//! `setup`、`uninstall` 两个命令共用的部分。规则见 docs/design/architecture.md 第八节。
//!
//! 读环境变量、标准输入、当前时间、程序位置都在这个文件里，读一次再往下传；
//! 两个命令的流程在 setup.rs、uninstall.rs。

mod backup;
mod settings;
mod setup;
mod ui;
mod uninstall;

pub use setup::setup;
pub use uninstall::uninstall;

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

use jiff::ZonedDateTime;
use serde_json::Value;

use crate::config::{self, Config, Lang};
use crate::hosts::{HOSTS, Host};
use settings::Settings;
use ui::{Selection, Text};

pub struct Options {
    /// 不提问，全部用默认答案（setup 会替换已有状态栏；uninstall 全部还原后删除程序和配置目录）
    pub yes: bool,
}

/// 两个命令都用到的外部信息。
struct Context {
    home: PathBuf,
    /// one-hud 自己的目录，`~/.config/one-hud`
    dir: PathBuf,
    /// 写进工具配置的程序路径，如 `~/.local/bin/one-hud`
    program: String,
    /// 程序的真实位置
    program_path: PathBuf,
    /// 标准输入是终端才提问；被脚本调用时不问
    interactive: bool,
    /// 备份文件名里的时间，如 `20261130-021500`
    stamp: String,
    lang_env: Option<String>,
}

impl Context {
    fn read() -> Result<Context, String> {
        let var = |key: &str| env::var(key).ok().filter(|v| !v.is_empty());
        let lang_env = var("LANG");
        let missing_home = || {
            ui::text(
                Config::load(None, lang_env.as_deref()).lang,
                Text::MissingHome,
            )
        };
        let home = var("HOME").ok_or_else(missing_home)?;
        let config_file = config::path(Some(&home), var("XDG_CONFIG_HOME").as_deref())
            .ok_or_else(missing_home)?;
        let dir = config_file
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(missing_home)?;
        let home = PathBuf::from(home);
        let program_path = env::current_exe()
            .and_then(fs::canonicalize)
            .map_err(|e| e.to_string())?;
        let now = ZonedDateTime::now();
        let stamp = format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            now.year(),
            now.month(),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        );
        Ok(Context {
            program: settings::program_for_command(&program_path, &home),
            home,
            dir,
            program_path,
            interactive: io::stdin().is_terminal(),
            stamp,
            lang_env,
        })
    }

    fn config_file(&self) -> PathBuf {
        self.dir.join("config.toml")
    }

    fn backups(&self) -> PathBuf {
        self.dir.join("backups")
    }

    /// 打印用的路径：用户主目录写成 `~`。
    fn show(&self, path: &Path) -> String {
        match path.strip_prefix(&self.home) {
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => path.display().to_string(),
        }
    }

    /// 本机装了的工具，以及各自的 `settings.json` 路径。
    fn installed_hosts(&self) -> Vec<(&'static dyn Host, PathBuf)> {
        let env = |key: &str| env::var(key).ok();
        HOSTS
            .iter()
            .copied()
            .filter_map(|host| {
                let dir = host.config_dir(&self.home, &env);
                dir.is_dir().then(|| (host, dir.join("settings.json")))
            })
            .collect()
    }

    /// 从带编号的清单里挑选，返回选中的下标（从 0 开始）；空表示取消。
    /// 加 `--yes` 或不在终端里运行时不问，全选。看不懂的回答重新问，最多三次。
    fn choose(&self, lang: Lang, opts: &Options, restore: bool, count: usize) -> Vec<usize> {
        if opts.yes || !self.interactive {
            return (0..count).collect();
        }
        for _ in 0..3 {
            let Some(answer) = self.ask(&ui::text(lang, Text::Choose { restore, count })) else {
                return Vec::new();
            };
            match ui::parse_selection(&answer, count) {
                Selection::All => return (0..count).collect(),
                Selection::Cancel => return Vec::new(),
                Selection::Some(picked) => return picked,
                Selection::Invalid => say(&ui::text(lang, Text::Unclear)),
            }
        }
        Vec::new()
    }

    /// 打印提问，读一行回答。按 Ctrl-D 结束输入或读取出错时返回空。
    fn ask(&self, prompt: &str) -> Option<String> {
        let mut out = io::stdout();
        let _ = write!(out, "{prompt}");
        let _ = out.flush();
        let mut answer = String::new();
        match io::stdin().read_line(&mut answer) {
            Ok(0) | Err(_) => {
                say("");
                None
            }
            Ok(_) => Some(answer),
        }
    }

    /// 改一个工具的状态栏：先备份原文件，再只改 `statusLine` 一项。
    /// 返回备份路径（用于打印）；原来没有这个文件时返回空，打印「新建了配置文件」。
    fn apply(
        &self,
        host: &dyn Host,
        settings: &mut Settings,
        value: Option<Value>,
    ) -> Result<Option<String>, String> {
        // 原来没有这个文件：存一份空配置当作备份，记下「安装前没有状态栏」，卸载时据此如实提示
        let content = settings.original.as_deref().unwrap_or(b"{}\n");
        let backup = backup::create(&self.backups(), host.name(), content, &self.stamp)
            .map_err(|e| e.to_string())?;
        let created = settings.original.is_none();
        settings.set_status_line(value);
        settings.write().map_err(|e| e.to_string())?;
        Ok((!created).then(|| self.show(&backup)))
    }
}

/// 清单的一行：要改动的工具带编号，不改动的留空对齐。
fn row(number: Option<usize>, name: &str, line: &str) -> String {
    let tag = number.map_or_else(String::new, |n| format!("{n})"));
    format!("  {tag:<3} {name:<16} {line}")
}

/// 打印一行；写失败（比如输出被关掉）直接忽略。
fn say(text: &str) {
    let _ = writeln!(io::stdout(), "{text}");
}

/// 部分失败时，每个失败已经打印过原因，返回空的错误信息，只让退出码为 1。
fn finish(ok: bool) -> Result<(), String> {
    if ok { Ok(()) } else { Err(String::new()) }
}
