# `conctr-auth`

Implements local account authentication, first-password setup, recovery and
revocable sessions. It owns the `AccountStore` interface that
[`conctr-storage`](../conctr-storage/README.md) implements for SQL databases.
The [management API](../conctr-api/README.md) handles the HTTP transport.

## Provision a local account

Follow the [accounts and permissions guide](../conctr-api-dioxus/README.md#accounts-and-permissions)
for the `conctr-account` command, supported roles and password handoff.

## Check the crate

Run from the repository root.

```sh
cargo test -p conctr-auth
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
