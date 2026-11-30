//! 备份：改工具配置前把整个原文件存一份，卸载时从备份里找出安装前的状态栏。
//!
//! 位置 `~/.config/one-hud/backups/`，文件名 `<工具名>-settings.json.<年月日-时分秒>.bak`，
//! 同一秒内重复就加 `-2` 等后缀。Claude 的配置里可能有用户写在 `env` 里的密钥，
//! 所以目录权限 0700、文件权限 0600。

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// 存一份备份，返回备份文件的路径。`stamp` 形如 `20261130-021500`。
pub fn create(dir: &Path, host: &str, content: &[u8], stamp: &str) -> io::Result<PathBuf> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    for seq in 1.. {
        let suffix = if seq == 1 {
            String::new()
        } else {
            format!("-{seq}")
        };
        let path = dir.join(format!("{host}-settings.json.{stamp}{suffix}.bak"));
        let opened = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path);
        match opened {
            Ok(mut file) => {
                file.write_all(content)?;
                file.sync_all()?;
                return Ok(path);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("没有可用的备份文件名"))
}

/// 这个工具的全部备份，最新的在前。
pub fn list(dir: &Path, host: &str) -> Vec<PathBuf> {
    let prefix = format!("{host}-settings.json.");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<((String, u32), PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let middle = name.strip_prefix(&prefix)?.strip_suffix(".bak")?;
            Some((sort_key(middle)?, entry.path()))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, path)| path).collect()
}

/// `20261130-021500` 或 `20261130-021500-2` → (时间, 序号)。直接按文件名排序不行：
/// `-2` 排在 `.bak` 前面，会把同一秒里后建的备份排到前面去。
fn sort_key(middle: &str) -> Option<(String, u32)> {
    let mut parts = middle.splitn(3, '-');
    let (date, time) = (parts.next()?, parts.next()?);
    let valid = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    if !valid(date, 8) || !valid(time, 6) {
        return None;
    }
    let seq = match parts.next() {
        Some(seq) => seq.parse().ok()?,
        None => 1,
    };
    Some((format!("{date}{time}"), seq))
}

/// 安装前的状态栏，从这个工具最近一份「状态栏不是 one-hud」的备份里取。
/// 返回值：外层为空表示找不到可用的备份；`Some(None)` 表示安装前没有这一项。
pub fn previous_status_line(
    dir: &Path,
    host: &str,
    is_one_hud: impl Fn(&Value) -> bool,
) -> Option<Option<Value>> {
    list(dir, host).into_iter().find_map(|path| {
        let text = fs::read_to_string(path).ok()?;
        let Ok(Value::Object(mut data)) = serde_json::from_str::<Value>(&text) else {
            return None;
        };
        match data.shift_remove("statusLine") {
            Some(line) if is_one_hud(&line) => None,
            other => Some(other),
        }
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir =
                std::env::temp_dir().join(format!("one-hud-backup-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn ours(line: &Value) -> bool {
        line.get("command")
            .and_then(Value::as_str)
            .is_some_and(|c| c.contains("one-hud"))
    }

    #[test]
    fn creates_private_backups_without_overwriting() {
        let dir = TempDir::new("create");
        let first = create(&dir.0, "claude", b"one", "20261130-021500").unwrap();
        let second = create(&dir.0, "claude", b"two", "20261130-021500").unwrap();
        assert!(first.ends_with("claude-settings.json.20261130-021500.bak"));
        assert!(second.ends_with("claude-settings.json.20261130-021500-2.bak"));
        assert_eq!(fs::read(&first).unwrap(), b"one");
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&first), 0o600);
        assert_eq!(mode(&dir.0), 0o700);
    }

    #[test]
    fn lists_newest_first_per_host() {
        let dir = TempDir::new("list");
        create(&dir.0, "claude", b"a", "20261129-235959").unwrap();
        create(&dir.0, "claude", b"b", "20261130-021500").unwrap();
        create(&dir.0, "claude", b"c", "20261130-021500").unwrap();
        create(&dir.0, "antigravity", b"d", "20261231-000000").unwrap();
        fs::write(dir.0.join("claude-settings.json.junk.bak"), b"x").unwrap();
        let contents: Vec<_> = list(&dir.0, "claude")
            .iter()
            .map(|p| fs::read(p).unwrap())
            .collect();
        assert_eq!(contents, [b"c", b"b", b"a"]);
        assert!(list(&dir.0.join("missing"), "claude").is_empty());
    }

    #[test]
    fn finds_status_line_before_install() {
        let dir = TempDir::new("previous");
        let backup = |json: &str, stamp: &str| {
            create(&dir.0, "claude", json.as_bytes(), stamp).unwrap();
        };
        assert_eq!(
            previous_status_line(&dir.0, "claude", ours),
            None,
            "没有备份"
        );

        backup(
            r#"{"statusLine": {"command": "claude-hud"}}"#,
            "20261130-010000",
        );
        backup(
            r#"{"statusLine": {"command": "one-hud --host=claude"}}"#,
            "20261130-020000",
        );
        backup("not json", "20261130-030000");
        assert_eq!(
            previous_status_line(&dir.0, "claude", ours),
            Some(Some(serde_json::json!({"command": "claude-hud"}))),
            "跳过 one-hud 自己的和读不出来的备份"
        );

        backup(r#"{"theme": "dark"}"#, "20261130-040000");
        assert_eq!(
            previous_status_line(&dir.0, "claude", ours),
            Some(None),
            "安装前没有状态栏"
        );
    }
}
