use color_eyre::{Result, eyre::eyre};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::ui;

pub const DEFAULT_CONFIG_SOURCES: &[&str] = &[
    "/usr/share/cldl/default_config.toml",
    "/opt/homebrew/share/cldl/default_config.toml",
];

pub fn generate_configs(home: &Path) -> Result<()> {
    generate_configs_from(home, DEFAULT_CONFIG_SOURCES)
}

/// Generate the user's config file from the first available source location.
pub fn generate_configs_from(home: &Path, sources: &[&str]) -> Result<()> {
    let config_directory = home.join(".config").join("cldl");
    let config_file = config_directory.join("config.toml");

    if config_file.exists() {
        ui::info("Config file already exists, nothing to do.");
        return Ok(());
    }

    fs::create_dir_all(&config_directory)?;

    let source = sources
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .ok_or_else(|| eyre!("Default config file not found."))?;

    fs::copy(&source, &config_file)?;
    fs::set_permissions(&config_file, fs::Permissions::from_mode(0o644))?;
    fs::OpenOptions::new()
        .write(true)
        .open(&config_file)?
        .sync_all()?;

    ui::ok("Successfully generated config file.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_the_first_available_source() {
        let home = tempfile::tempdir().unwrap();
        let source_directory = tempfile::tempdir().unwrap();
        let missing = source_directory.path().join("missing.toml");
        let valid = source_directory.path().join("default_config.toml");
        std::fs::write(&valid, "[general]\nask_rm_on_check = false\n").unwrap();

        generate_configs_from(
            home.path(),
            &[missing.to_str().unwrap(), valid.to_str().unwrap()],
        )
        .unwrap();

        let generated = home.path().join(".config/cldl/config.toml");
        assert_eq!(
            std::fs::read_to_string(&generated).unwrap(),
            "[general]\nask_rm_on_check = false\n"
        );
        let mode = std::fs::metadata(generated).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644);
    }

    #[test]
    fn does_not_overwrite_an_existing_config() {
        let home = tempfile::tempdir().unwrap();
        let config_directory = home.path().join(".config/cldl");
        std::fs::create_dir_all(&config_directory).unwrap();
        let config_file = config_directory.join("config.toml");
        std::fs::write(&config_file, "existing").unwrap();

        let source_directory = tempfile::tempdir().unwrap();
        let source = source_directory.path().join("default.toml");
        std::fs::write(&source, "new").unwrap();

        generate_configs_from(home.path(), &[source.to_str().unwrap()]).unwrap();
        assert_eq!(std::fs::read_to_string(config_file).unwrap(), "existing");
    }

    #[test]
    fn missing_source_is_an_error() {
        let home = tempfile::tempdir().unwrap();
        let error = generate_configs_from(home.path(), &["/definitely/not/here.toml"]).unwrap_err();
        assert_eq!(error.to_string(), "Default config file not found.");
    }
}
