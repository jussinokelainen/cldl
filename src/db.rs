use color_eyre::{Result, eyre::eyre};
use rusqlite::{Connection, OptionalExtension, params};
use std::fs;
use std::path::{Path, PathBuf};

pub const TODO_DB_FILE: &str = ".cldl.db";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoStruct {
    pub title: String,
    pub content: String,
    pub time: i64,
    pub priority: i64,
    pub tag: String,
    pub file: String,
    pub line: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListTag {
    All,
    Only,
    Except,
}

pub fn local_db_path(cwd: &Path) -> PathBuf {
    cwd.join(TODO_DB_FILE)
}

pub fn todo_exists(cwd: &Path) -> bool {
    local_db_path(cwd).exists()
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

pub fn open_todo_db(path: &Path) -> Result<Connection> {
    Ok(Connection::open(path)?)
}

/// Create the local todo table. The caller is responsible for checking that
/// the database file does not already exist.
pub fn init_db(path: &Path) -> Result<()> {
    let connection = open_todo_db(path)?;
    connection.execute(
        "CREATE TABLE todo(
            title VARCHAR UNIQUE NOT NULL,
            content VARCHAR NOT NULL,
            time INTEGER NOT NULL,
            priority INTEGER NOT NULL,
            tag VARCHAR NOT NULL,
            file VARCHAR NOT NULL,
            line INTEGER NOT NULL
        );",
        [],
    )?;
    Ok(())
}

/// Get an entry's content. Missing entries and entries with empty content are
/// both reported as `None`, mirroring the original implementation.
pub fn entry_content(path: &Path, title: &str) -> Result<Option<String>> {
    let connection = open_todo_db(path)?;
    let content = connection
        .query_row(
            "SELECT content FROM todo WHERE UPPER(title) = UPPER(?1);",
            [title],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    Ok(content.filter(|content| !content.is_empty()))
}

pub fn entry_exists(path: &Path, title: &str) -> Result<bool> {
    Ok(entry_content(path, title)?.is_some())
}

pub fn insert_entry(path: &Path, entry: &TodoStruct) -> Result<()> {
    let connection = open_todo_db(path)?;
    connection.execute(
        "INSERT INTO todo(title, content, time, priority, tag, file, line)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7);",
        params![
            entry.title,
            entry.content,
            entry.time,
            entry.priority,
            entry.tag,
            entry.file,
            entry.line
        ],
    )?;
    Ok(())
}

pub fn get_todo_slice(path: &Path, filter: ListTag, tag: &str) -> Result<Vec<TodoStruct>> {
    let connection = open_todo_db(path)?;
    let mut todos = Vec::new();

    let select = "SELECT title, content, time, priority, tag, file, line FROM todo";
    let mut collect = |statement: &mut rusqlite::Statement<'_>,
                       parameters: &[&dyn rusqlite::ToSql]|
     -> Result<()> {
        let rows = statement.query_map(parameters, |row| {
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
        Ok(())
    };

    match filter {
        ListTag::All => {
            let mut statement =
                connection.prepare(&format!("{select} ORDER BY priority DESC, time ASC;"))?;
            collect(&mut statement, &[])?;
        }
        ListTag::Only => {
            let mut statement = connection.prepare(&format!(
                "{select} WHERE tag = ?1 ORDER BY priority DESC, time ASC;"
            ))?;
            collect(&mut statement, &[&tag])?;
        }
        ListTag::Except => {
            let mut statement = connection.prepare(&format!(
                "{select} WHERE tag <> ?1 ORDER BY priority DESC, time ASC;"
            ))?;
            collect(&mut statement, &[&tag])?;
        }
    }

    Ok(todos)
}

pub fn entry_count(path: &Path) -> Result<i64> {
    let connection = open_todo_db(path)?;
    Ok(connection.query_row("SELECT COUNT(*) FROM todo;", [], |row| row.get(0))?)
}

pub fn delete_entry(path: &Path, title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute("DELETE FROM todo WHERE UPPER(title) = UPPER(?1);", [title])?)
}

pub fn update_content(path: &Path, content: &str, title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET content = ?1 WHERE UPPER(title) = UPPER(?2);",
        params![content, title],
    )?)
}

pub fn update_title(path: &Path, new_title: &str, old_title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET title = ?1 WHERE UPPER(title) = UPPER(?2);",
        params![new_title, old_title],
    )?)
}

pub fn update_file(path: &Path, file: &str, title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET file = ?1 WHERE UPPER(title) = UPPER(?2);",
        params![file, title],
    )?)
}

pub fn update_line(path: &Path, line: i64, title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET line = ?1 WHERE UPPER(title) = UPPER(?2);",
        params![line, title],
    )?)
}

pub fn update_priority(path: &Path, priority: i64, title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET priority = ?1 WHERE UPPER(title) = UPPER(?2);",
        params![priority, title],
    )?)
}

pub fn update_tag(path: &Path, tag: &str, title: &str) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET tag = ?1 WHERE UPPER(title) = UPPER(?2);",
        params![tag, title],
    )?)
}

pub fn clear_tags(path: &Path) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute("UPDATE todo SET tag = 'NONE';", [])?)
}

pub fn default_null_priorities(path: &Path, default_priority: i64) -> Result<usize> {
    let connection = open_todo_db(path)?;
    Ok(connection.execute(
        "UPDATE todo SET priority = ?1 WHERE priority IS NULL;",
        [default_priority],
    )?)
}

/// Add any missing columns to an existing todo table. Returns the names of
/// the columns that were added.
pub fn ensure_todo_schema(path: &Path) -> Result<Vec<&'static str>> {
    let connection = open_todo_db(path)?;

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

/// Used by the fix command to distinguish a missing schema from other errors.
pub fn table_exists(path: &Path) -> Result<bool> {
    let connection = open_todo_db(path)?;
    let exists: Option<String> = connection
        .query_row(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'todo';",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if exists.is_none() {
        return Err(eyre!("todo table does not exist"));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(TODO_DB_FILE);
        init_db(&path).unwrap();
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

        master_add(&connection, "/tmp/one/.cldl.db").unwrap();
        assert!(master_has_location(&connection, "/tmp/one/.cldl.db").unwrap());
        assert!(!master_has_location(&connection, "/tmp/two/.cldl.db").unwrap());
        assert_eq!(master_locations(&connection).unwrap().len(), 1);
        assert_eq!(
            master_location_count(&connection, "/tmp/one/.cldl.db").unwrap(),
            1
        );

        master_remove(&connection, "/tmp/one/.cldl.db").unwrap();
        assert!(!master_has_location(&connection, "/tmp/one/.cldl.db").unwrap());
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

    #[test]
    fn empty_content_counts_as_missing() {
        let (_directory, path) = test_db();
        let mut todo = entry("empty", 1, "NONE");
        todo.content = String::new();
        insert_entry(&path, &todo).unwrap();
        assert!(!entry_exists(&path, "empty").unwrap());
    }

    #[test]
    fn schema_repair_adds_missing_columns() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(TODO_DB_FILE);
        let connection = open_todo_db(&path).unwrap();
        connection
            .execute(
                "CREATE TABLE todo(title VARCHAR UNIQUE NOT NULL, content VARCHAR NOT NULL, time INTEGER NOT NULL);",
                [],
            )
            .unwrap();
        drop(connection);

        let added = ensure_todo_schema(&path).unwrap();
        assert_eq!(added, vec!["priority", "tag", "file", "line"]);
        assert!(table_exists(&path).unwrap());
        assert!(ensure_todo_schema(&path).unwrap().is_empty());
    }

    #[test]
    fn null_priorities_can_be_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(TODO_DB_FILE);
        let connection = open_todo_db(&path).unwrap();
        connection
            .execute(
                "CREATE TABLE todo(
                    title VARCHAR UNIQUE NOT NULL,
                    content VARCHAR NOT NULL,
                    time INTEGER NOT NULL,
                    priority INTEGER,
                    tag VARCHAR NOT NULL,
                    file VARCHAR NOT NULL,
                    line INTEGER NOT NULL
                 );",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO todo(title, content, time, priority, tag, file, line)
                 VALUES('null', 'content', 1, NULL, 'NONE', 'NO_FILE', 1);",
                [],
            )
            .unwrap();
        drop(connection);

        default_null_priorities(&path, 5).unwrap();
        let todos = get_todo_slice(&path, ListTag::All, "").unwrap();
        assert_eq!(todos[0].priority, 5);
    }
}
