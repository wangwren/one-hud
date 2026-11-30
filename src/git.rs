//! 查 git 分支和未提交的改动。运行外部命令只在这个文件里。
//!
//! 做法照 claude-hud 的 `collector.mjs`、`src/git.ts`（提交 936d537），细节见
//! docs/design/architecture.md 第十节「git 不缓存，每次刷新直接查」：
//! - 不加可选锁，免得和用户自己的 git 操作抢 `index.lock`
//! - 不弹密码、不联网
//! - 不执行仓库配置里写的命令：关掉 fsmonitor，清空仓库自己配置的 filter 驱动
//!   （仓库的配置和仓库里的文件一样不可信，而 git 会执行配置里写的命令）

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::sanitize::sanitize;
use crate::snapshot::GitInfo;

/// 每条 git 命令最多等多久
const TIMEOUT: Duration = Duration::from_secs(1);
/// 输出超过这么多就丢弃
const MAX_OUTPUT: u64 = 1024 * 1024;

/// 每条命令都加在最前面的参数。
const BASE_ARGS: &[&str] = &[
    "-c",
    "core.quotePath=false",
    "--no-optional-locks",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "protocol.allow=never",
];

const ENV: &[(&str, &str)] = &[
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GCM_INTERACTIVE", "Never"),
    ("GIT_NO_LAZY_FETCH", "1"),
];

#[derive(Debug, PartialEq)]
enum RunError {
    /// 超时或输出过大：仓库太大，退而只查分支名
    TooSlow,
    /// 没装 git、不是仓库等
    Failed,
}

/// 在 `dir` 里查分支和改动。不是 git 仓库、没装 git、查不出来，都返回空。
pub fn query(dir: &Path) -> Option<GitInfo> {
    let mut args: Vec<String> = BASE_ARGS.iter().map(|s| s.to_string()).collect();
    args.extend(filter_overrides(dir)?);
    let git = |extra: &[&str]| {
        let mut all = args.clone();
        all.extend(extra.iter().map(|s| s.to_string()));
        run("git", &all, dir, TIMEOUT)
    };

    let status = git(&[
        "status",
        "--porcelain=v2",
        "--branch",
        "-z",
        "--ignore-submodules=dirty",
    ]);
    let (mut info, has_commits) = match status {
        Ok((0, out)) => parse_status(&out)?,
        Err(RunError::TooSlow) => {
            let (code, out) = git(&["rev-parse", "--abbrev-ref", "HEAD"]).ok()?;
            let branch = String::from_utf8_lossy(&out).trim().to_string();
            if code != 0 || branch.is_empty() {
                return None;
            }
            let info = GitInfo {
                branch,
                ..GitInfo::default()
            };
            (info, false)
        }
        _ => return None,
    };
    if info.dirty && has_commits {
        let numstat = git(&[
            "diff-index",
            "-M",
            "--numstat",
            "-z",
            "--ignore-submodules=dirty",
            "HEAD",
        ]);
        if let Ok((0, out)) = numstat {
            (info.added, info.removed) = parse_numstat(&out);
        }
    }
    info.branch = sanitize(&info.branch);
    Some(info)
}

/// 找出仓库自己配置的 filter 驱动，返回清空它们的 `-c` 参数。
/// 驱动名有问题或查询失败时返回空，调用方就不再运行 git。
fn filter_overrides(dir: &Path) -> Option<Vec<String>> {
    let args = ["config", "--show-scope", "-z", "--get-regexp", "^filter\\."].map(String::from);
    match run("git", &args, dir, TIMEOUT) {
        // 没有任何 filter 配置时 git config 以 1 退出
        Ok((1, _)) => Some(Vec::new()),
        Ok((0, out)) => {
            let mut overrides = Vec::new();
            for name in untrusted_filters(&out)? {
                for setting in ["clean=", "process=", "required=false"] {
                    overrides.push("-c".to_string());
                    overrides.push(format!("filter.{name}.{setting}"));
                }
            }
            Some(overrides)
        }
        _ => None,
    }
}

/// 解析 `git config --show-scope -z --get-regexp` 的输出：`作用域\0键\n值\0` 重复。
/// 全局、系统两级是用户自己的配置，其余（仓库、工作树、被引入的文件等）都不可信。
fn untrusted_filters(out: &[u8]) -> Option<Vec<String>> {
    let text = String::from_utf8_lossy(out);
    let fields: Vec<&str> = text.split('\0').collect();
    let mut names: Vec<String> = Vec::new();
    for pair in fields.chunks(2) {
        let [scope, entry] = pair else { continue };
        if matches!(*scope, "global" | "system") {
            continue;
        }
        let key = entry.split('\n').next().unwrap_or_default();
        let name = key.strip_prefix("filter.")?.rsplit_once('.')?.0;
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        if !valid {
            return None;
        }
        if !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    Some(names)
}

/// 解析 `git status --porcelain=v2 --branch -z`：返回分支、是否有改动，以及是否已有提交。
fn parse_status(out: &[u8]) -> Option<(GitInfo, bool)> {
    let text = String::from_utf8_lossy(out);
    let (mut head, mut oid, mut dirty) = (None, None, false);
    let mut records = text.split('\0').filter(|r| !r.is_empty());
    while let Some(record) = records.next() {
        if let Some(value) = record.strip_prefix("# branch.head ") {
            head = Some(value.to_string());
        } else if let Some(value) = record.strip_prefix("# branch.oid ") {
            oid = Some(value.to_string());
        } else if !record.starts_with("# ") {
            // 改动、未合并、还没 git add 的新文件
            dirty = true;
            // 改名的记录后面跟着一段旧路径，跳过，免得把以「# 」开头的文件名当成分支信息
            if record.starts_with("2 ") {
                records.next();
            }
        }
    }
    let has_commits = oid.as_deref().is_some_and(|o| o != "(initial)");
    let branch = match head? {
        // 没在任何分支上：显示提交号前 7 位
        h if h == "(detached)" => oid?.chars().take(7).collect(),
        h => h,
    };
    let info = GitInfo {
        branch,
        dirty,
        ..GitInfo::default()
    };
    Some((info, has_commits))
}

/// 解析 `git diff-index -M --numstat -z`：`增\t删\t路径\0`；
/// 改名时路径为空，后面跟着旧路径、新路径两段。二进制文件是 `-\t-`，不计行数。
fn parse_numstat(out: &[u8]) -> (u64, u64) {
    let text = String::from_utf8_lossy(out);
    let mut records = text.split('\0');
    let (mut added, mut removed) = (0, 0);
    while let Some(record) = records.next() {
        let mut parts = record.splitn(3, '\t');
        let (Some(a), Some(r), Some(path)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        if path.is_empty() {
            records.next();
            records.next();
        }
        if let (Ok(a), Ok(r)) = (a.parse::<u64>(), r.parse::<u64>()) {
            added += a;
            removed += r;
        }
    }
    (added, removed)
}

/// 运行命令，最多等 `timeout`。返回退出码和标准输出。
fn run(
    program: &str,
    args: &[String],
    dir: &Path,
    timeout: Duration,
) -> Result<(i32, Vec<u8>), RunError> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .envs(ENV.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| RunError::Failed)?;
    let Some(stdout) = child.stdout.take() else {
        stop(&mut child);
        return Err(RunError::Failed);
    };

    // 另开线程读输出，主线程按时限等结果
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut buf = Vec::new();
        let read = stdout.take(MAX_OUTPUT + 1).read_to_end(&mut buf);
        let _ = sender.send(read.map(|_| buf));
    });
    let out = match receiver.recv_timeout(timeout) {
        Ok(Ok(buf)) if buf.len() as u64 <= MAX_OUTPUT => buf,
        Ok(Ok(_)) | Err(_) => {
            stop(&mut child);
            return Err(RunError::TooSlow);
        }
        Ok(Err(_)) => {
            stop(&mut child);
            return Err(RunError::Failed);
        }
    };
    match child.wait() {
        Ok(status) => Ok((status.code().unwrap_or(-1), out)),
        Err(_) => Err(RunError::Failed),
    }
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::time::Instant;

    #[test]
    fn status_on_branch() {
        let out = b"# branch.oid 0123456789abcdef\0# branch.head main\0";
        let (info, has_commits) = parse_status(out).unwrap();
        assert_eq!(info.branch, "main");
        assert!(!info.dirty);
        assert!(has_commits);
    }

    #[test]
    fn status_dirty_detached_and_initial() {
        let changed = b"# branch.oid 0123456789abcdef\0# branch.head (detached)\0? new.txt\0";
        let (info, _) = parse_status(changed).unwrap();
        assert_eq!(info.branch, "0123456");
        assert!(info.dirty, "还没 git add 的新文件也算改动");

        let renamed = b"# branch.oid 0123456789abcdef\0# branch.head main\0\
                        2 R. N... 100644 100644 100644 a b R100 new\0# branch.head evil\0";
        assert_eq!(parse_status(renamed).unwrap().0.branch, "main");

        let initial = b"# branch.oid (initial)\0# branch.head main\0";
        let (info, has_commits) = parse_status(initial).unwrap();
        assert_eq!(info.branch, "main");
        assert!(!has_commits);

        assert!(parse_status(b"").is_none(), "没有分支信息");
    }

    #[test]
    fn numstat_sums_lines_and_skips_binary_and_renames() {
        let out = b"3\t1\ta.txt\0-\t-\timage.png\0\
                    10\t0\t\0old\tname.txt\0new\tname.txt\0\
                    2\t5\tb.txt\0";
        assert_eq!(parse_numstat(out), (15, 6));
        assert_eq!(parse_numstat(b""), (0, 0));
    }

    #[test]
    fn filters_from_repo_config_are_untrusted() {
        let out = b"local\0filter.lfs.clean\ngit-lfs clean -- %f\0\
                    global\0filter.mine.clean\ncat\0\
                    worktree\0filter.lfs.process\ngit-lfs filter-process\0\
                    file\0filter.my-tool.v2.smudge\ncat\0";
        assert_eq!(
            untrusted_filters(out),
            Some(vec!["lfs".to_string(), "my-tool.v2".to_string()])
        );
    }

    #[test]
    fn strange_filter_names_stop_git() {
        let out = b"local\0filter.a b.clean\ncat\0";
        assert_eq!(untrusted_filters(out), None);
        assert_eq!(untrusted_filters(b""), Some(vec![]));
    }

    #[test]
    fn slow_command_is_killed() {
        let start = Instant::now();
        let result = run(
            "sleep",
            &["5".to_string()],
            Path::new("/"),
            Duration::from_millis(200),
        );
        assert_eq!(result, Err(RunError::TooSlow));
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn missing_program_fails() {
        let result = run("one-hud-no-such-program", &[], Path::new("/"), TIMEOUT);
        assert_eq!(result, Err(RunError::Failed));
    }
}
