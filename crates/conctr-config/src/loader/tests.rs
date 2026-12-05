use super::*;
use crate::LogFormat;

fn sources(dir: &Path, vars: &[(&str, &str)]) -> Sources<impl Fn(&str) -> Option<OsString>> {
    let vars: HashMap<String, OsString> = vars
        .iter()
        .map(|&(name, value)| (name.into(), value.into()))
        .collect();
    Sources::discover(dir, move |name| vars.get(name).cloned()).unwrap()
}

#[test]
fn missing_file_uses_defaults_without_creating_files() {
    let dir = tempfile::tempdir().unwrap();
    let config = sources(
        dir.path(),
        &[("CONCTR_DATABASE_URL", "postgresql://localhost/conctr")],
    )
    .server()
    .unwrap();
    assert_eq!(config.logging.level, "info");
    assert_eq!(config.logging.format, LogFormat::Pretty);
    assert!(config.logging.timestamps);
    assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
}

#[test]
fn partial_config_keeps_defaults_and_expands_values() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("config.toml"),
        r#"
[logging]
level = "${LEVEL:warn},conctr_api=${API_LEVEL}"
timestamps = "${TIMESTAMPS:false}"

[workspace]
public_origin = "https://${PUBLIC_HOST:conctr.example.com}"
"#,
    )
    .unwrap();
    let config = sources(
        dir.path(),
        &[
            ("API_LEVEL", "debug"),
            ("CONCTR_DATABASE_URL", "postgresql://localhost/conctr"),
        ],
    )
    .server()
    .unwrap();
    assert_eq!(config.logging.level, "warn,conctr_api=debug");
    assert_eq!(config.logging.format, LogFormat::Pretty);
    assert!(!config.logging.timestamps);
    assert!(config.logging.targets);
    assert_eq!(
        config.workspace.public_origin.as_deref(),
        Some("https://conctr.example.com")
    );
}

#[test]
fn environment_overrides_file_and_dotenv() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join(".env"),
        "CONCTR__LOGGING__FORMAT=json\nCONCTR__LOGGING__LEVEL=warn\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("config.toml"),
        r#"
[logging]
level = "${MISSING}"
format = "pretty"
targets = false
"#,
    )
    .unwrap();
    let config = sources(
        dir.path(),
        &[
            ("CONCTR__LOGGING__LEVEL", "error"),
            ("CONCTR__LOGGING__TARGETS", "true"),
        ],
    )
    .logging()
    .unwrap();
    assert_eq!(config.format, LogFormat::Json);
    assert_eq!(config.level, "error");
    assert!(config.targets);
}

#[test]
fn reports_missing_variables_and_redacts_invalid_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "[logging]\nformat = \"${LOG_FORMAT}\"\n").unwrap();
    let err = sources(dir.path(), &[]).logging().err().unwrap();
    assert!(matches!(err, ConfigError::MissingVariable(name) if name == "LOG_FORMAT"));

    let err = sources(dir.path(), &[("LOG_FORMAT", "private://value")])
        .logging()
        .err()
        .unwrap();
    assert!(err.to_string().contains("logging.format"));
    assert!(!format!("{err:?} {err}").contains("private://value"));

    fs::write(&path, "[logging]\nformat = 'private://value\n").unwrap();
    let err = sources(dir.path(), &[]).logging().err().unwrap();
    assert!(matches!(err, ConfigError::Syntax(_)));
    assert!(!format!("{err:?} {err}").contains("private://value"));

    fs::write(&path, "").unwrap();
    let err = sources(dir.path(), &[("CONCTR_DATABASE_URL", "private://value")])
        .server()
        .err()
        .unwrap();
    assert!(!format!("{err:?} {err}").contains("private://value"));
}

#[test]
fn native_logging_skips_server_placeholders() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("config.toml"),
        r#"
[workspace]
public_origin = "${SERVER_ONLY_ORIGIN}"
"#,
    )
    .unwrap();
    assert!(sources(dir.path(), &[]).logging().is_ok());
    assert!(matches!(
        sources(dir.path(), &[]).server(),
        Err(ConfigError::MissingVariable(_))
    ));
}

#[test]
fn loads_checkout_files_from_a_nested_launcher_directory() {
    let root = tempfile::tempdir().unwrap();
    let cwd = root.path().join("target").join("server");
    fs::create_dir_all(&cwd).unwrap();
    fs::write(root.path().join(".env.example"), "").unwrap();
    fs::write(
        root.path().join(".env"),
        "CONCTR_DATABASE_URL=postgresql://localhost/conctr\n",
    )
    .unwrap();
    fs::write(
        root.path().join("config.toml"),
        "[logging]\nformat = 'json'\n[workspace]\npublic_origin = 'https://conctr.example.com/'\n",
    )
    .unwrap();

    let config = sources(&cwd, &[]).server().unwrap();
    assert_eq!(config.logging.format, LogFormat::Json);
    assert_eq!(
        config.workspace.public_origin.as_deref(),
        Some("https://conctr.example.com")
    );
}

#[test]
fn database_reference_uses_dotenv_and_allows_the_direct_override() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("config.toml"),
        "[workspace]\ndatabase_url = '${DATABASE_URL}'\n",
    )
    .unwrap();
    let err = sources(dir.path(), &[]).server().err().unwrap();
    assert!(matches!(err, ConfigError::MissingVariable(name) if name == "DATABASE_URL"));
    let direct = sources(
        dir.path(),
        &[("CONCTR_DATABASE_URL", "postgres://localhost/direct")],
    )
    .server()
    .unwrap();
    assert_eq!(
        direct.workspace.database_url(),
        "postgres://localhost/direct"
    );

    fs::write(
        dir.path().join(".env"),
        "DATABASE_URL=postgres://localhost/dotenv\n",
    )
    .unwrap();
    let mapped = sources(dir.path(), &[]).server().unwrap();
    assert_eq!(
        mapped.workspace.database_url(),
        "postgres://localhost/dotenv"
    );
}

#[test]
fn rejects_literal_database_urls_without_echoing_them() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("config.toml"),
        "[workspace]\ndatabase_url = 'postgres://user:private@localhost/db'\n",
    )
    .unwrap();
    let err = sources(dir.path(), &[]).server().err().unwrap();
    assert!(err.to_string().contains("workspace.database_url"));
    assert!(!format!("{err:?} {err}").contains("private"));
}

#[test]
fn rolling_file_settings_are_typed_and_paths_resolve_beside_config() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("config.toml"),
        r#"
[logging]
output = "file"
directory = "diagnostics"
max_file_size_bytes = "${LOG_BYTES:1024}"
max_archives = 5
"#,
    )
    .unwrap();
    let config = sources(dir.path(), &[("CONCTR__LOGGING__MAX_ARCHIVES", "2")])
        .logging()
        .unwrap();
    assert_eq!(config.output, crate::LogOutput::File);
    assert_eq!(config.directory, dir.path().join("diagnostics"));
    assert_eq!(config.max_file_size_bytes, 1024);
    assert_eq!(config.max_archives, 2);
    assert!(
        sources(dir.path(), &[("CONCTR__LOGGING__MAX_ARCHIVES", "0")])
            .logging()
            .is_err()
    );
}

#[test]
fn rolling_limits_reject_values_coerced_to_integers_by_config() {
    let dir = tempfile::tempdir().unwrap();
    for (field, variable) in [
        (
            "max_file_size_bytes",
            "CONCTR__LOGGING__MAX_FILE_SIZE_BYTES",
        ),
        ("max_archives", "CONCTR__LOGGING__MAX_ARCHIVES"),
    ] {
        for value in ["true", "1.5", "'yes'", "'${LOG_LIMIT:yes}'"] {
            fs::write(
                dir.path().join("config.toml"),
                format!("[logging]\n{field} = {value}\n"),
            )
            .unwrap();
            assert!(matches!(
                sources(dir.path(), &[]).logging(),
                Err(ConfigError::InvalidField(path)) if path == format!("logging.{field}")
            ));
        }
        assert!(matches!(
            sources(dir.path(), &[(variable, "on")]).logging(),
            Err(ConfigError::InvalidField(path)) if path == format!("logging.{field}")
        ));
        assert!(sources(dir.path(), &[(variable, "10")]).logging().is_ok());
    }
}
