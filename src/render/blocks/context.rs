//! 上下文用量：`上下文 ■■■■■□□□□□ 45%`。会话刚开始还没有数据时不显示。

use super::{Detail, Piece, meter, pick};
use crate::render::Options;
use crate::render::theme::Style;
use crate::snapshot::Snapshot;

pub fn block(snap: &Snapshot, opts: &Options, detail: &Detail) -> Option<Vec<Piece>> {
    let pct = snap.context_pct?;
    let mut pieces = vec![
        Piece::new(pick(opts.lang, "上下文", "Context"), Style::Dim),
        Piece::space(),
    ];
    pieces.extend(meter(pct, detail.bars, None));
    Some(pieces)
}
