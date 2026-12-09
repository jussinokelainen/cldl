use color_eyre::{Result, eyre::eyre};
use std::io::Write;
use std::path::Path;

use crate::config::ColorConf;
use crate::{help, json, ui, util};

/// Rename a todo entry with the given title.
pub fn rename_todo(cwd: &Path, old_title: &str, colors: &ColorConf) -> Result<()> {
    let palette = ui::Palette::from_conf(colors).map_err(|message| eyre!("{message}"))?;

    if old_title.is_empty() {
        ui::error("Title required");
        return Ok(());
    }

    let db_path = json::local_json_path(cwd);
    if json::entry_content(&db_path, old_title)?.is_none() {
        ui::error(&format!("No todo list entry with title: {old_title}"));
        return Ok(());
    }

    println!(
        "{}Enter new title for todo entry titled {}: \x1b[0m",
        palette.wip, old_title
    );
    print!("{}❯ \x1b[0m", palette.border);
    let _ = std::io::stdout().flush();

    let new_title = match util::read_line() {
        Ok(line) => line,
        Err(_) => {
            ui::error("Error reading input, did text end with a newline?");
            print!("{}", help::USAGE_EDIT);
            return Ok(());
        }
    };
    let new_title = new_title.trim();

    json::update_title(&db_path, new_title, old_title)?;
    ui::ok(&format!(
        "Successfully changed title {old_title} to {new_title}"
    ));
    Ok(())
}
