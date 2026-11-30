//! `one-hud uninstall`：找出安装前的状态栏 → 列清单 → 确认 → 还原 → 问是否删除程序。
//! 规则见 docs/design/architecture.md 第八节。

use std::fs;
use std::io;

use super::backup;
use super::settings::{self, Settings};
use super::ui::{self, Line, Text};
use super::{Context, Options, finish, row, say};
use crate::config::{Config, Lang};

pub fn uninstall(opts: &Options) -> Result<(), String> {
    let ctx = Context::read()?;
    let lang = Config::load(Some(&ctx.config_file()), ctx.lang_env.as_deref()).lang;
    let mut todo = Vec::new();
    for (host, path) in ctx.installed_hosts() {
        let Ok(settings) = Settings::read(&path) else {
            continue;
        };
        if !settings
            .status_line()
            .is_some_and(|line| settings::is_one_hud(line, host.name()))
        {
            continue;
        }
        let previous = backup::previous_status_line(&ctx.backups(), host.name(), |line| {
            settings::is_one_hud(line, host.name())
        });
        todo.push((host, settings, previous));
    }
    let mut ok = true;
    if todo.is_empty() {
        say(&ui::text(lang, Text::NotInUse));
    } else {
        say(&ui::text(lang, Text::UninstallHeader(todo.len())));
        let backups = ctx.show(&ctx.backups());
        for (host, _, previous) in &todo {
            let line = match previous {
                Some(Some(_)) => Line::Restore,
                Some(None) => Line::Remove,
                None => Line::RemoveNoBackup(&backups),
            };
            say(&row(host.display_name(), &ui::line(lang, line)));
        }
        if !ctx.confirm(lang, opts) {
            say(&ui::text(lang, Text::Cancelled));
            return Ok(());
        }
        for (host, mut settings, previous) in todo {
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
    offer_delete(&ctx, lang, opts);
    finish(ok)
}

/// 卸载最后：问是否删除程序和配置目录，默认不删；不问的情况下只打印删除用的命令。
fn offer_delete(ctx: &Context, lang: Lang, opts: &Options) {
    let (program, dir) = (ctx.show(&ctx.program_path), ctx.show(&ctx.dir));
    let delete = ctx.interactive
        && !opts.yes
        && ui::parse_yes(
            &ctx.ask(&ui::text(lang, Text::DeleteAsk(&program, &dir))),
            false,
        );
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
