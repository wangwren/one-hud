//! 程序入口：只负责接住崩溃，具体流程在 lib 里。

use std::io::Write;
use std::panic;
use std::process::ExitCode;

use one_hud::cli;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match panic::catch_unwind(|| cli::run(&args)) {
        Ok(code) => code,
        // 安装命令崩溃：报错，退出码 1
        Err(_) if cli::is_install_command(&args) => {
            let _ = writeln!(std::io::stderr(), "one-hud: internal error");
            ExitCode::FAILURE
        }
        // 状态栏命令崩溃：照样输出、退出码 0。工具遇到空输出或非 0 退出码，会让状态栏变空白
        Err(_) => {
            let _ = writeln!(std::io::stdout(), "one-hud");
            ExitCode::SUCCESS
        }
    }
}
