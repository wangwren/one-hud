//! 数字、金额、时长、时刻的写法。规则见 docs/design/display.md「显示规则」。

use jiff::civil::Weekday;

use crate::config::Lang;

/// 百分比取整：四舍五入；没到 100 时最多显示 99，免得没用完却显示 100。
pub fn percent(pct: f64) -> u32 {
    let rounded = pct.round().max(0.0);
    if pct < 100.0 && rounded >= 100.0 {
        99
    } else {
        rounded as u32
    }
}

/// 进度条里已用的格子数，0 到 `cells`。
pub fn filled_cells(pct: f64, cells: usize) -> usize {
    let filled = (pct.clamp(0.0, 100.0) * cells as f64 / 100.0).round();
    (filled as usize).min(cells)
}

/// 费用：`~$1.24`。`~` 表示估算。
pub fn usd(cost: f64) -> String {
    format!("~${cost:.2}")
}

/// 时长：`45m`、`1h 33m`、`3h 05m`。
pub fn hours_minutes(minutes: u64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, m) => format!("{h}h {m:02}m"),
    }
}

/// 大数字缩写，每个数最多 4 个字符：
/// 1000 以下原样；1000–9999 一位小数加 k；1 万–99 万取整加 k；100 万以上一位小数加 M；
/// 末尾的 .0 去掉；四舍五入后进位到下一档的按下一档写。
pub fn count(n: u64) -> String {
    if n < 1_000 {
        return n.to_string();
    }
    if n < 10_000 {
        let tenths = (n + 50) / 100;
        if tenths < 100 {
            return with_tenths(tenths, "k");
        }
    }
    if n < 1_000_000 {
        let thousands = (n + 500) / 1_000;
        if thousands < 1_000 {
            return format!("{thousands}k");
        }
    }
    let tenths = (n + 50_000) / 100_000;
    if tenths < 100 {
        with_tenths(tenths, "M")
    } else {
        format!("{}M", (n + 500_000) / 1_000_000)
    }
}

/// 以十分之一为单位的数写成一位小数，末尾的 .0 去掉。
fn with_tenths(tenths: u64, unit: &str) -> String {
    match tenths % 10 {
        0 => format!("{}{unit}", tenths / 10),
        d => format!("{}.{d}{unit}", tenths / 10),
    }
}

/// 时刻：`19:00`。
pub fn clock(hour: i8, minute: i8) -> String {
    format!("{hour:02}:{minute:02}")
}

pub fn weekday(day: Weekday, lang: Lang) -> &'static str {
    let (zh, en) = match day {
        Weekday::Monday => ("周一", "Mon"),
        Weekday::Tuesday => ("周二", "Tue"),
        Weekday::Wednesday => ("周三", "Wed"),
        Weekday::Thursday => ("周四", "Thu"),
        Weekday::Friday => ("周五", "Fri"),
        Weekday::Saturday => ("周六", "Sat"),
        Weekday::Sunday => ("周日", "Sun"),
    };
    match lang {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_rounding() {
        assert_eq!(percent(23.5), 24);
        assert_eq!(percent(23.4), 23);
        assert_eq!(percent(99.6), 99, "没到 100 不显示 100");
        assert_eq!(percent(100.0), 100);
        assert_eq!(percent(-3.0), 0);
    }

    #[test]
    fn bar_cells() {
        assert_eq!(filled_cells(3.0, 10), 0);
        assert_eq!(filled_cells(45.0, 10), 5, "和预览脚本一样四舍五入");
        assert_eq!(filled_cells(25.0, 10), 3);
        assert_eq!(filled_cells(92.0, 10), 9);
        assert_eq!(filled_cells(150.0, 10), 10);
    }

    #[test]
    fn money_and_durations() {
        assert_eq!(usd(1.24), "~$1.24");
        assert_eq!(usd(16.8), "~$16.80");
        assert_eq!(hours_minutes(0), "0m");
        assert_eq!(hours_minutes(42), "42m");
        assert_eq!(hours_minutes(93), "1h 33m");
        assert_eq!(hours_minutes(185), "3h 05m");
    }

    #[test]
    fn big_numbers() {
        let cases = [
            (0, "0"),
            (12, "12"),
            (999, "999"),
            (1_000, "1k"),
            (1_234, "1.2k"),
            (2_000, "2k"),
            (9_949, "9.9k"),
            (9_960, "10k"),
            (12_345, "12k"),
            (987_654, "988k"),
            (999_499, "999k"),
            (999_600, "1M"),
            (1_300_000, "1.3M"),
            (9_960_000, "10M"),
            (123_456_789, "123M"),
        ];
        for (n, expected) in cases {
            assert_eq!(count(n), expected, "{n}");
            assert!(count(n).len() <= 4, "{n} 超过 4 个字符");
        }
    }

    #[test]
    fn clock_and_weekday() {
        assert_eq!(clock(8, 5), "08:05");
        assert_eq!(weekday(Weekday::Monday, Lang::Zh), "周一");
        assert_eq!(weekday(Weekday::Sunday, Lang::En), "Sun");
    }
}
