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
    conf: &RmConf,
) -> Result<()> {
    if rm_all {
        let db_path = json::local_json_path(cwd);
        if json::entry_count(&db_path)? != 0 {
            clikit::info!("The list is not empty!");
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
        clikit::error!("No entry found with title {title}");
    } else {
        clikit::ok!("Succesfully removed entry {title}");
        if conf.ask_full && json::entry_count(&db_path)? == 0 {
            clikit::info!("The last entry of this todo-list was removed.");
            if ui::ask_yes_no("Do you want to fully remove the list?") {
                remove_all_data(master, cwd)?;
            }
        }
    }

    Ok(())
}

pub fn remove_file_from(cwd: &Path, title: &str, rm_all: bool) -> Result<()> {
    if rm_all {
        let path = json::local_json_path(cwd);
        let todos = json::get_todo_slice(&path, json::ListTag::All, "", false)?;
        let mut path_res: Result<()> = Ok(());
        let mut line_res: Result<()> = Ok(());
        todos.iter().for_each(|t| {
            path_res = set::set_filepath_to_entry(cwd, &t.title, None);
            line_res = set::set_fileline_to_entry(cwd, &t.title, None);
        });
        if path_res.is_err() {
            return path_res;
        }
        if line_res.is_err() {
            return line_res;
        }
    } else {
        if title.is_empty() {
            print!("{}", help::USAGE_RM);
            return Ok(());
        }
        set::set_filepath_to_entry(cwd, &title, None)?;
        set::set_fileline_to_entry(cwd, &title, None)?;
    }
    Ok(())
}

/// Removes a tag from an entry with given title, or if rm_all is true,
/// removes all tags from all todo entries
pub fn remove_tag_from(cwd: &Path, title: &str, rm_all: bool) -> Result<()> {
    if rm_all {
        let db_path = json::local_json_path(cwd);
        clikit::info!("Clearing all tags in current todo list");
        json::clear_tags(&db_path)?;
    } else {
        if title.is_empty() {
            print!("{}", help::USAGE_RM);
            return Ok(());
        }
        set::set_tag_to_entry(cwd, title, None)?;
    }
    Ok(())
}

fn remove_all_data(master: &Connection, cwd: &Path) -> Result<()> {
    let todo_path = json::local_json_path(cwd);
    let todo_path_string = todo_path.to_string_lossy();

    db::master_remove(master, &todo_path_string)?;
    clikit::ok!("Removed \x1b[35m{todo_path_string}\x1b[0m from location list");

    fs::remove_file(&todo_path)?;
    clikit::ok!("Succesfully removed local database!");
    Ok(())
}
