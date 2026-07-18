use std::path::Path;

use git2::{Repository, Signature};

pub fn init_repo(entries_dir: &Path) -> Result<Repository, Box<dyn std::error::Error>> {
    let repo_path = entries_dir;
    if repo_path.join(".git").exists() {
        return Ok(Repository::open(repo_path)?);
    }
    Ok(Repository::init(repo_path)?)
}

pub fn open_repo(entries_dir: &Path) -> Result<Repository, Box<dyn std::error::Error>> {
    Ok(Repository::open(entries_dir)?)
}

pub fn auto_commit(
    repo: &Repository,
    relative_path: &Path,
    message: &str,
) -> Result<git2::Oid, Box<dyn std::error::Error>> {
    let mut index = repo.index()?;
    index.add_path(relative_path)?;
    index.write()?;
    let tree_oid = index.write_tree()?;
    let tree = repo.find_tree(tree_oid)?;

    let sig = Signature::now("entry", "entry@localhost")?;

    let commit_oid = if let Ok(head) = repo.head() {
        let parent = head.peel_to_commit()?;
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])?
    } else {
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[])?
    };

    Ok(commit_oid)
}

pub fn commit_message_for_entry(title: &str, date: &str) -> String {
    format!("Add entry: {} ({})", title, date)
}
