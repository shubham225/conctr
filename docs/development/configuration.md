# Application configuration and logging

Copy [config.example.toml](../../config.example.toml) to `config.toml` to
customize startup. Conctr can start without this file. The workspace server
requires a database URL from the process environment or a private `.env`.
For local PostgreSQL setup, see the
[sign-in guide](../../crates/conctr-api-dioxus/README.md#server-settings).

Native launchers look for `config.toml` and `.env` from the working directory
upward. In a source checkout, the directory containing `.env.example` bounds
the search so DX can start below the workspace root. Conctr never creates either
file. The WebAssembly UI uses Dioxus's browser console logger and has no
dependency on the startup configuration crate.

## Precedence

From highest to lowest, Conctr applies process environment overrides, entries
in a private `.env`, the TOML file and Rust defaults. Restart the executable to
apply configuration changes. For the logging filter, a process-level
`RUST_LOG` takes precedence over the resolved `logging.level`.

TOML string values support `${NAME}` and `${NAME:fallback}`. Lookup uses
the process environment first and then `.env`. A missing required variable
fails startup and names the variable. An explicitly empty value counts as
present. Placeholders can appear in longer strings and take effect after
layering. Conctr substitutes values before typed decoding, so a quoted
placeholder such as `timestamps = "${SHOW_TIMESTAMPS:true}"` can supply a
boolean. Substituted text is literal and cannot introduce TOML syntax or trigger
further interpolation.

Keep credentials in the process environment or a private `.env`. Configuration
errors identify the affected file, variable or field and omit raw setting values.
Only interpolate values appropriate for the setting. For example, a path to a
private credential handoff can appear in the server's local setup prompt.

## Database URL

Set `CONCTR_DATABASE_URL` directly or map an existing environment variable in
`config.toml`.

```toml
[workspace]
database_url = "${DATABASE_URL}"
```

`CONCTR_DATABASE_URL` takes precedence over the TOML mapping. The referenced
variable can come from the process environment or a private `.env`. With
neither a direct override nor a mapping, Conctr requires
`CONCTR_DATABASE_URL`. The TOML field accepts a single required variable
reference so credentials stay in the environment or private `.env`.

## Settings

| TOML setting | Environment override | Default and meaning |
| --- | --- | --- |
| `logging.level` | `CONCTR__LOGGING__LEVEL` | `info`. An EnvFilter directive list. |
| `logging.format` | `CONCTR__LOGGING__FORMAT` | `pretty`. Select `pretty` or `json`. |
| `logging.output` | `CONCTR__LOGGING__OUTPUT` | `stdout`. Select `stdout` or `file`. |
| `logging.directory` | `CONCTR__LOGGING__DIRECTORY` | `logs`. Relative paths resolve beside the located or expected `config.toml`. |
| `logging.max_file_size_bytes` | `CONCTR__LOGGING__MAX_FILE_SIZE_BYTES` | `10485760` (10 MiB). Positive size threshold for rotation. |
| `logging.max_archives` | `CONCTR__LOGGING__MAX_ARCHIVES` | `5`. Positive number of rotated files to retain. |
| `logging.timestamps` | `CONCTR__LOGGING__TIMESTAMPS` | `true`. Include timestamps. |
| `logging.targets` | `CONCTR__LOGGING__TARGETS` | `true`. Include the tracing target. |
| `logging.source_locations` | `CONCTR__LOGGING__SOURCE_LOCATIONS` | `false`. Include source file and line. |
| `workspace.public_origin` | `CONCTR_PUBLIC_ORIGIN` | Unset. Allows loopback development. Set the public HTTPS origin for remote access. |
| `workspace.database_url` | `CONCTR_DATABASE_URL` | Required on the server. PostgreSQL connection URL. |

Set rolling file size and archive limits to positive integers. Environment
overrides and placeholders can supply integer strings.

See [Add a configuration setting](adding-configuration.md) for a walkthrough
of the Rust types, loader, consumer and tests.

## Logging and request correlation

Set a global level followed by optional target overrides. Rust crate targets
use underscores. For example, this command shows warnings across the process,
auth events at debug and management HTTP module events at trace.

```sh
RUST_LOG=warn,conctr_auth=debug,conctr_api::http=trace dx serve --package conctr-web-dioxus
```

Native tracing events go to stdout by default. JSON mode writes one object
per event. Pretty output uses one line per event in rolling files. The local
first-login and password-recovery handoff prompts and startup diagnostics go to
stderr.

To write rolling files, set the following in `config.toml` and restart.

```toml
[logging]
output = "file"
format = "json"
directory = "logs"
max_file_size_bytes = 10485760
max_archives = 5
```

Conctr creates the directory and writes filtered events directly to
`conctr.log`. Once the active file reaches the threshold, the next event
triggers rotation. An event can take the file over the threshold. The newest
archive is `conctr.log.1`, and the default policy retains up to five archives.
If you lower the archive limit, startup removes numbered archives beyond the
new limit.
File mode writes Conctr tracing events to the file. DX's terminal prefixes and
other process output stay in the terminal. Warnings marked `[web]` come
from the browser logger that DX forwards to the terminal. Use the browser
developer console for those events and the server log for the corresponding
management HTTP status.

Each file destination has one writer. For concurrent server and native client
processes, set `CONCTR__LOGGING__DIRECTORY` separately for each process or use
stdout for one of them. Use a private log directory with access limited to
the account running Conctr. The background writer uses a bounded queue and
can apply backpressure under sustained load. Normal launcher shutdown flushes
the queue. Abrupt termination can lose buffered events.

Use the management response's `x-request-id` to correlate events. The Axum
middleware records HTTP method, matched route template, response status and
elapsed time in milliseconds, rounded to three decimal places. Request context
follows async work and the blocking auth workers.
The instrumentation omits headers beyond the validated request ID, raw URLs,
credentials, tokens and bodies.

## Adding OpenTelemetry later

`conctr-observability` composes a tracing registry at process startup. The
formatting layer has its own filter. An OpenTelemetry tracing or log layer can
join the registry with its own filtering and exporter settings when needed.
Initialize exporter providers and manage their shutdown at the executable
boundary. Configure a metrics provider there when metrics are introduced.
Existing business crates can keep their native tracing events and spans.
