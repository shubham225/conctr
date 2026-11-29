# Contributing to Conctr

Conctr is a Rust workspace with Dioxus web and desktop apps. Contributions can
improve the product, reusable controls, tests or documentation. The
[workspace and crate map](docs/architecture/crate-map.md) describes what each
package owns and where the integration runtime is still a scaffold.

## Report a bug or propose a change

Search the [issue tracker](https://github.com/shubham225/conctr/issues) for
existing reports. Include the affected package or app, your operating system
and toolchain versions, steps to reproduce, and the expected and actual
behavior. For a proposal, describe the problem and a concrete use case.
Redact credentials, session tokens, connection strings and temporary passwords
from logs and screenshots.

## Set up the workspace

Fork the repository, clone your fork and create a topic branch. Run commands
from the repository root. Install a Rust toolchain that supports edition 2024
with Rustfmt and Clippy. For frontend work, install the Dioxus CLI version listed
in the [workspace requirements](README.md#requirements). Install the WebAssembly
target for the web app and design kit.

```sh
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown
export CARGO_BUILD_JOBS=1
cargo metadata --no-deps --format-version 1
```

- [Web launcher](apps/web-dioxus/README.md) covers startup. The
  [sign-in guide](crates/conctr-api-dioxus/README.md) covers the local database,
  first login and password recovery.
- [Desktop launcher](apps/desktop-dioxus/README.md) covers native prerequisites
  and API configuration.
- [Design kit](apps/conctr-design-kit/README.md) covers gallery startup and
  browser checks for reusable controls.

See the [development setup](docs/development/setup.md) for workspace-wide checks
and [engineering learnings](docs/development/learnings.md) for manifest formatting,
scratch files and the low-memory workflow.

## Make a change

- Read [AGENTS.md](AGENTS.md) and the scoped instructions for the packages you
  touch. AI tools are optional.
- Keep domain rules, authentication policy and management API contracts
  independent of Dioxus. Enforce protected operations on the server.
- Put shared product routes and session UI in
  [the shared app](crates/conctr-app-dioxus/README.md) and OS behavior in the
  relevant launcher. Reuse [UI controls](crates/conctr-ui-dioxus/README.md)
  and follow the [theming guide](docs/development/theming.md). Update the
  gallery example when adding a reusable control.
- Document public APIs and update the owning README when changing startup,
  navigation or the way callers use a component.

## Verify your change

Start with the affected package or renderer. Keep heavy checks sequential.
For example, these commands check formatting and exercise the management API
with its server feature enabled.

```sh
cargo fmt --all --check
cargo check -p conctr-api --features server --message-format=short
cargo test -p conctr-api --features server
```

For UI changes, exercise the affected view with a keyboard, in both themes and
at a narrow viewport. Check reduced motion for animated views. On web, check
that the server-rendered page becomes interactive. For sign-in or routing
changes, open the affected URL before signing in and verify it again after login.

For documentation changes, run:

```sh
python3 docs/development/scripts/check_docs.py
```

## Open a pull request

Keep the change focused. Describe the problem, what changed and how you
verified it. Link related issues, mention any checks you could not run and
include screenshots or a short recording for visible changes. Call out any
configuration or migration steps reviewers need.

Conctr is available under the [MIT License](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE).
