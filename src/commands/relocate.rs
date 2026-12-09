use color_eyre::Result;
use rusqlite::Connection;
use std::path::Path;

use crate::{commands::check, db, json};

pub fn relocate_todo(
    master: &Connection,
    home: &Path,
    cwd: &Path,
    ask_rm_on_check: bool,
) -> Result<()> {
    let path = json::local_json_path(cwd);
    let path_string = path.to_string_lossy();

    if db::master_location_count(master, &path_string)? < 1 {
        clikit::info!("Adding local todo to location list");
        db::master_add(master, &path_string)?;
    } else {
        clikit::info!("Todo location already exists in the list");
    }

    check::check_todos(master, home, ask_rm_on_check, false, &[], false)
}
