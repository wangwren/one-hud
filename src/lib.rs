//! one-hud：给 AI 编程命令行工具用的统一底部状态栏。
//!
//! 模块划分和依赖规则见 docs/design/architecture.md 第六、七节。

pub mod cli;
pub mod config;
pub mod git;
pub mod hosts;
pub mod install;
pub mod render;
pub mod sanitize;
pub mod snapshot;
pub mod statusline;
