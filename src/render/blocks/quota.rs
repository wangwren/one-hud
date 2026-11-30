//! 额度：`5小时 ■■■□□□□□□□ 25% 16:47 重置 (2h 15m)`、`7天 ■■■■■■□□□□ 61% 周一 08:00 重置`。
//!
//! 重置时刻今天之内只显示时间，不是今天加星期几，已经过去的不显示。
//! 只有 5 小时额度加倒计时，平时调暗，额度用完时调亮。

use jiff::Timestamp;

use super::{Block, Detail, Kind, Piece, local, meter, pick, time_of_day};
use crate::config::Lang;
use crate::render::Options;
use crate::render::format;
use crate::render::theme::Style;
use crate::snapshot::{Quota, QuotaWindow};

pub fn block(quota: &Quota, opts: &Options, detail: &Detail) -> Block {
    let lang = opts.lang;
    let five_hour = quota.window == QuotaWindow::FiveHour;
    let label = match &quota.window {
        QuotaWindow::FiveHour => pick(lang, "5小时", "5h"),
        QuotaWindow::SevenDay => pick(lang, "7天", "7d"),
        QuotaWindow::Weekly => pick(lang, "每周", "Weekly"),
        QuotaWindow::Other(name) => name.as_str(),
    };
    let used_up = quota.used_pct >= 100.0;
    let mut pieces = vec![Piece::new(label, Style::Dim), Piece::space()];
    let used_up_text = used_up.then(|| pick(lang, "已用完", "used up"));
    pieces.extend(meter(quota.used_pct, detail.bars, used_up_text));

    let resets_at = quota
        .resets_at
        .and_then(|s| Timestamp::from_second(s).ok())
        .filter(|at| *at > opts.now);
    if let Some(at) = resets_at {
        let show_clock = if five_hour {
            detail.five_hour_clock
        } else {
            detail.long_reset
        };
        if show_clock {
            pieces.push(Piece::space());
            pieces.push(Piece::new(reset_text(opts, at), Style::Dim));
        }
        if five_hour {
            let style = if used_up { Style::Plain } else { Style::Dim };
            pieces.push(Piece::space());
            pieces.push(Piece::new(countdown(opts.now, at), style));
        }
    }
    Block {
        kind: if five_hour {
            Kind::FiveHour
        } else {
            Kind::LongQuota
        },
        pieces,
    }
}

/// `16:47 重置`、`周一 08:00 重置` / `resets 16:47`、`resets Mon 08:00`。
fn reset_text(opts: &Options, at: Timestamp) -> String {
    let reset = local(opts, at);
    let today = local(opts, opts.now).date() == reset.date();
    let time = time_of_day(opts, &reset);
    let when = if today {
        time
    } else {
        format!("{} {time}", format::weekday(reset.weekday(), opts.lang))
    };
    match opts.lang {
        Lang::Zh => format!("{when} 重置"),
        Lang::En => format!("resets {when}"),
    }
}

/// 倒计时 `(2h 15m)`，不到 1 分钟按 1 分钟算。
fn countdown(now: Timestamp, at: Timestamp) -> String {
    let seconds = (at.as_second() - now.as_second()).max(0) as u64;
    let minutes = seconds.div_ceil(60).max(1);
    format!("({})", format::hours_minutes(minutes))
}
