use color_eyre::Result;
use std::path::Path;

use crate::{help, json};

pub fn set_done_value(cwd: &Path, title: &str, value: bool) -> Result<()> {
    if title.is_empty() {
        print!("{}", help::USAGE_DONE);
        return Ok(());
    }

    let path = json::local_json_path(cwd);
    let rows_affected = json::set_done_to(&path, title, value)?;
    if rows_affected == 0 {
        clikit::error!("No entry found with title {title}");
    } else {
        let done_txt = match value {
            true => "done",
            false => "undone",
        };
        clikit::ok!("Succesfully set entry {title} as {done_txt}");
    }

    Ok(())
}

pub fn set_tag_as_done(cwd: &Path, tag: &str) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    let path = json::local_json_path(cwd);
    let done_count = json::set_tag_done(&path, tag)?;
    if done_count == 0 {
        clikit::error!("No entries found with tag {tag}")
    } else {
        clikit::ok!("Set all todos with tag {tag} as done.");
    }
    Ok(())
}

pub fn clear_done_todos(cwd: &Path) -> Result<()> {
    let path = json::local_json_path(cwd);
    let cleared_count = json::clear_done(&path)?;
    if cleared_count == 0 {
        clikit::info!("No done entries found, nothing to do.");
    } else {
        clikit::ok!("Deleted {cleared_count} done entries");
    }

    Ok(())
}
