use color_eyre::{Result, eyre::eyre};
use std::io::Write;
use std::path::Path;

use crate::config::{ColorConf, EditConf};
use crate::{help, json, ui, util};

pub fn edit_todo(
    cwd: &Path,
    title: &str,
    conf: &EditConf,
    colors: &ColorConf,
    clear_content: bool,
) -> Result<()> {
    let palette = ui::Palette::from_conf(colors).map_err(|message| eyre!("{message}"))?;

    if title.is_empty() {
        clikit::error!("Title required");
        return Ok(());
    }

    let db_path = json::local_json_path(cwd);
    let content = match json::entry_content(&db_path, title)? {
        Some(content) => content,
        None => {
            clikit::error!("No todo list entry found with title {title}");
            return Ok(());
        }
    };

    if clear_content {
        json::update_content(&db_path, "[ EMPTY ]", title)?;
        clikit::ok!("Content removed for entry {title}");
        return Ok(());
    }

    let content = util::wordwrap(&content, 50);
    println!("{}Old content for {}:", palette.default, title);
    println!("{}{}\x1b[0m\n", palette.content, content);

    if conf.keep_content {
        println!(
            "{}Enter content to be added into todo titled {}: \x1b[0m",
            palette.wip, title
        );
    } else {
        println!(
            "{}Enter new content for todo titled {}: \x1b[0m",
            palette.wip, title
        );
    }

    print!("{}❯ \x1b[0m", palette.border);
    let _ = std::io::stdout().flush();

    let new_content = match util::read_line() {
        Ok(line) => line,
        Err(_) => {
            clikit::error!("Error reading input, did text end with a newline?");
            print!("{}", help::USAGE_EDIT);
            return Ok(());
        }
    };
    let new_content = new_content.trim();

    let new_content = if conf.keep_content {
        format!("{content}\n\nNew edit:\n{new_content}")
    } else {
        new_content.to_string()
    };

    json::update_content(&db_path, &new_content, title)?;
    clikit::ok!("Successfully changed content for {title}");
    Ok(())
}
