//! one-hud 自己的配置：`config.toml`。
//!
//! 第一版只有显示语言一项。文件不存在、写错、值不认识，都退回默认值，不能让状态栏变空白。

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub lang: Lang,
}

/// 配置文件里的原始内容，每一项都可以不写。
#[derive(Deserialize)]
struct RawConfig {
    language: Option<String>,
}

impl Config {
    /// 读配置文件。`lang_env` 是环境变量 `LANG`，配置里没写语言时用它猜。
    pub fn load(path: Option<&Path>, lang_env: Option<&str>) -> Config {
        let text = path.and_then(|p| fs::read_to_string(p).ok());
        Config::parse(text.as_deref(), lang_env)
    }

    fn parse(text: Option<&str>, lang_env: Option<&str>) -> Config {
        let configured = text
            .and_then(|t| toml::from_str::<RawConfig>(t).ok())
            .and_then(|raw| raw.language)
            .and_then(|name| match name.as_str() {
                "zh" => Some(Lang::Zh),
                "en" => Some(Lang::En),
                _ => None,
            });
        Config {
            lang: configured.unwrap_or_else(|| guess_lang(lang_env)),
        }
    }
}

/// `LANG` 以 `zh` 开头（如 `zh_CN.UTF-8`）就用中文，否则英文。
fn guess_lang(lang_env: Option<&str>) -> Lang {
    match lang_env {
        Some(lang) if lang.starts_with("zh") => Lang::Zh,
        _ => Lang::En,
    }
}

/// 配置文件的位置：设了 `XDG_CONFIG_HOME`（须是绝对路径）就放它下面，否则放 `~/.config/`。
pub fn path(home: Option<&str>, xdg_config_home: Option<&str>) -> Option<PathBuf> {
    let base = match xdg_config_home.filter(|p| Path::new(p).is_absolute()) {
        Some(xdg) => PathBuf::from(xdg),
        None => Path::new(home.filter(|h| !h.is_empty())?).join(".config"),
    };
    Some(base.join("one-hud").join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_language_wins() {
        let config = Config::parse(Some("language = \"zh\"\n"), Some("en_US.UTF-8"));
        assert_eq!(config.lang, Lang::Zh);
    }

    #[test]
    fn falls_back_to_lang_env() {
        assert_eq!(Config::parse(None, Some("zh_CN.UTF-8")).lang, Lang::Zh);
        assert_eq!(Config::parse(None, Some("en_US.UTF-8")).lang, Lang::En);
        assert_eq!(Config::parse(None, None).lang, Lang::En);
    }

    #[test]
    fn broken_or_unknown_values_fall_back() {
        let zh = Some("zh_CN.UTF-8");
        assert_eq!(
            Config::parse(Some("language = "), zh).lang,
            Lang::Zh,
            "写错"
        );
        assert_eq!(
            Config::parse(Some("language = 1"), zh).lang,
            Lang::Zh,
            "类型不对"
        );
        assert_eq!(Config::parse(Some("language = \"fr\""), zh).lang, Lang::Zh);
        assert_eq!(
            Config::parse(Some("other = true\nlanguage = \"en\""), zh).lang,
            Lang::En,
            "不认识的项忽略"
        );
    }

    #[test]
    fn missing_file_uses_default() {
        let config = Config::load(Some(Path::new("/nonexistent/one-hud.toml")), None);
        assert_eq!(config.lang, Lang::En);
    }

    #[test]
    fn config_path() {
        assert_eq!(
            path(Some("/h"), None),
            Some(PathBuf::from("/h/.config/one-hud/config.toml"))
        );
        assert_eq!(
            path(Some("/h"), Some("/x")),
            Some(PathBuf::from("/x/one-hud/config.toml"))
        );
        assert_eq!(
            path(Some("/h"), Some("relative")),
            Some(PathBuf::from("/h/.config/one-hud/config.toml")),
            "相对路径的 XDG_CONFIG_HOME 不用"
        );
        assert_eq!(path(None, None), None);
    }
}
