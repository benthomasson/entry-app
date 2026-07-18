use std::path::PathBuf;

const CONFIG_PATH: &str = ".entry/config.toml";

#[derive(Debug, serde::Deserialize)]
struct ConfigFile {
    entries_dir: Option<String>,
}

fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(rest)
    } else {
        PathBuf::from(path)
    }
}

pub fn config_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(CONFIG_PATH)
}

pub fn default_entries_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("entries")
}

pub fn load_entries_dir() -> PathBuf {
    let config_path = config_path();
    if let Ok(content) = std::fs::read_to_string(&config_path) {
        if let Ok(config) = toml::from_str::<ConfigFile>(&content) {
            if let Some(dir) = config.entries_dir {
                return expand_tilde(&dir);
            }
        }
    }
    default_entries_dir()
}

pub fn ensure_default_config() {
    let config_path = config_path();
    if config_path.exists() {
        return;
    }
    if let Some(parent) = config_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let default_content = format!(
        r#"# Entry configuration
# Path to the entries directory
entries_dir = "{}"
"#,
        default_entries_dir().display()
    );
    let _ = std::fs::write(&config_path, default_content);
}
