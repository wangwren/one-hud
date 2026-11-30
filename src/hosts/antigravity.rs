//! Antigravity CLI：把状态栏 JSON 换成快照。
//!
//! 字段依据 <https://antigravity.google/docs/cli/statusline/>，2026-11-30 核对，
//! 并用同日采集的真实样本核对过（docs/research/host-interfaces.md 第六节）。
//! 换算规则见 docs/design/architecture.md 第十节「字段换算」「Antigravity 额度分组」。

use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::Value;

use super::{EnvLookup, Host, HostInput, field, locate, number, text};
use crate::sanitize::sanitize;
use crate::snapshot::{Quota, QuotaWindow, Snapshot};

/// 额度分组名的前缀：Gemini 模型一组，第三方模型（Claude、GPT）一组。
const GEMINI: &str = "gemini-";
const THIRD_PARTY: &str = "3p-";

pub struct Antigravity;

impl Host for Antigravity {
    fn name(&self) -> &'static str {
        "antigravity"
    }

    fn display_name(&self) -> &'static str {
        "Antigravity CLI"
    }

    /// `~/.gemini/antigravity-cli`。不能只看 `~/.gemini`，Gemini CLI 也用那个目录。
    fn config_dir(&self, home: &Path, _env: EnvLookup) -> PathBuf {
        home.join(".gemini").join("antigravity-cli")
    }

    fn to_snapshot(&self, input: &HostInput) -> Snapshot {
        let json = input.json;
        let (project, work_dir) = locate(json);
        let effort = text(json, &["model", "effort"]);
        let model = text(json, &["model", "display_name"])
            .map(|name| strip_effort(name, effort.as_deref()));
        let family = quota_family(model.as_deref());
        let quotas = field(json, &["quota"])
            .and_then(Value::as_object)
            .map(|groups| {
                groups
                    .iter()
                    .filter_map(|(name, group)| quota(name, group, family, input.now))
                    .collect()
            })
            .unwrap_or_default();
        Snapshot {
            model,
            effort,
            project,
            work_dir,
            git: None,
            // 官方不给用时
            elapsed_ms: None,
            cost_usd: number(json, &["cost", "total_usd"]),
            // 文档没写取值范围；真实样本 1.91 与剩余 98.09 相加为 100，是 0–100
            context_pct: number(json, &["context_window", "used_percentage"]),
            quotas,
            width: number(json, &["terminal_width"]).map(|w| w as usize),
        }
    }
}

/// 模型名自带推理强度，如 `Gemini 4 Neon (High)`：末尾括号里和推理强度相同时去掉，
/// 和 Claude 统一成「模型名 推理强度」的写法。
fn strip_effort(name: String, effort: Option<&str>) -> String {
    let Some(effort) = effort else { return name };
    let suffix = format!(" ({effort})");
    let Some(cut) = name.len().checked_sub(suffix.len()) else {
        return name;
    };
    match name.get(cut..) {
        Some(tail) if tail.eq_ignore_ascii_case(&suffix) => name[..cut].to_string(),
        _ => name,
    }
}

/// 当前模型用哪一组额度：模型名以 Gemini 开头或没有模型时用 Gemini 组，否则用第三方组。
fn quota_family(model: Option<&str>) -> &'static str {
    match model {
        Some(name) if !name.to_ascii_lowercase().starts_with("gemini") => THIRD_PARTY,
        _ => GEMINI,
    }
}

/// 分组名对应的额度窗口。另一组模型的额度返回空（不显示）；两组以外不认识的照原名显示。
fn window(name: &str, family: &str) -> Option<QuotaWindow> {
    let Some(prefix) = [GEMINI, THIRD_PARTY]
        .into_iter()
        .find(|p| name.starts_with(p))
    else {
        return Some(QuotaWindow::Other(sanitize(name)));
    };
    if prefix != family {
        return None;
    }
    Some(match &name[prefix.len()..] {
        "5h" => QuotaWindow::FiveHour,
        "weekly" => QuotaWindow::Weekly,
        _ => QuotaWindow::Other(sanitize(name)),
    })
}

/// `quota.<分组名>`：给的是剩余比例（0–1），换成已用比例（0–100）。
/// 只有 `remaining_amount`、没有比例的分组算不出百分比，不要；`disabled` 为 true 的不要。
/// 还没开始计时的分组 `reset_time` 是 1970 年，渲染时按「已过去」处理，不显示重置时刻。
fn quota(name: &str, group: &Value, family: &str, now: i64) -> Option<Quota> {
    if group.get("disabled").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let window = window(name, family)?;
    let remaining = number(group, &["remaining_fraction"])?.min(1.0);
    let resets_at = group
        .get("reset_time")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Timestamp>().ok())
        .map(Timestamp::as_second)
        .or_else(|| number(group, &["reset_in_seconds"]).map(|s| now + s as i64));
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

    fn fixture(name: &str) -> Value {
        let path = format!(
            "{}/tests/fixtures/antigravity/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn doc_example() {
        let snap = convert(&fixture("doc-example.json"), 0);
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
    fn real_sample_keeps_only_gemini_quotas() {
        let snap = convert(&fixture("subscriber.json"), 0);
        assert_eq!(snap.model.as_deref(), Some("Gemini 4 Neon"));
        assert_eq!(snap.effort.as_deref(), Some("high"));
        assert_eq!(snap.cost_usd, None, "这份样本没有 cost 字段");
        let windows: Vec<_> = snap.quotas.iter().map(|q| q.window.clone()).collect();
        assert_eq!(windows, [QuotaWindow::FiveHour, QuotaWindow::Weekly]);
    }

    #[test]
    fn third_party_model_uses_third_party_quotas() {
        let group = |used: f64| json!({"remaining_fraction": 1.0 - used});
        let json = json!({
            "model": {"display_name": "Claude Opus 5.5 (Thinking)"},
            "quota": {
                "gemini-5h": group(0.1), "gemini-weekly": group(0.2),
                "3p-5h": group(0.5), "3p-weekly": group(0.25)
            }
        });
        let snap = convert(&json, 0);
        assert_eq!(snap.model.as_deref(), Some("Claude Opus 5.5 (Thinking)"));
        let used: Vec<_> = snap
            .quotas
            .iter()
            .map(|q| (q.window.clone(), q.used_pct))
            .collect();
        assert_eq!(
            used,
            [(QuotaWindow::FiveHour, 50.0), (QuotaWindow::Weekly, 25.0)]
        );
    }

    #[test]
    fn effort_in_model_name() {
        assert_eq!(
            strip_effort("Gemini 4 Neon (High)".into(), Some("high")),
            "Gemini 4 Neon"
        );
        assert_eq!(
            strip_effort("Gemini (Low)".into(), Some("high")),
            "Gemini (Low)"
        );
        assert_eq!(strip_effort("Gemini (High)".into(), None), "Gemini (High)");
        assert_eq!(strip_effort("短".into(), Some("high")), "短");
        assert_eq!(
            strip_effort("模型名（high)".into(), Some("high")),
            "模型名（high)"
        );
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
            "gemini-5h": {"remaining_fraction": 0.75, "reset_in_seconds": 600},
            "gemini-daily": {"remaining_fraction": 0.5},
            "other\u{1b}": {"remaining_fraction": 0.5},
            "off": {"remaining_fraction": 0.5, "disabled": true},
            "amount-only": {"remaining_amount": 12},
            "bad-time": {"remaining_fraction": 1.5, "reset_time": "soon"}
        }});
        let mut quotas = convert(&json, 1000).quotas;
        quotas.sort_by_key(|q| format!("{:?}", q.window));
        let other = |name: &str, used_pct: f64| Quota {
            window: QuotaWindow::Other(name.into()),
            used_pct,
            resets_at: None,
        };
        assert_eq!(
            quotas,
            vec![
                Quota {
                    window: QuotaWindow::FiveHour,
                    used_pct: 25.0,
                    resets_at: Some(1600),
                },
                other("bad-time", 0.0),
                other("gemini-daily", 50.0),
                other("other?", 50.0),
            ]
        );
    }
}
