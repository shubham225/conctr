# `conctr-desktop-dioxus`

The desktop launcher supplies a native window, Conctr icon and custom title bar
to the shared product app. Window dragging, minimizing, maximizing and closing
are handled in the [desktop entry point](src/main.rs). Routes and session UI
live in the [shared app](../../crates/conctr-app-dioxus/README.md).

## Shared sign-in screen

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/readme/previews/sign-in.png">
  <img src="../../assets/readme/previews/sign-in.gif" alt="Conctr login page showing the Sequence buffer reorder messages beside the sign-in form">
</picture>

## Run locally

Install the Dioxus CLI and the desktop dependencies for your OS. See the
[Dioxus desktop setup](https://dioxuslabs.com/learn/0.7/getting_started/#platform-specific-dependencies).

Run from the repository root.

```sh
dx serve --package conctr-desktop-dioxus --platform desktop
```

The `desktop` feature enables the renderer and native API client. The `server`
feature hosts the workspace API for fullstack development. Cargo requires one
of these features to run the launcher directly. Packaged release
clients need the HTTPS `CONCTR_NATIVE_API_ORIGIN` at build time. See the
[configuration guide](../../crates/conctr-api-dioxus/README.md).

For native logging settings, see the
[configuration and logging guide](../../docs/development/configuration.md).

## Verify changes

From the repository root, check the launcher with its renderer enabled.

```sh
CARGO_BUILD_JOBS=1 cargo check -p conctr-desktop-dioxus --features desktop
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
