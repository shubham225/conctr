//! Process-wide tracing setup for Conctr executables.
//!
//! Call [`init`] once in the executable before starting application services.
//! Libraries can emit events and spans with the standard `tracing` macros.

mod rolling;

use conctr_config::{LogFormat, LogOutput, LoggingConfig};
use std::{env, ffi::OsStr, fmt, io};
use tracing_subscriber::{EnvFilter, Layer, Registry, filter::LevelFilter, layer::SubscriberExt};

/// A subscriber could not be configured or installed.
#[derive(Debug, PartialEq, Eq)]
pub enum InitError {
    /// The environment filter was malformed or had invalid Unicode.
    EnvironmentFilter,
    /// The configured filter was malformed.
    ConfiguredFilter,
    /// A process subscriber had already been installed.
    AlreadyInitialized,
    /// The configured file destination could not be opened.
    FileOutput(io::ErrorKind),
    /// Another process already owns the rolling files.
    FileInUse,
}

impl fmt::Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentFilter => f.write_str(
                "Invalid RUST_LOG filter. Use directives such as info,conctr_api=debug",
            ),
            Self::ConfiguredFilter => f.write_str(
                "Invalid logging.level filter. Use directives such as info,conctr_api=debug",
            ),
            Self::AlreadyInitialized => f.write_str("A global tracing subscriber is already installed"),
            Self::FileOutput(kind) => write!(f, "Cannot open rolling logs in logging.directory ({kind})"),
            Self::FileInUse => f.write_str(
                "Another Conctr process owns the rolling logs in logging.directory. Use a separate directory",
            ),
        }
    }
}

impl std::error::Error for InitError {}

/// Owns the resources needed to flush file logs and release the writer lock.
#[must_use = "keep the logging guard alive until the application shuts down"]
pub struct LoggingGuard {
    _rolling: Option<tracing_appender::non_blocking::WorkerGuard>,
}

/// Install the process subscriber before starting the application.
///
/// Keep the returned guard alive until shutdown so the rolling writer can
/// flush buffered events.
///
/// # Errors
///
/// Returns an error for an invalid filter, unavailable file destination, or
/// duplicate subscriber registration.
pub fn init(settings: &LoggingConfig) -> Result<LoggingGuard, InitError> {
    let filter = resolve_filter(settings, env::var_os("RUST_LOG").as_deref())?;
    // Apply filtering to this layer so future telemetry sinks can choose
    // independent policies.
    let (layer, rolling) = match settings.output {
        LogOutput::Stdout => (format_layer(settings, io::stdout), None),
        LogOutput::File => {
            let (writer, guard) = rolling::open(settings)?;
            (format_layer(settings, writer), Some(guard))
        }
    };
    let subscriber = Registry::default().with(layer.with_filter(filter));
    tracing::subscriber::set_global_default(subscriber)
        .map_err(|_| InitError::AlreadyInitialized)?;
    Ok(LoggingGuard { _rolling: rolling })
}

fn format_layer(
    settings: &LoggingConfig,
    writer: impl for<'a> tracing_subscriber::fmt::MakeWriter<'a> + Send + Sync + 'static,
) -> Box<dyn Layer<Registry> + Send + Sync> {
    let format = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        .with_target(settings.targets);
    match settings.format {
        LogFormat::Pretty if settings.output == LogOutput::File => {
            let format = format
                .compact()
                .with_file(settings.source_locations)
                .with_line_number(settings.source_locations)
                .with_ansi(false);
            if settings.timestamps {
                format.boxed()
            } else {
                format.without_time().boxed()
            }
        }
        LogFormat::Pretty => {
            let format = format
                .pretty()
                .with_file(settings.source_locations)
                .with_line_number(settings.source_locations)
                .with_ansi(false);
            if settings.timestamps {
                format.boxed()
            } else {
                format.without_time().boxed()
            }
        }
        LogFormat::Json => {
            let format = format
                .json()
                .with_file(settings.source_locations)
                .with_line_number(settings.source_locations);
            if settings.timestamps {
                format.boxed()
            } else {
                format.without_time().boxed()
            }
        }
    }
}

fn resolve_filter(settings: &LoggingConfig, env: Option<&OsStr>) -> Result<EnvFilter, InitError> {
    let (directives, error) = match env {
        Some(raw) => (
            raw.to_str().ok_or(InitError::EnvironmentFilter)?,
            InitError::EnvironmentFilter,
        ),
        None => (settings.level.as_str(), InitError::ConfiguredFilter),
    };
    EnvFilter::builder()
        .with_regex(false)
        .with_default_directive(LevelFilter::INFO.into())
        .parse(directives)
        .map_err(|_| error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_json_events_by_size_and_keeps_only_the_configured_archives() {
        use std::fs;
        let directory = tempfile::tempdir().unwrap();
        let settings = LoggingConfig {
            format: LogFormat::Json,
            output: LogOutput::File,
            directory: directory.path().join("logs"),
            max_file_size_bytes: 1,
            max_archives: 2,
            ..LoggingConfig::default()
        };
        let (writer, guard) = rolling::open(&settings).unwrap();
        assert!(matches!(
            rolling::open(&settings),
            Err(InitError::FileInUse)
        ));
        let subscriber = Registry::default().with(format_layer(&settings, writer));
        tracing::subscriber::with_default(subscriber, || {
            for sequence in 1..=4 {
                tracing::info!(sequence, "rolling test event");
            }
        });
        drop(guard);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            match rolling::open(&settings) {
                Ok(_) => break,
                Err(InitError::FileInUse) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(error) => panic!("Cannot reopen rolling logs: {error}"),
            }
        }
        for (name, sequence) in [("conctr.log", 4), ("conctr.log.1", 3), ("conctr.log.2", 2)] {
            let text = fs::read_to_string(settings.directory.join(name)).unwrap();
            let event: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(event["fields"]["sequence"], sequence);
        }
        assert!(!settings.directory.join("conctr.log.3").exists());
    }

    #[test]
    fn opening_with_a_lower_archive_limit_prunes_only_rolling_files() {
        let directory = tempfile::tempdir().unwrap();
        let settings = LoggingConfig {
            directory: directory.path().to_path_buf(),
            max_archives: 1,
            ..LoggingConfig::default()
        };
        for name in [
            "conctr.log.1",
            "conctr.log.2",
            "conctr.log.3",
            "conctr.log.03",
            "conctr.log.other",
        ] {
            std::fs::write(directory.path().join(name), "").unwrap();
        }
        let (_writer, _guard) = rolling::open(&settings).unwrap();
        for name in ["conctr.log.1", "conctr.log.03", "conctr.log.other"] {
            assert!(directory.path().join(name).exists());
        }
        for name in ["conctr.log.2", "conctr.log.3"] {
            assert!(!directory.path().join(name).exists());
        }
    }

    #[test]
    fn honors_formatter_metadata_settings() {
        for format in [LogFormat::Pretty, LogFormat::Json] {
            for show_metadata in [false, true] {
                let settings = LoggingConfig {
                    format,
                    output: LogOutput::File,
                    timestamps: show_metadata,
                    targets: show_metadata,
                    source_locations: show_metadata,
                    ..LoggingConfig::default()
                };
                let output = tempfile::NamedTempFile::new().unwrap();
                let subscriber =
                    Registry::default().with(format_layer(&settings, output.reopen().unwrap()));
                tracing::subscriber::with_default(subscriber, || {
                    tracing::info!(target: "sample_module", example_field = 42, "sample event");
                });
                let line = std::fs::read_to_string(output.path()).unwrap();
                assert!(line.contains("sample event"));
                assert!(line.ends_with('\n'));
                assert_eq!(line.lines().count(), 1);
                assert_eq!(line.contains("sample_module"), show_metadata);
                assert_eq!(line.contains("src/lib.rs"), show_metadata);
                if format == LogFormat::Json {
                    let json: serde_json::Value = serde_json::from_str(&line).unwrap();
                    assert_eq!(json["fields"]["example_field"], 42);
                    assert_eq!(json.get("timestamp").is_some(), show_metadata);
                    assert_eq!(json.get("line_number").is_some(), show_metadata);
                }
            }
        }
    }

    #[test]
    fn resolves_default_config_and_environment_in_order() {
        let mut config = LoggingConfig::default();
        assert_eq!(resolve_filter(&config, None).unwrap().to_string(), "info");
        config.level = "warn,conctr_auth=debug,conctr_api::http=trace".into();
        assert_eq!(
            resolve_filter(&config, None).unwrap().to_string(),
            "conctr_api::http=trace,conctr_auth=debug,warn",
        );
        assert_eq!(
            resolve_filter(&config, Some("error".as_ref()))
                .unwrap()
                .to_string(),
            "error"
        );
        assert_eq!(
            resolve_filter(&config, Some("".as_ref()))
                .unwrap()
                .to_string(),
            "info"
        );
    }

    #[test]
    fn reports_invalid_effective_filter_without_echoing_it() {
        let config = LoggingConfig {
            level: "private=value".into(),
            ..LoggingConfig::default()
        };
        assert_eq!(
            resolve_filter(&config, None).unwrap_err(),
            InitError::ConfiguredFilter
        );
        assert!(resolve_filter(&config, Some("info".as_ref())).is_ok());
        assert_eq!(
            resolve_filter(&config, Some("private=value".as_ref())).unwrap_err(),
            InitError::EnvironmentFilter
        );
    }
}
