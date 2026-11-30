//! 安装命令的提示文字（中英文）和问答解析。不读标准输入，读取在 mod.rs。

use crate::config::Lang;

/// 清单里每个工具的动作。
pub enum Line<'a> {
    Add,
    AlreadyDone,
    UpdatePath,
    /// 已有别的状态栏，列完清单后再问
    HasOther(&'a str),
    Replace(&'a str),
    SkipOther(&'a str),
    Unreadable,
    Restore,
    Remove,
    RemoveNoBackup(&'a str),
}

pub fn line(lang: Lang, line: Line) -> String {
    let zh = lang == Lang::Zh;
    match line {
        Line::Add if zh => "未配置状态栏 → 将配置".into(),
        Line::Add => "no status line → will configure".into(),
        Line::AlreadyDone if zh => "已在用 one-hud → 不动".into(),
        Line::AlreadyDone => "already uses one-hud → no change".into(),
        Line::UpdatePath if zh => "已在用 one-hud，但程序位置变了 → 更新路径".into(),
        Line::UpdatePath => "uses one-hud from another location → will update the path".into(),
        Line::Replace(old) if zh => format!("已有状态栏（{old}）→ 替换，原配置会备份"),
        Line::Replace(old) => {
            format!("has a status line ({old}) → will replace, original backed up")
        }
        Line::HasOther(old) if zh => format!("已有状态栏（{old}）"),
        Line::HasOther(old) => format!("has a status line ({old})"),
        Line::SkipOther(old) if zh => {
            format!("已有状态栏（{old}）→ 跳过（要替换，请在终端里运行 one-hud setup）")
        }
        Line::SkipOther(old) => format!(
            "has a status line ({old}) → skipped (to replace it, run `one-hud setup` in a terminal)"
        ),
        Line::Unreadable if zh => "配置文件不是标准 JSON（可能写了注释）→ 跳过".into(),
        Line::Unreadable => "settings file is not plain JSON (comments?) → skipped".into(),
        Line::Restore if zh => "还原为安装前的状态栏".into(),
        Line::Restore => "restore the status line from before one-hud".into(),
        Line::Remove if zh => "删除状态栏配置（安装前没有）".into(),
        Line::Remove => "remove the status line (there was none before one-hud)".into(),
        Line::RemoveNoBackup(dir) if zh => {
            format!("删除状态栏配置（没找到安装前的备份，备份目录：{dir}）")
        }
        Line::RemoveNoBackup(dir) => {
            format!("remove the status line (no backup from before one-hud found in {dir})")
        }
    }
}

/// 其余提示文字。
pub enum Text<'a> {
    MissingHome,
    Found(usize),
    NoTools,
    NothingToDo,
    Continue,
    Cancelled,
    ReplaceAsk(&'a str),
    ManualSnippet(&'a str, &'a str),
    Configured(&'a str, Option<&'a str>),
    Failed(&'a str, &'a str),
    TakesEffect(&'a str),
    UninstallHeader(usize),
    NotInUse,
    Restored(&'a str, Option<&'a str>),
    DeleteAsk(&'a str, &'a str),
    DeleteHint(&'a str, &'a str),
    Deleted,
}

pub fn text(lang: Lang, text: Text) -> String {
    let zh = lang == Lang::Zh;
    let backup_note = |path: Option<&str>| match (path, zh) {
        (Some(p), true) => format!("，改动前的备份在 {p}"),
        (Some(p), false) => format!("; backup of the previous file: {p}"),
        (None, true) => "（新建了配置文件）".into(),
        (None, false) => " (created the settings file)".into(),
    };
    match text {
        Text::MissingHome if zh => "找不到用户主目录：环境变量 HOME 没有设置".into(),
        Text::MissingHome => "cannot find the home directory: HOME is not set".into(),
        Text::Found(n) if zh => format!("发现 {n} 个工具："),
        Text::Found(n) => format!("Found {n} tool(s):"),
        Text::NoTools if zh => {
            "没有发现 Claude Code 或 Antigravity CLI 的配置目录，什么都没改。".into()
        }
        Text::NoTools => {
            "No Claude Code or Antigravity CLI config directory found; nothing changed.".into()
        }
        Text::NothingToDo if zh => "没有需要改动的。".into(),
        Text::NothingToDo => "Nothing to change.".into(),
        Text::Continue if zh => "继续？[Y/n] ".into(),
        Text::Continue => "Continue? [Y/n] ".into(),
        Text::Cancelled if zh => "已取消，什么都没改。".into(),
        Text::Cancelled => "Cancelled; nothing changed.".into(),
        Text::ReplaceAsk(name) if zh => format!(
            "{name} 已经在用别的状态栏，换成 one-hud 吗？原配置会先备份，one-hud uninstall 可原样还原 [Y/n] "
        ),
        Text::ReplaceAsk(name) => format!(
            "{name} already has a status line. Switch it to one-hud? The original is backed up first \
             and `one-hud uninstall` restores it [Y/n] "
        ),
        Text::ManualSnippet(path, snippet) if zh => {
            format!("    如需使用，请手动在 {path} 里加上：\n    {snippet}")
        }
        Text::ManualSnippet(path, snippet) => {
            format!("    To use one-hud, add this to {path} by hand:\n    {snippet}")
        }
        Text::Configured(name, backup) if zh => format!("  {name}：已配置{}", backup_note(backup)),
        Text::Configured(name, backup) => format!("  {name}: configured{}", backup_note(backup)),
        Text::Failed(name, err) if zh => format!("  {name}：失败，{err}"),
        Text::Failed(name, err) => format!("  {name}: failed, {err}"),
        Text::TakesEffect(config) if zh => {
            format!("新开会话或发一条消息后生效。one-hud 的配置文件：{config}")
        }
        Text::TakesEffect(config) => format!(
            "Takes effect in a new session or after the next message. one-hud config: {config}"
        ),
        Text::UninstallHeader(n) if zh => format!("将还原 {n} 个工具的状态栏："),
        Text::UninstallHeader(n) => format!("Will restore the status line of {n} tool(s):"),
        Text::NotInUse if zh => "没有工具在用 one-hud，什么都没改。".into(),
        Text::NotInUse => "No tool is using one-hud; nothing changed.".into(),
        Text::Restored(name, backup) if zh => format!("  {name}：已还原{}", backup_note(backup)),
        Text::Restored(name, backup) => format!("  {name}: restored{}", backup_note(backup)),
        Text::DeleteAsk(program, dir) if zh => {
            format!("是否同时删除程序 {program} 和配置目录 {dir}（含备份）？[y/N] ")
        }
        Text::DeleteAsk(program, dir) => {
            format!("Also delete the program {program} and {dir} (including backups)? [y/N] ")
        }
        Text::DeleteHint(program, dir) if zh => {
            format!("程序和配置目录还在，如需彻底删除：\n  rm {program}\n  rm -r {dir}")
        }
        Text::DeleteHint(program, dir) => format!(
            "The program and config directory are kept. To remove them:\n  rm {program}\n  rm -r {dir}"
        ),
        Text::Deleted if zh => "已删除。".into(),
        Text::Deleted => "Deleted.".into(),
    }
}

/// 选语言的提问。这时还没选语言，所以中英文都写。
pub fn language_prompt(default: Lang) -> String {
    let default = match default {
        Lang::Zh => "1",
        Lang::En => "2",
    };
    format!("显示语言 / Display language:\n  1) 中文\n  2) English\n请选择 / Choose [{default}]: ")
}

pub fn parse_language(answer: &str, default: Lang) -> Lang {
    match answer.trim() {
        "1" => Lang::Zh,
        "2" => Lang::En,
        _ => default,
    }
}

/// 解析 y / n 回答，空回答或看不懂的回答用默认值。
pub fn parse_yes(answer: &str, default: bool) -> bool {
    match answer.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => true,
        "n" | "no" => false,
        _ => default,
    }
}

/// 已有状态栏命令的摘要：最多 40 个字符，超出用 `…`。
pub fn summary(command: &str) -> String {
    const MAX: usize = 40;
    if command.chars().count() <= MAX {
        command.to_string()
    } else {
        let head: String = command.chars().take(MAX - 1).collect();
        format!("{head}…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        assert!(parse_yes("", true));
        assert!(!parse_yes("", false));
        assert!(parse_yes("Y", false));
        assert!(parse_yes(" yes\n", false));
        assert!(!parse_yes("n", true));
        assert!(parse_yes("maybe", true));
        assert_eq!(parse_language("1", Lang::En), Lang::Zh);
        assert_eq!(parse_language("2\n", Lang::Zh), Lang::En);
        assert_eq!(parse_language("", Lang::Zh), Lang::Zh);
        assert_eq!(parse_language("3", Lang::En), Lang::En);
    }

    #[test]
    fn long_commands_are_shortened() {
        assert_eq!(summary("node hud.js"), "node hud.js");
        let long = "x".repeat(50);
        assert_eq!(summary(&long).chars().count(), 40);
        assert!(summary(&long).ends_with('…'));
    }
}
