use color_eyre::{Result, eyre::eyre};
use rusqlite::Connection;
use std::path::Path;

use crate::config::Config;
use crate::db::{self, TODO_DB_FILE};
use crate::json::{self, ListTag, TodoStruct};
use crate::ui::{self, AppTimeZone, Palette, terminal_width};
use crate::util;

const MAX_WIDTH: i64 = 50;

#[allow(clippy::too_many_arguments)]
pub fn list_todo(
    master: &Connection,
    home: &Path,
    cwd: &Path,
    config: &Config,
    list_locations: bool,
    pager: bool,
    filter: ListTag,
    tag: &str,
    json: bool,
    list_done: bool,
) -> Result<()> {
    let timezone = AppTimeZone::parse(&config.general.timezone)
        .map_err(|_| eyre!("Failed to parse timezone"))?;
    let urgent_priority = config.priority.urgent;
    let wip_priority = config.priority.in_progress;
    let palette = Palette::from_conf(&config.colors).map_err(|message| eyre!("{message}"))?;

    if list_locations {
        // Default pager behavior is the opposite for location lists.
        if let Some(output) = list_all_todo_locations(home, master, &palette, !pager)? {
            print_list(&output, !pager);
        }
        return Ok(());
    }

    if !json::todo_exists(cwd) {
        // Check if there is an old sqlite todo list if no
        // json one is found
        if db::old_db_exists(cwd) {
            // Convert sqlite todo to json
            db::convert_db_to_json(master, cwd)?;
            clikit::info!(
                "Converted SQLite todo to json, ./{} can be removed",
                TODO_DB_FILE
            );
        } else {
            clikit::error!("No todo exists in current directory!");
            return Ok(());
        }
    }

    let db_path = json::local_json_path(cwd);
    let todos = json::get_todo_slice(&db_path, filter, tag, list_done)?;
    if todos.is_empty() {
        match filter {
            ListTag::Only => clikit::info!("No entries with tag {tag}"),
            ListTag::Except => clikit::info!("No entries without tag {tag}"),
            ListTag::All => clikit::info!("Todo list empty!"),
        }
        return Ok(());
    }

    let pager = if json {
        false
    } else if todos.len() == 1 {
        !pager
    } else {
        pager
    };

    let output = match json {
        false => format_list_items(
            &todos,
            &timezone,
            urgent_priority,
            wip_priority,
            &palette,
            pager,
        ),
        true => format_list_json(&todos),
    };
    print_list(&output, pager);
    Ok(())
}

fn print_list(output: &str, page: bool) {
    if page {
        ui::print_to_pager(output);
    } else {
        print!("{output}");
    }
}

/// Creates a string of prettified json from the todos. If there is an error
/// converting the todo structs to json, returns an empty string.
/// Does not convert the timestamp to readable text.
fn format_list_json(todos: &[TodoStruct]) -> String {
    let mut output = serde_json::to_string_pretty(&todos).unwrap_or_default();
    output.push('\n');
    output
}

/// Format all entries into the decorated box shown by `cldl list`.
pub fn format_list_items(
    todos: &[TodoStruct],
    timezone: &AppTimeZone,
    urgent_priority: i64,
    wip_priority: i64,
    palette: &Palette,
    apply_padding: bool,
) -> String {
    let mut output = String::new();

    pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
    output.push_str(&format!(
        "{}╔══{}══╗\n",
        palette.border,
        add_line(MAX_WIDTH)
    ));
    pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
    output.push_str(&format!(
        "{}║  {}  ║\x1b[0m",
        palette.border,
        add_space(MAX_WIDTH)
    ));

    for (index, row) in todos.iter().enumerate() {
        let current_box = index + 1;
        let mut priority_color = if row.priority >= wip_priority {
            palette.wip.as_str()
        } else if row.priority >= urgent_priority {
            palette.urgent.as_str()
        } else {
            palette.default.as_str()
        };

        output.push('\n');
        let wrapped_title = util::wordwrap(&row.title, MAX_WIDTH as usize);
        let mut longest_title_line = 0i64;
        for line in wrapped_title.split('\n') {
            let line_size = line.chars().count() as i64;
            if line_size > longest_title_line {
                longest_title_line = line_size;
            }
            output.push_str(&format_line(
                line,
                priority_color,
                &palette.border,
                apply_padding,
            ));
        }

        let underline_size = (longest_title_line + 4).min(MAX_WIDTH);
        output.push_str(&format_line(
            &add_line(underline_size),
            priority_color,
            &palette.border,
            apply_padding,
        ));

        if row.content != "[ EMPTY ]" && !row.content.is_empty() {
            let wrapped_content = util::wordwrap(&row.content, MAX_WIDTH as usize);
            for line in wrapped_content.split('\n') {
                let line = if line.len() % 2 != 0
                    && line.len() < MAX_WIDTH as usize
                    && row.title.chars().count() % 2 != 0
                {
                    format!(" {line}")
                } else {
                    line.to_string()
                };
                output.push_str(&format_line(
                    &line,
                    &palette.content,
                    &palette.border,
                    apply_padding,
                ));
            }
            pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
            output.push_str(&format!(
                "{}║  {}  ║\x1b[0m\n",
                palette.border,
                add_space(MAX_WIDTH)
            ));
        }

        if row.file != "NO_FILE" {
            let location = format!("{}:{}", row.file, row.line);
            let title_size = location.chars().count() as i64;
            output.push_str(&format_line(
                &location,
                &palette.file,
                &palette.border,
                apply_padding,
            ));
            output.push_str(&format_line(
                &add_line(title_size + 4),
                &palette.file,
                &palette.border,
                apply_padding,
            ));
        }

        if row.tag != "NONE" {
            output.push_str(&format_line(
                &format!("Tag: {}", row.tag),
                &palette.tag,
                &palette.border,
                apply_padding,
            ));
        }

        if priority_color == palette.default.as_str() {
            priority_color = palette.dim.as_str();
        }
        output.push_str(&format_line(
            &format!("Priority: {}", row.priority),
            priority_color,
            &palette.border,
            apply_padding,
        ));
        output.push_str(&format_line(
            &format!("Created: {}", timezone.format_unix(row.time)),
            &palette.dim,
            &palette.border,
            apply_padding,
        ));

        if current_box < todos.len() {
            pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
            output.push_str(&format!(
                "{}╠══{}══╣\x1b[0m\n",
                palette.border,
                add_line(MAX_WIDTH)
            ));
            pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
            output.push_str(&format!(
                "{}║  {}  ║\x1b[0m",
                palette.border,
                add_space(MAX_WIDTH)
            ));
        } else {
            pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
            output.push_str(&format!(
                "{}╚══{}══╝\x1b[0m\n",
                palette.border,
                add_line(MAX_WIDTH)
            ));
        }
    }

    output
}

fn format_line(content: &str, color: &str, border: &str, apply_padding: bool) -> String {
    let (left_padding, right_padding) = get_side_padding(content);
    let mut output = String::new();

    pad_content_to_center(&mut output, MAX_WIDTH + 2, apply_padding);
    output.push_str(&format!("{border}║{}", add_space(left_padding + 2)));
    output.push_str(color);
    output.push_str(content);
    output.push_str(border);
    output.push_str(&add_space(right_padding + 2));
    output.push_str("║\n");
    output
}

fn get_side_padding(content: &str) -> (i64, i64) {
    let content_size = content.chars().count() as i64;
    let free = (MAX_WIDTH - content_size).max(0);
    let left = free / 2;
    let right = free - left;
    (left, right)
}

fn pad_content_to_center(output: &mut String, content_width: i64, apply_padding: bool) {
    if !apply_padding {
        return;
    }

    let mut spacer_size = 1;
    if let Some(terminal_width) = terminal_width() {
        let terminal_middle = terminal_width / 2;
        let content_middle = content_width / 2;
        spacer_size = terminal_middle - content_middle;
    }

    if spacer_size < 0 {
        spacer_size = 0;
    }
    output.push_str(&" ".repeat(spacer_size as usize));
}

fn list_all_todo_locations(
    home: &Path,
    master: &Connection,
    palette: &Palette,
    apply_padding: bool,
) -> Result<Option<String>> {
    let home = home.to_string_lossy();
    let locations: Vec<String> = db::master_locations(master)?
        .into_iter()
        .map(|location| location.replacen(home.as_ref(), "~", 1))
        .collect();

    if locations.is_empty() {
        clikit::info!(
            "No list locations saved. 'cldl check -d' might help, see 'cldl check -h' for more.",
        );
        return Ok(None);
    }

    let longest_location = locations
        .iter()
        .map(|location| location.len())
        .max()
        .unwrap_or(0) as i64;
    let mut output = String::from("\n");

    pad_content_to_center(&mut output, longest_location + 2, apply_padding);
    output.push_str(&format!(
        "{}{}All todo list locations\x1b[0m\n",
        add_space(longest_location / 2 - 9),
        palette.default
    ));

    pad_content_to_center(&mut output, longest_location + 2, apply_padding);
    output.push_str(&format!(
        "{}╔══{}══╗\n",
        palette.border,
        add_line(longest_location)
    ));

    for location in &locations {
        let length_difference = longest_location - location.len() as i64;
        pad_content_to_center(&mut output, longest_location + 2, apply_padding);
        output.push_str(&format!(
            "{}║{}{}{}{}{}║\n",
            palette.border,
            add_space(length_difference / 2 + 2),
            palette.content,
            location,
            palette.border,
            add_space((length_difference + 1) / 2 + 2)
        ));
    }

    pad_content_to_center(&mut output, longest_location + 2, apply_padding);
    output.push_str(&format!(
        "{}╚══{}══╝\x1b[0m\n",
        palette.border,
        add_line(longest_location)
    ));

    Ok(Some(output))
}

fn add_line(length: i64) -> String {
    if length > 0 {
        "═".repeat(length as usize)
    } else {
        String::new()
    }
}

fn add_space(length: i64) -> String {
    if length > 0 {
        " ".repeat(length as usize)
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette {
            default: "<default>".to_string(),
            urgent: "<urgent>".to_string(),
            wip: "<wip>".to_string(),
            content: "<content>".to_string(),
            border: "<border>".to_string(),
            dim: "<dim>".to_string(),
            tag: "<tag>".to_string(),
            file: "<file>".to_string(),
        }
    }

    fn todo(title: &str) -> TodoStruct {
        TodoStruct {
            title: title.to_string(),
            content: "some content".to_string(),
            time: 0,
            priority: 1,
            tag: "NONE".to_string(),
            file: "NO_FILE".to_string(),
            line: 1,
            done: None,
        }
    }

    #[test]
    fn formatted_entry_contains_all_visible_fields() {
        let mut entry = todo("Buy milk");
        entry.priority = 20;
        entry.tag = "errands".to_string();
        entry.file = "src/main.rs".to_string();
        entry.line = 12;

        let output = format_list_items(&[entry], &ui::AppTimeZone::Utc, 10, 15, &palette(), false);

        assert!(output.starts_with("<border>╔══"));
        assert!(output.contains("Buy milk"));
        assert!(output.contains("<content>some content"));
        assert!(output.contains("Tag: errands"));
        assert!(output.contains("Priority: 20"));
        assert!(output.contains("Created: 1970-01-01 00:00:00 +0000 UTC"));
        assert!(output.contains("src/main.rs:12"));
        assert!(output.contains("╚══"));
    }

    #[test]
    fn empty_content_is_not_printed() {
        let mut entry = todo("Empty");
        entry.content = "[ EMPTY ]".to_string();
        let output = format_list_items(&[entry], &ui::AppTimeZone::Utc, 10, 15, &palette(), false);
        assert!(!output.contains("[ EMPTY ]"));
    }

    #[test]
    fn multiple_entries_get_a_middle_border() {
        let output = format_list_items(
            &[todo("first"), todo("second")],
            &ui::AppTimeZone::Utc,
            10,
            15,
            &palette(),
            false,
        );
        assert!(output.contains("╠══"));
        assert!(output.contains("first"));
        assert!(output.contains("second"));
    }

    #[test]
    fn priority_colors_follow_the_configured_thresholds() {
        let mut urgent = todo("urgent");
        urgent.priority = 10;
        let mut wip = todo("wip");
        wip.priority = 100;

        let output = format_list_items(
            &[urgent, wip, todo("normal")],
            &ui::AppTimeZone::Utc,
            10,
            100,
            &palette(),
            false,
        );
        assert!(output.contains("<urgent>"));
        assert!(output.contains("<wip>"));
        assert!(output.contains("<dim>Priority: 1"));
    }

    #[test]
    fn side_padding_centers_content() {
        assert_eq!(get_side_padding("ab"), (24, 24));
        assert_eq!(get_side_padding(""), (25, 25));
        assert_eq!(get_side_padding(&"x".repeat(50)), (0, 0));
        assert_eq!(get_side_padding(&"x".repeat(60)), (0, 0));
    }
}
