//! 模型与推理强度：`Opus high`。模型名用主色琥珀，推理强度调暗。

use super::Piece;
use crate::render::theme::Style;
use crate::snapshot::Snapshot;

pub fn block(snap: &Snapshot) -> Option<Vec<Piece>> {
    let model = snap.model.as_deref()?;
    let mut pieces = vec![Piece::new(model, Style::Model)];
    if let Some(effort) = snap.effort.as_deref() {
        pieces.push(Piece::space());
        pieces.push(Piece::new(effort, Style::Dim));
    }
    Some(pieces)
}
