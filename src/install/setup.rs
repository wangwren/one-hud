//! `one-hud setup`：选语言 → 扫描 → 列清单 → 确认 → 写入。规则见 docs/design/architecture.md 第八节。

use std::fs;
use std::os::unix::fs::DirBuilderExt;

use serde_json::Value;

use super::settings::{self, ReadError, Settings};
use super::ui::{self, Line, Text};
use super::{Context, Options, finish, row, say};
use crate::config::{Config, Lang};
use crate::sanitize::sanitize;

pub fn setup(opts: &Options) -> Result<(), String> {
    let ctx = Context::read()?;
    let lang = language(&ctx, opts)?;
    let hosts = ctx.installed_hosts();
    if hosts.is_empty() {
        say(&ui::text(lang, Text::NoTools));
        return Ok(());
    }
    say(&ui::text(lang, Text::Found(hosts.len())));
    let mut todo = Vec::new();
    let mut conflicts = Vec::new();
    for (host, path) in hosts {
        let name = host.display_name();
        let settings = match Settings::read(&path) {
            Ok(settings) => settings,
            Err(ReadError::NotJsonObject) => {
                say(&row(name, &ui::line(lang, Line::Unreadable)));
                let wanted = settings::one_hud_status_line(&ctx.program, host.name());
                let snippet = format!("\"statusLine\": {wanted}");
                say(&ui::text(
                    lang,
                    Text::ManualSnippet(&ctx.show(&path), &snippet),
                ));
                continue;
            }
            Err(ReadError::Io(e)) => {
                say(&ui::text(lang, Text::Failed(name, &e.to_string())));
                continue;
            }
        };
        let wanted = settings::one_hud_status_line(&ctx.program, host.name());
        let (line, new_value) = match settings.status_line() {
            None => (Line::Add, Some(wanted)),
            Some(current) if settings::is_one_hud(current, host.name()) => {
                if current.get("command") == wanted.get("command") {
                    (Line::AlreadyDone, None)
                } else {
                    // 只换程序路径，用户在这一项里加的其他设置（如 padding）保留
                    let mut updated = current.clone();
                    updated["command"] = wanted["command"].clone();
                    (Line::UpdatePath, Some(updated))
                }
            }
            Some(current) => {
                let old = describe(current);
                match on_conflict(ctx.interactive, opts.yes) {
                    OnConflict::Ask => {
                        say(&row(name, &ui::line(lang, Line::HasOther(&old))));
                        conflicts.push((host, settings, wanted));
                    }
                    OnConflict::Replace => {
                        say(&row(name, &ui::line(lang, Line::Replace(&old))));
                        todo.push((host, settings, wanted));
                    }
                    OnConflict::Skip => say(&row(name, &ui::line(lang, Line::SkipOther(&old)))),
                }
                continue;
            }
        };
        say(&row(name, &ui::line(lang, line)));
        if let Some(value) = new_value {
            todo.push((host, settings, value));
        }
    }
    // 列完清单，再逐个问已有别的状态栏的工具要不要替换，直接回车 = 替换
    for (host, settings, wanted) in conflicts {
        let question = ui::text(lang, Text::ReplaceAsk(host.display_name()));
        if ui::parse_yes(&ctx.ask(&question), true) {
            todo.push((host, settings, wanted));
        }
    }
    if todo.is_empty() {
        say(&ui::text(lang, Text::NothingToDo));
        return Ok(());
    }
    if !ctx.confirm(lang, opts) {
        say(&ui::text(lang, Text::Cancelled));
        return Ok(());
    }
    let mut ok = true;
    for (host, mut settings, value) in todo {
        let name = host.display_name();
        match ctx.apply(host, &mut settings, Some(value)) {
            Ok(backup) => say(&ui::text(lang, Text::Configured(name, backup.as_deref()))),
            Err(e) => {
                ok = false;
                say(&ui::text(lang, Text::Failed(name, &e)));
            }
        }
    }
    say(&ui::text(
        lang,
        Text::TakesEffect(&ctx.show(&ctx.config_file())),
    ));
    finish(ok)
}

/// 已经在用别的状态栏时怎么办。
#[derive(Debug, PartialEq)]
enum OnConflict {
    /// 在终端里运行：问用户
    Ask,
    /// 加了 `--yes`：按默认答案替换
    Replace,
    /// 被脚本调用、没法提问：跳过，不静默覆盖
    Skip,
}

fn on_conflict(interactive: bool, yes: bool) -> OnConflict {
    if yes {
        OnConflict::Replace
    } else if interactive {
        OnConflict::Ask
    } else {
        OnConflict::Skip
    }
}

/// `config.toml` 已存在就用里面的语言、不再问；不存在才问一次，然后生成它。
fn language(ctx: &Context, opts: &Options) -> Result<Lang, String> {
    let file = ctx.config_file();
    if file.exists() {
        return Ok(Config::load(Some(&file), ctx.lang_env.as_deref()).lang);
    }
    let guessed = Config::load(None, ctx.lang_env.as_deref()).lang;
    let lang = if ctx.interactive && !opts.yes {
        ui::parse_language(&ctx.ask(&ui::language_prompt(guessed)), guessed)
    } else {
        guessed
    };
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&ctx.dir)
        .and_then(|()| fs::write(&file, config_template(lang)))
        .map_err(|e| e.to_string())?;
    Ok(lang)
}

/// 第一次运行 setup 时生成的配置文件。
fn config_template(lang: Lang) -> String {
    match lang {
        Lang::Zh => "# one-hud 配置文件。改完后，状态栏下次刷新时生效。\n\n\
                     # 显示语言：zh（中文）或 en（英文）\nlanguage = \"zh\"\n"
            .to_string(),
        Lang::En => {
            "# one-hud config. Changes take effect the next time the status line refreshes.\n\n\
                     # Display language: zh (Chinese) or en (English)\nlanguage = \"en\"\n"
                .to_string()
        }
    }
}

/// 已有状态栏的摘要：优先显示命令，清洗后截短。
fn describe(status_line: &Value) -> String {
    let raw = match status_line.get("command").and_then(Value::as_str) {
        Some(command) => command.to_string(),
        None => status_line.to_string(),
    };
    ui::summary(&sanitize(&raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflict_handling() {
        assert_eq!(on_conflict(true, false), OnConflict::Ask);
        assert_eq!(on_conflict(true, true), OnConflict::Replace);
        assert_eq!(on_conflict(false, true), OnConflict::Replace);
        assert_eq!(
            on_conflict(false, false),
            OnConflict::Skip,
            "没法提问时不静默覆盖"
        );
    }
}
