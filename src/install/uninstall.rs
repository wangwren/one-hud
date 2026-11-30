//! `one-hud uninstall`：找出安装前的状态栏 → 列出带编号的清单 → 挑选 → 还原 →
//! 没有工具再用 one-hud 时问是否删除程序。
//! 规则见 docs/design/architecture.md 第八节。

use std::fs;
use std::io;
use std::path::Path;

use super::backup;
use super::settings::{self, Settings};
use super::ui::{self, Line, Text};
use super::{Context, Options, finish, row, say};
use crate::config::{Config, Lang};
use crate::hosts::Host;

pub fn uninstall(opts: &Options) -> Result<(), String> {
    let ctx = Context::read()?;
    let lang = Config::load(Some(&ctx.config_file()), ctx.lang_env.as_deref()).lang;
    let hosts = ctx.installed_hosts();
    // 在用 one-hud 的工具：(工具, 配置文件, 安装前的状态栏)，清单里按这个顺序编号
    let mut todo = Vec::new();
    let mut unreadable = Vec::new();
    for (host, path) in &hosts {
        match Settings::read(path) {
            Ok(settings) if uses_one_hud(*host, path) => {
                let previous = backup::previous_status_line(&ctx.backups(), host.name(), |line| {
                    settings::is_one_hud(line, host.name())
                });
                todo.push((*host, settings, previous));
            }
            Err(_) if uses_one_hud(*host, path) => unreadable.push((*host, path)),
            _ => {}
        }
    }
    let mut ok = true;
    if todo.is_empty() && unreadable.is_empty() {
        say(&ui::text(lang, Text::NotInUse));
    } else {
        say(&ui::text(lang, Text::UninstallHeader));
        let backups = ctx.show(&ctx.backups());
        for (i, (host, _, previous)) in todo.iter().enumerate() {
            let line = match previous {
                Some(Some(_)) => Line::Restore,
                Some(None) => Line::Remove,
                None => Line::RemoveNoBackup(&backups),
            };
            say(&row(
                Some(i + 1),
                host.display_name(),
                &ui::line(lang, line),
            ));
        }
        for (host, path) in &unreadable {
            say(&row(
                None,
                host.display_name(),
                &ui::line(lang, Line::Unreadable),
            ));
            say(&ui::text(lang, Text::ManualRemove(&ctx.show(path))));
        }
        let chosen = if todo.is_empty() {
            Vec::new()
        } else {
            ctx.choose(lang, opts, true, todo.len())
        };
        if !todo.is_empty() && chosen.is_empty() {
            say(&ui::text(lang, Text::Cancelled));
            return Ok(());
        }
        for (i, (host, mut settings, previous)) in todo.into_iter().enumerate() {
            if !chosen.contains(&i) {
                continue;
            }
            let name = host.display_name();
            match ctx.apply(host, &mut settings, previous.flatten()) {
                Ok(backup) => say(&ui::text(lang, Text::Restored(name, backup.as_deref()))),
                Err(e) => {
                    ok = false;
                    say(&ui::text(lang, Text::Failed(name, &e)));
                }
            }
        }
    }
    // 还原完重新检查：还有工具在用 one-hud 就不问删除程序，免得删了程序让它的状态栏坏掉
    let still: Vec<&str> = hosts
        .iter()
        .filter(|(host, path)| uses_one_hud(*host, path))
        .map(|(host, _)| host.display_name())
        .collect();
    if still.is_empty() {
        offer_delete(&ctx, lang, opts);
    } else {
        say(&ui::text(lang, Text::StillInUse(&still.join(", "))));
    }
    finish(ok)
}

/// 这个工具现在是不是在用 one-hud。配置文件读不出来时，看原文里有没有 one-hud 的命令；
/// 连原文都读不了，就当作还在用。
fn uses_one_hud(host: &dyn Host, path: &Path) -> bool {
    match Settings::read(path) {
        Ok(settings) => settings
            .status_line()
            .is_some_and(|line| settings::is_one_hud(line, host.name())),
        Err(_) => fs::read_to_string(path).map_or(true, |text| {
            text.contains("one-hud") && text.contains(&format!("--host={}", host.name()))
        }),
    }
}

/// 卸载最后：问是否删除程序和配置目录，直接回车 = 删除。只在所有工具都已还原、
/// 备份用不上时才会走到这里。加 `--yes` 按默认答案删除；被脚本调用又没加 `--yes` 时
/// 没法确认，不删，只打印删除用的命令。
fn offer_delete(ctx: &Context, lang: Lang, opts: &Options) {
    let (program, dir) = (ctx.show(&ctx.program_path), ctx.show(&ctx.dir));
    let delete = if opts.yes {
        true
    } else if ctx.interactive {
        ctx.ask(&ui::text(lang, Text::DeleteAsk(&program, &dir)))
            .is_some_and(|answer| ui::parse_yes(&answer, true))
    } else {
        false
    };
    if !delete {
        say(&ui::text(lang, Text::DeleteHint(&program, &dir)));
        return;
    }
    let removed =
        fs::remove_file(&ctx.program_path).and_then(|()| match fs::remove_dir_all(&ctx.dir) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        });
    match removed {
        Ok(()) => say(&ui::text(lang, Text::Deleted)),
        Err(e) => say(&ui::text(lang, Text::Failed("one-hud", &e.to_string()))),
    }
}
