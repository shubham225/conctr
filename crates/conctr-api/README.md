# `conctr-api`

Defines the management HTTP contracts shared by clients and the server.
Clients can use the session, system, workspace, credential and response types
without pulling in Axum.

## How it fits

```mermaid
flowchart LR
    Client -->|HTTP request| Router[Axum router] -->|typed result| Response[JSON response]
```

## Features

- Use the default crate for contract types and `api_path`.
- Enable `server` to use the Axum router. The web launcher mounts it alongside
  the Dioxus app. Call `http::initialize(&config.workspace)` with validated
  settings to prepare storage and get the configured router.

Session responses include the account's public profile. Authenticated users can
update their own display name and avatar with `POST /auth/profile`. Account
directory entries include display name, avatar and active status; installation
administrators can activate or deactivate member accounts. Password hashes
remain internal to authentication and storage.

See the [HTTP reference](../../docs/architecture/api-and-events.md) for routes,
response envelopes and Problem Details. The [Dioxus API client](../conctr-api-dioxus/README.md)
documents local server configuration and first sign-in.

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-api
cargo test -p conctr-api --features server
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
