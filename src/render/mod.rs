//! 渲染：快照 + 选项 → 几行文字。只做计算，不读文件、不运行命令、不读环境变量，
//! 当前时间、时区、语言都由调用方传进来，所以可以用固定输入比对输出来测试。
//!
//! 显示规格见 docs/design/display.md 第一节（方案 B，两行）。

mod blocks;
mod format;
mod layout;
mod theme;
mod width;

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::config::Lang;
use crate::snapshot::Snapshot;

pub struct Options {
    pub lang: Lang,
    /// 设了 `NO_COLOR` 时为 false，完全不输出颜色控制码
    pub color: bool,
    pub now: Timestamp,
    pub tz: TimeZone,
    /// 读不到本机时区、用的是 UTC：所有时刻后面标明 `UTC`
    pub tz_fallback: bool,
}

/// 渲染成多行文字，行与行之间用换行分开，末尾不带换行。没有任何内容时返回空字符串。
pub fn render(snap: &Snapshot, opts: &Options) -> String {
    let mut lines = layout::fit(|d| blocks::line_one(snap, opts, d), snap.width);
    lines.extend(layout::fit(|d| blocks::line_two(snap, opts, d), snap.width));
    lines
        .iter()
        .map(|line| {
            line.iter()
                .map(|piece| theme::paint(&piece.text, piece.style, opts.color))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
