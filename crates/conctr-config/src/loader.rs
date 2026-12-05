use crate::{LoggingConfig, ServerConfig, WorkspaceConfig, interpolation};
use config::{Config, FileFormat, Format, ValueKind};
use serde::Deserialize;
use std::{
    collections::HashMap,
    env,
    ffi::OsString,
    fmt, fs, io,
    path::{Path, PathBuf},
};

const DATABASE_URL: &str = "CONCTR_DATABASE_URL";

const LOGGING_OVERRIDES: &[(&str, &str)] = &[
    ("CONCTR__LOGGING__LEVEL", "logging.level"),
    ("CONCTR__LOGGING__FORMAT", "logging.format"),
    ("CONCTR__LOGGING__OUTPUT", "logging.output"),
    ("CONCTR__LOGGING__DIRECTORY", "logging.directory"),
    (
        "CONCTR__LOGGING__MAX_FILE_SIZE_BYTES",
        "logging.max_file_size_bytes",
    ),
    ("CONCTR__LOGGING__MAX_ARCHIVES", "logging.max_archives"),
    ("CONCTR__LOGGING__TIMESTAMPS", "logging.timestamps"),
    ("CONCTR__LOGGING__TARGETS", "logging.targets"),
    (
        "CONCTR__LOGGING__SOURCE_LOCATIONS",
        "logging.source_locations",
    ),
];
const SERVER_OVERRIDES: &[(&str, &str)] = &[
    (DATABASE_URL, "workspace.database_url"),
    ("CONCTR_PUBLIC_ORIGIN", "workspace.public_origin"),
];

/// A startup configuration failure whose diagnostics omit setting values.
#[derive(Debug)]
pub enum ConfigError {
    /// The process working directory could not be determined.
    WorkingDirectory,
    /// The optional file was present but unreadable.
    Read(PathBuf, io::ErrorKind),
    /// Configuration syntax was invalid.
    Syntax(PathBuf),
    /// A placeholder was malformed.
    Placeholder,
    /// A required variable was absent.
    MissingVariable(String),
    /// A setting variable was not Unicode.
    Encoding(String),
    /// A typed setting could not be decoded.
    InvalidField(String),
    /// A validated setting failed a semantic constraint.
    InvalidSetting(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WorkingDirectory => f.write_str("Cannot determine the startup working directory"),
            Self::Read(path, kind) => write!(f, "Cannot read {} ({kind})", path.display()),
            Self::Syntax(path) => write!(f, "Invalid configuration syntax in {}", path.display()),
            Self::Placeholder => {
                f.write_str("Invalid configuration placeholder. Use ${NAME} or ${NAME:fallback}")
            }
            Self::MissingVariable(name) => {
                write!(f, "Set the required environment variable {name}")
            }
            Self::Encoding(name) => {
                write!(f, "Environment variable {name} must contain valid Unicode")
            }
            Self::InvalidField(field) => write!(
                f,
                "Invalid configuration at {field}. Check setting names, types and allowed values"
            ),
            Self::InvalidSetting(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Settings {
    logging: LoggingConfig,
    workspace: WorkspaceSettings,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct WorkspaceSettings {
    database_url: Option<String>,
    public_origin: Option<String>,
}

/// Load and validate the server configuration before connecting to storage.
///
/// # Errors
///
/// Returns a redacted error when a configuration source, setting or required
/// database connection variable is invalid.
pub fn load_server() -> Result<ServerConfig, ConfigError> {
    let cwd = env::current_dir().map_err(|_| ConfigError::WorkingDirectory)?;
    Sources::discover(&cwd, |name| env::var_os(name))?.server()
}

/// Load native client logging settings without resolving server settings.
///
/// # Errors
///
/// Returns a redacted error when a configuration source or logging setting
/// is invalid.
pub fn load_logging() -> Result<LoggingConfig, ConfigError> {
    let cwd = env::current_dir().map_err(|_| ConfigError::WorkingDirectory)?;
    Sources::discover(&cwd, |name| env::var_os(name))?.logging()
}

struct Sources<F> {
    config_path: PathBuf,
    dotenv: HashMap<String, String>,
    process_env: F,
}

impl<F: Fn(&str) -> Option<OsString>> Sources<F> {
    fn discover(cwd: &Path, process_env: F) -> Result<Self, ConfigError> {
        let root = cwd
            .ancestors()
            .find(|dir| dir.join(".env.example").is_file());
        let config_path = locate(cwd, root, "config.toml")?;
        let dotenv_path = locate(cwd, root, ".env")?;
        let dotenv = match dotenvy::from_path_iter(&dotenv_path) {
            Ok(entries) => entries
                .collect::<Result<_, _>>()
                .map_err(|_| ConfigError::Syntax(dotenv_path.clone()))?,
            Err(dotenvy::Error::Io(err)) if err.kind() == io::ErrorKind::NotFound => HashMap::new(),
            Err(dotenvy::Error::Io(err)) => return Err(ConfigError::Read(dotenv_path, err.kind())),
            Err(_) => return Err(ConfigError::Syntax(dotenv_path)),
        };
        Ok(Self {
            config_path,
            dotenv,
            process_env,
        })
    }

    fn variable(&self, name: &str) -> Option<OsString> {
        (self.process_env)(name).or_else(|| self.dotenv.get(name).map(OsString::from))
    }

    fn settings(&self, server: bool) -> Result<Settings, ConfigError> {
        let mut builder = Config::builder();
        match fs::read_to_string(&self.config_path) {
            Ok(contents) => {
                let mut file = Config::default();
                // Tag file values so environment overrides can remain literal.
                file.cache = FileFormat::Toml
                    .parse(Some(&"config.toml".into()), &contents)
                    .map_err(|_| ConfigError::Syntax(self.config_path.clone()))?
                    .into();
                builder = builder.add_source(file);
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(ConfigError::Read(self.config_path.clone(), err.kind())),
        }
        let overrides = LOGGING_OVERRIDES
            .iter()
            .chain(SERVER_OVERRIDES.iter().filter(|_| server));
        for &(variable, key) in overrides {
            if let Some(raw) = self.variable(variable) {
                let value = raw
                    .into_string()
                    .map_err(|_| ConfigError::Encoding(variable.into()))?;
                builder = builder
                    .set_override(key, value)
                    .map_err(|_| ConfigError::InvalidField(key.into()))?;
            }
        }
        let mut merged = builder
            .build()
            .map_err(|_| ConfigError::Syntax(self.config_path.clone()))?;
        if !server && let ValueKind::Table(table) = &mut merged.cache.kind {
            table.retain(|name, _| name == "logging");
        }
        validate_database_reference(&merged.cache)?;
        interpolation::resolve(&mut merged.cache, &|name| self.variable(name))?;
        validate_log_limits(&merged.cache)?;
        let mut settings: Settings = serde_path_to_error::deserialize(merged)
            .map_err(|err| ConfigError::InvalidField(err.path().to_string()))?;
        let logging = &mut settings.logging;
        if logging.directory.as_os_str().is_empty() {
            return Err(ConfigError::InvalidSetting(
                "logging.directory must not be empty",
            ));
        }
        if logging.max_file_size_bytes == 0 || logging.max_archives == 0 {
            return Err(ConfigError::InvalidSetting(
                "logging.max_file_size_bytes and logging.max_archives must be greater than zero",
            ));
        }
        if let Some(dir) = self.config_path.parent() {
            logging.directory = dir.join(&logging.directory);
        }
        Ok(settings)
    }

    fn server(&self) -> Result<ServerConfig, ConfigError> {
        let settings = self.settings(true)?;
        let database_url = settings
            .workspace
            .database_url
            .ok_or_else(|| ConfigError::MissingVariable(DATABASE_URL.into()))?;
        if !matches!(
            database_url.split_once("://"),
            Some(("postgres" | "postgresql", _))
        ) || url::Url::parse(&database_url).is_err()
        {
            return Err(ConfigError::InvalidSetting(
                "workspace.database_url (CONCTR_DATABASE_URL) must be a valid PostgreSQL connection URL",
            ));
        }
        let public_origin = settings
            .workspace
            .public_origin
            .filter(|origin| !origin.is_empty())
            .map(validate_origin)
            .transpose()?;
        Ok(ServerConfig {
            logging: settings.logging,
            workspace: WorkspaceConfig {
                database_url,
                public_origin,
            },
        })
    }

    fn logging(&self) -> Result<LoggingConfig, ConfigError> {
        Ok(self.settings(false)?.logging)
    }
}

// The config deserializer coerces floats and booleans to integers. Check the
// resolved values first while preserving numeric environment strings.
fn validate_log_limits(root: &config::Value) -> Result<(), ConfigError> {
    let ValueKind::Table(sections) = &root.kind else {
        return Ok(());
    };
    let Some(config::Value {
        kind: ValueKind::Table(logging),
        ..
    }) = sections.get("logging")
    else {
        return Ok(());
    };
    for field in ["max_file_size_bytes", "max_archives"] {
        if let Some(setting) = logging.get(field) {
            let integer = match &setting.kind {
                ValueKind::I64(_) | ValueKind::I128(_) | ValueKind::U64(_) | ValueKind::U128(_) => {
                    true
                }
                ValueKind::String(text) => text.parse::<u64>().is_ok(),
                _ => false,
            };
            if !integer {
                return Err(ConfigError::InvalidField(format!("logging.{field}")));
            }
        }
    }
    Ok(())
}

// Only the file layer needs this check. An environment override already
// carries the URL as a literal, without storing it on disk in TOML.
fn validate_database_reference(root: &config::Value) -> Result<(), ConfigError> {
    if let ValueKind::Table(sections) = &root.kind
        && let Some(workspace) = sections.get("workspace")
        && let ValueKind::Table(fields) = &workspace.kind
        && let Some(url) = fields.get("database_url")
        && url.origin().is_some()
        && !matches!(&url.kind, ValueKind::String(text)
            if text.strip_prefix("${").and_then(|s| s.strip_suffix('}'))
                .is_some_and(interpolation::valid_name))
    {
        return Err(ConfigError::InvalidSetting(
            "workspace.database_url in config.toml requires a single environment reference such as ${DATABASE_URL}",
        ));
    }
    Ok(())
}

fn locate(cwd: &Path, root: Option<&Path>, name: &str) -> Result<PathBuf, ConfigError> {
    for dir in cwd.ancestors() {
        let path = dir.join(name);
        match path.try_exists() {
            Ok(true) => return Ok(path),
            Ok(false) if Some(dir) == root => break,
            Ok(false) => {}
            Err(err) => return Err(ConfigError::Read(path, err.kind())),
        }
    }
    Ok(root.unwrap_or(cwd).join(name))
}

fn validate_origin(origin: String) -> Result<String, ConfigError> {
    let origin = origin.strip_suffix('/').unwrap_or(&origin);
    if matches!(url::Url::parse(origin), Ok(url)
        if matches!(url.scheme(), "http" | "https")
            && url.origin().ascii_serialization() == origin)
    {
        return Ok(origin.into());
    }
    Err(ConfigError::InvalidSetting(
        "workspace.public_origin must be an HTTP(S) origin without a path, query, or credentials",
    ))
}

#[cfg(test)]
mod tests;
