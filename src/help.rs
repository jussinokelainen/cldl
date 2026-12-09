use crate::ui;

pub const MAIN_USAGE: &str =
    "Usage: cldl [-h | --help] <command> [<args>]\n    Use cldl --help to see available commands\n";

pub const HELP_MAIN: &str = r#"Help for cldl:
  Flags:
      --help, -h           | Show this message

  Available commands:
      list-commands        | list all available commands separated by newlines
      generate-configs     | Generate a config file with default values
      set                  | Set some values of todo entries, see cldl set --help
      init                 | Create new todo in current directory
      check                | Check all locations saved by the program whether
                           | the list actually exists.
      relocate             | Add todo missing from location list
      list, ls             | List all todo list entries
      add                  | Add new entry into todo list
      rm, remove, done     | Remove todo list entry or entire list
      edit                 | Edit an existing todo entry
      fix                  | Fixes the todo table, useful after breaking changes
      rename               | Change the title of a todo entry
      delete-lists         | delete all lists that have the locations saved.
                           | Use with caution.

  For more info about commands, use 'cldl <command> --help'

  Todo application that creates local per-directory todo-lists with sqlite
  List entry titles are case-insensitive when editing or removing them,
  so be careful naming them. Adding multiple entries with the same name
  might result to undefined behavior (maybe fixed later), and trying to
  remove one of them most likely removes all.

  If a panic error occurs, most likely something went wrong when interacting
  with the sqlite databases (although it is not the only way panics can occur)

  Configuration expects a file '~/.config/cldl/config.toml'."#;

pub const USAGE_ADD: &str = "Usage: cldl add [-h | --help] [--auto-init] [-t | --tag] [-p | --priority] <title>\n    Use 'cldl add --help' to see more\n";

pub const HELP_ADD: &str = r#"Help for cldl add:
    Available arguments:
        --help, -h     | Show this message
        --auto-init    | Automatically initialize a new todo when adding
                       | an entry and a list doesn't exist yet.
                       | Can be used without a value to set auto-init
                       | to true, or with a true/false to set the value
                       | (If used without giving the value, it must be after
                       | the title of the entry, otherwise the first word of
                       | the title is interpreted as the value)
        --priority, -p | Specify the priority that will be set for this entry
                       | regardless of default_priority, and it will not be
                       | asked later regardless of ask_priority
        --tag, -t      | Set the tag for a new entry
        --empty, -e    | Adds todo without asking for content
        --file, -f     | Specify the file connected to the entry
        --line, -l     | Specify the line in the file

    Use 'cldl add <title>' where <title> is what you want as a title for the
    new todo entry. Titles can be entered with spaces in them without having
    to use quotes

    Inputting content will be finished by inputting a newline,
    (most likely by pressing 'enter'), Errors may otherwise occur.
    Content can be empty by inputting nothing, or using the --empty argument.

    Config option 'auto_init' Determines whether a new local database is
    created automatically or asked before doing it"#;

pub const USAGE_CHECK: &str =
    "Usage: cldl check [-h | --help] [--no-confirm]\n    Use 'cldl check --help' to see more\n";

pub const HELP_CHECK: &str = r#"Help for cldl check:
    Available arguments:
        --help, -h        | Show this message
        --no-confirm      | Don't ask for confirmation before deleting
                          | local databases, regardless of what configs have
        --directories, -d | check directories that are defined in configs for
                          | hidden lists
        --verbose, -v     | make checks more verbose

    Checks all the saved locations of local todo lists and looks for locations
    that do not have the corresponding list files, and asks to delete them"#;

pub const USAGE_EDIT: &str = "Usage: cldl edit [-h | --help] [-k | --keep] <title>\n    Use 'cldl edit --help' to see more\n";

pub const HELP_EDIT: &str = r#"Help for cldl edit:
    Available arguments:
        --help, -h  | Show this message
        --keep, -k  | Toggles the behavior of keeping on edit

    Edit an existing todo list entry with a given title. Can be configured
    to either keep the existing content or override it by default

    Same text inputting rules apply for editing as adding a new entry,
    Check 'cldl add --help'."#;

pub const USAGE_FIX: &str =
    "Usage: cldl fix [-h | --help]\n    Use 'cldl fix --help' to see more\n";

pub const HELP_FIX: &str = r#"Help for cldl fix:
    Available arguments:
        --help, -h   | Show this message

    This command will be useful after making breaking
    changes to the program and its databases. It checks
    whether a local todo list has all the required columns,
    and adds them if they don't exist."#;

pub const USAGE_INIT: &str =
    "Default usage: cldl init [-h | --help]\n    Use 'cldl init --help' to see more\n";

pub const HELP_INIT: &str = r#"Help for cldl init:
    Available arguments:
        --help, -h  | Show this message

    Initialize a local todo list in current directory
    Might be a useless command, since initialization can also
    be done when adding an entry"#;

pub const USAGE_LIST: &str = "Usage: cldl list [-h | --help] [-a | --all] [-p | --pager]\n    Use 'cldl list --help' to see more\n";

pub const HELP_LIST: &str = r#"Help for cldl list:
    Available arguments:
        --help, -h   | Show this message
        --all, -a    | List all locations with todo's
        --pager, -p  | Toggle pagering behavior, by default normal lists
                     | get pagered, location lists don't
        --tag, -t    | Only list entries with a certain tag
        --except, -e | Only list entries without a certain tag
        --json, -j   | List the todo content as raw json
        --done, -d   | List done todo entries instead of undone ones

    Show content in a local todo list, or alternatively with '--all'
    show all locations with todo lists"#;

pub const USAGE_RELOCATE: &str =
    "Default usage: cldl relocate [-h | --help]\n    Use 'cldl relocate --help' to see more\n";

pub const HELP_RELOCATE: &str = r#"Help for cldl relocate:
    Available arguments:
        --help, -h  | Show this message

    If a cldl list exists in current location but
    it isn't present in the location list, adds
    it and checks the location list for non-existent
    locations.

    Useful when renaming directories etc."#;

pub const USAGE_RENAME: &str =
    "Usage: cldl rename [-h | --help] <title>\n    Use 'cldl fix --help' to see more\n";

pub const HELP_RENAME: &str = r#"Help for cldl rename:
    Available arguments:
        --help, -h   | Show this message

    This command is used to change the title
    of and existing todo entry."#;

pub const USAGE_RM: &str =
    "Usage: cldl rm [-h | --help] [-a | --all] <title>\n    Use 'cldl rm --help' to see more\n";

pub const HELP_RM: &str = r#"Help for cldl rm:
    Available arguments:
        --help, -h  | Show help for cldl rm
        --all, -a   | Fully remove cldl list from current directory
        --tag, -t   | Remove the tag from an entry. If used together with
                    | --all, clears all tags in current list
        --file, -f  | Clear the file set for an entry

    Use 'cldl rm <title>' where <title> is the title
    for the list entry to be deleted."#;

pub const USAGE_DONE: &str = "Usage: cldl done [-h | --help] [-c | --clear] <title>\n    Use 'cldl done --help' to see more\n";

pub const HELP_DONE: &str = r#"Help for cldl done:
    Available arguments:
        --help, -h   | Show help for cldl rm
        --clear, -c  | Clears all done todos from the json file.
        --undone, -u | Sets the todo entry as undone

    Use 'cldl done <title>' where <title> is the title
    for the list entry to be set as done. When using the --clear
    flag no title is required, and giving one does nothing."#;

pub const USAGE_SET: &str = "Usage: cldl set [-h | --help] [-p | --priority] <title>\n    Use 'cldl set --help' to see more\n";

pub const HELP_SET: &str = r#"Help for cldl set:
    Available arguments:
        --help, -h     | Show this message
        --priority, -p | Set the priority of an entry
        --tag, -t      | Set the tag of an entry
        --file, -f     | Set the file of an entry
        --line, -l     | Set the file's line number of an entry

    Set various things in already existing entries should be simple"#;

pub fn main_usage() {
    print!("{MAIN_USAGE}");
}

pub fn print_help(message: &str) {
    ui::print_help_msg(message);
}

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
        "rm",
        "set",
    ] {
        println!("{command}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_usage_mentions_the_help_flag() {
        assert!(MAIN_USAGE.contains("cldl [-h | --help] <command>"));
    }

    #[test]
    fn main_help_lists_every_command() {
        for command in [
            "list-commands",
            "generate-configs",
            "set",
            "init",
            "check",
            "relocate",
            "list, ls",
            "add",
            "rm, remove, done",
            "edit",
            "fix",
            "rename",
            "delete-lists",
        ] {
            assert!(HELP_MAIN.contains(command), "missing {command}");
        }
    }

    #[test]
    fn command_usage_strings_are_not_empty() {
        for usage in [
            USAGE_ADD,
            USAGE_CHECK,
            USAGE_EDIT,
            USAGE_FIX,
            USAGE_INIT,
            USAGE_LIST,
            USAGE_RELOCATE,
            USAGE_RENAME,
            USAGE_RM,
            USAGE_SET,
        ] {
            assert!(usage.starts_with("Usage: cldl") || usage.starts_with("Default usage: cldl"));
        }
    }
}
