use std::path::Path;

use crate::storage;

pub fn cmd_show(
    entries_dir: &Path,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let full_path = if Path::new(path).is_absolute() {
        std::path::PathBuf::from(path)
    } else {
        entries_dir.join(path)
    };

    let entry = storage::read_entry(&full_path)?;
    print!("{}", entry.body);
    Ok(())
}
