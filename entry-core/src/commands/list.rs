use std::path::Path;

use crate::{format, storage};

pub fn cmd_list(
    entries_dir: &Path,
    since: Option<&str>,
    until: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let since_date = since
        .map(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d"))
        .transpose()?;
    let until_date = until
        .map(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d"))
        .transpose()?;

    let entries = storage::list_entries(entries_dir, since_date, until_date)?;

    if entries.is_empty() {
        println!("No entries found.");
        return Ok(());
    }

    for entry in &entries {
        println!("{}", format::format_entry_line(entry));
    }
    println!("\n{} entries", entries.len());
    Ok(())
}
