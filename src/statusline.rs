//! 状态栏命令的流程：读输入 → 转换 → 补查 → 渲染 → 打印。

use std::io::Write;

/// 状态栏命令。任何情况下都至少输出一行。
pub fn run(_host: Option<&str>) {
    let _ = writeln!(std::io::stdout(), "one-hud");
}
