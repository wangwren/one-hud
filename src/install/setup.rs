//! `one-hud setup`：选语言 → 扫描 → 列出带编号的清单 → 挑选 → 写入。规则见 docs/design/architecture.md 第八节。

use std::fs;
use std::os::unix::fs::DirBuilderExt;

use serde_json::Value;

use super::settings::{self, ReadError, Settings};
use super::ui::{self, Line, Text};
use super::{Context, Options, finish, row, say};
use crate::config::{Config, Lang};
use crate::hosts::Host;
use crate::sanitize::sanitize;

/// 要改动的一个工具：(工具, 配置文件, 新的 statusLine)。
type Item = (&'static dyn Host, Settings, Value);

pub fn setup(opts: &Options) -> Result<(), String> {
    let ctx = Context::read()?;
    let lang = language(&ctx, opts)?;
    let hosts = ctx.installed_hosts();
    if hosts.is_empty() {
        say(&ui::text(lang, Text::NoTools));
        return Ok(());
    }
    say(&ui::text(lang, Text::Found(hosts.len())));
    // 要改动的工具，清单里按这个顺序编号
    let mut todo: Vec<Item> = Vec::new();
    let list = |todo: &mut Vec<Item>, name: &str, line: Line, item: Option<Item>| {
        let number = item.is_some().then_some(todo.len() + 1);
        say(&row(number, name, &ui::line(lang, line)));
        todo.extend(item);
    };
    for (host, path) in hosts {
        let name = host.display_name();
        let settings = match Settings::read(&path) {
            Ok(settings) => settings,
            Err(ReadError::NotJsonObject) => {
                list(&mut todo, name, Line::Unreadable, None);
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
        match settings.status_line().cloned() {
            None => list(&mut todo, name, Line::Add, Some((host, settings, wanted))),
            Some(current) if settings::is_one_hud(&current, host.name()) => {
                if current.get("command") == wanted.get("command") {
                    list(&mut todo, name, Line::AlreadyDone, None);
                } else {
                    // 只换程序路径，用户在这一项里加的其他设置（如 padding）保留
                    let mut updated = current;
                    updated["command"] = wanted["command"].clone();
                    list(
                        &mut todo,
                        name,
                        Line::UpdatePath,
                        Some((host, settings, updated)),
                    );
                }
            }
            Some(current) => {
                let old = describe(&current);
                if replaces_others(ctx.interactive, opts.yes) {
                    list(
                        &mut todo,
                        name,
                        Line::Replace(&old),
                        Some((host, settings, wanted)),
                    );
                } else {
                    list(&mut todo, name, Line::SkipOther(&old), None);
                }
            }
        }
    }
    if todo.is_empty() {
        say(&ui::text(lang, Text::NothingToDo));
        return Ok(());
    }
    let chosen = ctx.choose(lang, opts, false, todo.len());
    if chosen.is_empty() {
        say(&ui::text(lang, Text::Cancelled));
        return Ok(());
    }
    let mut ok = true;
    for (i, (host, mut settings, value)) in todo.into_iter().enumerate() {
        if !chosen.contains(&i) {
            continue;
        }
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

/// 已经在用别的状态栏时，能不能列进清单替换：在终端里运行（用户会挑选）或加了 `--yes` 才能；
/// 被脚本调用、没法表态时跳过，不静默覆盖。
fn replaces_others(interactive: bool, yes: bool) -> bool {
    interactive || yes
}

/// `config.toml` 已存在就用里面的语言、不再问；不存在才问一次，然后生成它。
fn language(ctx: &Context, opts: &Options) -> Result<Lang, String> {
    let file = ctx.config_file();
    if file.exists() {
        return Ok(Config::load(Some(&file), ctx.lang_env.as_deref()).lang);
    }
    let guessed = Config::load(None, ctx.lang_env.as_deref()).lang;
    let lang = if ctx.interactive && !opts.yes {
        ctx.ask(&ui::language_prompt(guessed))
            .map_or(guessed, |answer| ui::parse_language(&answer, guessed))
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
    fn replacing_needs_a_chance_to_say_no() {
        assert!(replaces_others(true, false));
        assert!(replaces_others(false, true));
        assert!(!replaces_others(false, false), "没法提问时不静默覆盖");
    }
}
