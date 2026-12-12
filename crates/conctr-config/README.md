# `conctr-config`

Native launchers read startup settings through two entry points. The web server needs both workspace and logging settings. The desktop client can load its logging settings independently.

## How it fits

```mermaid
flowchart LR
    Sources[Environment, .env and TOML] --> Loader[Typed settings loader] --> Launcher[Native launcher]
```

## Load settings

| Caller | Entry point | Result |
| --- | --- | --- |
| Management host | `load_server()` | A `ServerConfig` with logging settings and a validated database URL and optional public origin. |
| Native client | `load_logging()` | A `LoggingConfig` for initializing the process subscriber. |

Use the [example configuration](../../config.example.toml) for optional TOML settings. Supply `CONCTR_DATABASE_URL` in the process environment or a private `.env` file. A TOML database setting can reference an environment variable with `${DATABASE_URL}`. Configuration errors identify the field or missing variable and omit its value.

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-config
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
