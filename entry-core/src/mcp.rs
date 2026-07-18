use std::net::SocketAddr;
use std::path::PathBuf;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{schemars, tool, tool_router, transport::stdio, ServiceExt};
use tokio_util::sync::CancellationToken;

use crate::{format, search, storage};

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct AddEntryParams {
    #[schemars(description = "Title for the new entry")]
    title: String,
    #[schemars(
        description = "Body content for the entry (markdown). If omitted, a default template is used."
    )]
    #[serde(default)]
    content: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct SearchParams {
    #[schemars(description = "Search query string")]
    query: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct ListParams {
    #[schemars(description = "Only show entries on or after this date (YYYY-MM-DD)")]
    #[serde(default)]
    since: Option<String>,
    #[schemars(description = "Only show entries on or before this date (YYYY-MM-DD)")]
    #[serde(default)]
    until: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct GetEntryParams {
    #[schemars(
        description = "Path to the entry file (relative to entries dir, e.g. entries/2026/07/18/my-note.md)"
    )]
    path: String,
}

#[derive(Clone)]
pub struct EntryServer {
    entries_dir: PathBuf,
}

#[tool_router(server_handler)]
impl EntryServer {
    #[tool(
        description = "Create a new diary entry with a title and optional content. Returns the path to the created file. The entry is auto-committed to git."
    )]
    async fn add_entry(&self, Parameters(params): Parameters<AddEntryParams>) -> String {
        let entries_dir = self.entries_dir.clone();
        tokio::task::spawn_blocking(move || {
            match storage::create_entry(&entries_dir, &params.title, params.content.as_deref()) {
                Ok(entry) => {
                    // auto-commit
                    if let Ok(repo) = crate::git::open_repo(&entries_dir)
                        .or_else(|_| crate::git::init_repo(&entries_dir))
                    {
                        let msg = crate::git::commit_message_for_entry(&entry.title, &entry.date);
                        let _ = crate::git::auto_commit(&repo, &entry.path, &msg);
                    }
                    format!(
                        "Created entry: {}\nPath: {}",
                        entry.title,
                        entries_dir.join(&entry.path).display()
                    )
                }
                Err(e) => format!("Error creating entry: {}", e),
            }
        })
        .await
        .unwrap()
    }

    #[tool(
        description = "Search across all diary entries by keyword. Returns matching entries with titles, dates, and paths."
    )]
    async fn search_entry(&self, Parameters(params): Parameters<SearchParams>) -> String {
        let entries_dir = self.entries_dir.clone();
        tokio::task::spawn_blocking(move || {
            match search::search_entries(&entries_dir, &params.query) {
                Ok(results) if results.is_empty() => "No results found.".to_string(),
                Ok(results) => {
                    let mut out = String::new();
                    for entry in &results {
                        out.push_str(&format::format_entry_line(entry));
                        out.push('\n');
                    }
                    out.push_str(&format!("\n{} results", results.len()));
                    out
                }
                Err(e) => format!("Error searching: {}", e),
            }
        })
        .await
        .unwrap()
    }

    #[tool(
        description = "List diary entries, optionally filtered by date range. Returns entries sorted newest first."
    )]
    async fn list_entry(&self, Parameters(params): Parameters<ListParams>) -> String {
        let entries_dir = self.entries_dir.clone();
        tokio::task::spawn_blocking(move || {
            let since = params
                .since
                .as_deref()
                .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
            let until = params
                .until
                .as_deref()
                .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());

            match storage::list_entries(&entries_dir, since, until) {
                Ok(entries) if entries.is_empty() => "No entries found.".to_string(),
                Ok(entries) => {
                    let mut out = String::new();
                    for entry in &entries {
                        out.push_str(&format::format_entry_line(entry));
                        out.push('\n');
                    }
                    out.push_str(&format!("\n{} entries", entries.len()));
                    out
                }
                Err(e) => format!("Error listing: {}", e),
            }
        })
        .await
        .unwrap()
    }

    #[tool(description = "Get the full content of a diary entry by its path.")]
    async fn get_entry(&self, Parameters(params): Parameters<GetEntryParams>) -> String {
        let entries_dir = self.entries_dir.clone();
        tokio::task::spawn_blocking(move || {
            let full_path = if std::path::Path::new(&params.path).is_absolute() {
                PathBuf::from(&params.path)
            } else {
                entries_dir.join(&params.path)
            };

            match storage::read_entry(&full_path) {
                Ok(entry) => entry.body,
                Err(e) => format!("Error reading entry: {}", e),
            }
        })
        .await
        .unwrap()
    }
}

pub async fn run_server(entries_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let server = EntryServer {
        entries_dir: entries_dir.to_path_buf(),
    };
    let service = server
        .serve(stdio())
        .await
        .map_err(|e| format!("Failed to start MCP server: {}", e))?;
    service
        .waiting()
        .await
        .map_err(|e| format!("MCP server error: {}", e))?;
    Ok(())
}

pub async fn run_http_server(
    entries_dir: PathBuf,
    addr: SocketAddr,
    cancel_token: CancellationToken,
) -> Result<(), Box<dyn std::error::Error>> {
    use rmcp::transport::streamable_http_server::{
        session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
    };
    use std::sync::Arc;

    let config = StreamableHttpServerConfig::default()
        .with_stateful_mode(true)
        .with_cancellation_token(cancel_token.clone());

    let session_manager = Arc::new(LocalSessionManager::default());

    let service = StreamableHttpService::new(
        move || {
            Ok(EntryServer {
                entries_dir: entries_dir.clone(),
            })
        },
        session_manager,
        config,
    );

    let app = axum::Router::new().route("/mcp", axum::routing::any_service(service));

    eprintln!("Entry MCP server listening on http://{}/mcp", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            cancel_token.cancelled().await;
        })
        .await?;

    Ok(())
}
