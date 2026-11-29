# `conctr-storage`

Provides the SQLx connection pool and account repository used by the
management server. `Database` selects PostgreSQL or MariaDB from the URL.
`SqlAccounts` implements authentication’s `AccountStore` interface.
Versioned schemas live in [migrations/](migrations/).

Use the [account storage guide](../conctr-api-dioxus/README.md#postgresql-account-storage)
to configure a development server.

## Check the crate

Run from the repository root.

```sh
cargo test -p conctr-storage
```

The database integration tests are ignored by default. Set `DATABASE_URL`
to a disposable instance with permission to create test databases, then run
only the tests for that engine.

```sh
cargo test -p conctr-storage --test databases postgres_ -- --ignored
# Or, with a MariaDB DATABASE_URL:
cargo test -p conctr-storage --test databases mariadb_ -- --ignored
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
