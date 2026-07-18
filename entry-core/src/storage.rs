use std::path::{Path, PathBuf};

use crate::types::{slugify, Entry};

const DEFAULT_TEMPLATE: &str = "## Overview

## Details

## Next Steps

## Related

";

pub fn create_entry(
    entries_dir: &Path,
    title: &str,
    content: Option<&str>,
) -> Result<Entry, Box<dyn std::error::Error>> {
    let now = chrono::Local::now();
    let date_str = now.format("%Y-%m-%d").to_string();
    let time_str = now.format("%H:%M").to_string();
    let year = now.format("%Y").to_string();
    let month = now.format("%m").to_string();
    let day = now.format("%d").to_string();

    let slug = slugify(title);
    let filename = format!("{}.md", slug);

    let dir = entries_dir
        .join("entries")
        .join(&year)
        .join(&month)
        .join(&day);
    std::fs::create_dir_all(&dir)?;

    let file_path = dir.join(&filename);
    if file_path.exists() {
        return Err(format!("File already exists: {}", file_path.display()).into());
    }

    let header = format!(
        "# {}\n\n**Date:** {}\n**Time:** {}\n\n",
        title, date_str, time_str
    );

    let body = match content {
        Some(c) => format!("{}{}\n", header, c),
        None => format!("{}{}", header, DEFAULT_TEMPLATE),
    };

    std::fs::write(&file_path, &body)?;

    let rel_path = PathBuf::from("entries")
        .join(&year)
        .join(&month)
        .join(&day)
        .join(&filename);

    Ok(Entry {
        title: title.to_string(),
        date: date_str,
        time: time_str,
        slug,
        path: rel_path,
        body,
    })
}

pub fn read_entry(path: &Path) -> Result<Entry, Box<dyn std::error::Error>> {
    let body = std::fs::read_to_string(path)?;

    let mut title = String::new();
    let mut date = String::new();
    let mut time = String::new();

    for line in body.lines() {
        if title.is_empty() && line.starts_with("# ") {
            title = line[2..].trim().to_string();
        } else if line.starts_with("**Date:**") {
            date = line.trim_start_matches("**Date:**").trim().to_string();
        } else if line.starts_with("**Time:**") {
            time = line.trim_start_matches("**Time:**").trim().to_string();
        }
        if !title.is_empty() && !date.is_empty() && !time.is_empty() {
            break;
        }
    }

    let slug = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let rel_path = extract_relative_path(path);

    Ok(Entry {
        title,
        date,
        time,
        slug,
        path: rel_path,
        body,
    })
}

fn extract_relative_path(path: &Path) -> PathBuf {
    let components: Vec<_> = path.components().collect();
    for (i, c) in components.iter().enumerate() {
        if c.as_os_str() == "entries" {
            return components[i..].iter().collect();
        }
    }
    path.to_path_buf()
}

pub fn list_entries(
    entries_dir: &Path,
    since: Option<chrono::NaiveDate>,
    until: Option<chrono::NaiveDate>,
) -> Result<Vec<Entry>, Box<dyn std::error::Error>> {
    let base = entries_dir.join("entries");
    if !base.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();
    walk_entries(&base, &mut entries)?;

    if let Some(since_date) = since {
        entries.retain(|e| {
            chrono::NaiveDate::parse_from_str(&e.date, "%Y-%m-%d")
                .map(|d| d >= since_date)
                .unwrap_or(true)
        });
    }
    if let Some(until_date) = until {
        entries.retain(|e| {
            chrono::NaiveDate::parse_from_str(&e.date, "%Y-%m-%d")
                .map(|d| d <= until_date)
                .unwrap_or(true)
        });
    }

    entries.sort_by(|a, b| (&b.date, &b.time).cmp(&(&a.date, &a.time)));
    Ok(entries)
}

fn walk_entries(dir: &Path, entries: &mut Vec<Entry>) -> Result<(), Box<dyn std::error::Error>> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk_entries(&path, entries)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            match read_entry(&path) {
                Ok(e) => entries.push(e),
                Err(_) => continue,
            }
        }
    }
    Ok(())
}
