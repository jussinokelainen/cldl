use crate::config::ColorConf;
use crate::util;
use chrono::{DateTime, Local, TimeZone, Utc};
use chrono_tz::Tz;
use std::fmt::Display;
use std::io::Write;
use std::process::{Command, Stdio};
use terminal_size::{Height, Width, terminal_size};

/// ANSI escape sequences derived from the configured hex colors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub default: String,
    pub urgent: String,
    pub wip: String,
    pub content: String,
    pub border: String,
    pub dim: String,
    pub tag: String,
    pub file: String,
}

impl Palette {
    pub fn from_conf(conf: &ColorConf) -> Result<Self, String> {
        Ok(Self {
            default: hex_to_rgb_string(&conf.default)
                .map_err(|_| "Failed to parse default color".to_string())?,
            urgent: hex_to_rgb_string(&conf.urgent)
                .map_err(|_| "Failed to parse urgent color".to_string())?,
            wip: hex_to_rgb_string(&conf.wip)
                .map_err(|_| "Failed to parse wip color".to_string())?,
            content: hex_to_rgb_string(&conf.content)
                .map_err(|_| "Failed to parse content color".to_string())?,
            border: hex_to_rgb_string(&conf.border)
                .map_err(|_| "Failed to parse border color".to_string())?,
            dim: hex_to_rgb_string(&conf.dim)
                .map_err(|_| "Failed to parse dim color".to_string())?,
            tag: hex_to_rgb_string(&conf.tag)
                .map_err(|_| "Failed to parse tag color".to_string())?,
            file: hex_to_rgb_string(&conf.file)
                .map_err(|_| "Failed to parse file color".to_string())?,
        })
    }
}

/// Convert a `#RRGGBB` color to a 24-bit ANSI foreground sequence.
pub fn hex_to_rgb_string(hex: &str) -> Result<String, String> {
    if hex.chars().count() != 7 || !hex.starts_with('#') {
        return Err(format!("invalid hex color: {hex}"));
    }

    let parse = |range: std::ops::Range<usize>| -> Result<u8, String> {
        u8::from_str_radix(&hex[range], 16).map_err(|error| error.to_string())
    };

    let red = parse(1..3)?;
    let green = parse(3..5)?;
    let blue = parse(5..7)?;
    Ok(format!("\x1b[38;2;{red};{green};{blue}m"))
}

pub fn ok(message: &str) {
    println!("[\x1b[32m OK \x1b[0m] {message}");
}

pub fn info(message: &str) {
    println!("[\x1b[35m INFO \x1b[0m] {message}");
}

pub fn error(message: &str) {
    println!("[\x1b[31m ERROR \x1b[0m] {message}");
}

/// Fatal errors get printed and terminate the process with status 1.
pub fn die(message: &str) -> ! {
    error(message);
    std::process::exit(1);
}

pub fn ask_yes_no(question: &str) -> bool {
    loop {
        print!("{question} [y/n]: ");
        let _ = std::io::stdout().flush();

        let answer = match util::read_line() {
            Ok(answer) => answer,
            Err(_) => {
                error("Error reading input");
                continue;
            }
        };

        match answer.trim() {
            "y" => return true,
            "n" => return false,
            _ => println!("Invalid answer, try again."),
        }
    }
}

/// Print a help message directly, or through a pager when it is taller than
/// the terminal.
pub fn print_help_msg(message: &str) {
    if message.is_empty() {
        return;
    }

    let max_height = terminal_size().map(|(_, Height(height))| i64::from(height) - 4);
    let line_count = message.matches('\n').count() as i64 + 1;

    if max_height.is_some_and(|height| line_count > height) {
        print_to_pager(message);
    } else {
        println!("{message}");
    }
}

pub fn print_to_pager(content: &str) {
    let mut child = match Command::new("/usr/bin/less")
        .arg("-R")
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => die("Error in running less, is it installed?"),
    };

    if let Some(stdin) = child.stdin.as_mut() {
        // The user may quit the pager before everything has been written.
        let _ = stdin.write_all(content.as_bytes());
    }

    match child.wait() {
        Ok(status) if status.success() => {}
        _ => die("Error in running less, is it installed?"),
    }
}

pub fn terminal_width() -> Option<i64> {
    terminal_size().map(|(Width(width), _)| i64::from(width))
}

/// The timezone configured for displayed timestamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTimeZone {
    Local,
    Utc,
    Named(Tz),
}

impl AppTimeZone {
    pub fn parse(name: &str) -> Result<Self, String> {
        let name = name.trim();
        if name.is_empty() || name == "UTC" {
            Ok(Self::Utc)
        } else if name == "Local" {
            Ok(Self::local())
        } else {
            name.parse::<Tz>()
                .map(Self::Named)
                .map_err(|_| format!("invalid timezone: {name}"))
        }
    }

    fn local() -> Self {
        if let Ok(timezone) = std::env::var("TZ") {
            let timezone = timezone.trim_start_matches(':');
            if timezone.eq_ignore_ascii_case("UTC") {
                return Self::Utc;
            }
            if timezone.contains('/')
                && let Ok(timezone) = timezone.parse::<Tz>()
            {
                return Self::Named(timezone);
            }
        }

        if let Ok(timezone) = iana_time_zone::get_timezone()
            && let Ok(timezone) = timezone.parse::<Tz>()
        {
            return Self::Named(timezone);
        }

        Self::Local
    }

    pub fn format_unix(&self, seconds: i64) -> String {
        match self {
            Self::Local => {
                let datetime = Local.timestamp_opt(seconds, 0).single().unwrap_or_else(|| {
                    DateTime::<Utc>::from_timestamp(seconds, 0)
                        .unwrap()
                        .with_timezone(&Local)
                });
                format_datetime(datetime)
            }
            Self::Utc => {
                let datetime = Utc.timestamp_opt(seconds, 0).unwrap();
                format_datetime(datetime)
            }
            Self::Named(timezone) => {
                let datetime = timezone.timestamp_opt(seconds, 0).unwrap();
                format_datetime(datetime)
            }
        }
    }
}

fn format_datetime<Tz>(datetime: DateTime<Tz>) -> String
where
    Tz: TimeZone,
    Tz::Offset: Display,
{
    let head = datetime.format("%Y-%m-%d %H:%M:%S").to_string();
    let nanos = datetime.timestamp_subsec_nanos();
    let fraction = if nanos == 0 {
        String::new()
    } else {
        let mut fraction = format!(".{nanos:09}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
        fraction
    };
    let offset = datetime.format("%z");
    let zone = datetime.format("%Z");
    format!("{head}{fraction} {offset} {zone}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_conversion_matches_the_original_format() {
        assert_eq!(
            hex_to_rgb_string("#FFFFFF").unwrap(),
            "\x1b[38;2;255;255;255m"
        );
        assert_eq!(
            hex_to_rgb_string("#00ff80").unwrap(),
            "\x1b[38;2;0;255;128m"
        );
    }

    #[test]
    fn invalid_colors_are_rejected() {
        assert!(hex_to_rgb_string("FFFFFF").is_err());
        assert!(hex_to_rgb_string("#FFFFF").is_err());
        assert!(hex_to_rgb_string("#FFFFFG").is_err());
        assert!(hex_to_rgb_string("").is_err());
    }

    #[test]
    fn palette_reports_which_color_failed() {
        let colors = ColorConf {
            urgent: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse urgent color"
        );
        let colors = ColorConf {
            default: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse default color"
        );
        let colors = ColorConf {
            wip: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse wip color"
        );
        let colors = ColorConf {
            dim: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse dim color"
        );
        let colors = ColorConf {
            content: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse content color"
        );
        let colors = ColorConf {
            border: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse border color"
        );
        let colors = ColorConf {
            tag: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse tag color"
        );
        let colors = ColorConf {
            file: "nope".to_string(),
            ..ColorConf::default()
        };
        assert_eq!(
            Palette::from_conf(&colors).unwrap_err(),
            "Failed to parse file color"
        );
    }

    #[test]
    fn utc_timestamps_use_go_like_formatting() {
        assert_eq!(
            AppTimeZone::Utc.format_unix(0),
            "1970-01-01 00:00:00 +0000 UTC"
        );
    }

    #[test]
    fn named_timezones_are_supported() {
        let timezone = AppTimeZone::parse("Europe/Helsinki").unwrap();
        let formatted = timezone.format_unix(0);
        assert!(formatted.starts_with("1970-01-01 02:00:00 +0200"));
    }

    #[test]
    fn local_and_utc_aliases_parse() {
        assert!(matches!(
            AppTimeZone::parse("Local").unwrap(),
            AppTimeZone::Local | AppTimeZone::Named(_)
        ));
        assert_eq!(AppTimeZone::parse("").unwrap(), AppTimeZone::Utc);
        assert_eq!(AppTimeZone::parse("UTC").unwrap(), AppTimeZone::Utc);
        assert!(AppTimeZone::parse("Not/AZone").is_err());
    }
}
