# `conctr-app-dioxus`

The web and desktop launchers use this crate for sign-in, workspace navigation,
credential management and settings.

## Shared sign-in screen

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/readme/previews/sign-in.png">
  <img src="../../assets/readme/previews/sign-in.gif" alt="Conctr login page showing the Sequence buffer reorder messages beside the sign-in form">
</picture>

## Workspace navigation

The web and desktop launchers share a responsive sidebar and session theme toggle.
The 240 px sidebar can collapse on wide screens. From 768 to 1279 px, navigation uses a 64 px icon rail. Below 768 px, the header control opens a 280 px drawer.
The default sign-in destination is the workspace directory at `/workspaces`.
Workspace deep links resume after sign-in. The header breadcrumb shows the
active workspace. Open its switcher to change
workspaces or open **View all workspaces**. The directory shows workspace cards
and offers search when the list exceeds six entries. **Create workspace** opens
a dialog with a live avatar preview and a color that is stored with the workspace.
A direct visit to `/workspaces/new` opens the same dialog over the directory.
The switcher keeps the current page when changing workspaces. If that page is
unavailable in the destination, the app shows Page not found. Selecting a
workspace in the directory opens its Dashboard. The dashboard uses sample data
for workflow metrics, activity, the latest failure and recent runs. The System
details card shows the live server version, operating system and architecture.
The first keyboard stop skips to the page content.
Settings in the sidebar footer opens the active workspace’s settings. General,
Users and Teams share a content width, a full-height settings navigation panel
on desktop and a horizontal section menu on mobile. The workspace shell reserves
scrollbar space across pages. Users without an active workspace can choose one
from Settings. Installation
administrators can change **General** settings and manage workspace grants in
**Users** and **Teams**. Administrator permissions are always granted and
read-only. Open **Members** on a team to search or remove current members.
**Add members** opens a searchable, paginated picker with page selection and a
selected-only filter. Select users across pages and submit them together.
The Users directory shows each account's display name and selected avatar.
Installation administrators can activate or deactivate member accounts. The
Profile page lets a signed-in user update their display name and choose one of
the available DiceBear avatars.
Other users can view General settings.
The shared sign-in screen protects direct navigation to product pages.
See [account setup and API security](../conctr-api-dioxus/README.md).

| Navigation group | Destinations |
| --- | --- |
| Installation | Dashboard (`/dashboard`), Workspaces (`/workspaces` and the `/` redirect), Create workspace (`/workspaces/new`) |
| Workspace | Dashboard (`/workspaces/{id}`) |
| Settings | Workspace chooser (`/settings/workspace`), Workspace (`/workspaces/{id}/settings`), Users (`/settings` or `/workspaces/{id}/settings/users`), Teams (`/settings/teams` or `/workspaces/{id}/settings/teams`) |
| Connectivity | Credentials, Connections, Endpoints under `/workspaces/{id}` |
| Message transformation | Field mappings and Transformers under `/workspaces/{id}` |
| Channels and routing | Queues and Pipelines under `/workspaces/{id}` |
| Operations | Run history under `/workspaces/{id}/runs` |
| Account and support | Profile (`/workspaces/{id}/profile`), Notifications and Help under `/workspaces/{id}` when a workspace is selected. |

Workspace settings manage visibility, direct user and team grants, and ownership transfer.
Open **Connectivity → Credentials** at `/workspaces/{id}/credentials`. The
catalog shows owned and received credentials with live search, method and
workspace-access filters, table and card views, and pagination. Compact screens use cards. Search includes
descriptions and public identifiers. Sort by name or last update and choose
6, 12, or 24 rows. Connection usage displays a dash until a connection registry
supplies reference counts.

Create, view, and edit in a side sheet. New credentials support Basic Auth,
API keys in a named request header or query parameter, Bearer tokens, and OAuth 2.0 Client
Credentials. Passwords, tokens, and client secrets are write-only. The catalog shows the username, key name, or client ID submitted as the public identifier. Secret input actions
are grouped with their fields, and editing can preserve or replace saved
values. Existing credentials using other methods remain in the catalog.

**Share** opens a searchable, paginated workspace picker with a Selected
filter. The editor stages its selection until the credential is saved. On a
saved credential, applying the picker updates access directly. Sharing and
revoking are subject to server authorization, and a workspace uses one
case-insensitive name namespace for owned credentials and incoming shares.
On a sharing failure, the page refreshes the catalog so operators can check
which changes took effect before retrying.
Connections, endpoints, transformers, mappings, queues, pipelines, and run history
have scoped navigation while their underlying features are under development.

The app checks for keyboard, pointer and scroll activity every five minutes and
renews the workspace session if it detected activity since the last check. It
can check sooner when the session is close to expiry. Sessions expire after 15
minutes without renewal.

Session-check failures appear in the shared toast viewport on the sign-in screen.

The sign-in screen chooses one integration illustration per client mount. The selection
stays in place during login, password setup, recovery and theme changes. Each
[scene](src/sign_in/scenes/) owns its SVG geometry and animation timeline. To add
a scene, add an SVG there and register its copy and artwork in
[the catalog](src/sign_in/scenes/catalog.rs). The shared player handles pause,
window visibility and the system reduced-motion preference.

## Verify changes

Run the [web launcher](../../apps/web-dioxus/README.md) to verify product
routes. Navigate directly to the affected page before signing in, then check
it again after login. For shell changes, check the sidebar, narrow layout and
theme switch. Verify desktop behavior in the
[desktop launcher](../../apps/desktop-dioxus/README.md).

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.

## Native API configuration

Set `CONCTR_NATIVE_API_ORIGIN` to the server's HTTPS origin, such as
`https://workspace.example`. An optional trailing slash is accepted. Configure
the origin before launching the native renderer.

## Logging

Native launchers load and validate logging settings before installing the
shared subscriber. The browser logs to the developer console. For a failed
management call, search the server logs for its response `x-request-id`.
See the [configuration and logging guide](../../docs/development/configuration.md)
for filters, output formats and request fields.
