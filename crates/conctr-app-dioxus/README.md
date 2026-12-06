# Shared Conctr app

The web and desktop launchers share a responsive sidebar and session theme toggle.
Use the header control to collapse the sidebar or open the drawer on narrow screens.
Select the Conctr logo to open Dashboard. The expanded sidebar also shows the app version.
Dashboard loads server build details from `GET /api/v1/system/details`.
The header breadcrumb shows the current page and links back to Dashboard from other
destinations on larger screens. The first keyboard stop skips to the page content.
The sidebar footer places Settings and Help above the account menu, which
provides Profile, Notifications and Log out. The shared sign-in screen protects direct navigation
to every product page. See [account setup and API security](../conctr-api-dioxus/README.md).

| Navigation group | Destinations |
| --- | --- |
| Workspace | Dashboard (`/`) |
| Connectivity | Credentials (`/credentials`), Connections (`/connections`), Endpoints (`/endpoints`) |
| Message transformation | Field mappings (`/mappings`), Transformers (`/transformers`) |
| Channels and routing | Channels and queues (`/queues`), Workflow pipeline (`/pipelines`) |
| Operations | History (`/runs`) |
| Sidebar footer | Settings (`/settings`), Help (`/help`) |
| User menu | Profile (`/profile`), Notifications (`/notifications`) |

Dashboard displays live system details. Credentials lets workspace administrators
search saved outbound authentication in a full-width workspace table. Use **New credential** or
**Edit** to open the dialog for creating, renaming, rotating or deleting
credentials. Saved values are write-only in the editor. The remaining named destinations are under
development. The login URL redirects to Dashboard, where the session gate handles
access. See the [routes](src/routes.rs) and [app entry points](src/lib.rs).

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
