//! 解析命令行参数。手写，不引第三方库：状态栏（--host）、setup、uninstall、--version、--help。

use std::io::Write;
use std::process::ExitCode;

use crate::install::{self, Options};
use crate::statusline;

const HELP: &str = "\
one-hud - a unified status line for AI coding CLIs

Usage:
  one-hud setup [--yes] [--replace]    Point Claude Code / Antigravity CLI at one-hud
                                       (--replace: replace an existing status line, backed up first)
  one-hud uninstall [--yes]            Restore the status lines from before one-hud
  one-hud --host=<claude|antigravity>  Read the status JSON from stdin, print the status line
  one-hud --version                    Print the version
  one-hud --help                       Print this help";

#[derive(Debug, PartialEq)]
enum Command {
    Statusline { host: Option<String> },
    Setup { yes: bool, replace: bool },
    Uninstall { yes: bool },
    Version,
    Help,
}

/// 按参数执行对应的命令，返回退出码。状态栏命令任何情况下都返回 0。
pub fn run(args: &[String]) -> ExitCode {
    match parse(args) {
        Command::Statusline { host } => statusline::run(host.as_deref()),
        Command::Setup { yes, replace } => {
            return finish(install::setup(&Options { yes, replace }));
        }
        Command::Uninstall { yes } => {
            return finish(install::uninstall(&Options {
                yes,
                replace: false,
            }));
        }
        Command::Version => print_line(&format!("one-hud {}", env!("CARGO_PKG_VERSION"))),
        Command::Help => print_line(HELP),
    }
    ExitCode::SUCCESS
}

/// 是不是安装命令。程序崩溃时，安装命令报错并返回 1，状态栏命令照旧输出保底内容。
pub fn is_install_command(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("setup" | "uninstall")
    )
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            if !message.is_empty() {
                let _ = writeln!(std::io::stderr(), "one-hud: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

/// 不认识的参数直接忽略，免得以后加参数时旧配置让状态栏出错。
fn parse(args: &[String]) -> Command {
    match args.first().map(String::as_str) {
        Some("setup") => {
            return Command::Setup {
                yes: has_flag(args, "--yes"),
                replace: has_flag(args, "--replace"),
            };
        }
        Some("uninstall") => {
            return Command::Uninstall {
                yes: has_flag(args, "--yes"),
            };
        }
        _ => {}
    }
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

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter()
        .any(|arg| arg == flag || (flag == "--yes" && arg == "-y"))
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

    #[test]
    fn install_commands() {
        assert_eq!(
            parse(&args(&["setup"])),
            Command::Setup {
                yes: false,
                replace: false
            }
        );
        assert_eq!(
            parse(&args(&["setup", "--replace", "-y"])),
            Command::Setup {
                yes: true,
                replace: true
            }
        );
        assert_eq!(
            parse(&args(&["uninstall", "--yes"])),
            Command::Uninstall { yes: true }
        );
        assert!(is_install_command(&args(&["setup"])));
        assert!(!is_install_command(&args(&["--host=claude"])));
    }
}
