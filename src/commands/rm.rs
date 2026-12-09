use color_eyre::Result;
use rusqlite::Connection;
use std::fs;
use std::path::Path;

use crate::config::RmConf;
use crate::{commands::set, db, help, json, ui};

pub fn rm_todo(
    master: &Connection,
    cwd: &Path,
    title: &str,
    rm_all: bool,
    rm_tag: bool,
    conf: &RmConf,
) -> Result<()> {
    if rm_all && rm_tag {
        let db_path = json::local_json_path(cwd);
        ui::info("Clearing all tags in current todo list");
        json::clear_tags(&db_path)?;
        return Ok(());
    } else if rm_tag {
        if title.is_empty() {
            print!("{}", help::USAGE_RM);
            return Ok(());
        }
        set::set_tag_to_entry(cwd, title, "NONE")?;
        return Ok(());
    } else if rm_all {
        let db_path = json::local_json_path(cwd);
        if json::entry_count(&db_path)? != 0 {
            ui::info("The list is not empty!");
            if ui::ask_yes_no("Do you still want to remove it?") {
                remove_all_data(master, cwd)?;
            }
        } else if conf.always_confirm_full {
            if ui::ask_yes_no("Are you sure?") {
                remove_all_data(master, cwd)?;
            }
        } else {
            remove_all_data(master, cwd)?;
        }
        return Ok(());
    }

    if title.is_empty() {
        print!("{}", help::USAGE_RM);
        return Ok(());
    }

    let db_path = json::local_json_path(cwd);
    let rows_affected = json::delete_entry(&db_path, title)?;
    if rows_affected == 0 {
        ui::error(&format!("No entry found with title {title}"));
    } else {
        ui::ok(&format!("Succesfully removed entry {title}"));
        if conf.ask_full && json::entry_count(&db_path)? == 0 {
            ui::info("The last entry of this todo-list was removed.");
            if ui::ask_yes_no("Do you want to fully remove the list?") {
                remove_all_data(master, cwd)?;
            }
        }
    }

    Ok(())
}

fn remove_all_data(master: &Connection, cwd: &Path) -> Result<()> {
    let todo_path = json::local_json_path(cwd);
    let todo_path_string = todo_path.to_string_lossy();

    db::master_remove(master, &todo_path_string)?;
    ui::ok(&format!(
        "Removed \x1b[35m{todo_path_string}\x1b[0m from location list"
    ));

    fs::remove_file(&todo_path)?;
    ui::ok("Succesfully removed local database!");
    Ok(())
}
