use color_eyre::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const TODO_JSON_FILE: &str = ".cldl.json";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct TodoStruct {
    pub title: String,
    pub content: String,
    pub time: i64,
    pub priority: i64,
    pub tag: Option<String>,
    pub file: Option<String>,
    pub line: Option<i64>,
    pub done: Option<bool>,
}

impl PartialOrd for TodoStruct {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.priority == other.priority {
            return Some(self.time.cmp(&other.time));
        }
        Some(self.priority.cmp(&other.priority))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListTag {
    All,
    Only,
    Except,
}

pub fn local_json_path(cwd: &Path) -> PathBuf {
    cwd.join(TODO_JSON_FILE)
}

pub fn todo_exists(cwd: &Path) -> bool {
    local_json_path(cwd).exists()
}

/// Create the local todo table. The caller is responsible for checking that
/// the json file does not already exist.
pub fn init_json(path: &Path) -> Result<()> {
    Ok(std::fs::write(path, "[]")?)
}

/// Reads the json file, returns a vector of it's contents. Does not do
/// any extra checking whether the file exists before trying to read it
fn read_json(path: &Path) -> Result<Vec<TodoStruct>> {
    let read_json: String = std::fs::read_to_string(path)?;
    let json_todos: Vec<TodoStruct> = serde_json::from_str(&read_json)?;
    Ok(json_todos)
}

/// Writes the todos vector into the json file, does not check whether
/// the file exists before trying to write to it.
fn write_json(path: &Path, todos: &[TodoStruct]) -> Result<()> {
    let json: String = serde_json::to_string_pretty(todos)?;
    Ok(std::fs::write(path, &json)?)
}

/// Get an entry's content. Missing entries and entries with empty content are
/// both reported as `None`, mirroring the original implementation.
pub fn entry_content(path: &Path, title: &str) -> Result<Option<String>> {
    let mut todos = read_json(path)?;
    todos.retain(|t| t.title == title);
    match todos.is_empty() {
        true => Ok(None),
        false => Ok(if let Some(first) = todos.into_iter().next() {
            Some(first.content)
        } else {
            None
        }),
    }
}

pub fn entry_exists(path: &Path, title: &str) -> Result<bool> {
    let mut todos = read_json(path)?;
    todos.retain(|t| t.title.to_uppercase() == title.to_uppercase());
    Ok(!todos.is_empty())
}

pub fn insert_entry(path: &Path, entry: &TodoStruct) -> Result<()> {
    let mut todos = read_json(path)?;
    todos.push(entry.to_owned());
    write_json(path, &todos)
}

pub fn get_todo_slice(
    path: &Path,
    filter: ListTag,
    tag: &str,
    show_done: bool,
) -> Result<Vec<TodoStruct>> {
    let mut todos = match filter {
        ListTag::All => read_json(path)?,
        ListTag::Only => {
            let mut tmp = read_json(path)?;
            tmp.retain(|t| t.tag == Some(tag.to_string()));
            tmp
        }
        ListTag::Except => {
            let mut tmp = read_json(path)?;
            tmp.retain(|t| t.tag != Some(tag.to_string()));
            tmp
        }
    };

    if !show_done {
        todos.retain(|t| t.done != Some(true));
    } else {
        todos.retain(|t| t.done == Some(true));
    }

    todos.sort_by(|a, b| b.partial_cmp(a).unwrap());
    Ok(todos)
}

pub fn entry_count(path: &Path) -> Result<i64> {
    let todos = read_json(path)?;
    Ok(todos.len() as i64)
}

pub fn delete_entry(path: &Path, title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let original_len = todos.len();
    todos.retain(|t| t.title.to_uppercase() != title.to_uppercase());

    let len_diff = original_len - todos.len();
    write_json(path, &todos)?;
    Ok(len_diff as usize)
}

pub fn update_content(path: &Path, content: &str, title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == title.to_uppercase() {
            t.content = content.to_owned();
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn set_done_to(path: &Path, title: &str, value: bool) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == title.to_uppercase() {
            t.done = Some(value);
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn set_tag_done(path: &Path, tag: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.tag.clone().unwrap_or_default().to_uppercase() == tag.to_uppercase() {
            t.done = Some(true);
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn update_title(path: &Path, new_title: &str, old_title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == old_title.to_uppercase() {
            t.title = new_title.to_owned();
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn update_file(path: &Path, file: Option<String>, title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == title.to_uppercase() {
            t.file = file.to_owned();
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn update_line(path: &Path, line: Option<i64>, title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == title.to_uppercase() {
            t.line = line.to_owned();
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn update_priority(path: &Path, priority: i64, title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == title.to_uppercase() {
            t.priority = priority.to_owned();
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn get_tag(path: &Path, title: &str) -> Result<Option<String>> {
    let todos = read_json(path)?;
    if let Some(todo) = todos.iter().find(|t| t.title == title) {
        return Ok(todo.tag.to_owned());
    }
    Ok(None)
}

pub fn update_tag(path: &Path, tag: Option<String>, title: &str) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        if t.title.to_uppercase() == title.to_uppercase() {
            t.tag = tag.to_owned();
            edited_count += 1;
        }
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn clear_tags(path: &Path) -> Result<usize> {
    let mut todos = read_json(path)?;
    let mut edited_count = 0;
    todos.iter_mut().for_each(|t| {
        t.tag = None;
        edited_count += 1;
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn clear_done(path: &Path) -> Result<usize> {
    let mut todos = read_json(path)?;
    let start_count = todos.len();
    todos.retain(|t| t.done != Some(true));
    write_json(path, &todos)?;
    Ok(start_count - todos.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(title: &str, priority: i64, tag: &str) -> TodoStruct {
        TodoStruct {
            title: title.to_string(),
            content: format!("content for {title}"),
            time: 1,
            priority,
            tag: Some(tag.to_string()),
            file: None,
            line: Some(1),
            done: None,
        }
    }

    fn test_db() -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(TODO_JSON_FILE);
        init_json(&path).unwrap();
        (directory, path)
    }

    #[test]
    fn inserts_and_queries_entries() {
        let (_directory, path) = test_db();
        insert_entry(&path, &entry("first", 1, "NONE")).unwrap();
        insert_entry(&path, &entry("second", 10, "work")).unwrap();

        assert!(entry_exists(&path, "FIRST").unwrap());
        assert_eq!(
            entry_content(&path, "first").unwrap().as_deref(),
            Some("content for first")
        );
        assert_eq!(entry_count(&path).unwrap(), 2);

        let todos = get_todo_slice(&path, ListTag::All, "", false).unwrap();
        assert_eq!(todos[0].title, "second");
        assert_eq!(todos[1].title, "first");
    }

    #[test]
    fn filters_entries_by_tag() {
        let (_directory, path) = test_db();
        insert_entry(&path, &entry("first", 1, "NONE")).unwrap();
        insert_entry(&path, &entry("second", 2, "work")).unwrap();

        let only = get_todo_slice(&path, ListTag::Only, "work", false).unwrap();
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].title, "second");

        let except = get_todo_slice(&path, ListTag::Except, "work", false).unwrap();
        assert_eq!(except.len(), 1);
        assert_eq!(except[0].title, "first");
    }

    #[test]
    fn updates_every_supported_field_case_insensitively() {
        let (_directory, path) = test_db();
        insert_entry(&path, &entry("first", 1, "NONE")).unwrap();

        update_content(&path, "new content", "FIRST").unwrap();
        update_title(&path, "renamed", "FIRST").unwrap();
        update_file(&path, Some(String::from("src/main.rs")), "RENAMED").unwrap();
        update_line(&path, Some(42), "Renamed").unwrap();
        update_priority(&path, 9, "rEnAmEd").unwrap();
        update_tag(&path, Some(String::from("work")), "RENAMED").unwrap();

        let todos = get_todo_slice(&path, ListTag::All, "", false).unwrap();
        assert_eq!(todos[0].title, "renamed");
        assert_eq!(todos[0].content, "new content");
        assert_eq!(todos[0].file, Some("src/main.rs".to_string()));
        assert_eq!(todos[0].line, Some(42));
        assert_eq!(todos[0].priority, 9);
        assert_eq!(todos[0].tag, Some("work".to_string()));
    }

    #[test]
    fn deletes_entries_and_clears_tags() {
        let (_directory, path) = test_db();
        insert_entry(&path, &entry("first", 1, "work")).unwrap();
        insert_entry(&path, &entry("second", 2, "home")).unwrap();

        assert_eq!(delete_entry(&path, "FIRST").unwrap(), 1);
        assert_eq!(delete_entry(&path, "missing").unwrap(), 0);
        assert_eq!(entry_count(&path).unwrap(), 1);

        clear_tags(&path).unwrap();
        let todos = get_todo_slice(&path, ListTag::All, "", false).unwrap();
        assert_eq!(todos[0].tag, None);
    }

    #[test]
    fn missing_entries_are_not_found() {
        let (_directory, path) = test_db();
        assert!(!entry_exists(&path, "missing").unwrap());
        assert!(entry_content(&path, "missing").unwrap().is_none());
    }
}
