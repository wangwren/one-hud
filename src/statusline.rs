//! 状态栏命令的流程：读输入 → 转换 → 补查 → 渲染 → 打印。
//!
//! 读标准输入、环境变量、当前时间只在这里做，每次运行读一次，再作为参数往下传。

use std::env;
use std::io::{self, IsTerminal, Read, Write};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

use crate::config::{self, Config};
use crate::git;
use crate::hosts::{self, Host, HostInput};
use crate::render::{self, Options};

/// 标准输入最多读 1 MB。工具传来的 JSON 只有几 KB，超出的部分不读。
const MAX_INPUT: u64 = 1024 * 1024;

/// 没给 `--host` 或工具名不认识：只会是配置写错了，提示直接显示在状态栏上。
const HOST_HINT: &str = "one-hud: --host=claude|antigravity";

/// 什么都渲染不出来时的保底内容。
const FALLBACK: &str = "one-hud";

/// 状态栏命令。任何情况下都至少输出一行。
pub fn run(host_name: Option<&str>) {
    let output = match host_name.and_then(hosts::find) {
        Some(host) => produce(host),
        None => HOST_HINT.to_string(),
    };
    let output = if output.trim().is_empty() {
        FALLBACK.to_string()
    } else {
        output
    };
    // 写失败（比如工具已经取消了这次运行）直接忽略
    let _ = writeln!(io::stdout().lock(), "{output}");
}

fn produce(host: &dyn Host) -> String {
    let json = read_input();
    let now = Timestamp::now();
    let (tz, tz_fallback) = match TimeZone::try_system() {
        Ok(tz) => (tz, false),
        Err(_) => (TimeZone::UTC, true),
    };
    let var = |name: &str| env::var(name).ok();
    let config_path = config::path(var("HOME").as_deref(), var("XDG_CONFIG_HOME").as_deref());
    let config = Config::load(config_path.as_deref(), var("LANG").as_deref());

    let mut snap = host.to_snapshot(&HostInput {
        json: &json,
        columns: var("COLUMNS").and_then(|c| c.trim().parse().ok()),
        now: now.as_second(),
    });
    snap.git = snap.work_dir.as_deref().and_then(git::query);
    render::render(
        &snap,
        &Options {
            lang: config.lang,
            color: var("NO_COLOR").is_none_or(|v| v.is_empty()),
            now,
            tz,
            tz_fallback,
        },
    )
}

/// 读工具交过来的 JSON。标准输入是终端（用户手动运行）时不读，免得一直等着；
/// 读不出来或不是 JSON，就当作什么都没给，各块按缺数据处理。
fn read_input() -> Value {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        return Value::Null;
    }
    let mut buf = Vec::new();
    if stdin.lock().take(MAX_INPUT).read_to_end(&mut buf).is_err() {
        return Value::Null;
    }
    serde_json::from_slice(&buf).unwrap_or(Value::Null)
}
