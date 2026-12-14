use clikit::FlagParse;
use color_eyre::Result;
use rusqlite::Connection;
use std::path::Path;
use std::process;

use crate::commands;
use crate::config::{Config, RmConf};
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

/// This function chooses the main logic of the whole program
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
        "done" => return handle_done(cwd, &args[1..], &conf.rm),
        "edit" => return handle_edit(cwd, &conf, &args[1..]),
        "set" => return handle_set(cwd, &args[1..]),
        "rename" => return handle_rename(cwd, &conf, &args[1..]),
        "fix" => return handle_fix(cwd, &args[1..], conf.priority.default),
        "check" => return handle_check(home, master, &conf, &args[1..]),
        "relocate" => return handle_relocate(home, cwd, master, &conf, &args[1..]),
        "delete-lists" => return commands::delete_lists::delete_saved_lists(master, home),
        _ => {}
    }

    #[derive(FlagParse, Debug)]
    struct Flags {
        #[flag(short = 'h', long = "help")]
        help: bool,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_MAIN);
    if parsed.help {
        help::print_help(help::HELP_MAIN);
    }

    Ok(())
}

/// Function to parse flags from a struct that derives FlagParse
///
/// # Examples:
///
/// ```
/// # use cldl::help;
/// # use cldl::app::parse_flags;
/// # use clikit::FlagParse;
/// #[derive(FlagParse, Debug)]
/// struct Flags {
///     #[flag(short = 'h', long = "help")]
///     help: bool,
///
///     #[flag(short = 'c', long = "color")]
///     color: Option<String>,
/// }
///
/// let parsed = parse_flags::<Flags>(
///     &["--help".to_string(), "--color=always".to_string()],
///     help::USAGE_INIT,
/// );
///
/// assert!(parsed.help);
/// assert_eq!(parsed.color, Some("always".to_string()));
/// ```
pub fn parse_flags<T: FlagParse>(args: &[String], usage: &str) -> T {
    T::parse_from(&args.iter().map(String::as_str).collect::<Vec<_>>()).unwrap_or_else(|e| {
        clikit::error!("{e}");
        help::print_help(usage);
        std::process::exit(1)
    })
}

fn has_protected_tag(cwd: &Path, title: &str, conf: &RmConf) -> bool {
    let path = json::local_json_path(cwd);
    if let Ok(some_tag) = json::get_tag(&path, title)
        && let Some(tag) = some_tag
    {
        let found = conf.protected_tags.iter().find(|t| t.to_string() == tag);
        if found.is_some() {
            return true;
        }
    }
    false
}

fn handle_init(cwd: &Path, master: &Connection, args: &[String]) -> Result<()> {
    #[derive(FlagParse, Debug)]
    struct Flags {
        #[flag(short = 'h', long = "help")]
        help: bool,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_INIT);
    if parsed.help {
        help::print_help(help::HELP_INIT);
        return Ok(());
    }

    commands::init::init_todo(master, cwd)
}

fn handle_add(cwd: &Path, master: &Connection, conf: &Config, args: &[String]) -> Result<()> {
    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,
        #[flag(short = 'e', long = "empty")]
        empty: bool,

        // Value flags
        #[flag(short = 'f', long = "file")]
        file: Option<String>,
        #[flag(short = 'l', long = "line")]
        line: Option<String>,
        #[flag(short = 'p', long = "priority")]
        priority: Option<String>,
        #[flag(short = 't', long = "tag")]
        tag: Option<String>,

        // Optional value flags
        #[flag(long = "auto-init", optional_value)]
        auto_init: Option<Option<String>>,

        // Positional arguments
        #[positional]
        normal_str: Vec<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_ADD);
    if parsed.help {
        help::print_help(help::HELP_ADD);
        return Ok(());
    }

    let mut add_conf = conf.add.clone();
    add_conf.ask_tags = parsed.tag.is_none();

    let mut data = commands::add::AddInfo {
        empty_content: parsed.empty,
        tag: parsed.tag,
        ..commands::add::AddInfo::default()
    };

    if let Some(file) = parsed.file {
        if Path::new(&file).exists() {
            data.file_path = Some(file);
        } else {
            clikit::error!("Specified file not found");
            process::exit(1);
        }
    }
    if let Some(line) = parsed.line {
        match line.parse::<i64>() {
            Ok(num) => data.file_line = Some(num),
            Err(_) => {
                clikit::error!("Invalid number for line number");
                process::exit(1);
            }
        }
    }
    let mut priority = conf.priority.default;
    if let Some(prio) = parsed.priority {
        match prio.parse::<i64>() {
            Ok(new_priority) => {
                priority = new_priority;
                add_conf.ask_priority = false;
            }
            Err(_) => {
                clikit::error!("Priority value must be integer");
                return Ok(());
            }
        }
    }
    data.priority = priority;

    if let Some(init) = parsed.auto_init {
        match init {
            Some(value) => match value.as_str() {
                "true" => add_conf.auto_init = true,
                "false" => add_conf.auto_init = false,
                _ => {
                    clikit::error!("Bad value for auto-init: {value}");
                    return Ok(());
                }
            },
            None => add_conf.auto_init = true,
        }
    }

    let title = parsed.normal_str.join(" ");
    commands::add::add_todo(master, cwd, &title, &add_conf, data, &conf.colors)
}

fn handle_list(
    home: &Path,
    cwd: &Path,
    master: &Connection,
    conf: &Config,
    args: &[String],
) -> Result<()> {
    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,
        #[flag(short = 'a', long = "all")]
        all: bool,
        #[flag(short = 'p', long = "pager")]
        pager: bool,
        #[flag(short = 'j', long = "json")]
        json: bool,
        #[flag(short = 'd', long = "done")]
        done: bool,

        // Value flags
        #[flag(short = 't', long = "tag")]
        tag_only: Option<String>,
        #[flag(short = 'e', long = "except")]
        tag_except: Option<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_LIST);
    if parsed.help {
        help::print_help(help::HELP_LIST);
        return Ok(());
    }

    if parsed.all {
        // Default pager behavior is the opposite for location lists.
        commands::list::list_locations(home, master, &conf.colors, parsed.pager)?;
        return Ok(());
    }

    let mut filter_by_tag = ListTag::All;
    let mut tag = String::new();
    if let Some(except) = parsed.tag_except {
        filter_by_tag = ListTag::Except;
        tag = except;
    }
    if let Some(only) = parsed.tag_only {
        filter_by_tag = ListTag::Only;
        tag = only;
    }

    let opts = commands::list::ListConf {
        pager: !parsed.pager,
        filter: filter_by_tag,
        tag,
        json: parsed.json,
        list_done: parsed.done,
    };
    commands::list::list_todo(master, cwd, conf, &opts)
}

fn handle_remove(cwd: &Path, master: &Connection, conf: &Config, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,
        #[flag(short = 'a', long = "all")]
        all: bool,
        #[flag(short = 't', long = "tag")]
        tag: bool,
        #[flag(short = 'f', long = "file")]
        file: bool,

        // Positional arguments
        #[positional]
        normal_str: Vec<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_RM);
    if parsed.help {
        help::print_help(help::HELP_RM);
        return Ok(());
    }

    let mut op_done = false;
    let title = parsed.normal_str.join(" ");

    if parsed.tag {
        commands::rm::remove_tag_from(cwd, &title, parsed.all)?;
        op_done = true
    }
    if parsed.file {
        commands::rm::remove_file_from(cwd, &title, parsed.all)?;
        op_done = true;
    }

    // Only remove the todo if an operation wasn't already done
    if !op_done {
        if has_protected_tag(cwd, &title, &conf.rm) {
            clikit::warn!("Tried to remove entry with protected tag!")
        } else {
            commands::rm::rm_todo(master, cwd, &title, parsed.all, &conf.rm)?;
        }
        Ok(())
    } else {
        Ok(())
    }
}

fn handle_done(cwd: &Path, args: &[String], conf: &RmConf) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }
    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,
        #[flag(short = 'c', long = "clear")]
        clear: bool,
        #[flag(short = 'u', long = "undo")]
        undo: bool,
        #[flag(short = 't', long = "tag")]
        tag: Option<String>,

        // Positional arguments
        #[positional]
        normal_str: Vec<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_DONE);
    if parsed.help {
        help::print_help(help::HELP_DONE);
        return Ok(());
    }

    if parsed.clear {
        commands::done::clear_done_todos(cwd)?;
        return Ok(());
    }
    if let Some(tag) = parsed.tag {
        commands::done::set_tag_as_done(cwd, &tag)?;
        return Ok(());
    }

    let title = parsed.normal_str.join(" ");
    if has_protected_tag(cwd, &title, conf) {
        clikit::info!("Tried to set entry with protected tag as done")
    } else {
        commands::done::set_done_value(cwd, &title, !parsed.undo)?;
    }
    Ok(())
}

fn handle_edit(cwd: &Path, conf: &Config, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }
    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,
        #[flag(short = 'k', long = "keep")]
        keep: bool,
        #[flag(short = 'e', long = "empty")]
        empty: bool,

        // Positional arguments
        #[positional]
        normal_str: Vec<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_EDIT);
    if parsed.help {
        help::print_help(help::HELP_EDIT);
        return Ok(());
    }

    let mut edit_conf = conf.edit.clone();
    if parsed.keep {
        edit_conf.keep_content = !edit_conf.keep_content;
    }

    let title = parsed.normal_str.join(" ");
    commands::edit::edit_todo(cwd, &title, &edit_conf, &conf.colors, parsed.empty)
}

fn handle_set(cwd: &Path, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,

        // Value flags
        #[flag(short = 'f', long = "file")]
        file: Option<String>,
        #[flag(short = 'l', long = "line")]
        line: Option<String>,
        #[flag(short = 'p', long = "priority")]
        priority: Option<String>,
        #[flag(short = 't', long = "tag")]
        tag: Option<String>,

        // Positional arguments
        #[positional]
        normal_str: Vec<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_SET);
    if parsed.help {
        help::print_help(help::HELP_SET);
        return Ok(());
    }

    let mut op_done = false;
    let title = parsed.normal_str.join(" ");

    if let Some(file) = parsed.file {
        op_done = true;
        if Path::new(&file).exists() {
            commands::set::set_filepath_to_entry(cwd, &title, Some(file))?;
        } else {
            clikit::error!("Specified file not found");
            process::exit(1);
        }
    }

    if let Some(line) = parsed.line {
        op_done = true;
        match line.parse::<i64>() {
            Ok(line_number) => {
                commands::set::set_fileline_to_entry(cwd, &title, Some(line_number))?;
            }
            Err(_) => {
                clikit::error!("Invalid number for line number");
                process::exit(1);
            }
        }
    }

    if let Some(priority) = parsed.priority {
        op_done = true;
        match priority.parse::<i64>() {
            Ok(new_priority) => {
                commands::set::edit_priority(cwd, &title, new_priority)?;
            }
            Err(_) => {
                clikit::error!("Invalid number for flag priority");
                process::exit(1);
            }
        }
    }
    if let Some(tag) = parsed.tag {
        op_done = true;
        commands::set::set_tag_to_entry(cwd, &title, Some(tag))?;
    }

    // If none of the above were executed, print usage
    if !op_done {
        print!("{}", help::USAGE_SET);
        process::exit(1);
    }

    Ok(())
}

fn handle_rename(cwd: &Path, conf: &Config, args: &[String]) -> Result<()> {
    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,

        // Positional arguments
        #[positional]
        normal_str: Vec<String>,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_RENAME);
    if parsed.help {
        help::print_help(help::HELP_RENAME);
        return Ok(());
    }

    let title = parsed.normal_str.join(" ");
    commands::rename::rename_todo(cwd, &title, &conf.colors)
}

fn handle_fix(cwd: &Path, args: &[String], default_priority: i64) -> Result<()> {
    if !db::old_db_exists(cwd) {
        clikit::error!("No old SQLite todo exists in current directory!");
        return Ok(());
    }

    #[derive(FlagParse, Debug)]
    struct Flags {
        #[flag(short = 'h', long = "help")]
        help: bool,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_FIX);
    if parsed.help {
        help::print_help(help::HELP_FIX);
        return Ok(());
    }

    commands::fix::fix_todo_table(cwd, default_priority)
}

fn handle_check(home: &Path, master: &Connection, conf: &Config, args: &[String]) -> Result<()> {
    #[derive(FlagParse, Debug)]
    struct Flags {
        // Boolean flags
        #[flag(short = 'h', long = "help")]
        help: bool,
        #[flag(long = "no-confirm")]
        no_confirm: bool,
        #[flag(short = "d", long = "directories")]
        directories: bool,
        #[flag(short = "v", long = "verbose")]
        verbose: bool,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_CHECK);
    if parsed.help {
        help::print_help(help::HELP_CHECK);
        return Ok(());
    }

    let mut general = conf.general.clone();

    // Only change the value if the flag was given,
    // otherwise use the config option
    if parsed.no_confirm {
        general.ask_rm_on_check = false
    }

    commands::check::check_todos(
        master,
        home,
        general.ask_rm_on_check,
        parsed.directories,
        &general.checkdirs,
        parsed.verbose,
    )
}

fn handle_relocate(
    home: &Path,
    cwd: &Path,
    master: &Connection,
    conf: &Config,
    args: &[String],
) -> Result<()> {
    #[derive(FlagParse, Debug)]
    struct Flags {
        #[flag(short = 'h', long = "help")]
        help: bool,
    }

    let parsed = parse_flags::<Flags>(args, help::USAGE_RELOCATE);
    if parsed.help {
        help::print_help(help::HELP_RELOCATE);
        return Ok(());
    }

    if !json::todo_exists(cwd) {
        clikit::error!("No todo exists in current directory!");
        return Ok(());
    }

    commands::relocate::relocate_todo(master, home, cwd, conf.general.ask_rm_on_check)
}
