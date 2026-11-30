//! 把显示块拼成行，按宽度降级、折行。
//!
//! 两行各自处理，哪一行放不下才动哪一行。降级顺序见 docs/design/display.md「终端变窄时」。

use super::blocks::{Block, Detail, Kind, Piece};
use super::theme::{SEPARATOR, Style};
use super::width::width;

/// 块与块之间 ` │ ` 占的列数
const SEPARATOR_WIDTH: usize = 3;

enum Step {
    /// ① 去掉 7 天 / 每周额度的重置时刻
    LongReset,
    /// ② 去掉 5 小时额度的固定时刻，保留倒计时
    FiveHourClock,
    /// ③ 进度条换成纯数字
    Bars,
    /// ④ 去掉增删行
    Diff,
    /// ④ 丢掉整块
    Drop(Kind),
}

/// 模型和上下文不在里面：它们不丢，只剩它们还放不下时才折行。
const STEPS: &[Step] = &[
    Step::LongReset,
    Step::FiveHourClock,
    Step::Bars,
    Step::Drop(Kind::Now),
    Step::Diff,
    Step::Drop(Kind::Elapsed),
    Step::Drop(Kind::Cost),
    Step::Drop(Kind::LongQuota),
    Step::Drop(Kind::FiveHour),
    Step::Drop(Kind::Repo),
];

/// 排出一行：`build` 按细节程度生成这一行的块。
/// 放得下就原样；放不下就按 `STEPS` 一步步降级；最后还放不下就按块折行。
/// 宽度未知时不降级。没有任何块时返回空列表（这一行不显示）。
pub fn fit(build: impl Fn(&Detail) -> Vec<Block>, max_width: Option<usize>) -> Vec<Vec<Piece>> {
    let mut detail = Detail::FULL;
    let mut dropped: Vec<Kind> = Vec::new();
    let visible = |detail: &Detail, dropped: &[Kind]| -> Vec<Block> {
        build(detail)
            .into_iter()
            .filter(|block| !dropped.contains(&block.kind))
            .collect()
    };
    let mut blocks = visible(&detail, &dropped);
    let Some(max_width) = max_width else {
        return wrap(blocks, usize::MAX);
    };
    for step in STEPS {
        if line_width(&blocks) <= max_width {
            break;
        }
        match step {
            Step::LongReset => detail.long_reset = false,
            Step::FiveHourClock => detail.five_hour_clock = false,
            Step::Bars => detail.bars = false,
            Step::Diff => detail.diff = false,
            Step::Drop(kind) => {
                // 丢掉后这一行一块都不剩，就不丢
                if blocks.iter().all(|block| block.kind == *kind) {
                    continue;
                }
                dropped.push(*kind);
            }
        }
        blocks = visible(&detail, &dropped);
    }
    wrap(blocks, max_width)
}

fn block_width(block: &Block) -> usize {
    block.pieces.iter().map(|piece| width(&piece.text)).sum()
}

fn line_width(blocks: &[Block]) -> usize {
    let content: usize = blocks.iter().map(block_width).sum();
    content + SEPARATOR_WIDTH * blocks.len().saturating_sub(1)
}

/// 按块折行：一块一块往当前行放，放不下就另起一行。单独一块就超宽的，自己占一行。
fn wrap(blocks: Vec<Block>, max_width: usize) -> Vec<Vec<Piece>> {
    let mut lines: Vec<Vec<Block>> = Vec::new();
    let mut used = 0;
    for block in blocks {
        let w = block_width(&block);
        match lines.last_mut() {
            Some(line) if used + SEPARATOR_WIDTH + w <= max_width => {
                used += SEPARATOR_WIDTH + w;
                line.push(block);
            }
            _ => {
                used = w;
                lines.push(vec![block]);
            }
        }
    }
    lines.into_iter().map(join).collect()
}

/// 块之间加上分隔符 ` │ `，摊平成一串文字段。
fn join(blocks: Vec<Block>) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (i, block) in blocks.into_iter().enumerate() {
        if i > 0 {
            pieces.push(Piece::space());
            pieces.push(Piece::new(SEPARATOR, Style::Dim));
            pieces.push(Piece::space());
        }
        pieces.extend(block.pieces);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: Kind, text: &str) -> Block {
        Block {
            kind,
            pieces: vec![Piece::new(text, Style::Plain)],
        }
    }

    fn texts(lines: &[Vec<Piece>]) -> Vec<String> {
        lines
            .iter()
            .map(|line| line.iter().map(|p| p.text.as_str()).collect())
            .collect()
    }

    /// 一行：模型、用时、当前时间，各 10 列
    fn sample(_: &Detail) -> Vec<Block> {
        vec![
            block(Kind::Model, "model-0123"),
            block(Kind::Elapsed, "elapsed-01"),
            block(Kind::Now, "now-012345"),
        ]
    }

    #[test]
    fn fits_without_change() {
        let lines = fit(sample, Some(36));
        assert_eq!(texts(&lines), ["model-0123 │ elapsed-01 │ now-012345"]);
        assert_eq!(texts(&fit(sample, None)).len(), 1, "宽度未知不降级");
    }

    #[test]
    fn drops_blocks_in_order() {
        assert_eq!(texts(&fit(sample, Some(35))), ["model-0123 │ elapsed-01"]);
        assert_eq!(texts(&fit(sample, Some(22))), ["model-0123"]);
    }

    #[test]
    fn wraps_when_model_alone_is_too_wide() {
        let lines = fit(
            |_| {
                vec![
                    block(Kind::Model, "model-0123"),
                    block(Kind::Context, "ctx-012345"),
                ]
            },
            Some(12),
        );
        assert_eq!(texts(&lines), ["model-0123", "ctx-012345"]);
    }

    #[test]
    fn never_empties_a_line() {
        let lines = fit(|_| vec![block(Kind::Now, "now-0123456789")], Some(5));
        assert_eq!(texts(&lines), ["now-0123456789"]);
        assert!(fit(|_| vec![], Some(5)).is_empty());
    }

    #[test]
    fn detail_steps_run_before_dropping() {
        let build = |d: &Detail| {
            let text = if d.bars { "ctx-bar-bar" } else { "ctx" };
            vec![block(Kind::Context, text), block(Kind::Now, "now")]
        };
        assert_eq!(texts(&fit(build, Some(9))), ["ctx │ now"]);
    }
}
