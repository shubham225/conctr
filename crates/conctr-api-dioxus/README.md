# `conctr-api-dioxus`

This crate adapts the management API to Dioxus. Client calls reuse the response
types from `conctr-api` and convert HTTP problems to `ServerFnError`. With the
`server` feature it re-exports router setup for the fullstack host. See the
[client implementation](src/lib.rs).

## How it fits

```mermaid
flowchart LR
    Page[Dioxus page] --> Client[Typed HTTP client] --> API[Management API]
```

## Start the app

Configure the database as described below, then run this command from the
repository root. It starts the UI and API together. Open the URL printed by DX
to sign in.

```sh
dx serve --package conctr-web-dioxus
```

1. On a fresh install the username is **admin**. The server prints the location
   of your private temporary password file. Open that file on the server computer
   and copy its contents into the login window.
2. Sign in with that password. Choose and confirm your own password in the login
   window. Finishing setup opens the workspace and retires the temporary password.
3. On future starts, sign in with your saved password. Existing installations
   use their current accounts. Restarting during first-run setup keeps the
   same temporary password until setup succeeds.

## Server settings

Set `CONCTR_DATABASE_URL` in the process environment, or copy
[.env.example](../../.env.example) to a private workspace `.env` and edit the
connection there. You can also map a custom environment variable with
`workspace.database_url` in `config.toml`. The launcher reads settings once
at startup. See the
[configuration and logging guide](../../docs/development/configuration.md) for
the optional TOML file, environment precedence and log controls.

### Workspaces and access

Use the sidebar to create or switch workspaces after signing in. The installation
administrator can provision members under **Settings → Users** and manage
teams under **Settings → Teams**.
Installation administrators manage user and team permissions in workspace settings.
Workspace and directory requests use the same session and HTTP client as sign-in.
The server resolves grants against local account IDs, independently of the login
method. See the [management contracts](../../docs/architecture/api-and-events.md).

## PostgreSQL account storage

On Ubuntu, install the service and client. For a fresh installation run:

```sh
sudo apt update
sudo apt install postgresql postgresql-client
sudo systemctl enable --now postgresql
sudo -u postgres createuser --login conctr-admin
sudo -u postgres psql -c '\password "conctr-admin"'
sudo -u postgres createdb --owner=conctr-admin conctr
```

Skip creation commands for a role or database you already created. The password
prompt hides input. The server role needs permission to create and update tables
in the target database. Use this connection in the workspace `.env`:

```dotenv
CONCTR_DATABASE_URL=postgresql://conctr-admin@127.0.0.1:5432/conctr
```

Run `touch ~/.pgpass && chmod 600 ~/.pgpass` and edit that file privately. Add
`127.0.0.1:5432:conctr:conctr-admin:YOUR_PASSWORD` using the role password.
Escape a literal colon as `\:` and a backslash as `\\`. Verify the connection
with `psql -X -w -h 127.0.0.1 -U conctr-admin -d conctr -c 'SELECT current_user'`.
Restart Conctr. SQLx applies schema migrations automatically.

Accounts are stored in the selected database. The OS user's Conctr configuration
directory holds the private initial-admin invitation and temporary password
recovery handoffs.

Open the exact URL printed by Dioxus. For remote access, set `CONCTR_PUBLIC_ORIGIN` to the exact external HTTPS origin
(scheme, host and optional port, with an optional trailing slash), terminate TLS at a
trusted reverse proxy, and keep the backend private. Allow only the product's
origin to call the API from browsers. Never log password request bodies, cookies
or password handoff contents. Keep handoffs outside public assets.

For a packaged desktop launcher, set `CONCTR_NATIVE_API_ORIGIN` in the
workspace-root `.env` or build environment to the HTTPS address of this same
fullstack server. The native build includes only this public setting from the file.
Native release launchers require this setting. Native debug builds also support
the Dioxus local development server.

## Accounts and permissions

Installation administrators can provision members under **Settings → Users**.
For offline administration, run
`cargo run -p conctr-auth --bin conctr-account -- USERNAME member` in a private
terminal to generate a bcrypt hash. When replacing an unsupported hash in an existing
account, update only `password_hash` in its existing `conctr_accounts` row using a
parameterized database client. Retain the account ID and restart Conctr.

For password recovery, choose **Forgot password?** and submit the workspace
username. For a provisioned account, the server writes a private JSON handoff
file in the private handoff directory and prints its path in the server terminal. The
administrator verifies the requester's identity through a trusted channel before
privately delivering the temporary password. It expires after 15 minutes or a
server restart. Repeat requests reuse the active password.

Sign in with the same username and temporary password, then choose a permanent
password. Completing the reset consumes the temporary password and revokes that
account's previous sessions. Other accounts keep their sessions.

## How a request is checked

1. The login form posts credentials to `/api/v1/auth/login`. The server verifies
   the stored password hash on a blocking worker. Each process allows two concurrent
   verifications. Each rolling minute permits ten attempts per username and
   120 attempts across the installation.
2. Conctr issues a signed JWT with a 15-minute idle window in a host-only, Secure, HttpOnly,
   SameSite=Strict cookie. The session lookup returns the username and remaining lifetime. Dioxus
   attaches its custom request header, and browsers send their origin on POST.
   The server checks both for browser calls. A native HTTP client uses its cookie jar.
3. Every protected endpoint verifies the signature, algorithm, issuer,
   audience, expiry and active session ID. The local account supplies its role.
   The client calls `/api/v1/auth/session` to restore the UI after a refresh.
4. Log out calls `/api/v1/auth/logout`, revokes the session ID and clears the
   cookie. Restarting the server rotates its randomly generated signing key and
   clears every session. An idle session requires signing in again.

The Dioxus client calls the management router hosted by the product launcher.
Other frontends can use the same cookie and JSON endpoints. See the
[HTTP contract](../../docs/architecture/api-and-events.md).

For the password hash parameters and the reasons for pinning JWT algorithms,
issuer and audience, see the [OWASP password storage guidance](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)
and [JWT best current practices](https://www.rfc-editor.org/rfc/rfc8725).

## Deployment scope

Local accounts, session revocation, signing keys and rate limits currently serve
a single server process. Restarting the server requires clients to sign in again.

## Verify changes

Run `cargo check -p conctr-api-dioxus` for the client and
`cargo check -p conctr-api-dioxus --features server` for the server adapter.
Use the [web launcher](../../apps/web-dioxus/README.md) to verify the affected
request in the app.

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
