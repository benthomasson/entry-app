use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    pub title: String,
    pub date: String,
    pub time: String,
    pub slug: String,
    pub path: PathBuf,
    pub body: String,
}

pub fn slugify(text: &str) -> String {
    let text = text.to_lowercase();
    let text = text.trim();
    let mut result = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '-' {
            result.push(c);
        } else if c == ' ' || c == '_' {
            result.push('-');
        }
    }
    // collapse multiple hyphens
    let mut collapsed = String::new();
    let mut prev_hyphen = false;
    for c in result.chars() {
        if c == '-' {
            if !prev_hyphen {
                collapsed.push(c);
            }
            prev_hyphen = true;
        } else {
            collapsed.push(c);
            prev_hyphen = false;
        }
    }
    collapsed.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slugify_basic() {
        assert_eq!(slugify("My Finding Title"), "my-finding-title");
    }

    #[test]
    fn test_slugify_special_chars() {
        assert_eq!(slugify("Hello, World! (2026)"), "hello-world-2026");
    }

    #[test]
    fn test_slugify_underscores() {
        assert_eq!(slugify("some_file_name"), "some-file-name");
    }

    #[test]
    fn test_slugify_multiple_spaces() {
        assert_eq!(slugify("too   many   spaces"), "too-many-spaces");
    }

    #[test]
    fn test_slugify_leading_trailing() {
        assert_eq!(slugify("  -hello-  "), "hello");
    }
}
