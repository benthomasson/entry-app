use std::path::Path;

use crate::{format, search};

pub fn cmd_search(
    entries_dir: &Path,
    query: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let results = search::search_entries(entries_dir, query)?;

    if results.is_empty() {
        println!("No results found.");
        return Ok(());
    }

    for entry in &results {
        println!("{}", format::format_entry_line(entry));
    }
    println!("\n{} results", results.len());
    Ok(())
}
