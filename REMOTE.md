# Remote access and artifacts

**Private pilot.** Keep both workstation listeners on loopback. A separate
authenticated portal serves personal and administrative views. Building
the workstation console alone does not activate these routes.

## Human access

The dedicated Rust portal uses `platform.cells.bitop.dev`. Reserve
`cells.bitop.dev` for the product site and `docs.cells.bitop.dev` for
the [public guides](site/README.md). Neither static site receives a portal
session or proxies requests to the controller.
The [personal portal](https://github.com/bitop-cells/cells-web/blob/main/PORTAL.md)
implements OIDC for Authentik with a signed `cells-users` group and an
explicit subject-to-member mapping. Use one redirect flow with a registered HTTPS
callback, state, nonce, PKCE and issuer and audience checks. Keep sessions
server-side, protect mutations against cross-site requests and invalidate
sessions on logout. Reject proxy-supplied identity and group headers.

| Portal path | Intended audience | Server-side scope |
|---|---|---|
| / | Anyone reaching the service | Sign-in shell without task data |
| /work | cells-users | Only tasks and reports for the authenticated owner |
| /admin | Mapped members of both cells-users and cells-admins | Dedicated manager for fleet lifecycle and host admission, without exec |

The registered callback is `https://platform.cells.bitop.dev/auth/callback`.
Recheck the exact redirect, memberships and ingress policy on each change. Grant no rights by default. Keep `cells-operators`
unmapped until its allowed operations are agreed. Keep Grafana private
and separate from application access.

The controller must verify owner, agent delegation, action, scope and
expiry together. Use a distinct private member certificate per owner. Never reuse a personal credential, trust a browser-provided
owner or grant an unrestricted operator proxy. Enforce authorization
again for direct IDs, file reads, cancellation and any future terminal
session. Keep the controller, link, database, Prometheus, RustFS, OpenBao,
terminal transport and MCP private.

## Reports

The [task service](API.md#delegated-tasks) stores bounded reports
in PostgreSQL for seven days. The browser can copy a log tail or save inline
text. Larger files stay in the private executor directory. Define independent
retention for that directory, database backups and exported files.

### Future object storage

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
