use color_eyre::Result;
use rusqlite::Connection;
use std::path::Path;

use crate::{db, json};

pub fn init_todo(master: &Connection, cwd: &Path) -> Result<()> {
    let path = json::local_json_path(cwd);

    if path.exists() {
        clikit::error!("Todo already exists in current directory!");
        return Ok(());
    }

    json::init_json(&path)?;
    db::master_add(master, &path.to_string_lossy())?;
    clikit::ok!("New todo created!");
    Ok(())
}
