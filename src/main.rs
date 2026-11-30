//! 程序入口：只负责接住崩溃，具体流程在 lib 里。

use std::io::Write;
use std::panic;

fn main() {
    // 任何情况下都要有输出、退出码为 0：工具遇到空输出或非 0 退出码，会让状态栏变空白。
    let args: Vec<String> = std::env::args().skip(1).collect();
    if panic::catch_unwind(|| one_hud::cli::run(&args)).is_err() {
        let _ = writeln!(std::io::stdout(), "one-hud");
    }
}
