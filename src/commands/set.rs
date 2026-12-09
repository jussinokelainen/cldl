use color_eyre::Result;
use std::path::Path;

use crate::json;

pub fn set_filepath_to_entry(cwd: &Path, title: &str, file_path: &str) -> Result<()> {
    let db_path = json::local_json_path(cwd);
    if json::entry_content(&db_path, title)?.is_none() {
        clikit::error!("No todo entry exists with title {title}");
        return Ok(());
    }

    clikit::info!("Setting filepath of {title} to {file_path}");
    json::update_file(&db_path, file_path, title)?;
    Ok(())
}

pub fn set_fileline_to_entry(cwd: &Path, title: &str, line_number: i64) -> Result<()> {
    let db_path = json::local_json_path(cwd);
    if json::entry_content(&db_path, title)?.is_none() {
        clikit::error!("No todo entry exists with title {title}");
        return Ok(());
    }

    clikit::info!("Setting line number of {title} to {line_number}");
    json::update_line(&db_path, line_number, title)?;
    Ok(())
}

pub fn edit_priority(cwd: &Path, title: &str, new_priority: i64) -> Result<()> {
    let db_path = json::local_json_path(cwd);
    if json::entry_content(&db_path, title)?.is_none() {
        clikit::error!("No todo entry exists with title {title}");
        return Ok(());
    }

    clikit::info!("Setting priority of {title} to {new_priority}");
    json::update_priority(&db_path, new_priority, title)?;
    Ok(())
}

pub fn set_tag_to_entry(cwd: &Path, title: &str, tag: &str) -> Result<()> {
    let db_path = json::local_json_path(cwd);
    if json::entry_content(&db_path, title)?.is_none() {
        clikit::error!("No todo entry exists with title {title}");
        return Ok(());
    }

    clikit::info!("Setting tag of {title} to {tag}");
    json::update_tag(&db_path, tag, title)?;
    Ok(())
}
