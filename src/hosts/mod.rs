//! 每个工具一个文件，负责把它的 JSON 换成统一快照。
//!
//! 转换之后的代码不再知道是哪个工具调用的。接入新工具：新增一个文件，在 `HOSTS` 里加一行。
//!
//! JSON 先读成通用的 `Value`，再按路径逐个取字段：某个字段缺失或类型不对，只少显示一项，
//! 不会整份数据读不出来。

mod antigravity;
mod claude;

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::sanitize::sanitize;
use crate::snapshot::Snapshot;

/// 转换时用到的全部输入。环境变量、当前时间由 statusline 读好传进来。
pub struct HostInput<'a> {
    /// 工具从标准输入交过来的 JSON；读不出来时是空对象
    pub json: &'a Value,
    /// 环境变量 `COLUMNS`
    pub columns: Option<usize>,
    /// 当前时间，秒级时间戳
    pub now: i64,
}

/// 读环境变量的函数。hosts 不直接读环境变量，由调用方传进来，测试时可以传假的。
pub type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>;

pub trait Host: Sync {
    /// 命令参数 `--host=` 后面写的名字
    fn name(&self) -> &'static str;
    /// 给人看的名字，如 `Claude Code`
    fn display_name(&self) -> &'static str;
    fn to_snapshot(&self, input: &HostInput) -> Snapshot;
    /// 这个工具的配置目录：目录存在才算装了这个工具，状态栏配置在目录下的 `settings.json`。
    fn config_dir(&self, home: &Path, env: EnvLookup) -> PathBuf;
}

/// 登记列表：支持的全部工具。
pub static HOSTS: &[&dyn Host] = &[&claude::Claude, &antigravity::Antigravity];

/// 按 `--host=` 的名字找到对应的工具。
pub fn find(name: &str) -> Option<&'static dyn Host> {
    HOSTS.iter().copied().find(|host| host.name() == name)
}

/// 按路径取字段，如 `["cost", "total_usd"]`。
fn field<'a>(json: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(json, |value, key| value.get(key))
}

/// 取文字字段：去掉首尾空白、清洗控制字符；空字符串当作没有。
fn text(json: &Value, path: &[&str]) -> Option<String> {
    let raw = field(json, path)?.as_str()?.trim();
    (!raw.is_empty()).then(|| sanitize(raw))
}

/// 取数字字段：只接受有限的非负数。
fn number(json: &Value, path: &[&str]) -> Option<f64> {
    field(json, path)?
        .as_f64()
        .filter(|n| n.is_finite() && *n >= 0.0)
}

/// 项目名和查 git 的目录。两个工具的字段同名，共用这一段。
///
/// 项目名取 `workspace.project_dir` 的最后一级，没有再用 `workspace.current_dir`、`cwd`；
/// git 在 `workspace.current_dir`（没有就用 `cwd`）里查。
fn locate(json: &Value) -> (Option<String>, Option<PathBuf>) {
    let raw = |path: &[&str]| {
        field(json, path)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    };
    let current = raw(&["workspace", "current_dir"]).or_else(|| raw(&["cwd"]));
    let project = raw(&["workspace", "project_dir"])
        .or(current)
        .and_then(|dir| Path::new(dir).file_name())
        .map(|name| sanitize(&name.to_string_lossy()));
    (project, current.map(PathBuf::from))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_registered_hosts() {
        assert_eq!(find("claude").map(|h| h.name()), Some("claude"));
        assert_eq!(find("antigravity").map(|h| h.name()), Some("antigravity"));
        assert!(find("codex").is_none());
    }

    #[test]
    fn config_dirs() {
        let home = Path::new("/h");
        let dir = |name: &str, env: EnvLookup| find(name).map(|h| h.config_dir(home, env));
        let unset = |_: &str| None;
        let custom = |key: &str| (key == "CLAUDE_CONFIG_DIR").then(|| "/custom".to_string());
        let empty = |_: &str| Some(String::new());
        assert_eq!(dir("claude", &unset), Some(PathBuf::from("/h/.claude")));
        assert_eq!(dir("claude", &custom), Some(PathBuf::from("/custom")));
        assert_eq!(dir("claude", &empty), Some(PathBuf::from("/h/.claude")));
        assert_eq!(
            dir("antigravity", &custom),
            Some(PathBuf::from("/h/.gemini/antigravity-cli"))
        );
    }

    #[test]
    fn text_is_trimmed_and_sanitized() {
        let json = json!({"a": {"b": "  x\u{1b}[2Jy "}, "empty": "  ", "n": 3});
        assert_eq!(text(&json, &["a", "b"]).as_deref(), Some("x?[2Jy"));
        assert_eq!(text(&json, &["empty"]), None);
        assert_eq!(text(&json, &["n"]), None, "类型不对");
        assert_eq!(text(&json, &["a", "missing"]), None);
    }

    #[test]
    fn number_rejects_bad_values() {
        let json = json!({"ok": 1.5, "neg": -1, "str": "2", "null": null});
        assert_eq!(number(&json, &["ok"]), Some(1.5));
        assert_eq!(number(&json, &["neg"]), None);
        assert_eq!(number(&json, &["str"]), None);
        assert_eq!(number(&json, &["null"]), None);
    }

    #[test]
    fn locate_prefers_project_dir_for_name_and_current_dir_for_git() {
        let json = json!({
            "cwd": "/w/repo/sub",
            "workspace": {"current_dir": "/w/repo/sub", "project_dir": "/w/repo"}
        });
        let (project, dir) = locate(&json);
        assert_eq!(project.as_deref(), Some("repo"));
        assert_eq!(dir, Some(PathBuf::from("/w/repo/sub")));
    }

    #[test]
    fn locate_falls_back_to_cwd() {
        let (project, dir) = locate(&json!({"cwd": "/w/a\u{1b}b"}));
        assert_eq!(project.as_deref(), Some("a?b"));
        assert_eq!(
            dir,
            Some(PathBuf::from("/w/a\u{1b}b")),
            "交给 git 的路径保持原样"
        );
        assert_eq!(locate(&json!({"cwd": "/"})).0, None);
        assert_eq!(locate(&json!({})), (None, None));
    }
}
