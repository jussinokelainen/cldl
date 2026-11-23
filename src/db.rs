use color_eyre::Result;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const TODO_JSON_FILE: &str = ".cldl.json";
pub const TODO_DB_FILE: &str = ".cldl.db";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct TodoStruct {
    pub title: String,
    pub content: String,
    pub time: i64,
    pub priority: i64,
    pub tag: String,
    pub file: String,
    pub line: i64,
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

pub fn old_db_exists(cwd: &Path) -> bool {
    cwd.join(TODO_DB_FILE).exists()
}

pub fn old_db_path(cwd: &Path) -> PathBuf {
    cwd.join(TODO_DB_FILE)
}

/// Converts old SQLite todo lists to json, does not remove the SQLite version.
pub fn convert_db_to_json(master: &Connection, cwd: &Path) -> Result<()> {
    let todo_path = local_json_path(cwd);
    let mut todos = Vec::new();
    let connection = Connection::open(old_db_path(cwd))?;

    let mut statement =
        connection.prepare("SELECT title, content, time, priority, tag, file, line FROM todo ORDER BY priority DESC, time ASC;")?;
    let rows = statement.query_map([], |row| {
        Ok(TodoStruct {
            title: row.get(0)?,
            content: row.get(1)?,
            time: row.get(2)?,
            priority: row.get(3)?,
            tag: row.get(4)?,
            file: row.get(5)?,
            line: row.get(6)?,
        })
    })?;
    for row in rows {
        todos.push(row?);
    }

    let json: String = serde_json::to_string_pretty(&todos)?;
    std::fs::write(&todo_path, json)?;
    master_add(master, &todo_path.to_string_lossy())?;
    Ok(())
}

pub fn file_exists(path: &Path) -> bool {
    path.exists()
}

pub fn master_dir(home: &Path) -> PathBuf {
    home.join(".local").join("share").join("cldl")
}

pub fn master_db_path(home: &Path) -> PathBuf {
    master_dir(home).join(".cldl.db")
}

/// Create the location database under `~/.local/share/cldl`.
pub fn create_master_db(home: &Path) -> Result<Connection> {
    let directory = master_dir(home);
    fs::create_dir_all(&directory)?;

    let connection = Connection::open(master_db_path(home))?;
    connection.execute(
        "CREATE TABLE IF NOT EXISTS locations (location VARCHAR UNIQUE);",
        [],
    )?;
    Ok(connection)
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

pub fn get_todo_slice(path: &Path, filter: ListTag, tag: &str) -> Result<Vec<TodoStruct>> {
    let mut todos = match filter {
        ListTag::All => read_json(path)?,
        ListTag::Only => {
            let mut tmp = read_json(path)?;
            tmp.retain(|t| t.tag == tag);
            tmp
        }
        ListTag::Except => {
            let mut tmp = read_json(path)?;
            tmp.retain(|t| t.tag != tag);
            tmp
        }
    };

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

pub fn update_file(path: &Path, file: &str, title: &str) -> Result<usize> {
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

pub fn update_line(path: &Path, line: i64, title: &str) -> Result<usize> {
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

pub fn update_tag(path: &Path, tag: &str, title: &str) -> Result<usize> {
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
        t.tag = "NONE".to_owned();
        edited_count += 1;
    });
    write_json(path, &todos)?;
    Ok(edited_count)
}

pub fn open_old_db(path: &Path) -> Result<Connection> {
    Ok(Connection::open(path)?)
}

pub fn default_null_priorities(path: &Path, default_priority: i64) -> Result<usize> {
    let connection = open_old_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET priority = ?1 WHERE priority IS NULL;",
        [default_priority],
    )?)
}

/// Add any missing columns to an existing todo table. Returns the names of
/// the columns that were added.
pub fn ensure_todo_schema(path: &Path) -> Result<Vec<&'static str>> {
    let connection = open_old_db(path)?;

    let mut statement = connection.prepare("PRAGMA table_info(todo)")?;
    let columns = statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut present = Vec::new();
    for column in columns {
        present.push(column?);
    }

    let mut added = Vec::new();
    for (name, definition) in [
        (
            "title",
            r#"ALTER TABLE todo ADD COLUMN title VARCHAR UNIQUE NOT NULL DEFAULT "NONE";"#,
        ),
        (
            "content",
            r#"ALTER TABLE todo ADD COLUMN content VARCHAR NOT NULL DEFAULT "[ EMPTY ]";"#,
        ),
        (
            "time",
            "ALTER TABLE todo ADD COLUMN time INTEGER NOT NULL DEFAULT 1;",
        ),
        (
            "priority",
            "ALTER TABLE todo ADD COLUMN priority INTEGER NOT NULL DEFAULT 1;",
        ),
        (
            "tag",
            r#"ALTER TABLE todo ADD COLUMN tag VARCHAR NOT NULL DEFAULT "NONE";"#,
        ),
        (
            "file",
            r#"ALTER TABLE todo ADD COLUMN file VARCHAR NOT NULL DEFAULT "NO_FILE";"#,
        ),
        (
            "line",
            "ALTER TABLE todo ADD COLUMN line INTEGER NOT NULL DEFAULT 1;",
        ),
    ] {
        if !present.iter().any(|column| column == name) {
            connection.execute(definition, [])?;
            added.push(name);
        }
    }

    Ok(added)
}

pub fn master_add(connection: &Connection, location: &str) -> Result<()> {
    connection.execute("INSERT INTO locations(location) VALUES(?1);", [location])?;
    Ok(())
}

pub fn master_has_location(connection: &Connection, location: &str) -> Result<bool> {
    let found: Option<String> = connection
        .query_row(
            "SELECT location FROM locations WHERE location = ?1;",
            [location],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

pub fn master_remove(connection: &Connection, location: &str) -> Result<()> {
    connection.execute("DELETE FROM locations WHERE location = ?1;", [location])?;
    Ok(())
}

pub fn master_locations(connection: &Connection) -> Result<Vec<String>> {
    let mut statement = connection.prepare("SELECT location FROM locations;")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut locations = Vec::new();
    for row in rows {
        locations.push(row?);
    }
    Ok(locations)
}

pub fn master_location_count(connection: &Connection, location: &str) -> Result<i64> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM locations WHERE location = ?1;",
        [location],
        |row| row.get(0),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(TODO_JSON_FILE);
        init_json(&path).unwrap();
        (directory, path)
    }

    fn entry(title: &str, priority: i64, tag: &str) -> TodoStruct {
        TodoStruct {
            title: title.to_string(),
            content: format!("content for {title}"),
            time: 1,
            priority,
            tag: tag.to_string(),
            file: "NO_FILE".to_string(),
            line: 1,
        }
    }

    #[test]
    fn creates_master_database_and_tracks_locations() {
        let home = tempfile::tempdir().unwrap();
        let connection = create_master_db(home.path()).unwrap();
        assert!(master_db_path(home.path()).exists());

        master_add(&connection, "/tmp/one/.cldl.json").unwrap();
        assert!(master_has_location(&connection, "/tmp/one/.cldl.json").unwrap());
        assert!(!master_has_location(&connection, "/tmp/two/.cldl.json").unwrap());
        assert_eq!(master_locations(&connection).unwrap().len(), 1);
        assert_eq!(
            master_location_count(&connection, "/tmp/one/.cldl.json").unwrap(),
            1
        );

        master_remove(&connection, "/tmp/one/.cldl.json").unwrap();
        assert!(!master_has_location(&connection, "/tmp/one/.cldl.json").unwrap());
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

        let todos = get_todo_slice(&path, ListTag::All, "").unwrap();
        assert_eq!(todos[0].title, "second");
        assert_eq!(todos[1].title, "first");
    }

    #[test]
    fn filters_entries_by_tag() {
        let (_directory, path) = test_db();
        insert_entry(&path, &entry("first", 1, "NONE")).unwrap();
        insert_entry(&path, &entry("second", 2, "work")).unwrap();

        let only = get_todo_slice(&path, ListTag::Only, "work").unwrap();
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].title, "second");

        let except = get_todo_slice(&path, ListTag::Except, "work").unwrap();
        assert_eq!(except.len(), 1);
        assert_eq!(except[0].title, "first");
    }

    #[test]
    fn updates_every_supported_field_case_insensitively() {
        let (_directory, path) = test_db();
        insert_entry(&path, &entry("first", 1, "NONE")).unwrap();

        update_content(&path, "new content", "FIRST").unwrap();
        update_title(&path, "renamed", "FIRST").unwrap();
        update_file(&path, "src/main.rs", "RENAMED").unwrap();
        update_line(&path, 42, "Renamed").unwrap();
        update_priority(&path, 9, "rEnAmEd").unwrap();
        update_tag(&path, "work", "RENAMED").unwrap();

        let todos = get_todo_slice(&path, ListTag::All, "").unwrap();
        assert_eq!(todos[0].title, "renamed");
        assert_eq!(todos[0].content, "new content");
        assert_eq!(todos[0].file, "src/main.rs");
        assert_eq!(todos[0].line, 42);
        assert_eq!(todos[0].priority, 9);
        assert_eq!(todos[0].tag, "work");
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
        let todos = get_todo_slice(&path, ListTag::All, "").unwrap();
        assert_eq!(todos[0].tag, "NONE");
    }

    #[test]
    fn missing_entries_are_not_found() {
        let (_directory, path) = test_db();
        assert!(!entry_exists(&path, "missing").unwrap());
        assert!(entry_content(&path, "missing").unwrap().is_none());
    }
}
