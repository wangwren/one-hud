//! 显示块：每块一个文件，把快照里的一项变成几段带样式的文字。数据为空时没有这一块。
//!
//! 第一行：模型、项目与分支、用时、费用、当前时间；第二行：上下文、各个额度。

mod context;
mod cost;
mod elapsed;
mod model;
mod now;
mod quota;
mod repo;

use jiff::{Timestamp, ZonedDateTime};

use super::Options;
use super::format;
use super::theme::{self, BAR_CELLS, BAR_EMPTY, BAR_FULL, Style};
use crate::config::Lang;
use crate::snapshot::{QuotaWindow, Snapshot};

/// 一段带样式的文字。
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub text: String,
    pub style: Style,
}

impl Piece {
    pub fn new(text: impl Into<String>, style: Style) -> Piece {
        Piece {
            text: text.into(),
            style,
        }
    }

    pub fn space() -> Piece {
        Piece::new(" ", Style::Plain)
    }
}

/// 块的种类：终端变窄时按种类丢块。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Model,
    Repo,
    Elapsed,
    Cost,
    Now,
    Context,
    FiveHour,
    /// 7 天、每周和不认识的额度
    LongQuota,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub kind: Kind,
    pub pieces: Vec<Piece>,
}

/// 每块显示多少细节。终端变窄时逐项关掉。
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// 7 天、每周额度的重置时刻
    pub long_reset: bool,
    /// 5 小时额度的固定重置时刻（倒计时一直保留）
    pub five_hour_clock: bool,
    /// 进度条；关掉后只显示百分比
    pub bars: bool,
    /// 增删行
    pub diff: bool,
}

impl Detail {
    pub const FULL: Detail = Detail {
        long_reset: true,
        five_hour_clock: true,
        bars: true,
        diff: true,
    };
}

pub fn line_one(snap: &Snapshot, opts: &Options, detail: &Detail) -> Vec<Block> {
    [
        (Kind::Model, model::block(snap)),
        (Kind::Repo, repo::block(snap, detail)),
        (Kind::Elapsed, elapsed::block(snap)),
        (Kind::Cost, cost::block(snap, opts)),
        (Kind::Now, Some(now::block(opts))),
    ]
    .into_iter()
    .filter_map(|(kind, pieces)| {
        Some(Block {
            kind,
            pieces: pieces?,
        })
    })
    .collect()
}

pub fn line_two(snap: &Snapshot, opts: &Options, detail: &Detail) -> Vec<Block> {
    let mut quotas: Vec<_> = snap.quotas.iter().collect();
    quotas.sort_by_key(|q| match q.window {
        QuotaWindow::FiveHour => 0,
        QuotaWindow::SevenDay => 1,
        QuotaWindow::Weekly => 2,
        QuotaWindow::Other(_) => 3,
    });
    let context = context::block(snap, opts, detail).map(|pieces| Block {
        kind: Kind::Context,
        pieces,
    });
    context
        .into_iter()
        .chain(quotas.into_iter().map(|q| quota::block(q, opts, detail)))
        .collect()
}

/// 按语言二选一。
fn pick(lang: Lang, zh: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

/// 换成本地时间。
fn local(opts: &Options, at: Timestamp) -> ZonedDateTime {
    at.to_zoned_datetime(opts.tz.clone())
}

/// 时刻 `19:00`；读不到本机时区、用的是 UTC 时，后面标明 `UTC`。
fn time_of_day(opts: &Options, at: &ZonedDateTime) -> String {
    let clock = format::clock(at.hour(), at.minute());
    if opts.tz_fallback {
        format!("{clock} UTC")
    } else {
        clock
    }
}

/// 进度条加百分比，如 `■■■■■□□□□□ 45%`；关掉进度条时只有 `45%`。
/// `text` 给了就代替百分比，如「已用完」。
fn meter(pct: f64, bars: bool, text: Option<&str>) -> Vec<Piece> {
    let shown = format::percent(pct);
    let style = theme::usage(shown);
    let mut pieces = Vec::new();
    if bars {
        let filled = format::filled_cells(pct, BAR_CELLS);
        pieces.push(Piece::new(BAR_FULL.repeat(filled), style));
        pieces.push(Piece::new(BAR_EMPTY.repeat(BAR_CELLS - filled), Style::Dim));
        pieces.push(Piece::space());
    }
    let text = text.map_or_else(|| format!("{shown}%"), String::from);
    pieces.push(Piece::new(text, style));
    pieces
}
