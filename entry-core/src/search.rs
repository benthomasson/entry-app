use std::path::Path;

use crate::storage;
use crate::types::Entry;

pub fn search_entries(
    entries_dir: &Path,
    query: &str,
) -> Result<Vec<Entry>, Box<dyn std::error::Error>> {
    let all = storage::list_entries(entries_dir, None, None)?;
    let query_lower = query.to_lowercase();
    let terms: Vec<&str> = query_lower.split_whitespace().collect();

    let mut results: Vec<Entry> = all
        .into_iter()
        .filter(|e| {
            let title_lower = e.title.to_lowercase();
            let body_lower = e.body.to_lowercase();
            terms.iter().all(|t| title_lower.contains(t) || body_lower.contains(t))
        })
        .collect();

    results.sort_by(|a, b| (&b.date, &b.time).cmp(&(&a.date, &a.time)));
    Ok(results)
}
