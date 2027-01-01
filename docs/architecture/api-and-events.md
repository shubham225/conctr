# Management HTTP API

The server feature of `conctr-api` exposes an Axum router. A host mounts the
router alongside its frontend. Authentication policy and account provisioning
belong to `conctr-auth`. The Dioxus client uses the same HTTP contract as other
clients. Send `X-Request-Client: conctr` on management requests. The built-in
client sends `dioxus`, which is also accepted. Browser origin checks apply to both.

| Endpoint | Successful response |
| --- | --- |
| `POST /api/v1/auth/login` | 200 with `{"data":"SignedIn"}` or `{"data":"SetPassword"}` |
| `POST /api/v1/auth/forgot-password` | 204 for a recovery request with a username. The operator delivers the private temporary password. |
| `POST /api/v1/auth/first-password` | 204 with a session cookie and empty body. Requires the username, temporary password, and replacement password. |
| `POST /api/v1/auth/session` | 200 with username, display name, avatar URL and remaining lifetime in `data`, or `{"data":null}` |
| `POST /api/v1/auth/session/renew` | 200 with session information and a renewed cookie. Requires an unexpired session. |
| `POST /api/v1/auth/profile` | 204 after updating the signed-in account's display name and avatar. |
| `POST /api/v1/auth/logout` | 204 with an expired cookie and empty body |
| `GET /api/v1/workspaces` | 200 with visible workspaces and a continuation cursor. Supports `search` and `after`. |
| `POST /api/v1/workspaces` | 201 with the created workspace. The caller owns it. Optional `color` defaults to `indigo`. Accepted values are `indigo`, `teal`, `coral`, `pink`, `blue`, and `violet`. |
| `GET /api/v1/workspaces/{workspace}` | 200 with workspace details and the caller's effective permissions. |
| `PATCH /api/v1/workspaces/{workspace}` | 200 with updated name, description, discovery or color. Requires installation administrator access. |
| `GET /api/v1/workspaces/{workspace}/access` | 200 with the user and team directory and direct grants. Requires installation administrator access. |
| `PUT /api/v1/workspaces/{workspace}/access` | 204 after enabling or removing the specified user or team permission. Requires installation administrator access. |
| `PUT /api/v1/workspaces/{workspace}/owner` | 204 after transferring ownership to an existing account. Requires installation administrator access. |
| `GET, POST /api/v1/workspaces/{workspace}/credentials` | 200 with credential summaries and a continuation cursor, or 201 with the created summary. |
| `GET /api/v1/workspaces/{workspace}/credentials/catalog` | 200 with a searchable page of visible owned and incoming credential summaries. Outgoing share metadata requires share permission. |
| `PUT, DELETE /api/v1/workspaces/{workspace}/credentials/{id}` | 200 with the updated summary, or 204 after deletion. Omitting material on update preserves the stored value. |
| `GET, PUT /api/v1/workspaces/{workspace}/credential-shares` | 200 with visible incoming and outgoing shares, or 204 after granting or revoking use. |
| `GET, POST /api/v1/directory/users` | 200 with account summaries (username, display name, avatar and active status), or 201 after provisioning a local member. |
| `PUT /api/v1/directory/users/{id}/active` | 204 after enabling or disabling a member account. Disabling revokes its sessions. |
| `GET, POST /api/v1/directory/teams` | 200 with team summaries, or 201 with the named team. |
| `GET, PUT /api/v1/directory/teams/{id}/members` | 200 with member account IDs, or 204 after changing membership. |
| `GET /api/v1/system/details` | 200 with server build version, operating system and architecture. Requires a session. |

Private is the default. Public discovery provides signed-in users with summary
metadata. Opening a workspace requires ownership, installation admin authority,
or an effective `workspace.read` grant on that workspace. Direct and team grants
combine, and applicable actions also require their respective permission.
Only installation administrators can update workspace settings, manage user and
team grants, transfer ownership, or administer the installation directory.
Workspace ownership and existing grants do not confer these capabilities. The
grant endpoint rejects new grants for administrator-only permissions and changes
to an installation administrator’s direct grants. User directory entries expose
`installation_admin` for permission displays.

Account summaries and session information include `display_name` and the
selected `avatar_url`; the password hash is never part of an API response.
Profile updates accept one of the shared DiceBear avatar URLs. Only
installation administrators can change another member's active status, and
administrator accounts cannot be deactivated through the directory endpoint.

Credential summaries include a public description (up to 500 characters), a
public identifier (up to 512 characters), and creation and update times in Unix
seconds. A missing timestamp means the record predates timestamp tracking.
Clients explicitly supply public metadata. Omit the description or identifier
during a rename to retain it. Rotating material clears the previous identifier
unless the client supplies a replacement. Existing encrypted material stays private.
API key material accepts `placement` of `header` (default) or `query`. The
`header` field names the header or query parameter.

Credential names are trimmed and compared case-insensitively within each
workspace, including incoming shares. Creating, renaming, or sharing a
credential returns `409 CREDENTIAL_NAME_CONFLICT` when the operation would
add another credential with the same name to any affected workspace.

Credential operations validate both the workspace and credential IDs. The server
encrypts authentication material before persistence. Management responses include
only metadata. Credential shares apply to a named recipient workspace visible to
the grantor at creation. Source credential updates apply to subsequent server-side
uses through the share. Revoking the share or deleting the source credential stops
subsequent resolution by the recipient. The integration runtime must enforce
destination-side use permission before requesting authentication material.

The root router mounts feature routers under a shared version prefix. Each feature
registers its own HTTP methods and relative paths. The Rust client uses the same
`conctr_api::API_VERSION` through `api_path`. Coordinate client and server changes when the wire contract changes.

Success bodies use `application/json`. Optional `meta.page` and `meta.warnings`
are omitted when empty. Errors use `application/problem+json` with a relative
problem type URI, stable application code, title, safe detail and matching HTTP
status. Multiple invalid fields include `errors` with JSON Pointer locations.
Malformed request bodies receive 400. Field validation can return 422.
Clients can supply a request ID of 1–128 ASCII letters, digits, periods, hyphens
or underscores. The server returns the accepted or generated ID in `X-Request-ID`
and includes it in the request tracing span. Login limits return 429 and
`Retry-After: 60`. See [Problem Details](https://www.rfc-editor.org/rfc/rfc9457.html)
and [JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901.html).

For example, a request for system details without a valid session returns 401
with a Problem Details body.

```json
{
  "type": "/problems/session-required",
  "title": "Session required",
  "status": 401,
  "detail": "Sign in to continue.",
  "code": "SESSION_REQUIRED"
}
```

Reuse the [response types](../../crates/conctr-api/src/response.rs) and
[HTTP error conversion](../../crates/conctr-api/src/http/problem.rs). The
[management tests](../../crates/conctr-api/tests/management.rs) exercise the wire
contract. See [engineering learnings](../development/learnings.md) when extending it.
