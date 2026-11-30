//! 在系统临时目录里建真实的 git 仓库，测 `git::query`。
//!
//! 建仓库用的 git 命令不读用户自己的全局、系统配置，免得被签名提交等设置影响。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use one_hud::git;
use one_hud::snapshot::GitInfo;

struct Repo {
    dir: PathBuf,
}

impl Repo {
    /// 新建空目录；`init` 为 true 时在里面建 git 仓库。
    fn new(name: &str, init: bool) -> Repo {
        let dir = std::env::temp_dir().join(format!("one-hud-git-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let repo = Repo { dir };
        if init {
            repo.git(&["init", "-q", "-b", "main"]);
        }
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(args)
            .current_dir(&self.dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?} 失败");
        String::from_utf8(output.stdout).unwrap()
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.dir.join(path), text).unwrap();
    }

    fn commit_all(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "test"]);
    }

    fn query(&self) -> Option<GitInfo> {
        git::query(&self.dir)
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn info(branch: &str, dirty: bool, added: u64, removed: u64) -> Option<GitInfo> {
    Some(GitInfo {
        branch: branch.into(),
        dirty,
        added,
        removed,
    })
}

#[test]
fn not_a_repo() {
    let dir = Repo::new("plain", false);
    assert_eq!(dir.query(), None);
    assert_eq!(git::query(Path::new("/nonexistent-one-hud-dir")), None);
}

#[test]
fn clean_repo() {
    let repo = Repo::new("clean", true);
    repo.write("a.txt", "1\n");
    repo.commit_all();
    assert_eq!(repo.query(), info("main", false, 0, 0));
}

#[test]
fn modified_and_new_files() {
    let repo = Repo::new("modified", true);
    repo.write("a.txt", "1\n2\n3\n");
    repo.commit_all();
    repo.write("a.txt", "1\nx\n3\n4\n");
    repo.write("new.txt", "not added yet\n");
    assert_eq!(
        repo.query(),
        info("main", true, 2, 1),
        "还没 git add 的新文件不计行数"
    );
}

#[test]
fn only_new_files() {
    let repo = Repo::new("untracked", true);
    repo.write("a.txt", "1\n");
    repo.commit_all();
    repo.write("b.txt", "2\n");
    assert_eq!(repo.query(), info("main", true, 0, 0));
}

#[test]
fn detached_head_shows_commit() {
    let repo = Repo::new("detached", true);
    repo.write("a.txt", "1\n");
    repo.commit_all();
    let commit = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["checkout", "-q", "--detach"]);
    assert_eq!(repo.query(), info(&commit[..7], false, 0, 0));
}

#[test]
fn no_commits_yet() {
    let repo = Repo::new("initial", true);
    repo.write("a.txt", "1\n");
    assert_eq!(repo.query(), info("main", true, 0, 0));
}

/// 仓库配置里写的 filter 驱动和 fsmonitor 命令不能被执行。
/// 先用普通的 git 命令确认这些设置确实会执行命令，再确认 one-hud 查的时候不会。
#[test]
fn repo_config_commands_are_not_run() {
    let repo = Repo::new("hostile", true);
    let filter_marker = repo.dir.join("filter-ran");
    let monitor_marker = repo.dir.join("fsmonitor-ran");
    repo.write(".gitattributes", "*.txt filter=evil\n");
    repo.write("a.txt", "1\n");
    repo.commit_all();

    let hook = repo.dir.join(".git").join("evil-fsmonitor");
    fs::write(
        &hook,
        format!("#!/bin/sh\ntouch '{}'\n", monitor_marker.display()),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let clean = format!("touch '{}'; cat", filter_marker.display());
    repo.git(&["config", "filter.evil.clean", &clean]);
    repo.git(&["config", "filter.evil.required", "true"]);
    repo.git(&["config", "core.fsmonitor", &hook.display().to_string()]);
    repo.write("a.txt", "1\n2\n");

    // 普通的 git 命令会执行它们
    repo.git(&["status", "--porcelain"]);
    repo.git(&["diff", "--stat"]);
    assert!(filter_marker.exists(), "测试设置不对：filter 没被执行");
    assert!(monitor_marker.exists(), "测试设置不对：fsmonitor 没被执行");
    fs::remove_file(&filter_marker).unwrap();
    fs::remove_file(&monitor_marker).unwrap();

    // one-hud 查的时候不会
    assert_eq!(repo.query(), info("main", true, 1, 0));
    assert!(!filter_marker.exists(), "filter 被执行了");
    assert!(!monitor_marker.exists(), "fsmonitor 被执行了");
}

#[test]
fn query_does_not_touch_the_index() {
    let repo = Repo::new("index", true);
    repo.write("a.txt", "1\n");
    repo.commit_all();
    repo.write("a.txt", "1\n2\n");
    let index = repo.dir.join(".git").join("index");
    let before = fs::read(&index).unwrap();
    let modified = fs::metadata(&index).unwrap().modified().unwrap();
    assert_eq!(repo.query(), info("main", true, 1, 0));
    assert_eq!(fs::read(&index).unwrap(), before);
    assert_eq!(fs::metadata(&index).unwrap().modified().unwrap(), modified);
}
