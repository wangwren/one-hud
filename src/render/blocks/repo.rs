//! 项目与分支：`one-hud main* +12 -3`。`*` 表示有未提交的改动，为 0 的一边增删行不显示。

use super::{Detail, Piece};
use crate::render::format;
use crate::render::theme::Style;
use crate::snapshot::Snapshot;

pub fn block(snap: &Snapshot, detail: &Detail) -> Option<Vec<Piece>> {
    let mut pieces = Vec::new();
    if let Some(project) = snap.project.as_deref() {
        pieces.push(Piece::new(project, Style::Strong));
    }
    if let Some(git) = &snap.git {
        if !pieces.is_empty() {
            pieces.push(Piece::space());
        }
        let mark = if git.dirty { "*" } else { "" };
        pieces.push(Piece::new(format!("{}{mark}", git.branch), Style::Branch));
        if detail.diff {
            let changes = [
                (git.added, "+", Style::Added),
                (git.removed, "-", Style::Removed),
            ];
            for (lines, sign, style) in changes.into_iter().filter(|(n, ..)| *n > 0) {
                pieces.push(Piece::space());
                pieces.push(Piece::new(format!("{sign}{}", format::count(lines)), style));
            }
        }
    }
    (!pieces.is_empty()).then_some(pieces)
}
