//! 安装与卸载：直接运行编译好的程序，`HOME` 指向临时目录，在里面造出两个工具的配置。
//! 标准输入不是终端，所以程序不提问：没加 `--yes` 时按「被脚本调用」的规则处理，
//! 加了 `--yes` 时全部用默认答案。在终端里逐个提问的流程要人来测。
//! 不要在这里运行 `uninstall --yes`：它按默认答案会删掉程序本身，也就是被测的这个程序。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 原来用着别的状态栏，4 空格缩进，权限 0644。
const OTHER: &str = r#"{
    "env": {
        "FOO": "bar"
    },
    "statusLine": {
        "type": "command",
        "command": "node /x/claude-hud.js"
    },
    "theme": "dark"
}
"#;

struct Home {
    dir: PathBuf,
}

impl Home {
    fn new(name: &str) -> Home {
        let dir =
            std::env::temp_dir().join(format!("one-hud-install-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Home { dir }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.path(rel)).unwrap()
    }

    fn backups(&self) -> Vec<PathBuf> {
        match fs::read_dir(self.path(".config/one-hud/backups")) {
            Ok(entries) => entries.map(|e| e.unwrap().path()).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// 运行程序，返回 (是否成功, 标准输出)。
    fn run(&self, args: &[&str], env: &[(&str, &str)]) -> (bool, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_one-hud"));
        command
            .args(args)
            .env("HOME", &self.dir)
            .env("LANG", "en_US.UTF-8")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("CLAUDE_CONFIG_DIR")
            .stdin(Stdio::null())
            .stderr(Stdio::null());
        for (key, value) in env {
            command.env(key, value);
        }
        let output = command.output().unwrap();
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
        )
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// setup 写进配置的命令：程序在临时用户目录之外，写的是完整路径。
fn one_hud_command(host: &str) -> String {
    let program = fs::canonicalize(env!("CARGO_BIN_EXE_one-hud")).unwrap();
    format!("{} --host={host}", program.display())
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn keeps_other_status_line_by_default() {
    let home = Home::new("keep");
    home.write(".claude/settings.json", OTHER);
    let (ok, out) = home.run(&["setup"], &[]);
    assert!(ok);
    assert!(
        out.contains("skipped (to replace it, run `one-hud setup` in a terminal)"),
        "被脚本调用时没法提问，不静默覆盖：{out}"
    );
    assert_eq!(home.read(".claude/settings.json"), OTHER);
    assert!(home.backups().is_empty());
}

#[test]
fn yes_replaces_then_uninstall_restores_exactly() {
    let home = Home::new("replace");
    let settings = ".claude/settings.json";
    home.write(settings, OTHER);
    fs::set_permissions(home.path(settings), fs::Permissions::from_mode(0o644)).unwrap();

    let (ok, out) = home.run(&["setup", "--yes"], &[]);
    assert!(ok, "{out}");
    let expected = OTHER.replace("node /x/claude-hud.js", &one_hud_command("claude"));
    assert_eq!(
        home.read(settings),
        expected,
        "只换了 statusLine，顺序和缩进不变"
    );
    assert_eq!(mode(&home.path(settings)), 0o644);
    let backups = home.backups();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), OTHER);
    assert_eq!(mode(&backups[0]), 0o600);
    assert_eq!(mode(&home.path(".config/one-hud/backups")), 0o700);

    let (ok, out) = home.run(&["uninstall"], &[]);
    assert!(ok, "{out}");
    assert!(
        out.contains("restore the status line from before one-hud"),
        "{out}"
    );
    assert_eq!(home.read(settings), OTHER, "和 setup 之前逐字节一致");
    assert!(
        out.contains("rm -r ~/.config/one-hud"),
        "不在终端里运行时不删，只打印命令"
    );
    assert!(home.path(".config/one-hud").exists());
}

#[test]
fn uninstall_keeps_changes_made_after_setup() {
    let home = Home::new("later-change");
    let settings = ".claude/settings.json";
    home.write(settings, OTHER);
    home.run(&["setup", "--yes"], &[]);
    let changed = home.read(settings).replace(
        "\"theme\": \"dark\"",
        "\"theme\": \"light\",\n    \"model\": \"opus\"",
    );
    home.write(settings, &changed);

    home.run(&["uninstall"], &[]);
    let expected = OTHER.replace(
        "\"theme\": \"dark\"",
        "\"theme\": \"light\",\n    \"model\": \"opus\"",
    );
    assert_eq!(home.read(settings), expected);
}

#[test]
fn creates_missing_settings_file() {
    let home = Home::new("create");
    fs::create_dir_all(home.path(".gemini/antigravity-cli")).unwrap();
    let settings = ".gemini/antigravity-cli/settings.json";

    let (ok, out) = home.run(&["setup"], &[]);
    assert!(ok, "{out}");
    assert!(out.contains("Antigravity CLI"), "{out}");
    let written: serde_json::Value = serde_json::from_str(&home.read(settings)).unwrap();
    assert_eq!(
        written["statusLine"]["command"],
        one_hud_command("antigravity")
    );
    assert_eq!(mode(&home.path(settings)), 0o600);
    assert!(out.contains("created the settings file"), "{out}");
    let backups = home.backups();
    assert_eq!(backups.len(), 1, "原来没有文件，存一份空配置当备份");
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), "{}\n");

    let (ok, out) = home.run(&["uninstall"], &[]);
    assert!(ok, "{out}");
    assert!(out.contains("there was none before one-hud"), "{out}");
    assert_eq!(home.read(settings), "{}\n");
}

#[test]
fn json_with_comments_is_skipped() {
    let home = Home::new("comments");
    let text = "{\n  // my settings\n  \"theme\": \"dark\"\n}\n";
    home.write(".claude/settings.json", text);
    let (ok, out) = home.run(&["setup"], &[]);
    assert!(ok);
    assert!(out.contains("not plain JSON"), "{out}");
    assert!(
        out.contains("\"statusLine\": {"),
        "打印需要手动加的那一段：{out}"
    );
    assert_eq!(home.read(".claude/settings.json"), text);
}

#[test]
fn running_setup_twice_changes_nothing() {
    let home = Home::new("twice");
    home.write(".claude/settings.json", "{\n  \"theme\": \"dark\"\n}\n");
    home.run(&["setup"], &[]);
    let after_first = home.read(".claude/settings.json");
    let backups = home.backups().len();

    let (ok, out) = home.run(&["setup"], &[]);
    assert!(ok);
    assert!(out.contains("already uses one-hud"), "{out}");
    assert!(out.contains("Nothing to change"), "{out}");
    assert_eq!(home.read(".claude/settings.json"), after_first);
    assert_eq!(home.backups().len(), backups);
}

#[test]
fn moved_program_updates_only_the_path() {
    let home = Home::new("moved");
    home.write(
        ".claude/settings.json",
        "{\n  \"statusLine\": {\n    \"type\": \"command\",\n    \"command\": \"~/old/one-hud --host=claude\",\n    \"padding\": 1\n  }\n}\n",
    );
    let (_, out) = home.run(&["setup"], &[]);
    assert!(out.contains("→ update the path"), "{out}");
    let written: serde_json::Value =
        serde_json::from_str(&home.read(".claude/settings.json")).unwrap();
    assert_eq!(written["statusLine"]["command"], one_hud_command("claude"));
    assert_eq!(written["statusLine"]["padding"], 1, "用户加的 padding 保留");
}

#[test]
fn symlinked_settings_stay_a_link() {
    let home = Home::new("symlink");
    home.write(
        "dotfiles/claude-settings.json",
        "{\n  \"theme\": \"dark\"\n}\n",
    );
    fs::create_dir_all(home.path(".claude")).unwrap();
    std::os::unix::fs::symlink(
        home.path("dotfiles/claude-settings.json"),
        home.path(".claude/settings.json"),
    )
    .unwrap();

    let (ok, out) = home.run(&["setup"], &[]);
    assert!(ok, "{out}");
    let link = fs::symlink_metadata(home.path(".claude/settings.json")).unwrap();
    assert!(link.file_type().is_symlink());
    assert!(
        home.read("dotfiles/claude-settings.json")
            .contains("one-hud")
    );
}

#[test]
fn respects_claude_config_dir() {
    let home = Home::new("config-dir");
    home.write("custom-claude/settings.json", "{}\n");
    let custom = home.path("custom-claude");
    let (ok, out) = home.run(
        &["setup"],
        &[("CLAUDE_CONFIG_DIR", custom.to_str().unwrap())],
    );
    assert!(ok, "{out}");
    assert!(home.read("custom-claude/settings.json").contains("one-hud"));
    assert!(!home.path(".claude").exists());
}

#[test]
fn config_file_is_created_once() {
    let home = Home::new("config");
    home.write(".claude/settings.json", "{}\n");
    home.run(&["setup"], &[]);
    assert!(
        home.read(".config/one-hud/config.toml")
            .contains("language = \"en\"")
    );

    let home = Home::new("config-existing");
    home.write(".claude/settings.json", "{}\n");
    home.write(".config/one-hud/config.toml", "language = \"zh\"\n");
    let (_, out) = home.run(&["setup"], &[]);
    assert!(out.contains("发现 1 个工具"), "已有配置的语言优先：{out}");
    assert_eq!(
        home.read(".config/one-hud/config.toml"),
        "language = \"zh\"\n"
    );
}

#[test]
fn no_tools_and_no_home() {
    let home = Home::new("empty");
    let (ok, out) = home.run(&["setup"], &[]);
    assert!(ok);
    assert!(out.contains("nothing changed"), "{out}");
    let (ok, out) = home.run(&["uninstall"], &[]);
    assert!(ok);
    assert!(out.contains("No tool is using one-hud"), "{out}");

    let (ok, _) = home.run(&["setup"], &[("HOME", "")]);
    assert!(!ok, "没有 HOME 时报错，退出码 1");
}

#[test]
fn program_is_kept_while_a_tool_still_uses_it() {
    let home = Home::new("still-in-use");
    home.write(".claude/settings.json", OTHER);
    home.run(&["setup", "--yes"], &[]);
    // Antigravity 的配置写了注释，读不出来，但里面配着 one-hud
    home.write(
        ".gemini/antigravity-cli/settings.json",
        "{\n  // mine\n  \"statusLine\": {\"command\": \"one-hud --host=antigravity\"}\n}\n",
    );
    let (ok, out) = home.run(&["uninstall"], &[]);
    assert!(ok, "{out}");
    assert_eq!(home.read(".claude/settings.json"), OTHER);
    assert!(
        out.contains("Remove the statusLine entry"),
        "提示手动删除：{out}"
    );
    assert!(out.contains("Antigravity CLI still use one-hud"), "{out}");
    assert!(!out.contains("rm -r"), "还有工具在用，不提删除程序：{out}");
}
