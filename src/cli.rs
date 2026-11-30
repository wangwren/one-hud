//! 解析命令行参数。手写，不引第三方库：第一版只有 --host、--version、--help。

use std::io::Write;

use crate::statusline;

const HELP: &str = "\
one-hud - a unified status line for AI coding CLIs

Usage:
  one-hud --host=<claude|antigravity>  Read the status JSON from stdin, print the status line
  one-hud --version                    Print the version
  one-hud --help                       Print this help";

#[derive(Debug, PartialEq)]
enum Command {
    Statusline { host: Option<String> },
    Version,
    Help,
}

/// 按参数执行对应的命令。
pub fn run(args: &[String]) {
    match parse(args) {
        Command::Statusline { host } => statusline::run(host.as_deref()),
        Command::Version => print_line(&format!("one-hud {}", env!("CARGO_PKG_VERSION"))),
        Command::Help => print_line(HELP),
    }
}

/// 不认识的参数直接忽略，免得以后加参数时旧配置让状态栏出错。
fn parse(args: &[String]) -> Command {
    let mut host = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" | "-h" => return Command::Help,
            "--version" | "-V" => return Command::Version,
            "--host" => host = iter.next().cloned(),
            _ => {
                if let Some(name) = arg.strip_prefix("--host=") {
                    host = Some(name.to_string());
                }
            }
        }
    }
    Command::Statusline { host }
}

/// 写标准输出失败（比如对方已经关掉管道）时直接忽略，不能因此崩溃。
fn print_line(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn host(name: &str) -> Command {
        Command::Statusline {
            host: Some(name.to_string()),
        }
    }

    #[test]
    fn host_with_equals_sign() {
        assert_eq!(parse(&args(&["--host=claude"])), host("claude"));
    }

    #[test]
    fn host_as_separate_argument() {
        assert_eq!(
            parse(&args(&["--host", "antigravity"])),
            host("antigravity")
        );
    }

    #[test]
    fn missing_host_still_runs_statusline() {
        assert_eq!(parse(&[]), Command::Statusline { host: None });
        assert_eq!(
            parse(&args(&["--host"])),
            Command::Statusline { host: None }
        );
    }

    #[test]
    fn unknown_arguments_are_ignored() {
        assert_eq!(parse(&args(&["--future", "--host=claude"])), host("claude"));
    }

    #[test]
    fn help_and_version() {
        assert_eq!(parse(&args(&["--help"])), Command::Help);
        assert_eq!(parse(&args(&["-V"])), Command::Version);
    }
}
