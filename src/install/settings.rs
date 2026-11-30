//! 改工具的 `settings.json`：只动 `statusLine` 一项，其余内容、键顺序、缩进、末尾换行、
//! 文件权限都不变。规则见 docs/design/architecture.md 第八节。

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Map, Value, json};

const KEY: &str = "statusLine";
/// 新建的配置文件和识别不出权限时用的权限：只有自己能读写
const PRIVATE: u32 = 0o600;

#[derive(Debug)]
pub enum ReadError {
    Io(io::Error),
    /// 文件不是 JSON 对象，比如写了注释。这种文件不改
    NotJsonObject,
}

/// 读进来的 `settings.json`。
#[derive(Debug)]
pub struct Settings {
    /// 要写入的真实文件：`settings.json` 是链接时，是它指向的文件
    target: PathBuf,
    data: Map<String, Value>,
    indent: String,
    trailing_newline: bool,
    /// 原文件的权限；文件原本不存在时为空
    mode: Option<u32>,
    /// 原文件的内容，备份用；文件原本不存在时为空
    pub original: Option<Vec<u8>>,
}

impl Settings {
    /// 读配置文件。文件不存在时得到一份空配置，写入时新建。
    pub fn read(path: &Path) -> Result<Settings, ReadError> {
        if !path.exists() {
            return Ok(Settings {
                target: path.to_path_buf(),
                data: Map::new(),
                indent: "  ".to_string(),
                trailing_newline: true,
                mode: None,
                original: None,
            });
        }
        // 很多人用工具统一管理配置文件，settings.json 可能是链接：改它指向的文件，链接保留
        let target = fs::canonicalize(path).map_err(ReadError::Io)?;
        let raw = fs::read(&target).map_err(ReadError::Io)?;
        let mode = fs::metadata(&target)
            .map_err(ReadError::Io)?
            .permissions()
            .mode()
            & 0o7777;
        let text = String::from_utf8_lossy(&raw);
        let Ok(Value::Object(data)) = serde_json::from_str::<Value>(&text) else {
            return Err(ReadError::NotJsonObject);
        };
        Ok(Settings {
            target,
            data,
            indent: detect_indent(&text),
            trailing_newline: text.ends_with('\n'),
            mode: Some(mode),
            original: Some(raw),
        })
    }

    pub fn status_line(&self) -> Option<&Value> {
        self.data.get(KEY)
    }

    /// 设置或删除 `statusLine`。已有这一项时原位替换；删除时保持其余键的顺序。
    pub fn set_status_line(&mut self, value: Option<Value>) {
        match value {
            Some(value) => {
                self.data.insert(KEY.to_string(), value);
            }
            None => {
                self.data.shift_remove(KEY);
            }
        }
    }

    /// 写回文件：先写临时文件再改名替换，中途出错不会留下写了一半的配置。
    pub fn write(&self) -> io::Result<()> {
        let mut out = Vec::new();
        let formatter = PrettyFormatter::with_indent(self.indent.as_bytes());
        let mut serializer = Serializer::with_formatter(&mut out, formatter);
        Value::Object(self.data.clone()).serialize(&mut serializer)?;
        if self.trailing_newline {
            out.push(b'\n');
        }
        let name = self
            .target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let temp = self.target.with_file_name(format!(".{name}.one-hud-tmp"));
        let mode = self.mode.unwrap_or(PRIVATE);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&temp)?;
        file.write_all(&out)?;
        file.sync_all()?;
        fs::set_permissions(&temp, fs::Permissions::from_mode(mode))?;
        fs::rename(&temp, &self.target)
    }
}

/// 从原文件识别缩进：第一个以空白开头的行的开头空白；识别不出用 2 个空格。
fn detect_indent(text: &str) -> String {
    text.lines()
        .find_map(|line| {
            let indent: String = line
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect();
            (!indent.is_empty()).then_some(indent)
        })
        .unwrap_or_else(|| "  ".to_string())
}

/// one-hud 写进配置的状态栏。
pub fn one_hud_status_line(program: &str, host: &str) -> Value {
    json!({"type": "command", "command": format!("{program} --host={host}")})
}

/// 这个状态栏是不是 one-hud 的：命令里同时有 `one-hud` 和 `--host=<工具名>`。
pub fn is_one_hud(status_line: &Value, host: &str) -> bool {
    status_line
        .get("command")
        .and_then(Value::as_str)
        .is_some_and(|c| c.contains("one-hud") && c.contains(&format!("--host={host}")))
}

/// 写进配置的程序路径：在用户主目录下的写成 `~/...`，配置里不出现用户名；
/// 有空格或特殊字符时写成加单引号的完整路径（`~` 在引号里不会展开，所以不能两者兼用）。
pub fn program_for_command(program: &Path, home: &Path) -> String {
    let full = program.to_string_lossy();
    if let Ok(rest) = program.strip_prefix(home) {
        let rest = rest.to_string_lossy();
        if is_shell_safe(&rest) {
            return format!("~/{rest}");
        }
    }
    if is_shell_safe(&full) {
        full.into_owned()
    } else {
        format!("'{}'", full.replace('\'', r"'\''"))
    }
}

fn is_shell_safe(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '+'))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// 测试用的临时目录，测完删掉。
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir = std::env::temp_dir()
                .join(format!("one-hud-settings-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn indent_detection() {
        assert_eq!(detect_indent("{\n    \"a\": 1\n}"), "    ");
        assert_eq!(detect_indent("{\n\t\"a\": 1\n}"), "\t");
        assert_eq!(detect_indent("{\"a\": 1}"), "  ");
    }

    #[test]
    fn one_hud_detection() {
        let ours = one_hud_status_line("~/.local/bin/one-hud", "claude");
        assert!(is_one_hud(&ours, "claude"));
        assert!(!is_one_hud(&ours, "antigravity"));
        let other = json!({"type": "command", "command": "node claude-hud.js"});
        assert!(!is_one_hud(&other, "claude"));
        assert!(!is_one_hud(&json!("one-hud --host=claude"), "claude"));
    }

    #[test]
    fn program_path_in_command() {
        let home = Path::new("/Users/me");
        let p = |s: &str| program_for_command(Path::new(s), home);
        assert_eq!(p("/Users/me/.local/bin/one-hud"), "~/.local/bin/one-hud");
        assert_eq!(p("/opt/tools/one-hud"), "/opt/tools/one-hud");
        assert_eq!(
            p("/Users/me/my tools/one-hud"),
            "'/Users/me/my tools/one-hud'"
        );
        assert_eq!(p("/tmp/it's/one-hud"), r"'/tmp/it'\''s/one-hud'");
        let spaced_home = Path::new("/Users/John Smith");
        assert_eq!(
            program_for_command(
                Path::new("/Users/John Smith/.local/bin/one-hud"),
                spaced_home
            ),
            "~/.local/bin/one-hud",
            "~ 展开后的空格不会被拆开"
        );
    }

    #[test]
    fn round_trip_keeps_order_indent_and_permissions() {
        let dir = TempDir::new("round-trip");
        let path = dir.0.join("settings.json");
        let original = "{\n    \"z\": 1,\n    \"statusLine\": {\n        \"type\": \"command\"\n    },\n    \"a\": [],\n    \"中文\": \"值\"\n}\n";
        fs::write(&path, original).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();

        let mut settings = Settings::read(&path).unwrap();
        settings.set_status_line(Some(json!({"command": "x"})));
        settings.write().unwrap();
        let written = fs::read_to_string(&path).unwrap();
        assert!(
            written
                .starts_with("{\n    \"z\": 1,\n    \"statusLine\": {\n        \"command\": \"x\"")
        );
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o640
        );

        let mut settings = Settings::read(&path).unwrap();
        settings.set_status_line(Some(json!({"type": "command"})));
        settings.write().unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            original,
            "改回去后逐字节一致"
        );

        let mut settings = Settings::read(&path).unwrap();
        settings.set_status_line(None);
        settings.write().unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "{\n    \"z\": 1,\n    \"a\": [],\n    \"中文\": \"值\"\n}\n",
            "删除后其余键顺序不变"
        );
    }

    #[test]
    fn missing_file_is_created_private() {
        let dir = TempDir::new("missing");
        let path = dir.0.join("settings.json");
        let mut settings = Settings::read(&path).unwrap();
        assert!(settings.original.is_none());
        settings.set_status_line(Some(json!({"type": "command"})));
        settings.write().unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "{\n  \"statusLine\": {\n    \"type\": \"command\"\n  }\n}\n"
        );
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            PRIVATE
        );
    }

    #[test]
    fn json_with_comments_is_not_touched() {
        let dir = TempDir::new("comments");
        let path = dir.0.join("settings.json");
        fs::write(&path, "{\n  // note\n  \"a\": 1\n}\n").unwrap();
        assert!(matches!(
            Settings::read(&path),
            Err(ReadError::NotJsonObject)
        ));
        fs::write(&path, "[1, 2]").unwrap();
        assert!(matches!(
            Settings::read(&path),
            Err(ReadError::NotJsonObject)
        ));
    }

    #[test]
    fn symlink_is_kept() {
        let dir = TempDir::new("symlink");
        let real = dir.0.join("dotfiles-settings.json");
        let link = dir.0.join("settings.json");
        fs::write(&real, "{\n  \"a\": 1\n}\n").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let mut settings = Settings::read(&link).unwrap();
        settings.set_status_line(Some(json!({"type": "command"})));
        settings.write().unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(fs::read_to_string(&real).unwrap().contains("statusLine"));
    }
}
