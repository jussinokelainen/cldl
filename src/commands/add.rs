use chrono::Utc;
use color_eyre::{Result, eyre::eyre};
use rusqlite::Connection;
use std::io::Write;
use std::path::Path;

use crate::db::TODO_DB_FILE;
use crate::json::{self, TodoStruct};
use crate::{commands::init, config::AddConf, config::ColorConf, db, ui, util};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddInfo {
    pub priority: i64,
    pub tag: String,
    pub empty_content: bool,
    pub file_path: String,
    pub file_line: i64,
}

impl Default for AddInfo {
    fn default() -> Self {
        Self {
            priority: 0,
            tag: "NONE".to_string(),
            empty_content: false,
            file_path: "NO_FILE".to_string(),
            file_line: 1,
        }
    }
}

/// Add a new todo with a title given as an argument, if the title is unique.
pub fn add_todo(
    master: &Connection,
    cwd: &Path,
    title: &str,
    conf: &AddConf,
    data: AddInfo,
    colors: &ColorConf,
) -> Result<()> {
    let palette = ui::Palette::from_conf(colors).map_err(|message| eyre!("{message}"))?;

    if !json::todo_exists(cwd) {
        if db::old_db_exists(cwd) {
            db::convert_db_to_json(master, cwd)?;
            clikit::info!(
                "Converted SQLite todo to json, ./{} can be removed",
                TODO_DB_FILE
            );
        } else {
            let initialize = if conf.auto_init {
                true
            } else {
                clikit::info!("Not todo currently exists in this directory");
                ui::ask_yes_no("Do you want to initialize a new one?")
            };

            if initialize {
                init::init_todo(master, cwd)?;
                println!();
            } else {
                return Ok(());
            }
        }
    }

    if title.is_empty() {
        clikit::info!("Title is required");
        print!("{}", crate::help::USAGE_ADD);
        return Ok(());
    }

    let db_path = json::local_json_path(cwd);
    if json::entry_exists(&db_path, title)? {
        clikit::error!("Failed to add new todo. Please select a unique title.");
        return Ok(());
    }

    let mut data = data;
    let content = if data.empty_content {
        "[ EMPTY ]".to_string()
    } else {
        println!(
            "{}Enter contents for new todo titled {}: \x1b[0m",
            palette.content, title
        );
        print!("{}❯ \x1b[0m", palette.border);
        let _ = std::io::stdout().flush();

        let line = match util::read_line() {
            Ok(line) => line,
            Err(_) => {
                clikit::error!("Error reading input, did text end with a newline");
                print!("{}", crate::help::USAGE_ADD);
                return Ok(());
            }
        };

        let content = line.trim().to_string();
        if content.is_empty() {
            "[ EMPTY ]".to_string()
        } else {
            content
        }
    };

    if conf.ask_priority {
        data.priority = ask_priority(&palette);
    }
    if conf.ask_tags {
        data.tag = ask_tag(&palette);
    }

    json::insert_entry(
        &db_path,
        &TodoStruct {
            title: title.to_string(),
            content,
            time: Utc::now().timestamp(),
            priority: data.priority,
            tag: data.tag.clone(),
            file: data.file_path.clone(),
            line: data.file_line,
            done: Some(false),
        },
    )?;

    let extension = util::go_filepath_ext(&data.file_path);
    let comment_prefix = util::line_comment_for_ext(&extension);
    let comment_line = format!(
        "{comment_prefix} CLDL-ENTRY: title: {title}, priority: {}, tag: {}",
        data.priority, data.tag
    );
    let _ = util::insert_line(
        Path::new(&data.file_path),
        data.file_line - 1,
        &comment_line,
    );

    clikit::ok!("Successfully added new todo {title}");
    Ok(())
}

fn ask_priority(palette: &ui::Palette) -> i64 {
    loop {
        print!(
            "{}Enter priority to be set for this entry:\x1b[0m ",
            palette.wip
        );
        let _ = std::io::stdout().flush();

        let answer = match util::read_line() {
            Ok(answer) => answer,
            Err(_) => {
                clikit::error!("Error reading input, try again.");
                continue;
            }
        };

        match answer.trim().parse::<i64>() {
            Ok(priority) => return priority,
            Err(_) => clikit::error!("Input must be an integer, try again."),
        }
    }
}

fn ask_tag(palette: &ui::Palette) -> String {
    loop {
        print!("{}Enter tag to be set for this entry:\x1b[0m ", palette.tag);
        let _ = std::io::stdout().flush();

        let answer = match util::read_line() {
            Ok(answer) => answer,
            Err(_) => {
                clikit::error!("Error reading input, try again.");
                continue;
            }
        };

        let answer = answer.trim().to_string();
        return if answer.is_empty() {
            "NONE".to_string()
        } else {
            answer
        };
    }
}
