//! 费用：`费用 ~$1.24` / `Cost ~$1.24`。工具按标价估算，不是实际扣费，所以带 `~`。为 0 不显示。

use super::{Piece, pick};
use crate::render::Options;
use crate::render::format;
use crate::render::theme::Style;
use crate::snapshot::Snapshot;

pub fn block(snap: &Snapshot, opts: &Options) -> Option<Vec<Piece>> {
    // 不到半美分，按两位小数写出来是 $0.00，当作 0
    let cost = snap.cost_usd.filter(|c| *c >= 0.005)?;
    let label = pick(opts.lang, "费用", "Cost");
    let text = format!("{label} {}", format::usd(cost));
    Some(vec![Piece::new(text, Style::Dim)])
}
