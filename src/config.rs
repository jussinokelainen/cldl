use serde::Deserialize;
use std::path::Path;

/// All configuration options for the application.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConf,
    pub add: AddConf,
    pub edit: EditConf,
    pub priority: PriorityConf,
    pub rm: RmConf,
    pub colors: ColorConf,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GeneralConf {
    pub ask_rm_on_check: bool,
    pub timezone: String,
    pub checkdirs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AddConf {
    pub auto_init: bool,
    pub ask_priority: bool,
    pub ask_tags: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct EditConf {
    pub keep_content: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PriorityConf {
    pub default: i64,
    pub urgent: i64,
    pub in_progress: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RmConf {
    pub ask_full: bool,
    pub always_confirm_full: bool,
    pub protected_tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ColorConf {
    pub default: String,
    pub urgent: String,
    pub wip: String,
    pub content: String,
    pub border: String,
    pub dim: String,
    pub tag: String,
    pub file: String,
}

impl Default for GeneralConf {
    fn default() -> Self {
        Self {
            ask_rm_on_check: true,
            timezone: "Local".to_string(),
            checkdirs: Vec::new(),
        }
    }
}

impl Default for PriorityConf {
    fn default() -> Self {
        Self {
            default: 0,
            urgent: 10,
            in_progress: 100,
        }
    }
}

impl Default for RmConf {
    fn default() -> Self {
        Self {
            ask_full: false,
            always_confirm_full: true,
            protected_tags: Vec::new(),
        }
    }
}

impl Default for ColorConf {
    fn default() -> Self {
        Self {
            default: "#99FFFF".to_string(),
            urgent: "#FF8000".to_string(),
            wip: "#66FF66".to_string(),
            content: "#FFFFFF".to_string(),
            border: "#FF99FF".to_string(),
            dim: "#404040".to_string(),
            tag: "#FFFF66".to_string(),
            file: "#99FFFF".to_string(),
        }
    }
}

impl Config {
    /// Load a config file. Returns `None` when the file cannot be read or
    /// parsed, which makes the caller fall back to the default configuration.
    /// Fields missing from an existing file keep their default values.
    pub fn load(path: &Path) -> Option<Self> {
        let contents = std::fs::read_to_string(path).ok()?;
        toml::from_str(&contents).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_original_application() {
        let config = Config::default();
        assert!(config.general.ask_rm_on_check);
        assert_eq!(config.general.timezone, "Local");
        assert!(config.general.checkdirs.is_empty());
        assert!(!config.add.auto_init);
        assert!(!config.add.ask_priority);
        assert!(!config.add.ask_tags);
        assert!(!config.edit.keep_content);
        assert_eq!(config.priority.default, 0);
        assert_eq!(config.priority.urgent, 10);
        assert_eq!(config.priority.in_progress, 100);
        assert!(!config.rm.ask_full);
        assert!(config.rm.always_confirm_full);
        assert_eq!(config.colors.default, "#99FFFF");
        assert_eq!(config.colors.urgent, "#FF8000");
        assert_eq!(config.colors.wip, "#66FF66");
        assert_eq!(config.colors.content, "#FFFFFF");
        assert_eq!(config.colors.border, "#FF99FF");
        assert_eq!(config.colors.dim, "#404040");
        assert_eq!(config.colors.tag, "#FFFF66");
        assert_eq!(config.colors.file, "#99FFFF");
    }

    #[test]
    fn partial_config_keeps_defaults_for_unspecified_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r##"
[general]
ask_rm_on_check = false

[priority]
default = 7

[colors]
tag = "#123456"
"##,
        )
        .unwrap();

        let config = Config::load(&path).unwrap();
        assert!(!config.general.ask_rm_on_check);
        assert_eq!(config.general.timezone, "Local");
        assert_eq!(config.priority.default, 7);
        assert_eq!(config.priority.urgent, 10);
        assert_eq!(config.colors.tag, "#123456");
        assert_eq!(config.colors.default, "#99FFFF");
    }

    #[test]
    fn missing_or_invalid_file_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Config::load(&dir.path().join("nope.toml")).is_none());

        let invalid = dir.path().join("invalid.toml");
        std::fs::write(&invalid, "[general\nnope =").unwrap();
        assert!(Config::load(&invalid).is_none());
    }

    #[test]
    fn bundled_default_config_parses() {
        let config = Config::load(Path::new("default_config.toml")).unwrap();
        assert!(config.general.ask_rm_on_check);
        assert_eq!(config.priority.default, 1);
        assert_eq!(config.priority.urgent, 10);
        assert_eq!(config.colors.default, "#99FFFF");
    }
}
