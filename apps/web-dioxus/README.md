# Conctr web launcher

The browser build launches the shared product `App`. The server loads typed
configuration, initializes tracing and calls `serve_workspace` to mount the
management API alongside the server-rendered app. The `web` and `server` Cargo features select those entry points.
See the [launcher](src/main.rs) and [shared app](../../crates/conctr-app-dioxus/README.md).

## Run locally

Install the Dioxus CLI and WebAssembly target listed in the
[workspace requirements](../../README.md#requirements). Configure local account
storage using the [server setup guide](../../crates/conctr-api-dioxus/README.md#server-settings).

Run from the repository root and open the URL printed by DX.

```sh
dx serve --package conctr-web-dioxus
```

Use the [sign-in guide](../../crates/conctr-api-dioxus/README.md) for first login,
recovery and server settings. Use the header breadcrumb to create or switch workspaces.
Open **Connectivity → Credentials** in the selected workspace to manage
outbound authentication or share credential use with another workspace. See
[credential storage](../../crates/conctr-storage/README.md#credential-storage)
for key backup and restore.

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
