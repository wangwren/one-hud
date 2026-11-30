//! Claude Code：把状态栏 JSON 换成快照。
//!
//! 字段依据 <https://code.claude.com/docs/en/statusline>，2026-11-30 核对，
//! 换算规则见 docs/design/architecture.md 第十节「字段换算」。

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{EnvLookup, Host, HostInput, field, locate, number, text};
use crate::snapshot::{Quota, QuotaWindow, Snapshot};

/// 官方要求每行比终端窄至少 4 列，否则会被截断成 `…`。
const WIDTH_MARGIN: usize = 4;

pub struct Claude;

impl Host for Claude {
    fn name(&self) -> &'static str {
        "claude"
    }

    fn display_name(&self) -> &'static str {
        "Claude Code"
    }

    /// 设了 `CLAUDE_CONFIG_DIR` 就用它，否则 `~/.claude`。
    fn config_dir(&self, home: &Path, env: EnvLookup) -> PathBuf {
        env("CLAUDE_CONFIG_DIR")
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".claude"))
    }

    fn to_snapshot(&self, input: &HostInput) -> Snapshot {
        let json = input.json;
        let (project, work_dir) = locate(json);
        Snapshot {
            model: text(json, &["model", "display_name"]),
            effort: text(json, &["effort", "level"]),
            project,
            work_dir,
            git: None,
            elapsed_ms: number(json, &["cost", "total_duration_ms"]).map(|ms| ms as u64),
            cost_usd: number(json, &["cost", "total_cost_usd"]),
            context_pct: number(json, &["context_window", "used_percentage"]),
            quotas: [
                ("five_hour", QuotaWindow::FiveHour),
                ("seven_day", QuotaWindow::SevenDay),
            ]
            .into_iter()
            .filter_map(|(key, window)| quota(json, key, window))
            .collect(),
            width: input.columns.map(|c| c.saturating_sub(WIDTH_MARGIN)),
        }
    }
}

/// `rate_limits.<key>`：`used_percentage` 是 0–100 的已用比例，`resets_at` 是秒级时间戳。
fn quota(json: &Value, key: &str, window: QuotaWindow) -> Option<Quota> {
    let limit = field(json, &["rate_limits", key])?;
    Some(Quota {
        window,
        used_pct: number(limit, &["used_percentage"])?,
        resets_at: number(limit, &["resets_at"]).map(|s| s as i64),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn convert(json: &Value, columns: Option<usize>) -> Snapshot {
        Claude.to_snapshot(&HostInput {
            json,
            columns,
            now: 0,
        })
    }

    #[test]
    fn official_example() {
        let json: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/claude/doc-example.json"))
                .unwrap();
        let snap = convert(&json, Some(120));
        assert_eq!(
            snap,
            Snapshot {
                model: Some("Opus".into()),
                effort: Some("high".into()),
                project: Some("directory".into()),
                work_dir: Some(PathBuf::from("/current/working/directory")),
                git: None,
                elapsed_ms: Some(45000),
                cost_usd: Some(0.01234),
                context_pct: Some(8.0),
                quotas: vec![
                    Quota {
                        window: QuotaWindow::FiveHour,
                        used_pct: 23.5,
                        resets_at: Some(1738425600),
                    },
                    Quota {
                        window: QuotaWindow::SevenDay,
                        used_pct: 41.2,
                        resets_at: Some(1738857600),
                    },
                ],
                width: Some(116),
            }
        );
    }

    #[test]
    fn empty_input_gives_empty_snapshot() {
        assert_eq!(convert(&json!({}), None), Snapshot::default());
    }

    #[test]
    fn nulls_and_wrong_types_only_drop_that_field() {
        let json = json!({
            "model": {"display_name": 42},
            "effort": null,
            "cost": {"total_cost_usd": "1.2", "total_duration_ms": 1000},
            "context_window": {"used_percentage": null},
            "rate_limits": {"five_hour": {"resets_at": 1}, "seven_day": {"used_percentage": 5}}
        });
        let snap = convert(&json, None);
        assert_eq!(snap.model, None);
        assert_eq!(snap.effort, None);
        assert_eq!(snap.cost_usd, None);
        assert_eq!(snap.elapsed_ms, Some(1000));
        assert_eq!(snap.context_pct, None);
        assert_eq!(
            snap.quotas,
            vec![Quota {
                window: QuotaWindow::SevenDay,
                used_pct: 5.0,
                resets_at: None,
            }],
            "缺已用比例的额度不要，缺重置时刻的保留"
        );
    }

    #[test]
    fn narrow_terminal_does_not_underflow() {
        assert_eq!(convert(&json!({}), Some(2)).width, Some(0));
    }
}
