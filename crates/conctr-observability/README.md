# `conctr-observability`

Installs the process-wide tracing subscriber for native Conctr executables. Libraries emit events through `tracing` and inherit the subscriber installed by the launcher.

## How it fits

```mermaid
flowchart LR
    Settings[LoggingConfig] --> Subscriber[Tracing subscriber] --> Output[Stdout or rolling file]
```

## Initialize logging

Call `init(&settings)` once during startup with a [validated logging configuration](../conctr-config/README.md). Keep the returned `LoggingGuard` alive while the executable is running so the file writer can finish queued events on shutdown.

Choose pretty or JSON formatting and stdout or rolling file output in the [example configuration](../../config.example.toml). File output uses the configured directory, maximum file size and archive count. Set `RUST_LOG` to override the configured level, for example `info,conctr_api=debug`. Invalid filters and attempts to install a second subscriber return an `InitError`.

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-observability
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
