use entry_core::{commands, config, mcp};

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "entry", about = "Create chronologically organized documentation entries", version = env!("CARGO_PKG_VERSION"))]
struct Cli {
    #[arg(long, global = true)]
    dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new entry
    Create {
        title: String,
        #[arg(short, long)]
        content: Option<String>,
        #[arg(short = 'f', long)]
        content_file: Option<PathBuf>,
        #[arg(short, long)]
        edit: bool,
        #[arg(short, long)]
        quiet: bool,
    },

    /// Open an existing entry in $EDITOR
    Edit {
        path: PathBuf,
    },

    /// List entries
    List {
        #[arg(long)]
        since: Option<String>,
        #[arg(long)]
        until: Option<String>,
    },

    /// Search across entries
    Search {
        query: String,
    },

    /// Print entry content
    Show {
        path: String,
    },

    /// Initialize entries directory and git repo
    Init,

    /// Run MCP server over stdio
    Mcp,
}

fn main() {
    let cli = Cli::parse();

    let entries_dir = cli.dir.unwrap_or_else(|| config::load_entries_dir());

    let result = match cli.command {
        Commands::Init => commands::init::cmd_init(&entries_dir),

        Commands::Mcp => {
            let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
            rt.block_on(mcp::run_server(&entries_dir))
        }

        Commands::Create { title, content, content_file, edit, quiet } => {
            let body = if let Some(file) = content_file {
                Some(std::fs::read_to_string(&file).unwrap_or_else(|e| {
                    eprintln!("Failed to read content file: {}", e);
                    std::process::exit(1);
                }))
            } else {
                content
            };
            commands::create::cmd_create(
                &entries_dir,
                &title,
                body.as_deref(),
                edit,
                quiet,
            )
        }

        Commands::Edit { path } => {
            let full_path = if path.is_absolute() {
                path
            } else {
                entries_dir.join(path)
            };
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());
            let status = std::process::Command::new(&editor)
                .arg(full_path.to_string_lossy().as_ref())
                .status()
                .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) });
            match status {
                Ok(s) if s.success() => Ok(()),
                Ok(_) => {
                    eprintln!("Editor exited with non-zero status");
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }

        Commands::List { since, until } => {
            commands::list::cmd_list(&entries_dir, since.as_deref(), until.as_deref())
        }

        Commands::Search { query } => {
            commands::search::cmd_search(&entries_dir, &query)
        }

        Commands::Show { path } => {
            commands::show::cmd_show(&entries_dir, &path)
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
