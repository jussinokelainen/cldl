use color_eyre::Result;
use rusqlite::{Connection, OptionalExtension};
use std::fs;
use std::path::{Path, PathBuf};

use crate::json::{self, TodoStruct};

pub const TODO_DB_FILE: &str = ".cldl.db";

pub fn old_db_exists(cwd: &Path) -> bool {
    cwd.join(TODO_DB_FILE).exists()
}

pub fn old_db_path(cwd: &Path) -> PathBuf {
    cwd.join(TODO_DB_FILE)
}

/// Converts old SQLite todo lists to json, does not remove the SQLite version.
pub fn convert_db_to_json(master: &Connection, cwd: &Path) -> Result<()> {
    let todo_path = json::local_json_path(cwd);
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
            done: Some(false),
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
}
