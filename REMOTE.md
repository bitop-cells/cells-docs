# Remote access and artifacts

**Proposed integration.** The current console is a workstation tool. Keep
both loopback listeners local. None of the routes below are enabled by
building the application. Infrastructure provisioning is separate.

## Human access

Pangolin would route `cells.bitop.dev` to a separate Rust web service.
The application would authenticate through Authentik and verify the
identity server-side. Use one redirect flow with a registered HTTPS
callback, state, nonce, PKCE and issuer and audience checks. Keep sessions
server-side, protect mutations against cross-site requests and invalidate
sessions on logout. Reject proxy-supplied identity and group headers.

| Proposed path | Intended audience | Server-side scope |
|---|---|---|
| / | Authenticated members | Only destinations the current user can open |
| /work | cells-users | Only tasks and reports for the authenticated owner |
| /admin | cells-admins | Fleet administration with explicit authorization and audit |

The exact callback, memberships, operator permissions and ingress policy
need owner approval. Grant no rights by default. Keep `cells-operators`
unmapped until its allowed operations are agreed. Keep Grafana private
and separate from application access.

The controller must verify owner, agent delegation, action, scope and
expiry together. Use a dedicated web service identity with narrow private
API access. Never reuse a personal credential, trust a browser-provided
owner or grant an unrestricted operator proxy. Enforce authorization
again for direct IDs, file reads, cancellation and any future terminal
session. Keep the controller, link, database, Prometheus, RustFS, OpenBao,
terminal transport and MCP private.

## Reports

The infrastructure handoff identifies a private path-style S3 bucket
`bitop-cells-artifacts`, region `us-east-1`, and the prefix `tasks/`.
The proposed key is `tasks/<controller-task-id>/<artifact-id>`. Generate
both IDs on the server and keep the display filename in metadata. A
launcher-local task ID, filename or object key cannot confer access.
Bind owner, agent, artifact length, SHA-256, creation time and retention
deadline to the controller record. Separate task outcome from cleanup.

Before sending any real data, require protected transport or authenticated
application encryption, dedicated OpenBao/ESO credentials, restricted
network access and an agreed deletion policy. Serve downloads through the
authenticated application after an owner check. Verify integrity before
delivery and deny access after expiry. Never distribute bucket credentials
to browsers, agents or guests. Do not reinitialize storage.

## Release checks

1. Prove two-owner separation for lists, direct task and artifact IDs,
   anonymous requests, wrong groups, expired grants and revoked sessions.
   Check generation conflicts and unknown mutation outcomes independently.
2. Review signed image provenance, the web-only GitOps diff, ingress,
   both ends of private API access, access rules and rollback. Keep
   the existing controller and database independent of the web release.
3. Verify privately with the expected image digest, readiness probes,
   denied direct access and attributable audit records. A reviewed
   external route can follow only after those checks pass.
4. Disable the new route first on rollback, then revert the scoped web
   revision. Preserve the single controller writer and unrelated workloads.
