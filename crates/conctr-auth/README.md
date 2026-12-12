# `conctr-auth`

Implements local account authentication, first-password setup, recovery and
revocable sessions. It owns the `AccountStore` interface that
[`conctr-storage`](../conctr-storage/README.md) implements for SQL databases.
The [management API](../conctr-api/README.md) handles the HTTP transport.

## How it fits

```mermaid
flowchart LR
    Handler[Session handler] --> Auth[WorkspaceAuth] --> Store[AccountStore]
```

## Provision a local account

Follow the [accounts and permissions guide](../conctr-api-dioxus/README.md#accounts-and-permissions)
for the `conctr-account` command, supported roles and password handoff.

New and reset passwords use bcrypt at cost 12 with a random salt. Choose at
least 15 characters and at most 71 UTF-8 bytes. If startup reports an unsupported
password hash, replace the affected account's stored hash with a supported bcrypt
hash. Keep the account ID so its workspace ownership and grants stay attached.

## Use workspace sessions

Call `WorkspaceAuth::session_principal` to read owned identity metadata,
`WorkspaceAuth::renew_session` to extend an unexpired session on activity, and
`WorkspaceAuth::logout` to revoke an issued session. Password changes can
temporarily block these operations, so call them from a blocking worker in
async hosts. `WorkspaceAuth::request_recovery` returns the private handoff path when
it creates a file. The host delivers that path to the operator.

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-auth
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
