//! 计算文字在终端里占几列：中文、emoji 占 2 列，`■□│◔` 这类宽度不确定的字符按 1 列算。

use unicode_width::UnicodeWidthStr;

pub fn width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_columns() {
        assert_eq!(width("Opus"), 4);
        assert_eq!(width("上下文"), 6);
        assert_eq!(width("■□│◔"), 4);
    }
}
