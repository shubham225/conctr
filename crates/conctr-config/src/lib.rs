//! Typed startup configuration for Conctr's native executables.

mod interpolation;
mod loader;

use serde::Deserialize;
use std::path::PathBuf;

/// Validated configuration for hosting a workspace.
pub struct ServerConfig {
    /// Formatting and filtering for the process subscriber.
    pub logging: LoggingConfig,
    /// Settings used to construct the management router.
    pub workspace: WorkspaceConfig,
}

/// Server settings kept outside of the browser and native UI.
pub struct WorkspaceConfig {
    database_url: String,
    /// Public browser origin. An absent value permits local development.
    pub public_origin: Option<String>,
}

impl WorkspaceConfig {
    /// Return the connection URL for initializing database storage.
    pub fn database_url(&self) -> &str {
        &self.database_url
    }
}

/// Subscriber settings shared by server and native launchers.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LoggingConfig {
    /// An EnvFilter directive list.
    pub level: String,
    /// The event formatter.
    pub format: LogFormat,
    /// Where formatted events are written.
    pub output: LogOutput,
    /// Directory for rolling files. The loader resolves relative paths.
    pub directory: PathBuf,
    /// Roll over after this many bytes have been written.
    pub max_file_size_bytes: u64,
    /// Number of rotated files to retain, in addition to the active file.
    pub max_archives: usize,
    /// Include event timestamps.
    pub timestamps: bool,
    /// Include Rust tracing targets.
    pub targets: bool,
    /// Include Rust source files and line numbers.
    pub source_locations: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".into(),
            format: LogFormat::Pretty,
            output: LogOutput::Stdout,
            directory: "logs".into(),
            max_file_size_bytes: 10 * 1024 * 1024,
            max_archives: 5,
            timestamps: true,
            targets: true,
            source_locations: false,
        }
    }
}

/// Destination for formatted log events.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogOutput {
    /// Write to the process stdout stream.
    Stdout,
    /// Write to size-based rolling files.
    File,
}

/// Log event representation.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    /// Human-readable output.
    Pretty,
    /// One JSON object per event.
    Json,
}

pub use loader::{ConfigError, load_logging, load_server};
