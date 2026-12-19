//! Helpers shared by CLI commands.

#[cfg(any(
    test,
    feature = "issue",
    feature = "user",
    all(feature = "project", feature = "project_writable")
))]
use chrono::{DateTime, NaiveDate, Utc};

/// Type alias for CLI results
pub type CliResult<T = ()> = anyhow::Result<T>;

#[cfg(any(
    test,
    feature = "issue",
    feature = "user",
    all(feature = "project", feature = "project_writable")
))]
/// Convert NaiveDate to start of day DateTime<Utc> (00:00:00)
pub fn date_to_start_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_time(chrono::NaiveTime::MIN).and_utc()
}

#[cfg(any(test, feature = "issue", feature = "user"))]
/// Convert NaiveDate to end of day DateTime<Utc> (23:59:59)
pub fn date_to_end_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_hms_opt(23, 59, 59)
        .expect("23:59:59 is always valid")
        .and_utc()
}

#[cfg(any(test, feature = "project", feature = "wiki"))]
/// Truncate text safely at UTF-8 boundary
///
/// If the text is longer than max_length, truncates it and adds "..."
pub fn truncate_text(text: &str, max_length: usize) -> String {
    if text.len() <= max_length {
        text.to_string()
    } else {
        format!("{}...", &text[..text.floor_char_boundary(max_length)])
    }
}

#[cfg(any(test, feature = "project"))]
/// Format bytes in human-readable form (B, KB, MB, GB, TB)
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{bytes} B")
    } else {
        format!("{:.1} {}", size, UNITS[unit_index])
    }
}

#[cfg(any(feature = "team", feature = "webhook"))]
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
}

#[cfg(any(feature = "team", feature = "webhook"))]
pub fn print_json(value: &impl serde::Serialize) -> CliResult {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

#[cfg(any(feature = "team", feature = "webhook"))]
pub fn escape_csv(s: &str) -> std::borrow::Cow<'_, str> {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\"")).into()
    } else {
        s.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_text() {
        assert_eq!(truncate_text("Hello", 10), "Hello");
        assert_eq!(truncate_text("Hello World", 5), "Hello...");
        assert_eq!(truncate_text("こんにちは世界", 9), "こんに...");
        assert_eq!(truncate_text("こんにちは世界", 8), "こん...");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1048576), "1.0 MB");
        assert_eq!(format_bytes(1073741824), "1.0 GB");
    }

    #[test]
    fn test_date_conversions() {
        let date = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
        let start = date_to_start_of_day(date);
        let end = date_to_end_of_day(date);

        assert_eq!(start.format("%H:%M:%S").to_string(), "00:00:00");
        assert_eq!(end.format("%H:%M:%S").to_string(), "23:59:59");
    }
}

#[cfg(all(test, any(feature = "team", feature = "webhook")))]
mod csv_tests {
    use super::*;

    #[test]
    fn test_escape_csv_no_special_chars() {
        let input = "simple text";
        let result = escape_csv(input);
        assert_eq!(result, "simple text");
    }

    #[test]
    fn test_escape_csv_with_comma() {
        let input = "hello, world";
        let result = escape_csv(input);
        assert_eq!(result, "\"hello, world\"");
    }

    #[test]
    fn test_escape_csv_with_quotes() {
        let input = "say \"hello\"";
        let result = escape_csv(input);
        assert_eq!(result, "\"say \"\"hello\"\"\"");
    }
}
