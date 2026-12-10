use color_eyre::Result;
use std::path::Path;

use crate::json;

/// Prints all subcommands separated by newlines
/// (except list-commands, list-titles or short versions of list and remove)
pub fn list_commands() {
    for command in [
        "--help",
        "add",
        "check",
        "done",
        "edit",
        "fix",
        "generate-configs",
        "init",
        "list",
        "relocate",
        "remove",
        "rename",
        "set",
    ] {
        println!("{command}");
    }
}

/// Prints all currently undone todo's titles separated by newlines
pub fn list_titles(cwd: &Path) -> Result<()> {
    let path = json::local_json_path(cwd);
    let todos = json::get_todo_slice(&path, json::ListTag::All, "", false)?;
    todos.iter().for_each(|t| println!("'{}'", t.title));
    Ok(())
}
