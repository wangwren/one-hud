//! 颜色与字符。渲染代码只用这里的名字，不写死颜色码和符号；以后加多套样式只改这里。
//!
//! 配色依据 docs/design/display.md 第二节：颜色只表示主色（模型名）和紧急程度，
//! 其余信息分亮、暗两层，暗的一层用终端自带的暗淡样式。

/// 进度条已用的格子
pub const BAR_FULL: &str = "■";
/// 进度条没用的格子
pub const BAR_EMPTY: &str = "□";
/// 进度条一共几格
pub const BAR_CELLS: usize = 10;
/// 块与块之间的分隔符
pub const SEPARATOR: &str = "│";
/// 用时前面的小图标
pub const ELAPSED_ICON: &str = "◔";

/// 用到多少变橙
const WARN_AT: u32 = 70;
/// 用到多少变红
const CRIT_AT: u32 = 90;

const RESET: &str = "\x1b[0m";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// 终端默认文字色
    Plain,
    /// 暗的一层：标签、用时、费用、时刻、分隔符、进度条的空格子
    Dim,
    /// 加粗：项目名
    Strong,
    /// 主色琥珀：模型名
    Model,
    Branch,
    Ok,
    Warn,
    Crit,
    Added,
    Removed,
}

/// 按已用比例取颜色：正常青绿、70% 起橙色、90% 起红色。
pub fn usage(pct: u32) -> Style {
    if pct >= CRIT_AT {
        Style::Crit
    } else if pct >= WARN_AT {
        Style::Warn
    } else {
        Style::Ok
    }
}

/// 给一段文字加上颜色。`color` 为 false（设了 `NO_COLOR`）时原样返回。
pub fn paint(text: &str, style: Style, color: bool) -> String {
    match code(style) {
        Some(code) if color && !text.is_empty() => format!("{code}{text}{RESET}"),
        _ => text.to_string(),
    }
}

/// 256 色编号见 display.md 色板：深浅两种底色上对比度都超过 3。
fn code(style: Style) -> Option<&'static str> {
    match style {
        Style::Plain => None,
        Style::Dim => Some("\x1b[2m"),
        Style::Strong => Some("\x1b[1m"),
        Style::Model => Some("\x1b[38;5;136m"),
        Style::Branch => Some("\x1b[38;5;67m"),
        Style::Ok => Some("\x1b[38;5;30m"),
        Style::Warn => Some("\x1b[38;5;166m"),
        Style::Crit => Some("\x1b[38;5;160m"),
        Style::Added => Some("\x1b[38;5;65m"),
        Style::Removed => Some("\x1b[38;5;131m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_thresholds() {
        assert_eq!(usage(69), Style::Ok);
        assert_eq!(usage(70), Style::Warn);
        assert_eq!(usage(89), Style::Warn);
        assert_eq!(usage(90), Style::Crit);
    }

    #[test]
    fn paint_respects_no_color() {
        assert_eq!(paint("x", Style::Dim, true), "\x1b[2mx\x1b[0m");
        assert_eq!(paint("x", Style::Dim, false), "x");
        assert_eq!(paint("x", Style::Plain, true), "x");
        assert_eq!(paint("", Style::Dim, true), "");
    }
}
