//! 清洗外来文字：目录名、分支名、模型名等都可能藏着终端控制字符，打印前替换成 `?`。
//!
//! 字符范围参考 claude-hud 的 `src/utils/sanitize.ts`（提交 936d537）：
//! 编码 0x00–0x1F 的控制字符、DEL 和 0x80–0x9F 的控制字符，以及能改变文字显示方向的字符。
//! 不同的是这里替换成 `?` 而不是删除，让用户看得出名字里有特殊字符。
//! ESC 换成 `?` 之后，后面跟着的 `[31m` 之类只是普通文字，不会再起作用，
//! 所以不需要把整段控制命令识别出来。

/// 把不安全的字符逐个替换成 `?`。
pub fn sanitize(text: &str) -> String {
    text.chars()
        .map(|c| if is_unsafe(c) { '?' } else { c })
        .collect()
}

fn is_unsafe(c: char) -> bool {
    matches!(
        c,
        // 控制字符（含换行、制表、ESC）、DEL、0x80–0x9F 的控制字符
        '\u{0}'..='\u{1F}'
            | '\u{7F}'..='\u{9F}'
            // 改变文字显示方向的标记、嵌入、覆盖、隔离字符
            | '\u{061C}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_unchanged() {
        assert_eq!(sanitize("feature/登录-v2 ■□│◔"), "feature/登录-v2 ■□│◔");
    }

    #[test]
    fn escape_sequences_lose_their_escape() {
        assert_eq!(sanitize("main\u{1b}[31mred"), "main?[31mred");
        assert_eq!(
            sanitize("\u{1b}]0;title\u{7}name"),
            "?]0;title?name",
            "改终端标题的控制命令"
        );
    }

    #[test]
    fn control_characters_are_replaced() {
        assert_eq!(sanitize("a\nb\tc\rd"), "a?b?c?d");
        assert_eq!(sanitize("x\u{7f}y\u{9b}z"), "x?y?z");
    }

    #[test]
    fn direction_overrides_are_replaced() {
        assert_eq!(sanitize("abc\u{202E}fed"), "abc?fed");
        assert_eq!(sanitize("\u{2066}x\u{2069}"), "?x?");
        assert_eq!(sanitize("\u{200E}\u{200F}\u{061C}"), "???");
    }
}
