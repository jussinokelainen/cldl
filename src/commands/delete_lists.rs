use color_eyre::Result;
use rusqlite::Connection;
use std::fs;
use std::path::Path;

use crate::{db, ui};

pub fn delete_saved_lists(master: &Connection, home: &Path) -> Result<()> {
    let locations = db::master_locations(master)?;

    if locations.is_empty() {
        clikit::info!("No list locations saved, nothing to do.");
        return Ok(());
    }

    if ui::ask_yes_no("\x1b[31mRemoving lists CANNOT BE UNDONE.\x1b[0m Are you sure?") {
        for location in locations {
            clikit::info!("Removing {location}");
            let _ = fs::remove_file(location);
        }

        let _ = fs::remove_dir_all(db::master_dir(home));
    }

    Ok(())
}
