use crate::types::Entry;

pub fn format_entry_line(entry: &Entry) -> String {
    let title = truncate(&entry.title, 60);
    format!("{}  {}  {}", entry.date, title, entry.path.display())
}

pub fn format_entry_detail(entry: &Entry) -> String {
    format!(
        "# {}\n**Date:** {}\n**Time:** {}\n**Path:** {}\n",
        entry.title,
        entry.date,
        entry.time,
        entry.path.display()
    )
}

pub fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
