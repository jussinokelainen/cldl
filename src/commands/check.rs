use color_eyre::Result;
use rusqlite::Connection;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{db, json, ui};

pub fn check_todos(
    master: &Connection,
    home: &Path,
    confirm_removal: bool,
    check_directories: bool,
    directory_paths: &[String],
    verbose: bool,
) -> Result<()> {
    if check_directories {
        check_dir_list(master, home, directory_paths, verbose)
    } else {
        check_loc_list(master, confirm_removal)
    }
}

fn check_dir_list(
    master: &Connection,
    home: &Path,
    directory_paths: &[String],
    verbose: bool,
) -> Result<()> {
    ui::info("Checking for hidden cldl lists");
    if directory_paths.is_empty() {
        ui::info("No paths specified to check, nothing to do.");
        return Ok(());
    }

    let home_string = home.to_string_lossy();
    let mut found = Vec::new();

    for base_directory in directory_paths {
        let expanded = if base_directory.starts_with('~') {
            base_directory.replacen('~', home_string.as_ref(), 1)
        } else {
            base_directory.clone()
        };

        let base_path = PathBuf::from(&expanded);
        if !base_path.exists() {
            ui::info(&format!(
                "This specified base directory doesn't exist or was not found: {expanded}"
            ));
            continue;
        }

        if let Err(error) = collect_databases(&base_path, &mut found) {
            ui::error(&error.to_string());
            return Ok(());
        }
    }

    for path in found {
        let in_master = db::master_has_location(master, &path)?;
        let shortened = path.replacen(home_string.as_ref(), "~", 1);

        if in_master {
            if verbose {
                ui::ok(&format!(
                    "cldl list at\x1b[32m {shortened} \x1b[0mis already in saved locations"
                ));
            }
        } else {
            ui::info(&format!(
                "cldl list at\x1b[31m {shortened} \x1b[0mwas not in saved locations, adding..."
            ));
            db::master_add(master, &path)?;
        }
    }

    ui::ok("Checks done.");
    Ok(())
}

fn collect_databases(path: &Path, found: &mut Vec<String>) -> io::Result<()> {
    if path.is_dir() {
        let mut entries = fs::read_dir(path)?.collect::<Result<Vec<_>, io::Error>>()?;
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let entry_path = entry.path();
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                collect_databases(&entry_path, found)?;
            } else if entry_path.file_name().and_then(|name| name.to_str())
                == Some(json::TODO_JSON_FILE)
            {
                found.push(entry_path.to_string_lossy().into_owned());
            }
        }
    } else if path.file_name().and_then(|name| name.to_str()) == Some(json::TODO_JSON_FILE) {
        found.push(path.to_string_lossy().into_owned());
    }

    Ok(())
}

fn check_loc_list(master: &Connection, confirm_removal: bool) -> Result<()> {
    let locations = db::master_locations(master)?;

    for location in locations {
        if !Path::new(&location).exists() {
            ui::info(&format!(
                "This todo does not exist: \n\x1b[35m  {location}\x1b[0m"
            ));
            if confirm_removal {
                if ui::ask_yes_no("Do you want to remove it from the list?") {
                    remove_from_master_db(master, &location)?;
                }
            } else {
                remove_from_master_db(master, &location)?;
            }
        }
    }

    ui::ok("Checking successful");
    Ok(())
}

pub fn remove_from_master_db(master: &Connection, location: &str) -> Result<()> {
    db::master_remove(master, location)?;
    ui::ok(&format!(
        "Removed \x1b[35m{location}\x1b[0m from location list"
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_hidden_databases_recursively() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        let first = root.path().join(".cldl.json");
        let second = nested.join(".cldl.json");
        std::fs::write(&first, "").unwrap();
        std::fs::write(&second, "").unwrap();
        std::fs::write(root.path().join("not-a-database"), "").unwrap();

        let mut found = Vec::new();
        collect_databases(root.path(), &mut found).unwrap();
        found.sort();
        let mut expected = vec![
            first.to_string_lossy().into_owned(),
            second.to_string_lossy().into_owned(),
        ];
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn missing_locations_are_removed_without_confirmation() {
        let home = tempfile::tempdir().unwrap();
        let master = db::create_master_db(home.path()).unwrap();
        let missing = home.path().join("missing").join(".cldl.db");
        db::master_add(&master, &missing.to_string_lossy()).unwrap();

        check_todos(&master, home.path(), false, false, &[], false).unwrap();
        assert!(db::master_locations(&master).unwrap().is_empty());
    }

    #[test]
    fn existing_locations_are_kept() {
        let home = tempfile::tempdir().unwrap();
        let master = db::create_master_db(home.path()).unwrap();
        let existing = home.path().join(".cldl.db");
        std::fs::write(&existing, "").unwrap();
        db::master_add(&master, &existing.to_string_lossy()).unwrap();

        check_todos(&master, home.path(), false, false, &[], false).unwrap();
        assert_eq!(db::master_locations(&master).unwrap().len(), 1);
    }
}
