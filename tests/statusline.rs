//! 端到端测试。
//!
//! 一、输出比对：样本输入 → 实际输出，与 `tests/expected/` 下的文件比对。
//!    当前时刻、时区、宽度、git 信息都固定。颜色控制码换成 `{dim}`、`{/}` 这样的标记，
//!    改了显示，审查时能直接看出前后差别。改了显示规则后运行
//!    `UPDATE_EXPECTED=1 cargo test` 重新生成期望文件，再逐个检查差别是否符合预期。
//! 二、直接运行编译好的程序，喂各种坏输入，断言退出码为 0、输出不为空。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use jiff::Timestamp;
use jiff::tz::{Offset, TimeZone};
use one_hud::config::Lang;
use one_hud::hosts::{self, HostInput};
use one_hud::render::{self, Options};
use one_hud::snapshot::GitInfo;

/// 固定的「现在」：2026-11-30（周一）14:32，东八区
const NOW: i64 = 1_796_020_320;

struct Case {
    name: &'static str,
    host: &'static str,
    fixture: &'static str,
    git: Option<GitInfo>,
    /// 环境变量 `COLUMNS`；Antigravity 不看它，用样本里的 `terminal_width`
    columns: Option<usize>,
    lang: Lang,
    color: bool,
    tz_fallback: bool,
}

fn git(branch: &str, dirty: bool, added: u64, removed: u64) -> Option<GitInfo> {
    Some(GitInfo {
        branch: branch.into(),
        dirty,
        added,
        removed,
    })
}

fn case(name: &'static str, host: &'static str, fixture: &'static str, lang: Lang) -> Case {
    Case {
        name,
        host,
        fixture,
        git: git("main", true, 12, 3),
        columns: Some(124),
        lang,
        color: true,
        tz_fallback: false,
    }
}

fn cases() -> Vec<Case> {
    use Lang::{En, Zh};
    let subscriber = "claude/doc-subscriber.json";
    let near_limit = "claude/doc-near-limit.json";
    let start = "claude/doc-session-start.json";
    let antigravity = "antigravity/doc-typical.json";
    vec![
        // display.md 情况 1：Claude 订阅用户，平时
        case("claude-subscriber-zh", "claude", subscriber, Zh),
        case("claude-subscriber-en", "claude", subscriber, En),
        // 情况 2：上下文 92%、5 小时额度用完、7 天 78%；改动上千行
        Case {
            git: git("main", true, 1_200, 340),
            ..case("claude-near-limit-zh", "claude", near_limit, Zh)
        },
        Case {
            git: git("main", true, 1_200, 340),
            ..case("claude-near-limit-en", "claude", near_limit, En)
        },
        // 情况 3：API key 用户，没有额度
        case("claude-api-key-zh", "claude", "claude/doc-api-key.json", Zh),
        // 情况 4：Antigravity，没有用时
        case("antigravity-zh", "antigravity", antigravity, Zh),
        case("antigravity-en", "antigravity", antigravity, En),
        // 情况 5：会话刚开始，没有上下文数据、没有改动、费用为 0
        Case {
            git: git("main", false, 0, 0),
            ..case("claude-session-start-zh", "claude", start, Zh)
        },
        Case {
            git: git("main", false, 0, 0),
            ..case("claude-session-start-en", "claude", start, En)
        },
        // 情况 6：终端只有 64 列（可用 60 列）
        Case {
            columns: Some(64),
            ..case("claude-narrow-zh", "claude", subscriber, Zh)
        },
        Case {
            columns: Some(64),
            ..case("claude-narrow-en", "claude", subscriber, En)
        },
        // 更窄：只剩模型、上下文也放不下，按块折行
        Case {
            columns: Some(20),
            ..case("claude-very-narrow-zh", "claude", subscriber, Zh)
        },
        // 设了 NO_COLOR
        Case {
            color: false,
            ..case("claude-no-color-zh", "claude", subscriber, Zh)
        },
        // 读不到本机时区，所有时刻标明 UTC
        Case {
            tz_fallback: true,
            ..case("claude-utc-fallback-en", "claude", subscriber, En)
        },
        // 官方完整样例：额度的重置时刻已经过去，不显示；不在 git 仓库里；宽度未知
        Case {
            git: None,
            columns: None,
            ..case(
                "claude-doc-example-en",
                "claude",
                "claude/doc-example.json",
                En,
            )
        },
        // 模型名、推理强度、目录名里夹着控制字符（分支名由 git.rs 清洗，在它自己的测试里测）
        case(
            "claude-control-chars-en",
            "claude",
            "claude/doc-control-chars.json",
            En,
        ),
        // 真实样本（2026-11-30 采集，订阅用户，已脱敏）
        case(
            "claude-real-subscriber-zh",
            "claude",
            "claude/subscriber.json",
            Zh,
        ),
        // Antigravity 真实样本：不在 git 仓库里；四组额度只显示 Gemini 那组
        Case {
            git: None,
            ..case(
                "antigravity-real-subscriber-en",
                "antigravity",
                "antigravity/subscriber.json",
                En,
            )
        },
    ]
}

fn tests_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn render_case(case: &Case) -> String {
    let text = fs::read_to_string(tests_dir().join("fixtures").join(case.fixture)).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let host = hosts::find(case.host).unwrap();
    let mut snap = host.to_snapshot(&HostInput {
        json: &json,
        columns: case.columns,
        now: NOW,
    });
    snap.git = case.git.clone();
    let tz = if case.tz_fallback {
        TimeZone::UTC
    } else {
        TimeZone::fixed(Offset::constant(8))
    };
    render::render(
        &snap,
        &Options {
            lang: case.lang,
            color: case.color,
            now: Timestamp::from_second(NOW).unwrap(),
            tz,
            tz_fallback: case.tz_fallback,
        },
    )
}

/// 颜色控制码换成能读的标记。
fn readable(output: &str) -> String {
    let codes = [
        ("\x1b[0m", "{/}"),
        ("\x1b[2m", "{dim}"),
        ("\x1b[1m", "{bold}"),
        ("\x1b[38;5;136m", "{amber}"),
        ("\x1b[38;5;67m", "{slate}"),
        ("\x1b[38;5;30m", "{ok}"),
        ("\x1b[38;5;166m", "{warn}"),
        ("\x1b[38;5;160m", "{crit}"),
        ("\x1b[38;5;65m", "{add}"),
        ("\x1b[38;5;131m", "{del}"),
    ];
    let mut text = output.to_string();
    for (code, tag) in codes {
        text = text.replace(code, tag);
    }
    text
}

/// 除了换行，不能有任何控制字符（我们自己的颜色码已经换成标记）。
fn assert_no_control_chars(name: &str, text: &str) {
    let bad: Vec<char> = text
        .chars()
        .filter(|c| *c != '\n' && (c.is_control() || ('\u{202A}'..='\u{202E}').contains(c)))
        .collect();
    assert!(bad.is_empty(), "{name} 输出里有控制字符 {bad:?}");
}

#[test]
fn output_matches_expected() {
    let update = std::env::var_os("UPDATE_EXPECTED").is_some();
    let mut mismatches = Vec::new();
    for case in cases() {
        let actual = format!("{}\n", readable(&render_case(&case)));
        assert_no_control_chars(case.name, &actual);
        let path = tests_dir()
            .join("expected")
            .join(format!("{}.txt", case.name));
        if update {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &actual).unwrap();
            continue;
        }
        let expected = fs::read_to_string(&path).unwrap_or_default();
        if actual != expected {
            mismatches.push(format!(
                "== {} ==\n期望：\n{expected}实际：\n{actual}",
                case.name
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "输出和 tests/expected/ 不一致（确认改动正确后运行 UPDATE_EXPECTED=1 cargo test）：\n{}",
        mismatches.join("\n")
    );
}

/// 直接运行编译好的程序。环境变量固定成英文、有颜色、不读用户的配置文件。
fn run_binary(args: &[&str], stdin: &[u8]) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_one-hud"))
        .args(args)
        .env("LANG", "en_US.UTF-8")
        .env("HOME", "/nonexistent-one-hud-home")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("NO_COLOR")
        .env_remove("COLUMNS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    let output = child.wait_with_output().unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

#[test]
fn binary_always_exits_zero_with_output() {
    let doc_example = fs::read(tests_dir().join("fixtures/claude/doc-example.json")).unwrap();
    let inputs: [&[u8]; 8] = [
        b"",
        b"not json",
        b"[1, 2]",
        b"null",
        b"{\"model\": 5, \"cost\": \"x\", \"rate_limits\": []}",
        b"\xff\xfe\x00binary",
        b"{\"quota\": {\"g\": {\"remaining_fraction\": \"NaN\"}}}",
        &doc_example,
    ];
    let arg_sets: [&[&str]; 5] = [
        &["--host=claude"],
        &["--host=antigravity"],
        &["--host", "claude"],
        &["--host=codex"],
        &[],
    ];
    for args in arg_sets {
        for input in inputs {
            let (ok, stdout) = run_binary(args, input);
            let shown = String::from_utf8_lossy(input);
            assert!(ok, "退出码不为 0：参数 {args:?}，输入 {shown:?}");
            assert!(
                !stdout.trim().is_empty(),
                "输出为空：参数 {args:?}，输入 {shown:?}"
            );
        }
    }
}

#[test]
fn binary_hints_when_host_is_missing() {
    let (_, stdout) = run_binary(&[], b"{}");
    assert_eq!(stdout, "one-hud: --host=claude|antigravity\n");
}
