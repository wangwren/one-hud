//! Antigravity CLI：把状态栏 JSON 换成快照。
//!
//! 字段依据 <https://antigravity.google/docs/cli/statusline/>，2026-11-30 核对，
//! 换算规则见 docs/design/architecture.md 第十节「字段换算」。还没用真实样本核对过。

use jiff::Timestamp;
use serde_json::Value;

use super::{Host, HostInput, field, locate, number, text};
use crate::sanitize::sanitize;
use crate::snapshot::{Quota, QuotaWindow, Snapshot};

pub struct Antigravity;

impl Host for Antigravity {
    fn name(&self) -> &'static str {
        "antigravity"
    }

    fn to_snapshot(&self, input: &HostInput) -> Snapshot {
        let json = input.json;
        let (project, work_dir) = locate(json);
        let quotas = field(json, &["quota"])
            .and_then(Value::as_object)
            .map(|groups| {
                groups
                    .iter()
                    .filter_map(|(name, group)| quota(name, group, input.now))
                    .collect()
            })
            .unwrap_or_default();
        Snapshot {
            model: text(json, &["model", "display_name"]),
            effort: text(json, &["model", "effort"]),
            project,
            work_dir,
            git: None,
            // 官方不给用时
            elapsed_ms: None,
            cost_usd: number(json, &["cost", "total_usd"]),
            // 文档没写取值范围；官方样例 14.24 与剩余 85.76 相加为 100，按 0–100 处理
            context_pct: number(json, &["context_window", "used_percentage"]),
            quotas,
            width: number(json, &["terminal_width"]).map(|w| w as usize),
        }
    }
}

/// `quota.<分组名>`：给的是剩余比例（0–1），换成已用比例（0–100）。
/// 只有 `remaining_amount`、没有比例的分组算不出百分比，不要；`disabled` 为 true 的不要。
fn quota(name: &str, group: &Value, now: i64) -> Option<Quota> {
    if group.get("disabled").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let remaining = number(group, &["remaining_fraction"])?.min(1.0);
    let resets_at = group
        .get("reset_time")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Timestamp>().ok())
        .map(Timestamp::as_second)
        .or_else(|| number(group, &["reset_in_seconds"]).map(|s| now + s as i64));
    let window = match name {
        "gemini-weekly" => QuotaWindow::Weekly,
        // 文档只列了 gemini-weekly，其他分组照原名显示，采到真实样本后再补
        other => QuotaWindow::Other(sanitize(other)),
    };
    Some(Quota {
        window,
        used_pct: (1.0 - remaining) * 100.0,
        resets_at,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn convert(json: &Value, now: i64) -> Snapshot {
        Antigravity.to_snapshot(&HostInput {
            json,
            columns: Some(80),
            now,
        })
    }

    #[test]
    fn doc_example() {
        let json: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/antigravity/doc-example.json"
        ))
        .unwrap();
        let snap = convert(&json, 0);
        assert_eq!(snap.model.as_deref(), Some("Gemini Pro"));
        assert_eq!(snap.effort.as_deref(), Some("medium"));
        assert_eq!(snap.project.as_deref(), Some("project"));
        assert_eq!(snap.work_dir, Some(PathBuf::from("/Users/example/project")));
        assert_eq!(snap.elapsed_ms, None);
        assert_eq!(snap.cost_usd, Some(0.4213));
        assert_eq!(snap.context_pct, Some(14.24));
        assert_eq!(snap.width, Some(111), "用 terminal_width，不用 COLUMNS");
        assert_eq!(snap.quotas.len(), 1);
        let weekly = &snap.quotas[0];
        assert_eq!(weekly.window, QuotaWindow::Weekly);
        assert!((weekly.used_pct - 6.22).abs() < 1e-9);
        let expected: Timestamp = "2026-07-06T07:50:32Z".parse().unwrap();
        assert_eq!(weekly.resets_at, Some(expected.as_second()));
    }

    #[test]
    fn null_model_and_empty_input() {
        let snap = convert(&json!({"model": null}), 0);
        assert_eq!(snap.model, None);
        assert_eq!(snap.effort, None);
        assert_eq!(convert(&json!({}), 0).quotas, vec![]);
    }

    #[test]
    fn quota_groups() {
        let json = json!({"quota": {
            "gemini-5h\u{1b}": {"remaining_fraction": 0.75, "reset_in_seconds": 600},
            "off": {"remaining_fraction": 0.5, "disabled": true},
            "amount-only": {"remaining_amount": 12},
            "bad-time": {"remaining_fraction": 1.5, "reset_time": "soon"}
        }});
        let mut quotas = convert(&json, 1000).quotas;
        quotas.sort_by_key(|q| format!("{:?}", q.window));
        assert_eq!(
            quotas,
            vec![
                Quota {
                    window: QuotaWindow::Other("bad-time".into()),
                    used_pct: 0.0,
                    resets_at: None,
                },
                Quota {
                    window: QuotaWindow::Other("gemini-5h?".into()),
                    used_pct: 25.0,
                    resets_at: Some(1600),
                },
            ]
        );
    }
}
