use color_eyre::Result;
use std::path::Path;

use crate::{help, json, ui};

pub fn set_done_value(cwd: &Path, title: &str, value: bool) -> Result<()> {
    if title.is_empty() {
        print!("{}", help::USAGE_DONE);
        return Ok(());
    }

    let path = json::local_json_path(cwd);
    let rows_affected = json::set_done_to(&path, title, value)?;
    if rows_affected == 0 {
        ui::error(&format!("No entry found with title {title}"));
    } else {
        let done_txt = match value {
            true => "done",
            false => "undone",
        };
        ui::ok(&format!("Succesfully set entry {title} as {done_txt}"));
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
