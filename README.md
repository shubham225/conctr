# Conctr

<p align="center">
  <picture>
    <source
      media="(prefers-color-scheme: dark)"
      srcset="assets/readme/logo/horizontal-color-on-dark.svg"
    >
    <source
      media="(prefers-color-scheme: light)"
      srcset="assets/readme/logo/horizontal-color.svg"
    >
    <img
      src="assets/readme/logo/horizontal-color.svg"
      height="64"
      alt="CONCTR Logo"
    >
  </picture>
</p>

<p align="center">
  <a href="#technology"><picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Rust-1.99.1.svg?logo=rust&amp;variant=secondary&amp;size=sm&amp;radius=3&amp;mode=dark">
      <img src="https://shieldcn.dev/badge/Rust-1.99.1.svg?logo=rust&amp;variant=secondary&amp;size=sm&amp;radius=3&amp;mode=light" height="28" alt="Rust 1.99.1">
    </picture><picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Cargo-1.99.1.svg?logo=ri%3ALuPackage&amp;variant=secondary&amp;size=sm&amp;radius=3&amp;mode=dark">
      <img src="https://shieldcn.dev/badge/Cargo-1.99.1.svg?logo=ri%3ALuPackage&amp;variant=secondary&amp;size=sm&amp;radius=3&amp;mode=light" height="28" alt="Cargo 1.99.1">
    </picture><picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Dioxus-0.7.10.svg?logo=ri%3ALuDna&amp;variant=secondary&amp;size=sm&amp;radius=3&amp;mode=dark">
      <img src="https://shieldcn.dev/badge/Dioxus-0.7.10.svg?logo=ri%3ALuDna&amp;variant=secondary&amp;size=sm&amp;radius=3&amp;mode=light" height="28" alt="Dioxus 0.7.10">
    </picture></a>
</p>

<p align="center">
  <a href="#project-status"><picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Status-Early%20Development.svg?variant=secondary&amp;size=sm&amp;mode=dark&amp;logo=ri%3ARiTimeLine&amp;valueColor=ff8a6b">
      <img src="https://shieldcn.dev/badge/Status-Early%20Development.svg?variant=secondary&amp;size=sm&amp;mode=light&amp;logo=ri%3ARiTimeLine&amp;valueColor=c2410c" height="28" alt="Project status: early development">
    </picture></a>
  <a href="AGENTS.md"><picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Agent--Friendly-AGENTS.md-slate.svg?variant=secondary&amp;size=sm&amp;mode=dark&amp;logo=ri%3ARiRobot2Line">
      <img src="https://shieldcn.dev/badge/Agent--Friendly-AGENTS.md.svg?variant=secondary&amp;size=sm&amp;mode=light&amp;logo=ri%3ARiRobot2Line" height="28" alt="Agent-Friendly: AGENTS.md">
    </picture></a>
  <a href="#license"><picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/License-MIT_or_Apache--2.0-blue.svg?logo=ri%3ARiScales3Line&amp;variant=secondary&amp;size=sm&amp;mode=dark">
      <img src="https://shieldcn.dev/badge/License-MIT_or_Apache--2.0-blue.svg?logo=ri%3ARiScales3Line&amp;variant=secondary&amp;size=sm&amp;mode=light" height="28" alt="License: MIT or Apache-2.0">
    </picture></a>
</p>

<p align="center">
<b>CONCTR (pronounced Connector)</b> is an enterprise integration platform designed to connect applications, APIs, services, and data systems through a unified integration layer.
</p>

---

## Project status

Conctr is in early development. Users can sign in, recover a local account,
choose a workspace and manage outbound credentials. Administrators can manage
workspace access for users and teams. The Dashboard combines live server details
with sample workflow metrics. Integration execution and external adapters are
still proposed.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="assets/readme/previews/sign-in.png">
  <img src="assets/readme/previews/sign-in.gif" alt="Conctr login page showing the Sequence buffer reorder messages beside the sign-in form">
</picture>

The design kit runs separately and uses sample data. Its Toast example shows
how keyboard focus or hover expands a stack of notifications.

![Collapsed and expanded notifications in the design kit](assets/readme/previews/toast-stack.gif)

## Goals and future work

The goal is to let teams connect systems that use different APIs and message
formats. For example, an order integration could receive JSON from a storefront,
translate it into the XML expected by a supplier, and record whether delivery
succeeded.

Gregor Hohpe and Bobby Woolf’s *Enterprise Integration Patterns* guides this
design. A **Message Translator** addresses the format change in the order
example. A **Content-Based Router** could select a supplier using a field in
the order. Future work includes reusable connections, mapping and routing,
and a run history that helps operators trace failures. The execution model,
connector interfaces and persistence needs for integration runs remain open.

## Technology

- **Rust and Cargo** provide the backend language and the workspace for shared libraries and application launchers.
- **Axum, Tokio and Serde** serve the management API and encode its typed requests and responses as JSON.
- **WebAssembly and native desktop builds** deliver the shared client to browsers and desktop users. Rust UI components and Tailwind CSS supply controls styled with Conctr’s brand tokens.

## Requirements

- Rust and Cargo with support for the 2024 edition
- A PostgreSQL database and role for the management server with the default configuration
- [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/#install-the-dioxus-cli) 0.7.10
- `wasm32-unknown-unknown` Rust target for the web client

## Build and run

From the repository root, install the web target and build the web client and server.

```sh
rustup target add wasm32-unknown-unknown
dx build --package conctr-web-dioxus --web --fullstack --release
```

## Apps

For local development, run the command for the app you want from the repository root.

| App | Purpose | Run locally |
| --- | --- | --- |
| [Design kit](apps/conctr-design-kit/README.md) | Browse reusable components, icons and themes, and try mapping and workflow examples with sample data. | `dx serve --package conctr-design-kit --platform web` |
| [Web](apps/web-dioxus/README.md) | Open the workspace in a browser and run the management API alongside it. | `dx serve --package conctr-web-dioxus` |
| [Desktop](apps/desktop-dioxus/README.md) | Open the shared workspace in a native window with desktop window controls. | `dx serve --package conctr-desktop-dioxus --platform desktop` |

For the web app, create the database and configure the server connection using the [account storage guide](crates/conctr-api-dioxus/README.md#postgresql-account-storage). Then open the URL printed in the terminal. On first launch, the server prints the path
to a private temporary password file. Sign in as `admin` with that password and
choose a permanent one. The Dashboard shows the server version, operating system
and architecture.

## Configuration

Supply the database URL in the process environment or copy the [environment template](.env.example) to a private `.env` file. Process variables override file entries. Restart the server to apply changes. See the [configuration and logging guide](docs/development/configuration.md) for TOML options and precedence.

| Variable | Used by | Purpose |
| --- | --- | --- |
| `CONCTR_DATABASE_URL` | Server | Required database URL. Use a PostgreSQL connection URL. |
| `CONCTR_PUBLIC_ORIGIN` | Server | HTTPS origin used by browsers for remote access. Leave blank for local development. |
| `CONCTR_NATIVE_API_ORIGIN` | Desktop client build | HTTPS address of the server. Set before building a desktop release. |

## Architecture

The web and desktop clients share the workspace screens. Both call the versioned
management API over HTTP. For example, opening Dashboard requests
`GET /api/v1/system/details`. The server checks the session before returning its
build and platform details.

| Component | Responsibility |
| --- | --- |
| Application launchers | Start the web server or native window and load the shared workspace. |
| Shared client | Provide sign-in, navigation and Dashboard, and send management requests. |
| Management API (`conctr-api`) | Define request and response types and serve endpoints under `/api/v1`. |
| Authentication (`conctr-auth`) | Verify account credentials, handle password setup and recovery, and issue and revoke sessions. |

### Library guides

| Package | Responsibility |
| --- | --- |
| [conctr-ui-dioxus](crates/conctr-ui-dioxus/README.md) | Reusable controls, compositions, themes, icons, fonts and bundled styles. |
| [conctr-api-dioxus](crates/conctr-api-dioxus/README.md) | Dioxus client for the management HTTP API. Reuses the server's contract types. |
| [conctr-api](crates/conctr-api/README.md) | Framework-independent management contracts and an optional Axum HTTP server. |
| [conctr-core](crates/conctr-core/README.md) | Workspace identities and permission keys, outbound credential types and validation rules. |
| [conctr-config](crates/conctr-config/README.md) | Resolve startup sources, interpolate environment variables and validate typed settings. |
| [conctr-observability](crates/conctr-observability/README.md) | Compose and install the process tracing subscriber from logging settings. |
| [conctr-connectors](crates/conctr-connectors/README.md) | Proposed: Adapt a particular external system or protocol |
| [conctr-transform](crates/conctr-transform/README.md) | Proposed: Convert a message's structure or representation |
| [conctr-engine](crates/conctr-engine/README.md) | Proposed: Coordinate a running integration over time |
| [conctr-storage](crates/conctr-storage/README.md) | SQLx pool and PostgreSQL migrations, account and workspace repositories, team and user grants, and encrypted credentials with workspace shares. |
| [conctr-auth](crates/conctr-auth/README.md) | Local accounts, password setup and recovery, session issuance and revocation. |
| [conctr-gateway](crates/conctr-gateway/README.md) | Proposed: Expose integration endpoints to external systems |
| [conctr-app-dioxus](crates/conctr-app-dioxus/README.md) | Shared sign-in, workspace navigation, settings, directory administration, credential management, and Dashboard. |

### Architecture principles

- Keep business rules and management API contracts independent of the frontend
  framework so another client can use the same operations.
- Share screens across clients and keep operating-system behavior in each
  launcher. The desktop launcher, for example, owns native window controls.
- Enforce authorization on the server for every protected operation, including
  requests made directly to the API.
- Choose crate boundaries around working integrations. Start with a module and
  extract a library when independent callers need the same behavior.

## Contributing

Read the [contributing guide](CONTRIBUTING.md) for local setup, focused checks
and pull request guidance. Use the [workspace and crate map](docs/architecture/crate-map.md)
to find the package that owns a change.

## Tests

Run from the repository root. See the [contributing guide](CONTRIBUTING.md#verify-your-change)
for focused checks.

```sh
cargo test --workspace
cargo test -p conctr-api --features server
```

## License

Conctr is available under either the [MIT License](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE).
