//! 检查 docs/design/architecture.md 第七节的模块依赖规则。
//!
//! 按文本查：逐个读 src/ 下的源码，在 `#[cfg(test)]` 之前的部分里找不该出现的写法。
//! 测试模块按约定写在文件底部，不受这些规则限制。
//! `use std::{fs, ...}` 这种合并写法查不出来，写代码时不用这种写法引入受限模块。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

/// 某个范围里的文件不能出现的写法。`scope` 以 `/` 结尾表示整个目录，否则是单个文件。
struct Forbid {
    scope: &'static str,
    patterns: &'static [&'static str],
    reason: &'static str,
}

/// 第七节表格「不能用」一列。
const MODULE_RULES: &[Forbid] = &[
    Forbid {
        scope: "snapshot.rs",
        patterns: &["crate::"],
        reason: "snapshot 不能用任何本项目模块",
    },
    Forbid {
        scope: "sanitize.rs",
        patterns: &["crate::"],
        reason: "sanitize 不能用任何本项目模块",
    },
    Forbid {
        scope: "config.rs",
        patterns: &["crate::"],
        reason: "config 不能用任何本项目模块",
    },
    Forbid {
        scope: "hosts/",
        patterns: &["crate::render", "crate::git", "crate::install"],
        reason: "hosts 不能用 render、git、install",
    },
    Forbid {
        scope: "git.rs",
        patterns: &["crate::hosts", "crate::render", "crate::install"],
        reason: "git 不能用 hosts、render、install",
    },
    Forbid {
        scope: "render/",
        patterns: &[
            "crate::hosts",
            "crate::git",
            "crate::install",
            "std::fs",
            "std::process",
            "std::env",
        ],
        reason: "render 只做计算：不能用 hosts、git、install，不读文件、不运行命令、不读环境变量",
    },
    Forbid {
        scope: "statusline.rs",
        patterns: &["crate::install"],
        reason: "statusline 不能用 install",
    },
    Forbid {
        scope: "install/",
        patterns: &["crate::render", "crate::git", "crate::statusline"],
        reason: "install 不能用 render、git、statusline",
    },
];

/// 和外界打交道的写法，只能出现在指定的地方。
struct OnlyIn {
    patterns: &'static [&'static str],
    allowed: &'static [&'static str],
    reason: &'static str,
}

const IO_RULES: &[OnlyIn] = &[
    OnlyIn {
        patterns: &["stdin()", "env::var", "::now()"],
        allowed: &["statusline.rs", "install/mod.rs"],
        reason: "读标准输入、环境变量、当前时间只在两个命令的入口 statusline.rs、install/mod.rs，\
                 每次运行读一次再往下传",
    },
    OnlyIn {
        patterns: &["process::Command", "Command::new"],
        allowed: &["git.rs"],
        reason: "运行外部命令只在 git.rs",
    },
    OnlyIn {
        patterns: &[
            "fs::write",
            "File::create",
            "OpenOptions",
            "create_dir",
            "fs::rename",
            "fs::remove",
        ],
        allowed: &["install/"],
        reason: "写文件只在 install/",
    },
];

fn in_scope(path: &str, scope: &str) -> bool {
    if scope.ends_with('/') {
        path.starts_with(scope)
    } else {
        path == scope
    }
}

/// 读出 src/ 下所有 .rs 文件：(相对 src/ 的路径, 测试模块之前的内容)。
fn sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    collect(&root, &root, &mut out);
    assert!(!out.is_empty(), "没有读到任何源码文件");
    out
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(root, &path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            let body = match text.find("#[cfg(test)]") {
                Some(pos) => text[..pos].to_string(),
                None => text,
            };
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            out.push((rel, body));
        }
    }
}

#[test]
fn module_dependency_rules() {
    let mut violations = Vec::new();
    for (path, body) in sources() {
        for rule in MODULE_RULES.iter().filter(|r| in_scope(&path, r.scope)) {
            for pattern in rule.patterns.iter().filter(|p| body.contains(*p)) {
                violations.push(format!("{path} 出现 `{pattern}`：{}", rule.reason));
            }
        }
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
}

#[test]
fn outside_world_access_rules() {
    let mut violations = Vec::new();
    for (path, body) in sources() {
        for rule in IO_RULES {
            if rule.allowed.iter().any(|scope| in_scope(&path, scope)) {
                continue;
            }
            for pattern in rule.patterns.iter().filter(|p| body.contains(*p)) {
                violations.push(format!("{path} 出现 `{pattern}`：{}", rule.reason));
            }
        }
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
}

#[test]
fn rule_scopes_match() {
    assert!(in_scope("render/layout.rs", "render/"));
    assert!(in_scope("git.rs", "git.rs"));
    assert!(!in_scope("render.rs", "render/"));
    assert!(!in_scope("hosts/git.rs", "git.rs"));
}
