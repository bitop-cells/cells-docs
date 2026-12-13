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
| GET | /overview, /hosts, /cells | operator, viewer |
| GET | /cells/{id}, /cells/{id}/metrics | operator, viewer, owning runner |
| GET | /operations/{request_id} | operator, viewer, originating runner |
| GET | /events | operator or viewer; Server-Sent Events |
| POST | /cells | operator, runner |
| POST | /cells/{id}/start, /cells/{id}/stop, /cells/{id}/exec | operator, owning runner |
| DELETE | /cells/{id} | operator, owning runner |
| POST | /hosts/{alias}/drain, /hosts/{alias}/resume | operator |

Each mutation requires a unique Idempotency-Key header of 32 lowercase hex
digits. Persist it before sending. A reused key is a conflict, not a second
execution. Use application/json for non-empty bodies; maximum 16 KiB. For
example:

```json
{"name":"check-01","start":true,"class":"nano","ttl":300,"image":"ubuntu","region":"homelab","arch":"amd64"}
```

Use the current numeric generation in the body of start, stop and DELETE.
For exec provide both generation and command (up to 1024 bytes). Check the
returned exit_code even on HTTP 200. Reconcile uncertain requests against
operation and Cell state before any manual retry. Error responses include
400 for invalid input, 403 for access denial, 409 for conflicts or rejected
operations, 429 for quota exhaustion and 503 for unavailable infrastructure.
The API is not a complete mirror of the operator CLI; binary and PTY commands
stay on the private framed transport.

## Roles and quotas

Viewer can see fleet metadata, not execute. Runner is restricted to its own
API allocations, 1 vCPU, 1024 MiB RAM, 4 GiB disk, 3600 seconds maximum per
Cell, private-trust hosts and network none. Account quotas count both running
and stopped allocations, including uncertain pending creates. Ownership and
quota reservations are durable and claimed before dispatch. Verified delete
or complete owning-host inventory refresh releases confirmed allocations.
A create that loses its reply before confirmation can require manual
reconciliation. Never free its reservation on timeout. The operator is
unrestricted by account quota but still subject to host admission limits.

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
