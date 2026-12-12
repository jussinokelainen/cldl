use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// Get the user's home directory the same way the Go implementation does on
/// Unix: through `$HOME`.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
}

/// Read one line from stdin. Unlike `std::io::stdin().read_line`, reaching EOF
/// without any data is treated as an error, matching the Go implementation's
/// `bufio.Reader.ReadString` behavior.
pub fn read_line() -> io::Result<String> {
    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line)?;
    if bytes == 0 {
        Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            "unexpected end of input",
        ))
    } else {
        Ok(line)
    }
}

/// Port of `github.com/mitchellh/go-wordwrap.WrapString`.
///
/// The original wraps at whitespace only, counts runes rather than bytes, and
/// treats non-breaking spaces as normal characters.
#[allow(unused_assignments)]
pub fn wordwrap(input: &str, limit: usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut current = 0usize;
    let mut word_buf = String::new();
    let mut space_buf = String::new();
    let mut word_len = 0usize;
    let mut space_len = 0usize;

    for ch in input.chars() {
        if ch == '\n' {
            if word_buf.is_empty() {
                if current + space_len > limit {
                    current = 0;
                } else {
                    current += space_len;
                    out.push_str(&space_buf);
                }
                space_buf.clear();
                space_len = 0;
            } else {
                current += space_len + word_len;
                out.push_str(&space_buf);
                space_buf.clear();
                space_len = 0;
                out.push_str(&word_buf);
                word_buf.clear();
                word_len = 0;
            }
            out.push('\n');
            current = 0;
        } else if ch.is_whitespace() && ch != '\u{a0}' {
            if space_buf.is_empty() || !word_buf.is_empty() {
                current += space_len + word_len;
                out.push_str(&space_buf);
                space_buf.clear();
                space_len = 0;
                out.push_str(&word_buf);
                word_buf.clear();
                word_len = 0;
            }

            space_buf.push(ch);
            space_len += 1;
        } else {
            word_buf.push(ch);
            word_len += 1;

            if current + word_len + space_len > limit && word_len < limit {
                out.push('\n');
                current = 0;
                space_buf.clear();
                space_len = 0;
            }
        }
    }

    if word_buf.is_empty() {
        if current + space_len <= limit {
            out.push_str(&space_buf);
        }
    } else {
        out.push_str(&space_buf);
        out.push_str(&word_buf);
    }

    out
}

/// File extension lookup matching Go's `filepath.Ext` on Unix.
///
/// Go also treats a leading dot as part of the extension, so `.bashrc` returns
/// `.bashrc`, unlike `std::path::Path::extension`.
pub fn go_filepath_ext(path: &Option<String>) -> String {
    let Some(path) = path else {
        return String::new();
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(index) => name[index..].to_string(),
        None => String::new(),
    }
}

/// Return the line-comment prefix used for a file extension.
pub fn line_comment_for_ext(extension: &str) -> &'static str {
    match extension {
        ".go" | ".c" | ".cpp" | ".h" | ".hpp" | ".rs" | ".js" | ".ts" | ".java" | ".kt"
        | ".swift" => "//",
        ".py" | ".sh" | ".bash" | ".zsh" | ".yaml" | ".yml" | ".toml" | ".rb" => "#",
        ".lua" | ".sql" => "--",
        ".tex" => "%",
        ".vim" => "\"",
        _ => "#",
    }
}

/// Insert a line into a text file. Negative line numbers are treated as zero
/// and too-large numbers append at the end of the line list, exactly like the
/// Go version (which means inserting after a trailing newline).
pub fn insert_line(path: &Path, line_number: i64, new_line: &str) -> io::Result<()> {
    let data = fs::read(path)?;
    let mut lines: Vec<Vec<u8>> = data
        .split(|byte| *byte == b'\n')
        .map(<[u8]>::to_vec)
        .collect();

    let mut index = if line_number < 0 {
        0
    } else {
        line_number as usize
    };
    if index > lines.len() {
        index = lines.len();
    }
    lines.insert(index, new_line.as_bytes().to_vec());

    let mut output = Vec::with_capacity(data.len() + new_line.len() + 1);
    for (line_index, line) in lines.iter().enumerate() {
        if line_index > 0 {
            output.push(b'\n');
        }
        output.extend_from_slice(line);
    }
    fs::write(path, output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordwrap_keeps_short_text_unchanged() {
        assert_eq!(wordwrap("hello world", 50), "hello world");
    }

    #[test]
    fn wordwrap_wraps_at_whitespace() {
        assert_eq!(wordwrap("one two three", 7), "one two\nthree");
    }

    #[test]
    fn wordwrap_preserves_explicit_newlines() {
        assert_eq!(wordwrap("one\ntwo", 50), "one\ntwo");
    }

    #[test]
    fn wordwrap_keeps_long_words_intact() {
        assert_eq!(wordwrap("abcdefghij", 3), "abcdefghij");
    }

    #[test]
    fn wordwrap_counts_characters_not_bytes() {
        assert_eq!(wordwrap("ää ää", 3), "ää\nää");
    }

    #[test]
    fn go_extension_matches_dotfiles() {
        assert_eq!(go_filepath_ext(&Some("src/main.rs".to_string())), ".rs");
        assert_eq!(go_filepath_ext(&Some("archive.tar.gz".to_string())), ".gz");
        assert_eq!(go_filepath_ext(&Some(".bashrc".to_string())), ".bashrc");
        assert_eq!(go_filepath_ext(&Some("Makefile".to_string())), "");
        assert_eq!(go_filepath_ext(&Some("dir.with.dot/file".to_string())), "");
    }

    #[test]
    fn comment_prefixes_match_the_original_map() {
        assert_eq!(line_comment_for_ext(".rs"), "//");
        assert_eq!(line_comment_for_ext(".py"), "#");
        assert_eq!(line_comment_for_ext(".lua"), "--");
        assert_eq!(line_comment_for_ext(".tex"), "%");
        assert_eq!(line_comment_for_ext(".vim"), "\"");
        assert_eq!(line_comment_for_ext(".unknown"), "#");
        assert_eq!(line_comment_for_ext(""), "#");
    }

    #[test]
    fn insert_line_inserts_at_the_requested_position() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file.txt");
        std::fs::write(&path, "a\nb\nc\n").unwrap();

        insert_line(&path, 1, "x").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\nx\nb\nc\n");
    }

    #[test]
    fn insert_line_clamps_negative_and_large_numbers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file.txt");

        std::fs::write(&path, "a\nb\n").unwrap();
        insert_line(&path, -5, "start").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "start\na\nb\n");

        std::fs::write(&path, "a\nb\n").unwrap();
        insert_line(&path, 99, "end").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\nb\n\nend");
    }

    #[test]
    fn insert_line_reports_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        assert!(insert_line(&dir.path().join("missing"), 0, "x").is_err());
    }
}
