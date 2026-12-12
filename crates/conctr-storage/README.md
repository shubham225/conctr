# `conctr-storage`

Provides the SQLx connection pool and account repository used by the
management server. `Database` opens a PostgreSQL connection pool.
`SqlAccounts` implements authentication’s `AccountStore` interface.
Versioned schemas live in [migrations/](migrations/).

Use the [account storage guide](../conctr-api-dioxus/README.md#postgresql-account-storage)
to configure a development server.

## How it fits

```mermaid
flowchart LR
    Handler[Management server] --> Repository[SQLx repository] --> DB[(PostgreSQL)]
```

## Workspace storage

`SqlWorkspaces` stores workspace ownership, installation teams, and direct user
and team grants. The session identifies an account by its persistent local ID.
The repository reads effective permissions from current workspace grants and team
membership. The workspace migration places any existing credentials in a private
Default workspace owned by an installation administrator. Workspace avatar colors
are stored with workspace metadata and default to indigo.

## Credential storage

`SqlCredentials` shares the PostgreSQL pool with `SqlAccounts` and owns
credential queries. The catalog returns stable IDs and display metadata. Each credential has a single
owning workspace. For future endpoint execution, the server-side resolver requires
the source workspace, credential ID, and consumer workspace. It resolves a shared
credential only while the recipient has a corresponding share row.

Conctr stores credential material encrypted in PostgreSQL. Back up
`credentials.key` from the private Conctr configuration directory separately
from the database. Restore the same key with the database. Conctr creates the
file when it initializes an empty catalog.

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-storage
```

The database integration tests are ignored by default. Set `DATABASE_URL`
to a disposable PostgreSQL instance with permission to create test databases.

```sh
cargo test -p conctr-storage --test databases postgres_ -- --ignored
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
