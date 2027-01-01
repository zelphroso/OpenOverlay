//! Settings read from `~/.config/openoverlay/openoverlay.conf`.
//!
//! A plain `key = value` file; `#` starts a comment. Milestone 1 only needs
//! the two preferred shortcuts. A missing file means defaults.

use std::path::PathBuf;

/// Shortcut triggers use the XDG shortcuts format: modifiers CTRL, ALT, SHIFT,
/// LOGO (the Super key) joined by `+`, then an XKB key name.
pub const DEFAULT_TOGGLE: &str = "LOGO+grave";
pub const DEFAULT_PANIC: &str = "LOGO+SHIFT+grave";

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    /// Asked for the first time the shortcuts are bound. After that the
    /// desktop's own shortcut settings are the source of truth.
    pub toggle_shortcut: String,
    pub panic_shortcut: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            toggle_shortcut: DEFAULT_TOGGLE.into(),
            panic_shortcut: DEFAULT_PANIC.into(),
        }
    }
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("openoverlay").join("openoverlay.conf"))
    }

    pub fn load() -> Config {
        match Self::path().map(std::fs::read_to_string) {
            Some(Ok(text)) => Self::parse(&text),
            _ => Config::default(),
        }
    }

    pub fn parse(text: &str) -> Config {
        let mut config = Config::default();
        for (number, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                eprintln!(
                    "openoverlay: config line {} ignored (expected key = value)",
                    number + 1
                );
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "toggle_shortcut" if !value.is_empty() => config.toggle_shortcut = value.into(),
                "panic_shortcut" if !value.is_empty() => config.panic_shortcut = value.into(),
                other => eprintln!(
                    "openoverlay: config line {} ignored (unknown or empty key '{other}')",
                    number + 1
                ),
            }
        }
        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(Config::parse(""), Config::default());
    }

    #[test]
    fn reads_keys_and_skips_comments() {
        let config =
            Config::parse("# mine\n toggle_shortcut = CTRL+ALT+o # inline\nnonsense\nother = 1\n");
        assert_eq!(config.toggle_shortcut, "CTRL+ALT+o");
        assert_eq!(config.panic_shortcut, DEFAULT_PANIC);
    }
}
