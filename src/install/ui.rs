//! 安装命令的提示文字（中英文）和回答解析。不读标准输入，读取在 mod.rs。

use crate::config::Lang;

/// 清单里每个工具这一行写什么。
pub enum Line<'a> {
    Add,
    AlreadyDone,
    UpdatePath,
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
        Line::Add if zh => "未配置状态栏 → 配置".into(),
        Line::Add => "no status line → configure".into(),
        Line::AlreadyDone if zh => "已在用 one-hud → 不动".into(),
        Line::AlreadyDone => "already uses one-hud → no change".into(),
        Line::UpdatePath if zh => "已在用 one-hud，但程序位置变了 → 更新路径".into(),
        Line::UpdatePath => "uses one-hud from another location → update the path".into(),
        Line::Replace(old) if zh => format!("已有状态栏（{old}）→ 替换，原配置会先备份"),
        Line::Replace(old) => {
            format!("has a status line ({old}) → replace, the original is backed up first")
        }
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
    /// 挑选的提问：`restore` 为 true 是卸载，`count` 是清单里编了号的工具数
    Choose {
        restore: bool,
        count: usize,
    },
    Unclear,
    Cancelled,
    ManualSnippet(&'a str, &'a str),
    ManualRemove(&'a str),
    Configured(&'a str, Option<&'a str>),
    Failed(&'a str, &'a str),
    TakesEffect(&'a str),
    UninstallHeader,
    NotInUse,
    Restored(&'a str, Option<&'a str>),
    StillInUse(&'a str),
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
        Text::Choose { restore, count } => choose_prompt(zh, restore, count),
        Text::Unclear if zh => "没看懂。请输入编号（如 1,2），直接回车 = 全部，0 = 取消".into(),
        Text::Unclear => {
            "Didn't understand. Type numbers (e.g. 1,2), Enter for all, 0 to cancel".into()
        }
        Text::Cancelled if zh => "已取消，什么都没改。".into(),
        Text::Cancelled => "Cancelled; nothing changed.".into(),
        Text::ManualSnippet(path, snippet) if zh => {
            format!("        如需使用，请手动在 {path} 里加上：\n        {snippet}")
        }
        Text::ManualSnippet(path, snippet) => {
            format!("        To use one-hud, add this to {path} by hand:\n        {snippet}")
        }
        Text::ManualRemove(path) if zh => format!("        请手动删掉 {path} 里的 statusLine 一项"),
        Text::ManualRemove(path) => {
            format!("        Remove the statusLine entry from {path} by hand")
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
        Text::UninstallHeader if zh => "在用 one-hud 的工具：".into(),
        Text::UninstallHeader => "Tools using one-hud:".into(),
        Text::NotInUse if zh => "没有工具在用 one-hud，没有要还原的。".into(),
        Text::NotInUse => "No tool is using one-hud; nothing to restore.".into(),
        Text::Restored(name, backup) if zh => format!("  {name}：已还原{}", backup_note(backup)),
        Text::Restored(name, backup) => format!("  {name}: restored{}", backup_note(backup)),
        Text::StillInUse(names) if zh => format!("{names} 还在用 one-hud，程序和配置目录保留。"),
        Text::StillInUse(names) => {
            format!("{names} still use one-hud; the program and config directory are kept.")
        }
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

/// 如 `要配置哪些？直接回车 = 全部；只配置部分就输入编号，如 2；输入 0 取消 [1,2]: `。
fn choose_prompt(zh: bool, restore: bool, count: usize) -> String {
    let all: Vec<String> = (1..=count).map(|n| n.to_string()).collect();
    let all = all.join(",");
    match (zh, restore, count) {
        (true, _, 1) => {
            let verb = if restore { "还原" } else { "配置" };
            format!("要{verb}吗？直接回车 = 是；输入 0 取消 [{all}]: ")
        }
        (true, _, _) => {
            let verb = if restore { "还原" } else { "配置" };
            format!(
                "要{verb}哪些？直接回车 = 全部；只{verb}部分就输入编号，如 {count}；输入 0 取消 [{all}]: "
            )
        }
        (false, _, 1) => {
            let verb = if restore { "Restore" } else { "Configure" };
            format!("{verb} it? Enter = yes; 0 to cancel [{all}]: ")
        }
        (false, _, _) => {
            let verb = if restore { "restore" } else { "configure" };
            format!(
                "Which to {verb}? Enter = all; type numbers for some, e.g. {count}; 0 to cancel [{all}]: "
            )
        }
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

#[derive(Debug, PartialEq)]
pub enum Selection {
    All,
    Cancel,
    /// 选中的下标（从 0 开始，已排序去重）
    Some(Vec<usize>),
    Invalid,
}

/// 解析挑选的回答：空 = 全部；`0` = 取消；编号用逗号、顿号或空格分开。
pub fn parse_selection(answer: &str, count: usize) -> Selection {
    let answer = answer.trim();
    if answer.is_empty() {
        return Selection::All;
    }
    if answer == "0" {
        return Selection::Cancel;
    }
    let mut picked = Vec::new();
    let separators = |c: char| matches!(c, ',' | '，' | '、') || c.is_whitespace();
    for token in answer.split(separators).filter(|t| !t.is_empty()) {
        match token.parse::<usize>() {
            Ok(n) if (1..=count).contains(&n) => picked.push(n - 1),
            _ => return Selection::Invalid,
        }
    }
    picked.sort_unstable();
    picked.dedup();
    Selection::Some(picked)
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
        assert_eq!(parse_language("1", Lang::En), Lang::Zh);
        assert_eq!(parse_language("2\n", Lang::Zh), Lang::En);
        assert_eq!(parse_language("", Lang::Zh), Lang::Zh);
    }

    #[test]
    fn selections() {
        assert_eq!(parse_selection("\n", 2), Selection::All);
        assert_eq!(parse_selection(" 0 ", 2), Selection::Cancel);
        assert_eq!(parse_selection("2", 2), Selection::Some(vec![1]));
        assert_eq!(parse_selection("2,1 2", 3), Selection::Some(vec![0, 1]));
        assert_eq!(
            parse_selection("1，3、2", 3),
            Selection::Some(vec![0, 1, 2])
        );
        assert_eq!(parse_selection("3", 2), Selection::Invalid, "超出范围");
        assert_eq!(parse_selection("y", 2), Selection::Invalid);
        assert_eq!(parse_selection("0,1", 2), Selection::Invalid);
    }

    #[test]
    fn choose_prompts() {
        assert_eq!(
            choose_prompt(true, false, 2),
            "要配置哪些？直接回车 = 全部；只配置部分就输入编号，如 2；输入 0 取消 [1,2]: "
        );
        assert_eq!(
            choose_prompt(true, true, 1),
            "要还原吗？直接回车 = 是；输入 0 取消 [1]: "
        );
    }

    #[test]
    fn long_commands_are_shortened() {
        assert_eq!(summary("node hud.js"), "node hud.js");
        let long = "x".repeat(50);
        assert_eq!(summary(&long).chars().count(), 40);
        assert!(summary(&long).ends_with('…'));
    }
}
