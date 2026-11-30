//! 当前时间：`现在 14:32` / `Now 14:32`。显示的是上次刷新时的时间。

use super::{Piece, local, pick, time_of_day};
use crate::render::Options;
use crate::render::theme::Style;

pub fn block(opts: &Options) -> Vec<Piece> {
    let label = pick(opts.lang, "现在", "Now");
    let time = time_of_day(opts, &local(opts, opts.now));
    vec![Piece::new(format!("{label} {time}"), Style::Dim)]
}
