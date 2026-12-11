use clikit::flagger::{self, Arguments, Flagset};
use color_eyre::Result;
use rusqlite::Connection;
use std::path::Path;
use std::process;

use crate::commands;
use crate::config::Config;
use crate::json::{self, ListTag};
use crate::{db, help, util};

pub fn run() -> Result<()> {
    let Some(home) = util::home_dir() else {
        clikit::error!("Failed to get config directory");
        return Ok(());
    };

    let cwd = std::env::current_dir()?;
    let master = db::create_master_db(&home)?;

    let config_file = home.join(".config").join("cldl").join("config.toml");
    let conf = match Config::load(&config_file) {
        Some(conf) => conf,
        None => {
            clikit::info!("No config file found.");
            Config::default()
        }
    };

    let args: Vec<String> = std::env::args().skip(1).collect();
    handle_parsing(&home, &cwd, &master, conf, &args)
}

fn handle_parsing(
    home: &Path,
    cwd: &Path,
    master: &Connection,
    conf: Config,
    args: &[String],
) -> Result<()> {
    if args.is_empty() {
        help::main_usage();
        return Ok(());
    }

    match args[0].as_str() {
        "list-commands" => {
            commands::list_commands::list_commands();
            return Ok(());
        }
        "list-titles" => {
            if !json::todo_exists(cwd) {
                return Ok(());
            }
            commands::list_commands::list_titles(cwd)?;
            return Ok(());
        }
        "generate-configs" => {
            commands::configs::generate_configs(home)?;
            return Ok(());
        }
        "init" => return handle_init(cwd, master, &args[1..]),
        "list" | "ls" => return handle_list(home, cwd, master, &conf, &args[1..]),
        "add" => return handle_add(cwd, master, &conf, &args[1..]),
        "rm" | "remove" => return handle_remove(cwd, master, &conf, &args[1..]),
        "done" => return handle_done(cwd, &args[1..]),
        "edit" => return handle_edit(cwd, &conf, &args[1..]),
        "set" => return handle_set(cwd, &args[1..]),
        "rename" => return handle_rename(cwd, &conf, &args[1..]),
        "fix" => return handle_fix(cwd, &args[1..], conf.priority.default),
        "check" => return handle_check(home, master, &conf, &args[1..]),
        "relocate" => return handle_relocate(home, cwd, master, &conf, &args[1..]),
        "delete-lists" => return commands::delete_lists::delete_saved_lists(master, home),
        _ => {}
    }

    let parsed = match parse_flags(base_flags(), args) {
        Ok(parsed) => parsed,
        Err(_) => {
            clikit::error!("Bad arguments");
            help::main_usage();
            process::exit(1);
        }
    };

    if flags_of(&parsed).is_empty() && value_flags_of(&parsed).is_empty() {
        clikit::error!("Bad arguments");
        help::main_usage();
        process::exit(1);
    }

    if has_help(&parsed) {
        help::print_help(help::HELP_MAIN);
    }

    Ok(())
}

fn base_flags() -> Flagset {
    Flagset {
        flags: Some(vec!["h", "help"]),
        value_flags: None,
        opt_flags: None,
    }
}

fn add_flags(mut flagset: Flagset, flags: &[&'static str]) -> Flagset {
    flagset
        .flags
        .get_or_insert_with(Vec::new)
        .extend_from_slice(flags);
    flagset
}

fn add_value_flags(mut flagset: Flagset, flags: &[&'static str]) -> Flagset {
    flagset
        .value_flags
        .get_or_insert_with(Vec::new)
        .extend_from_slice(flags);
    flagset
}

fn add_optional_flags(mut flagset: Flagset, flags: &[&'static str]) -> Flagset {
    flagset
        .opt_flags
        .get_or_insert_with(Vec::new)
        .extend_from_slice(flags);
    flagset
}

fn parse_flags(
    flagset: Flagset,
    args: &[String],
) -> Result<Arguments, clikit::flagger::FlaggerError> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    flagger::parse_args(flagset, Some(&args))
}

fn flags_of(arguments: &Arguments) -> &[String] {
    arguments.flags.as_deref().unwrap_or(&[])
}

fn value_flags_of(arguments: &Arguments) -> &[(String, String)] {
    arguments.value_flags.as_deref().unwrap_or(&[])
}

fn normal_of(arguments: &Arguments) -> &[String] {
    arguments.normal_str.as_deref().unwrap_or(&[])
}

fn has_help(arguments: &Arguments) -> bool {
    flags_of(arguments)
        .iter()
        .any(|flag| flag == "h" || flag == "help")
}

fn joined_normal(arguments: &Arguments) -> String {
    normal_of(arguments).join(" ")
}

fn parse_or_exit(flagset: Flagset, args: &[String], usage: &str) -> Arguments {
    match parse_flags(flagset, args) {
        Ok(parsed) => parsed,
        Err(_) => {
            clikit::error!("Bad Arguments");
            print!("{usage}");
            process::exit(1);
        }
    }
}

fn handle_init(cwd: &Path, master: &Connection, args: &[String]) -> Result<()> {
    let parsed = parse_or_exit(base_flags(), args, help::USAGE_INIT);
    if has_help(&parsed) {
        help::print_help(help::HELP_INIT);
        return Ok(());
    }

    commands::init::init_todo(master, cwd)
}

fn handle_add(cwd: &Path, master: &Connection, conf: &Config, args: &[String]) -> Result<()> {
    let flagset = add_value_flags(
        add_flags(base_flags(), &["e", "empty"]),
        &["f", "file", "l", "line", "p", "priority", "t", "tag"],
    );
    let flagset = add_optional_flags(flagset, &["auto-init"]);
    let parsed = parse_or_exit(flagset, args, help::USAGE_ADD);

    let mut add_conf = conf.add.clone();
    let mut no_ask_content = false;

    for flag in flags_of(&parsed) {
        match flag.as_str() {
            "h" | "help" => {
                help::print_help(help::HELP_ADD);
                return Ok(());
            }
            "e" | "empty" => no_ask_content = true,
            "auto-init" => add_conf.auto_init = true,
            _ => {}
        }
    }

    let mut data = commands::add::AddInfo {
        empty_content: no_ask_content,
        ..commands::add::AddInfo::default()
    };
    let mut tag = "NONE".to_string();
    let mut priority = conf.priority.default;

    for (flag, value) in value_flags_of(&parsed) {
        match flag.as_str() {
            "f" | "file" => {
                if Path::new(value).exists() {
                    data.file_path = value.clone();
                } else {
                    clikit::error!("Specified file not found");
                    process::exit(1);
                }
            }
            "l" | "line" => match value.parse::<i64>() {
                Ok(line_number) => data.file_line = line_number,
                Err(_) => {
                    clikit::error!("Invalid number for line number");
                    process::exit(1);
                }
            },
            "p" | "priority" => match value.parse::<i64>() {
                Ok(new_priority) => {
                    priority = new_priority;
                    add_conf.ask_priority = false;
                }
                Err(_) => {
                    clikit::error!("Priority value must be integer");
                    return Ok(());
                }
            },
            "auto-init" => match value.as_str() {
                "true" => add_conf.auto_init = true,
                "false" => add_conf.auto_init = false,
                _ => {
                    clikit::error!("Bad value for auto-init: {value}");
                    return Ok(());
                }
            },
            "t" | "tag" => {
                tag = value.clone();
                add_conf.ask_tags = false;
            }
            _ => {}
        }
    }

    data.priority = priority;
    data.tag = tag;
    data.empty_content = no_ask_content;

    let title = joined_normal(&parsed);
    commands::add::add_todo(master, cwd, &title, &add_conf, data, &conf.colors)
}

fn handle_list(
    home: &Path,
    cwd: &Path,
    master: &Connection,
    conf: &Config,
    args: &[String],
) -> Result<()> {
    let flagset = add_value_flags(
        add_flags(
            base_flags(),
            &["a", "all", "p", "pager", "j", "json", "d", "done"],
        ),
        &["t", "tag", "e", "except"],
    );
    let parsed = parse_or_exit(flagset, args, help::USAGE_LIST);

    let mut list_all = false;
    let mut pager = true;
    let mut json = false;
    let mut list_done = false;

    for flag in flags_of(&parsed) {
        match flag.as_str() {
            "d" | "done" => list_done = true,
            "a" | "all" => list_all = true,
            "p" | "pager" => pager = false,
            "j" | "json" => json = true,
            "h" | "help" => {
                help::print_help(help::HELP_LIST);
                return Ok(());
            }
            _ => {}
        }
    }

    let mut filter_by_tag = ListTag::All;
    let mut tag = String::new();
    for (flag, value) in value_flags_of(&parsed) {
        match flag.as_str() {
            "t" | "tag" => {
                filter_by_tag = ListTag::Only;
                tag = value.clone();
            }
            "e" | "except" => {
                filter_by_tag = ListTag::Except;
                tag = value.clone();
            }
            _ => {}
        }
    }

    commands::list::list_todo(
        master,
        home,
        cwd,
        conf,
        list_all,
        pager,
        filter_by_tag,
        &tag,
        json,
        list_done,
    )
}

fn handle_remove(cwd: &Path, master: &Connection, conf: &Config, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    let flagset = add_flags(base_flags(), &["a", "all", "t", "tag", "f", "file"]);
    let parsed = parse_or_exit(flagset, args, help::USAGE_RM);

    let mut remove_all = false;
    let mut remove_tag = false;

    for flag in flags_of(&parsed) {
        match flag.as_str() {
            "f" | "file" => {
                let title = joined_normal(&parsed);
                commands::set::set_filepath_to_entry(cwd, &title, "NO_FILE")?;
                commands::set::set_fileline_to_entry(cwd, &title, 1)?;
                return Ok(());
            }
            "a" | "all" => remove_all = true,
            "t" | "tag" => remove_tag = true,
            "h" | "help" => {
                help::print_help(help::HELP_RM);
                return Ok(());
            }
            _ => {}
        }
    }

    let title = joined_normal(&parsed);
    commands::rm::rm_todo(master, cwd, &title, remove_all, remove_tag, &conf.rm)
}

fn handle_done(cwd: &Path, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    let flagset = add_value_flags(
        add_flags(base_flags(), &["c", "clear", "u", "undo"]),
        &["t", "tag"],
    );
    let parsed = parse_or_exit(flagset, args, help::USAGE_DONE);
    // Goal 'done' value of the entry, declared as mut here since
    // --undone might set it to false.
    let mut wanted_value = true;

    for flag in flags_of(&parsed) {
        match flag.as_str() {
            "u" | "undone" => wanted_value = false,
            "c" | "clear" => {
                commands::done::clear_done_todos(cwd)?;
                return Ok(());
            }
            "h" | "help" => {
                help::print_help(help::HELP_DONE);
                return Ok(());
            }
            _ => {}
        }
    }

    for (flag, value) in value_flags_of(&parsed) {
        match flag.as_str() {
            "t" | "tag" => {
                commands::done::set_tag_as_done(cwd, value)?;
                return Ok(());
            }
            _ => {}
        }
    }

    let title = joined_normal(&parsed);
    commands::done::set_done_value(cwd, &title, wanted_value)
}

fn handle_edit(cwd: &Path, conf: &Config, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    let flagset = add_flags(base_flags(), &["k", "keep"]);
    let parsed = parse_or_exit(flagset, args, help::USAGE_EDIT);

    let mut edit_conf = conf.edit.clone();
    for flag in flags_of(&parsed) {
        match flag.as_str() {
            "k" | "keep" => edit_conf.keep_content = !edit_conf.keep_content,
            "h" | "help" => {
                help::print_help(help::HELP_EDIT);
                return Ok(());
            }
            _ => {
                clikit::error!("Bad Arguments");
                print!("{}", help::USAGE_EDIT);
                process::exit(1);
            }
        }
    }

    let title = joined_normal(&parsed);
    commands::edit::edit_todo(cwd, &title, &edit_conf, &conf.colors)
}

fn handle_set(cwd: &Path, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    let flagset = add_value_flags(
        base_flags(),
        &["f", "file", "l", "line", "p", "priority", "t", "tag"],
    );
    let parsed = parse_or_exit(flagset, args, help::USAGE_SET);

    if flags_of(&parsed).is_empty() && value_flags_of(&parsed).is_empty() {
        print!("{}", help::USAGE_SET);
        process::exit(1);
    }

    if has_help(&parsed) {
        help::print_help(help::HELP_SET);
        return Ok(());
    }

    let title = joined_normal(&parsed);
    for (flag, value) in value_flags_of(&parsed) {
        match flag.as_str() {
            "f" | "file" => {
                if Path::new(value).exists() || value == "NO_FILE" {
                    commands::set::set_filepath_to_entry(cwd, &title, value)?;
                } else {
                    clikit::error!("Specified file not found");
                    process::exit(1);
                }
            }
            "l" | "line" => match value.parse::<i64>() {
                Ok(line_number) => {
                    commands::set::set_fileline_to_entry(cwd, &title, line_number)?;
                }
                Err(_) => {
                    clikit::error!("Invalid number for line number");
                    process::exit(1);
                }
            },
            "p" | "priority" => match value.parse::<i64>() {
                Ok(new_priority) => {
                    commands::set::edit_priority(cwd, &title, new_priority)?;
                }
                Err(_) => {
                    clikit::error!("Invalid number for flag priority");
                    process::exit(1);
                }
            },
            "t" | "tag" => commands::set::set_tag_to_entry(cwd, &title, value)?,
            _ => {}
        }
    }

    Ok(())
}

fn handle_rename(cwd: &Path, conf: &Config, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    let parsed = parse_or_exit(base_flags(), args, help::USAGE_RENAME);
    if has_help(&parsed) {
        help::print_help(help::HELP_RENAME);
        return Ok(());
    }

    let title = joined_normal(&parsed);
    commands::rename::rename_todo(cwd, &title, &conf.colors)
}

fn handle_fix(cwd: &Path, args: &[String], default_priority: i64) -> Result<()> {
    if !db::old_db_exists(cwd) {
        clikit::error!("No old SQLite todo exists in current directory!");
        return Ok(());
    }

    let parsed = parse_or_exit(base_flags(), args, help::USAGE_FIX);
    if has_help(&parsed) {
        help::print_help(help::HELP_FIX);
        return Ok(());
    }

    commands::fix::fix_todo_table(cwd, default_priority)
}

fn handle_check(home: &Path, master: &Connection, conf: &Config, args: &[String]) -> Result<()> {
    let flagset = add_flags(
        base_flags(),
        &["no-confirm", "directories", "d", "verbose", "v"],
    );
    let parsed = parse_or_exit(flagset, args, help::USAGE_CHECK);

    let mut general = conf.general.clone();
    let mut check_directories = false;
    let mut verbose_check = false;

    for flag in flags_of(&parsed) {
        match flag.as_str() {
            "h" | "help" => {
                help::print_help(help::HELP_CHECK);
                return Ok(());
            }
            "no-confirm" => general.ask_rm_on_check = false,
            "directories" | "d" => check_directories = true,
            "verbose" | "v" => verbose_check = true,
            _ => {}
        }
    }

    commands::check::check_todos(
        master,
        home,
        general.ask_rm_on_check,
        check_directories,
        &general.checkdirs,
        verbose_check,
    )
}

fn handle_relocate(
    home: &Path,
    cwd: &Path,
    master: &Connection,
    conf: &Config,
    args: &[String],
) -> Result<()> {
    let parsed = parse_or_exit(base_flags(), args, help::USAGE_RELOCATE);
    if has_help(&parsed) {
        help::print_help(help::HELP_RELOCATE);
        return Ok(());
    }

    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    commands::relocate::relocate_todo(master, home, cwd, conf.general.ask_rm_on_check)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_helpers_build_a_validating_flagset() {
        let flagset = add_optional_flags(
            add_value_flags(add_flags(base_flags(), &["a"]), &["b"]),
            &["c"],
        );
        assert_eq!(flagset.flags.as_deref(), Some(&["h", "help", "a"][..]));
        assert_eq!(flagset.value_flags.as_deref(), Some(&["b"][..]));
        assert_eq!(flagset.opt_flags.as_deref(), Some(&["c"][..]));
    }

    #[test]
    fn normal_strings_join_with_single_spaces() {
        let parsed = parse_flags(base_flags(), &["one".to_string(), "two".to_string()]).unwrap();
        assert_eq!(joined_normal(&parsed), "one two");
    }
}
