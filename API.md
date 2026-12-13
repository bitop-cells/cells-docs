# Private management API v1

Use a provisioned human or service credential. The HTTPS listener is separate
from both the CLI transport and the outbound worker gateway. The pilot uses
TLS 1.3, X25519MLKEM768, mutual certificates and HTTP/1.1. Verify the
dedicated issuer, server name controller.cells.internal and pinned server
key. Never send the operator key to JavaScript. Requests with Origin headers
are rejected. There is no bearer-token or password fallback.

The example client in cells-controller/tests/api-smoke.py uses an OpenSSL
3.5+ curl with public certificates picked from the activation calendar. Do
not use insecure TLS flags. Only use --exercise-empty-fleet on an empty
trusted test fleet; otherwise it makes read and authorization checks.

| Method | /v1 path | Access |
|---|---|---|
| GET | /me | authenticated account, kind, role and Cell cap |
| GET | /overview, /hosts, /cells | operator, manager, viewer |
| GET | /cells/{id}, /cells/{id}/metrics | operator, manager, viewer, owning runner |
| GET | /operations/{request_id} | operator, manager, viewer, originating runner |
| GET | /events | operator, manager or viewer with Server-Sent Events |
| POST | /placements/preview | runner, advisory read |
| POST | /cells | operator, manager, runner |
| POST | /cells/{id}/start, /cells/{id}/stop | operator, manager, owning runner |
| POST | /cells/{id}/exec | operator, owning runner |
| POST | /cells/{id}/put, /cells/{id}/get | operator, owning runner |
| DELETE | /cells/{id} | operator, manager, owning runner |
| POST | /hosts/{alias}/drain, /hosts/{alias}/resume | operator, manager |

Each mutation requires a unique Idempotency-Key header of 32 lowercase hex
digits. Persist it before sending. A reused key is a conflict, not a second
execution. Use application/json for non-empty bodies. The limit is 16 KiB
except for authorized upload requests, which allow 66 KiB. A create request
can include these fields.

```json
{"name":"check-01","start":true,"class":"nano","ttl":300,"image":"ubuntu","region":"homelab","arch":"amd64"}
```

Use the current numeric generation in the body of start, stop and DELETE.
For exec provide both generation and command (up to 1024 bytes). Check the
returned exit_code even on HTTP 200. Reconcile uncertain requests against
operation and Cell state before any manual retry. Error responses include
400 for invalid input, 403 for access denial, 409 for conflicts or rejected
operations, 429 for quota exhaustion and 503 for unavailable infrastructure.
For managers, 412 identifies a rejected generation, name or placement
precondition. A 409 may indicate a duplicate or uncertain outcome.
For manager operation lookups, 404 means no record was found at read time.
It does not prove the request was never dispatched.
PTY commands stay on the private framed transport.

## Managed guest files

The local controller build advertises `"file_transfer":"chunks-v1"` in
`GET /v1/me` for runners. This identifies the controller protocol. Workers
also need the managed guest helper. Use a new request key for every chunk.
Each transfer checks the active owning runner and the authoritative host
assignment, or an authenticated operator. Both put and get generate audit
transitions. The ledger stores metadata only.

Send a positive `generation`, a single non-hidden `name` (1–128 ASCII
letters, digits, dots, underscores or hyphens) and a byte `offset` starting
at zero, aligned to 49152 bytes. The maximum file size is 8 MiB.

- `POST /v1/cells/{id}/put` also requires total `size`, full lowercase
  hex `sha256` and standard base64 `data`. Use 49152 decoded bytes or
  the exact remaining length. An empty file uses one empty chunk. Check
  the next `offset` and `complete` flag. The guest checks the final hash
  and refuses to replace an existing file.
- `POST /v1/cells/{id}/get` returns `size`, base64 `data` and the full
  `sha256` on the first chunk. Check the Cell ID, request ID, stable size,
  exact byte count and digest before accepting a result. The same request
  key cannot be replayed to recover a missing body.

The [project launcher](https://github.com/bitop-cells/cells-mcp#pinned-project-jobs)
wraps these calls in a local journal. Its task IDs are local to the prepared
directory. A controller operation ID identifies only one request.

## Agent placement preview

`POST /v1/placements/preview` accepts only a size class, image and lease in
seconds. Omit the Idempotency-Key header. The tool takes no name, network,
identity, site, host or inventory. It uses network none and private sites.
The local [MCP server](https://github.com/bitop-cells/cells-mcp) additionally
requires a named service runner.

```json
{"class":"nano","image":"ubuntu","ttl":300}
```

Use busybox or ubuntu (24.04). The input accepts predefined classes and
15–86400 seconds so callers can distinguish invalid requests from valid
specifications beyond runner policy. Runner policy permits nano or micro
and up to 3600 seconds. An out-of-policy request returns a structured
decision such as `{"decision":"blocked","reasons":["runner_policy"]}`.

- `fits` means at least one observed private host can accept the request.
  The reasons list is empty. No capacity, quota or name is reserved.
- `blocked` can report `runner_policy`, `quota_exceeded`, `no_private_site`,
  `not_accepting`, `unsupported_isolation`, `insufficient_cpu`,
  `insufficient_memory` or `insufficient_scratch`.
- `unknown` includes `inventory_unavailable` if a busy, disconnected or
  malformed worker could change a negative decision. A healthy fit on a
  different worker is still sufficient.
- HTTP 503 indicates a busy preview or unavailable ledger. No host names,
  worker errors or other principals' allocations are returned.

The controller does not record a lifecycle operation for this advisory
read. Workers perform their normal lease cleanup during inspection. A busy
worker can be skipped. A stalled inspection can cause the link to reconnect.
Admission rechecks policy and capacity. Configure CELLS_SITES before
upgrading. Runner creates now require a private site map even when a caller
omits trust. Previously an unconfigured controller could skip this check.

## Roles and quotas

Viewer can see fleet metadata, not execute. Runner is restricted to its own
API allocations, 1 vCPU, 1024 MiB RAM, 4 GiB disk, 3600 seconds maximum per
Cell, private-trust hosts and network none. Account quotas count both running
and stopped allocations, including uncertain pending creates. Ownership and
quota reservations are durable and claimed before dispatch. Verified delete
or complete owning-host inventory refresh releases confirmed allocations.
A create that loses its reply before confirmation can require manual
reconciliation. Never free its reservation on timeout. An authenticated
worker refusal before allocation (name, capacity or admission) can release
the quota claim. Lost replies and boot failures remain uncertain. The operator is
unrestricted by account quota but still subject to host admission limits.

A manager is a trusted human with fleet-wide permission to start, stop or
delete **any** Cell and drain or resume **any** enrolled host. Managers cannot
execute guest commands. New placements require a site map and private trust.
They use the normal host resource and lease bounds, including the choice of
network policy. The 1–8 allocation cap counts the manager's own creates and
runs, including stopped Cells and uncertain reservations. The cap does not
restrict which existing Cells a manager can manage.

Provision one distinct identity per person through the offline account roster.
For example, an entry in the accounts object can be
`"alice":{"role":"manager","kind":"user","quota":2}`. Never reassign a principal
to a different person or service. Historical ownership and audit records use
that identifier. Use the updated issuer and controller together. Old controllers
will reject the new role. Adding it requires a coordinated identity rollout
as described in [enrollment](ENROLLMENT.md). The local console checks the
principal and role against /me, then pairs one tab on the same workstation.
Only the controller derives the audit actor from the client certificate.

These controls do not turn the single-operator Firecracker pilot into
a hostile multi-tenant cloud. Provision only trusted operators and services.
Roles and limits are deployed with the immutable certificate roster.

## Lifecycle monitoring

GET /events uses text/event-stream. Persist each event's numeric id and
reconnect with Last-Event-ID. The server sends operation transitions and
keepalives for bounded windows (about 45 seconds). The append-only activity
cursor is separate from CLI events, which pages mutable operation summaries.
Events cover controller operations, not every autonomous host transition.
Refresh inventory and sample /cells/{id}/metrics for live resource usage.
Incomplete inventory is not an empty fleet. The audit table records actor,
verb, request ID, Cell, host, state and timestamp, not command contents,
file or terminal bytes. It is not a tamper-proof external audit system.
