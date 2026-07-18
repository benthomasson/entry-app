use std::path::Path;

use crate::{git, storage};

pub fn cmd_create(
    entries_dir: &Path,
    title: &str,
    content: Option<&str>,
    edit: bool,
    quiet: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let entry = storage::create_entry(entries_dir, title, content)?;

    // auto-commit via libgit2
    if let Ok(repo) = git::open_repo(entries_dir).or_else(|_| git::init_repo(entries_dir)) {
        let commit_msg = git::commit_message_for_entry(&entry.title, &entry.date);
        let rel_path = entry.path.clone();
        match git::auto_commit(&repo, &rel_path, &commit_msg) {
            Ok(_) => {
                if !quiet {
                    eprintln!("Committed: {}", commit_msg);
                }
            }
            Err(e) => {
                if !quiet {
                    eprintln!("Warning: git commit failed: {}", e);
                }
            }
        }
    }

    if !quiet {
        println!("Created {}", entries_dir.join(&entry.path).display());
    }

    if edit {
        let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());
        let full_path = entries_dir.join(&entry.path);
        let status = std::process::Command::new(&editor)
            .arg(full_path.to_string_lossy().as_ref())
            .status()?;
        if !status.success() {
            eprintln!("Editor exited with non-zero status");
        }
    }

    Ok(())
}
