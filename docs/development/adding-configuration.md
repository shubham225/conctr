# Add a configuration setting to Conctr

Use this workflow for settings a launcher reads at startup. The walkthrough
uses the existing `logging.max_archives` setting, which controls how many
rotated log files Conctr retains.

1. **Add the typed field and its default.** Find the section in
   [conctr-config](../../crates/conctr-config/src/lib.rs). For this example,
   `LoggingConfig` defines `pub max_archives: usize`, and its `Default`
   implementation sets it to `5`. The section's `#[serde(default)]` lets
   older or partial TOML files omit the new field.
2. **Register the environment override.** In
   [loader.rs](../../crates/conctr-config/src/loader.rs), add
   `("CONCTR__LOGGING__MAX_ARCHIVES", "logging.max_archives")` to
   `LOGGING_OVERRIDES`. Use `SERVER_OVERRIDES` for workspace server settings.
   For a new section, add it to the loader's typed `Settings` struct and pass
   the section to its consumer. Server-only settings belong on the server
   loading path.
3. **Validate before starting services.** Serde handles type conversion. Add
   semantic checks in the loader, such as rejecting zero archives. Put the
   setting name and the expected constraint in the error. For settings that
   carry secrets, omit their values from diagnostics and keep the secrets in
   environment variables or a private `.env`.
4. **Pass the value to its consumer.** The launcher passes `LoggingConfig`
   into `conctr_observability::init`. The
   [rolling writer](../../crates/conctr-observability/src/rolling.rs) uses
   `settings.max_archives` to configure retention. Keep file and environment
   reads in the loader so all consumers see the same resolved settings.
5. **Update the example and test the behavior.** Add the field and its default
   to [config.example.toml](../../config.example.toml) and document its override
   in the [configuration reference](configuration.md#settings). Test the
   default, TOML value, environment precedence and an invalid value in
   [loader tests](../../crates/conctr-config/src/loader/tests.rs). Use a
   temporary directory and the existing environment fixture to keep tests
   independent of the developer's settings.

Run `cargo test -p conctr-config` and the affected consumer's tests, then
`python3 docs/development/scripts/check_docs.py` from the workspace root.
