use color_eyre::Result;
use std::path::Path;

use crate::{db, ui};

pub fn fix_todo_table(cwd: &Path, default_priority: i64) -> Result<()> {
    ui::info("Checking todo table");

    let db_path = db::local_db_path(cwd);
    let added = db::ensure_todo_schema(&db_path)?;
    for column in added {
        ui::info(&format!("Added missing {column} column"));
    }

    ui::info("Setting possible null priority values to default value");
    db::default_null_priorities(&db_path, default_priority)?;
    Ok(())
}
