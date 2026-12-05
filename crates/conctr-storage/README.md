# `conctr-storage`

Provides the SQLx connection pool and account repository used by the
management server. `Database` opens a PostgreSQL connection pool.
`SqlAccounts` implements authentication’s `AccountStore` interface.
Versioned schemas live in [migrations/](migrations/).

Use the [account storage guide](../conctr-api-dioxus/README.md#postgresql-account-storage)
to configure a development server.

## Credential storage

`SqlCredentials` shares the PostgreSQL pool with `SqlAccounts` and owns
credential queries. The catalog returns stable IDs and display metadata. The
server-side repository resolves a credential ID into authentication material
for future endpoint execution.

Conctr stores credential material encrypted in PostgreSQL. Back up
`credentials.key` from the private Conctr configuration directory separately
from the database. Restore the same key with the database. Conctr creates the
file when it initializes an empty catalog.

## Check the crate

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
