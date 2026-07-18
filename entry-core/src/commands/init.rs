use std::path::Path;

use crate::git;

pub fn cmd_init(entries_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let entries_path = entries_dir.join("entries");
    std::fs::create_dir_all(&entries_path)?;
    git::init_repo(entries_dir)?;
    println!("Initialized entries directory: {}", entries_path.display());
    println!("Initialized git repository: {}", entries_dir.display());
    Ok(())
}
