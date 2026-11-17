use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

struct TestEnvironment {
    home: TempDir,
    work: TempDir,
}

impl TestEnvironment {
    fn new() -> Self {
        Self {
            home: tempfile::tempdir().unwrap(),
            work: tempfile::tempdir().unwrap(),
        }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cldl"));
        command
            .args(args)
            .current_dir(self.work.path())
            .env("HOME", self.home.path())
            .env("TZ", "UTC");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn run_with_stdin(&self, args: &[&str], input: &str) -> Output {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn master_locations(&self) -> Vec<String> {
        let path = self.home.path().join(".local/share/cldl/.cldl.db");
        let connection = rusqlite::Connection::open(path).unwrap();
        let mut statement = connection
            .prepare("SELECT location FROM locations;")
            .unwrap();
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap();
        rows.map(Result::unwrap).collect()
    }

    fn local_db(&self) -> std::path::PathBuf {
        self.work.path().join(".cldl.json")
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "command failed\nstdout: {}\nstderr: {}",
        stdout(output),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_contains(output: &Output, expected: &str) {
    assert!(
        stdout(output).contains(expected),
        "expected {expected:?} in output:\n{}",
        stdout(output)
    );
}

#[test]
fn no_arguments_prints_usage() {
    let environment = TestEnvironment::new();
    let output = environment.run(&[]);
    assert_success(&output);
    assert_contains(&output, "Usage: cldl [-h | --help] <command> [<args>]");
}

#[test]
fn main_help_lists_commands() {
    let environment = TestEnvironment::new();
    let output = environment.run(&["--help"]);
    assert_success(&output);
    assert_contains(&output, "Help for cldl:");
    assert_contains(&output, "list-commands");
}

#[test]
fn list_commands_outputs_one_command_per_line() {
    let environment = TestEnvironment::new();
    let output = environment.run(&["list-commands"]);
    assert_success(&output);
    let output = stdout(&output);
    let lines: Vec<&str> = output
        .lines()
        .filter(|line| !line.starts_with('['))
        .collect();
    assert!(lines.contains(&"add"));
    assert!(lines.contains(&"rename"));
    assert!(lines.contains(&"list"));
    assert_eq!(lines.len(), 14);
}

#[test]
fn unknown_commands_and_flags_are_rejected() {
    let environment = TestEnvironment::new();

    let output = environment.run(&["not-a-command"]);
    assert_eq!(output.status.code(), Some(1));
    assert_contains(&output, "Bad arguments");

    let output = environment.run(&["list", "--not-a-flag"]);
    assert_eq!(output.status.code(), Some(1));
    assert_contains(&output, "Bad Arguments");
    assert_contains(&output, "Usage: cldl list");
}

#[test]
fn init_creates_local_and_master_databases() {
    let environment = TestEnvironment::new();

    let output = environment.run(&["init"]);
    assert_success(&output);
    assert_contains(&output, "New todo created!");
    assert!(environment.local_db().exists());
    assert!(
        environment
            .home
            .path()
            .join(".local/share/cldl/.cldl.db")
            .exists()
    );
    assert_eq!(environment.master_locations().len(), 1);

    let output = environment.run(&["init"]);
    assert_success(&output);
    assert_contains(&output, "Todo already exists in current directory!");
}

#[test]
fn add_list_and_duplicate_detection_work() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));

    let output = environment.run(&["add", "--empty", "first", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Successfully added new todo first entry");

    let output = environment.run(&["add", "--empty", "second", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Successfully added new todo second entry");

    let output = environment.run(&["list", "-p"]);
    assert_success(&output);
    assert_contains(&output, "first entry");
    assert_contains(&output, "second entry");
    assert_contains(&output, "Priority: 0");

    let output = environment.run(&["add", "--empty", "first", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Please select a unique title.");
}

#[test]
fn add_accepts_priority_tag_file_and_line() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));

    let source = environment.work.path().join("source.rs");
    std::fs::write(&source, "fn main() {}\n").unwrap();

    let output = environment.run(&[
        "add",
        "--empty",
        "--priority",
        "8",
        "--tag",
        "work",
        "--file",
        source.to_str().unwrap(),
        "--line",
        "1",
        "tagged",
        "entry",
    ]);
    assert_success(&output);
    assert_contains(&output, "Successfully added new todo tagged entry");
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        "// CLDL-ENTRY: title: tagged entry, priority: 8, tag: work\nfn main() {}\n"
    );

    let output = environment.run(&["list", "--tag", "work"]);
    assert_success(&output);
    assert_contains(&output, "tagged entry");
    assert_contains(&output, "Tag: work");
    assert_contains(&output, "Priority: 8");
    assert_contains(&output, "source.rs:1");
}

#[test]
fn list_filters_by_tag() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    assert_success(&environment.run(&["add", "--empty", "first"]));
    assert_success(&environment.run(&["add", "--empty", "second"]));
    assert_success(&environment.run(&["add", "--empty", "--tag", "work", "third"]));

    let output = environment.run(&["list", "--tag", "work"]);
    assert_success(&output);
    assert_contains(&output, "third");
    assert!(!stdout(&output).contains("first"));
    assert!(!stdout(&output).contains("second"));

    let output = environment.run(&["list", "-p", "--except", "work"]);
    assert_success(&output);
    assert_contains(&output, "first");
    assert_contains(&output, "second");
    assert!(!stdout(&output).contains("third"));
}

#[test]
fn set_updates_entry_fields() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    assert_success(&environment.run(&["add", "--empty", "my", "entry"]));

    let output = environment.run(&["set", "-p", "9", "my", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Setting priority of my entry to 9");

    let output = environment.run(&["set", "-t", "home", "my", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Setting tag of my entry to home");

    let output = environment.run(&["set", "-l", "42", "my", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Setting line number of my entry to 42");

    let output = environment.run(&["set", "-f", "NO_FILE", "my", "entry"]);
    assert_success(&output);
    assert_contains(&output, "Setting filepath of my entry to NO_FILE");

    let output = environment.run(&["list"]);
    assert_success(&output);
    assert_contains(&output, "Priority: 9");
    assert_contains(&output, "Tag: home");
    assert_contains(&output, "Created:");
}

#[test]
fn set_rejects_invalid_values() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    assert_success(&environment.run(&["add", "--empty", "entry"]));

    let output = environment.run(&["set", "-p", "nope", "entry"]);
    assert_eq!(output.status.code(), Some(1));
    assert_contains(&output, "Invalid number for flag priority");

    let output = environment.run(&["set", "-f", "/does/not/exist", "entry"]);
    assert_eq!(output.status.code(), Some(1));
    assert_contains(&output, "Specified file not found");
}

#[test]
fn edit_and_rename_read_replacement_text_from_stdin() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    assert_success(&environment.run(&["add", "--empty", "old", "title"]));

    let output = environment.run_with_stdin(&["edit", "old", "title"], "new content\n");
    assert_success(&output);
    assert_contains(&output, "Successfully changed content for old title");

    let output = environment.run(&["list"]);
    assert_success(&output);
    assert_contains(&output, "new content");

    let output = environment.run_with_stdin(&["rename", "old", "title"], "new title\n");
    assert_success(&output);
    assert_contains(&output, "Successfully changed title old title to new title");

    let output = environment.run(&["list"]);
    assert_success(&output);
    assert_contains(&output, "new title");
}

#[test]
fn remove_done_alias_and_remove_all_work() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    assert_success(&environment.run(&["add", "--empty", "first"]));
    assert_success(&environment.run(&["add", "--empty", "second"]));

    let output = environment.run(&["done", "first"]);
    assert_success(&output);
    assert_contains(&output, "Succesfully removed entry first");

    let output = environment.run(&["remove", "second"]);
    assert_success(&output);
    assert_contains(&output, "Succesfully removed entry second");

    let output = environment.run_with_stdin(&["rm", "--all"], "y\n");
    assert_success(&output);
    assert_contains(&output, "Succesfully removed local database!");
    assert!(!environment.local_db().exists());
    assert!(environment.master_locations().is_empty());
}

#[test]
fn clearing_tags_works_for_a_single_entry_and_the_whole_list() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    assert_success(&environment.run(&["add", "--empty", "--tag", "one", "first"]));
    assert_success(&environment.run(&["add", "--empty", "--tag", "two", "second"]));

    let output = environment.run(&["rm", "--tag", "first"]);
    assert_success(&output);
    assert_contains(&output, "Setting tag of first to NONE");

    let output = environment.run(&["rm", "--all", "--tag"]);
    assert_success(&output);
    assert_contains(&output, "Clearing all tags in current todo list");

    let output = environment.run(&["list", "-p"]);
    assert_success(&output);
    assert!(!stdout(&output).contains("Tag:"));
}

#[test]
fn check_removes_missing_locations() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));
    std::fs::remove_file(environment.local_db()).unwrap();

    let output = environment.run(&["check", "--no-confirm"]);
    assert_success(&output);
    assert_contains(&output, "Checking successful");
    assert!(environment.master_locations().is_empty());

    let output = environment.run(&["list", "--all"]);
    assert_success(&output);
    assert_contains(&output, "No list locations saved");
}

#[test]
fn relocate_adds_the_current_directory_to_the_location_list() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));

    let master_path = environment.home.path().join(".local/share/cldl/.cldl.db");
    let connection = rusqlite::Connection::open(&master_path).unwrap();
    connection.execute("DELETE FROM locations;", []).unwrap();
    drop(connection);

    let output = environment.run(&["relocate"]);
    assert_success(&output);
    assert_contains(&output, "Adding local todo to location list");
    assert_eq!(environment.master_locations().len(), 1);

    let output = environment.run(&["list", "--all"]);
    assert_success(&output);
    assert_contains(&output, "All todo list locations");
}

#[test]
fn check_directories_finds_and_adds_hidden_lists() {
    let environment = TestEnvironment::new();
    let hidden_directory = environment.work.path().join("nested/project");
    std::fs::create_dir_all(&hidden_directory).unwrap();
    let hidden_db = hidden_directory.join(".cldl.json");
    std::fs::write(&hidden_db, "").unwrap();

    let config_directory = environment.home.path().join(".config/cldl");
    std::fs::create_dir_all(&config_directory).unwrap();
    std::fs::write(
        config_directory.join("config.toml"),
        format!(
            "[general]\ncheckdirs = [\"{}\"]\n",
            environment.work.path().display()
        ),
    )
    .unwrap();

    let output = environment.run(&["check", "--directories", "--verbose"]);
    assert_success(&output);
    assert_contains(&output, "Checking for hidden cldl lists");
    assert_contains(&output, "was not in saved locations, adding...");
    assert_contains(&output, "Checks done.");
    assert_eq!(environment.master_locations().len(), 1);

    let output = environment.run(&["check", "-d", "-v"]);
    assert_success(&output);
    assert_contains(&output, "is already in saved locations");
}

#[test]
fn add_can_auto_initialize_a_list() {
    let environment = TestEnvironment::new();

    let output = environment.run(&["add", "--auto-init", "--empty", "created", "automatically"]);
    assert_success(&output);
    assert_contains(&output, "New todo created!");
    assert_contains(&output, "Successfully added new todo created automatically");
    assert!(environment.local_db().exists());
}

#[test]
fn add_reads_content_priority_and_tags_from_stdin() {
    let environment = TestEnvironment::new();
    assert_success(&environment.run(&["init"]));

    let config_directory = environment.home.path().join(".config/cldl");
    std::fs::create_dir_all(&config_directory).unwrap();
    std::fs::write(
        config_directory.join("config.toml"),
        "[add]\nask_priority = true\nask_tags = true\n",
    )
    .unwrap();

    let output =
        environment.run_with_stdin(&["add", "interactive", "entry"], "my content\n7\ncustom\n");
    assert_success(&output);
    assert_contains(&output, "Successfully added new todo interactive entry");

    let output = environment.run(&["list"]);
    assert_success(&output);
    assert_contains(&output, "my content");
    assert_contains(&output, "Priority: 7");
    assert_contains(&output, "Tag: custom");
}

#[test]
fn generate_configs_reports_a_missing_default_file() {
    let environment = TestEnvironment::new();
    // The test environment has no package-installed default config.
    if Path::new("/usr/share/cldl/default_config.toml").exists()
        || Path::new("/opt/homebrew/share/cldl/default_config.toml").exists()
    {
        return;
    }

    let output = environment.run(&["generate-configs"]);
    assert_eq!(output.status.code(), Some(1));
    assert_contains(&output, "Default config file not found.");
}
