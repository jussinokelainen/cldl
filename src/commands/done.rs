use color_eyre::Result;
use std::path::Path;

use crate::{help, json, ui};

pub fn set_as_done(cwd: &Path, title: &str) -> Result<()> {
    if title.is_empty() {
        print!("{}", help::USAGE_DONE);
        return Ok(());
    }

    let path = json::local_json_path(cwd);
    let rows_affected = json::set_done(&path, title)?;
    if rows_affected == 0 {
        ui::error(&format!("No entry found with title {title}"));
    } else {
        ui::ok(&format!("Succesfully set entry {title} as done"));
    }

    Ok(())
}

pub fn clear_done_todos(cwd: &Path) -> Result<()> {
    let path = json::local_json_path(cwd);
    let cleared_count = json::clear_done(&path)?;
    if cleared_count == 0 {
        ui::info("No done entries found, nothing to do.");
    } else {
        ui::ok(&format!("Deleted {cleared_count} done entries"));
    }

    Ok(())
}
