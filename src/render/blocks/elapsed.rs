//! 用时：`◔ 1h 33m`。只有 Claude 给，Antigravity 没有这一块。

use super::Piece;
use crate::render::format;
use crate::render::theme::{ELAPSED_ICON, Style};
use crate::snapshot::Snapshot;

pub fn block(snap: &Snapshot) -> Option<Vec<Piece>> {
    let minutes = snap.elapsed_ms? / 60_000;
    let text = format!("{ELAPSED_ICON} {}", format::hours_minutes(minutes));
    Some(vec![Piece::new(text, Style::Dim)])
}
