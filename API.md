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
| GET | /workspace | member, explicitly linked compute agents and assignments only |
| GET | /workspace/observed | same member scope with optional power and lease readings |
| GET | /workspace/streams | member, project receipts and stream totals on owned runners |
| GET | /sandboxes | dedicated service runner without a task grant, own recorded assignments only |
| GET | /compute/streams | linked runner, own project stream counts where available |
| GET | /compute/connections | linked runner, own unexpired connection receipts |
| POST | /compute/connections | opening requires project approval, linked runner can still withdraw |
| GET, POST | /compute/projects | dedicated service runner explicitly linked to a member, own compute groups only |
| GET | /services | controller operator or manager |
| GET | /cells/{id}, /cells/{id}/metrics | operator, manager, viewer, owning runner |
| GET | /operations/{request_id} | operator, manager, viewer, originating runner |
| GET | /events | operator, manager or viewer with Server-Sent Events |
| POST | /placements/preview | runner, advisory read |
| POST | /cells | operator, manager, runner |
| POST | /cells/{id}/start, /cells/{id}/stop | operator, manager, owning runner |
| POST | /cells/{id}/exec | operator, owning runner |
| POST | /cells/{id}/put, /cells/{id}/get | operator, owning runner |
| POST | /cells/{id}/put-receipt | original uploader with current access, read-only lookup |
| DELETE | /cells/{id} | operator, manager, owning runner |
| POST | /hosts/{alias}/drain, /hosts/{alias}/resume | operator, manager |

Each fleet mutation listed above requires a unique Idempotency-Key header of 32 lowercase hex
digits. Persist it before sending. A reused key is a conflict, not a second
execution. Use application/json for non-empty bodies. The limit is 16 KiB
except for authorized uploads and receipt lookups (66 KiB) and task finishes (256 KiB). A create request
can include these fields.

```json
{"name":"check-01","start":true,"class":"nano","ttl":300,"image":"ubuntu","region":"homelab","arch":"amd64"}
```

On a mixed fleet the default architecture is `amd64`, including project
previews. To request an ARM64 Cell set `"arch":"arm64"` and use
`"network":"none"`. Selecting a pool or pinning a host alone does not
override the architecture default. The pilot rejects other ARM network modes.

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

## Member workspace

`GET /v1/workspace` takes no query, body or idempotency key. Only the
authenticated member can read the snapshot. The response contains
`task_owner`, `observed_at` in Unix seconds and an `agents` array. Each
agent has `name`, `quota`, `used` and `cells`. Each Cell has `id`, `name` and
`created_at` in Unix seconds. At most 32 agents and eight assignments per
agent are returned. Inconsistent or oversized snapshots fail as a whole.

Only dedicated runners explicitly mapped by `compute_owner` participate.
The count includes all unreleased reservations, even if a launch is
unconfirmed or the quota was lowered. The list shows confirmed sandbox
assignments without probing the worker. No power or connectivity state
can be inferred from an assignment.

`GET /v1/workspace/observed` has the same request restrictions. Each listed
Cell may also have an `observation` with `state` (`running` or `stopped`),
positive `generation`, and `expires_at` and `observed_at` in Unix seconds.
The controller checks the worker session, assignment, ID and name. It can
request a list from idle workers that host the member's assigned Cells.
It omits readings 30 seconds old or within five seconds of lease expiry.
A missing reading gives no indication of power state. Use a fresh status
check through the runner before changing a Cell.

The member portal uses the observed route, rechecks session and owner, validates
freshness and removes `task_owner` before replying to `GET /api/workspace`.

### Member project streams

`GET /v1/workspace/streams` accepts the same member credential with no
parameters, key or request body. It returns linked dedicated runners in
name order, including runners with an empty project list. Each runner lists
up to eight unclosed, unexpired grants in project name order. For example,

```json
{"task_owner":"alex","observed_at":1797277200,"agents":[{"name":"builder","projects":[{"name":"store","revision":2,"expires_at":1797277300,"state":"confirmed","open":3}]}]}
```

`state` describes the opening receipt. An `unconfirmed` receipt always has
`open: null`. For a `confirmed` receipt, `open` is the total of established
streams across its directed rules, from 0 to 16, or null when unknown.
A split stream counts once. The controller checks approval, assignments,
worker sessions, agreement across workers and the grant again after
sampling. Drift, missing responses, unavailable links and batches above
eight keys per worker leave counts unknown. A confirmed receipt can
remain visible after approval withdrawal. The five-second accounting
margin does not extend visibility beyond expiry.

For the member view, send `GET /api/workspace` with the single header
`X-Cells-View: streams` and the usual session and CSRF token. Without
the selector this same path returns the assignment inventory. Other or
duplicate selectors return 400. The portal checks the session and owner
again before returning data and removes `task_owner`. Both member responses
omit worker names, ports, endpoints, rules and request keys. Members gain no
control over grants. The runner can use `GET /v1/compute/streams` for the
per-rule view.

### Member Cell activity

The disposable `insights` build adds `GET /v1/workspace/insights/{id}`.
Use one full Cell ID with the member credential. Omit the body, query and
idempotency key. The controller returns 404 for an absent or foreign
assignment. It resolves ownership from the current runner links and
rechecks it after waiting for the worker.

The response includes `task_owner`, `observed_at`, `agent`, `cell_id`,
`name`, `created_at`, `events`, `truncated` and `metrics`. Events list up to
20 operations by this runner in reverse dispatch order. Each `at` is the
request time in Unix seconds. The `verb` identifies a lifecycle, execution
or file operation. Its latest `state` is `ok`, `dispatched` or `unconfirmed`.
The log omits arguments, paths and command output.

For a confirmed running generation, `metrics` can include `generation`,
`observed_at`, `expires_at`, `cpu_usage_ns`, `host_memory_bytes` and
`host_tasks`. The sampling time is the ledger timestamp just before the
probe. A missing, stale or inconsistent sample gives `metrics: null`.
The history remains available on older workers.

The test portal selects this read with `X-Cells-View: insights` and
`X-Cells-Cell` on `GET /api/workspace`. It requires a signed-in member
and a CSRF token, verifies ownership and removes `task_owner`. This view
is disabled in the standard build.

### One-use member actions

Only the isolated `lifecycle` builds accept these operations. Ordinary
member credentials remain read-only. An offer applies to an assigned
Ubuntu 24.04 Cell with network `none`. The controller derives the
recipient from the dedicated runner's `compute_owner`.

| Runner request | Required JSON fields | Result |
|---|---|---|
| `POST /v1/compute/lifecycle` | `cell_id`, positive `generation`, `action` and `ttl_seconds` from 15 to 120 | The request ID as `approval_id`, target, action, expiry and request ID |
| `POST /v1/compute/lifecycle/revoke` | `approval_id` | The approval ID, fresh request ID and `revoked: true` |

Both requests require a fresh 32-character lowercase hexadecimal
`Idempotency-Key`. Only `stop` is eligible while running. A stopped Cell
can receive `start` or `delete`. An offer cannot outlive the lease.
There is at most one pending offer per Cell, eight per member and 64
across the controller. After eight issue attempts in ten seconds a
runner must wait. Restarting the controller discards pending offers.

The portal uses its same-origin `/api/workspace` route, a personal session,
CSRF header and `X-Cells-View: lifecycle`. GET lists current offers.
POST takes exactly `op` set to `confirm`, `approval_id`, `cell_id`,
`generation` and `action` in a JSON object up to 256 bytes. The browser
has no field for a principal, host, deadline or key. The portal signs the
request for that login using a dedicated proof key and sends it once to
`POST /v1/workspace/lifecycle` with the member's private credential.
The controller checks the proof, original worker connection, assignment,
boot, power state and lease. The signed-in member must confirm before
dispatch. Withdrawal and logout cannot undo an admitted command.

Lists return `observed_at` and `offers`. Each offer contains `agent`,
`approval_id`, `cell_id`, `generation`, `action` and `expires_at`.
A confirmed change returns `observed_at`, the original `offer` and
`result` with `state` and `generation`. Only start increments the
generation. The portal strips the owner, private login and request ID.
An unavailable or lost receipt is never a reason to repeat a change.
Check current status, quota and audit events before deciding what to do.

## Delegated tasks

This contract is available in the local PostgreSQL build. The pilot uses a
trusted executor with its own service runner credential and a pinned project
directory. Each human owner has a distinct `member` certificate (kind
`user`, quota 0). Each agent has a separate `submitter` certificate (kind
`service`, quota 0). Neither can access fleet endpoints, events, operations
or arbitrary execution. A member can read their history after a grant ends.
An agent needs an active grant and sees only tasks for its owner and plan.

Set `CELLS_TASK_GRANTS` on the controller to the path of a private JSON
array. Each entry contains `owner` (member principal), `agent` (submitter
principal), `expires_at` (Unix seconds) and `plan`. Use the
[executor's task-plan command](https://github.com/bitop-cells/cells-mcp#controller-managed-tasks)
and add a stable `project` label to its output. Keep its pinned `revision`,
`sha256`, `runner`, ordered `steps`, `artifacts` and `plan_sha256` intact.
Approve the source and result names out of band. The controller validates
the digest and roster at startup. Each agent and service runner appears in
at most one grant. A member can have several agents. Never reassign a
principal. Drain outstanding work before changing a runner or plan.

For a second project under the same member, issue a separate submitter
and runner pair. Give the executor its own pinned bundle and journal
directory. Register each submitter separately in the MCP client. Verify
that the member sees both projects and that each agent's history, direct
lookups and cancellation rights stay within its grant. A cursor from
another project yields an empty page for the restricted agent.

| Method | /v1 path | Authority and request |
|---|---|---|
| GET | /me | Member receives task_owner, submitter task_plan, assigned runner task_worker |
| GET | /tasks, /tasks/before/{cursor} | Member or submitter, up to 100 records, newest submissions first |
| GET | /tasks/{id} | Same scope, including the most recent 32 events and any retained report |
| POST | /tasks | Submitter supplies task_id, plan_sha256 and resources |
| POST | /tasks/{id}/cancel | Same submitter. Send `{}` for queued work or `{"allow_running":true}` to include running work |
| POST | /tasks/{id}/service | Original submitter with an approved service plan. Send `{}` for one GET of the private service root |
| POST | /tasks/claim | Assigned service runner supplies plan_sha256 and receives a claim or null |
| POST | /tasks/{id}/journal | Claim holder supplies claim_id, run and delete operation keys before launch |
| POST | /tasks/{id}/checkpoint | Cooperative executor supplies claim_id to read the stop flag |
| POST | /tasks/{id}/progress | Claim holder supplies claim_id, an approved step name and an optional output sample |
| POST | /tasks/{id}/finish | Claim holder supplies claim_id and a verified report or null |

Generate a 32-character lowercase hex task ID and save it before submission.
Use the task ID as the Idempotency-Key for submission, cancellation and the one-use service request.
An identical submission returns the existing task. Changing the resources
or grant under the same ID cannot launch another Cell. The resources object
contains `class`, `image` and `ttl` with the runner limits below. Read the
next page using the returned `next_before` ID. Each page and detail request
rechecks ownership. A foreign or absent detail ID returns 404. The portal
checks the controller's certificate-derived `task_owner` on every read.

#### One-use task service

Ordinary plans omit `service_port` and keep their original digest and
disabled network. For a reviewed service plan, the executor manifest
includes one integer `service_port` from 1024 through 65535 after `artifacts`
in the digest input. For example, `"service_port":8080` keeps its original
digest. Changing ports requires a new plan and grant. Remove non-8080
grants before rolling back to a controller with fixed port validation.
The controller permits this exception only for a cooperative task with
the journaled launch key, generated job name, approved resources and a
private AMD64 site. The guest has a private link without general egress.

The original submitter's `GET /v1/tasks/{id}` can include
`"service":{"port":8080,"access":"unused","expires_at":1797200000}`
while the service qualifies for the inventory below. Task status and
service metadata share one read-only snapshot. The field is absent
on lists, member reads and write replies. Older versions omit it too.
The agent receives no host, Cell address or response body from discovery.
Neither access value proves readiness or authorizes a retry.

Wait for the approved script's readiness signal. Send the task ID as
`Idempotency-Key` with the empty JSON object. The controller selects
the current assignment, checks the runner's launch and ownership records,
and requests `GET /` on the plan port of generation 1. The caller supplies
no URL, headers, port or Cell reference. The controller rechecks access
after dispatch. The grant, task and lease must still be active and a step must have been announced.
Cancellation, deletion or lost ownership withholds the result.

A successful reply contains `task_id`, `plan_sha256`, `port` and
`untrusted_text` (at most 4,096 UTF-8 bytes, no NUL). Treat it as guest
data. The audit records the submitter and target without the body. A
busy link returns HTTP 429 before dispatch only if the request is unused.
Only this refusal allows another attempt after a short delay. Once
recorded, the request is consumed even if dispatch fails or the reply
is lost. The queue deadline is one second. The worker link has a ten-second
socket read timeout and the controller waits up to 12 seconds for the reply. The worker reads up to 64 KiB and replaces
invalid UTF-8. Text over 4,096 bytes after conversion is withheld.
Check task status and cleanup separately.

#### Service inventory

`GET /v1/services` takes no body, query or idempotency key. The read
uses a PostgreSQL snapshot and never contacts a guest or consumes a
request. It returns `observed_at` in Unix seconds and a `services` array.
Each entry has only `cell_id`, `host`, `port` (the approved port), `access` and
`expires_at`. The earliest of grant expiry, task expiry, task deadline
and launch lease wins, rounded down to whole seconds. Only a matching
active service grant, running task with an announced step, ownership and assignment qualify.
A stop request immediately removes the entry from subsequent snapshots.

`unused` means no request was recorded at observation time. A recorded
request is `consumed` even if the outcome is unknown. Neither status
guarantees a working server. A failed read or more than 256 entries
returns an error instead of a partial list. Paired workstation managers
and portal fleet administrators can view the list. A portal operator
has fewer permissions than the controller's operator identity.

#### Queue and cancellation

The queue holds up to eight queued or running tasks per runner. One claim
can run at a time. The executor must receive journal acknowledgement before
launch. The controller checks run and deletion receipts against the runner's
operation records before accepting a successful launch or verified cleanup.
Execution and cleanup are separate outcomes. A failed test can have verified
cleanup. A lost result stays unconfirmed and cannot cause a second dispatch.

Only the submitting service with the original active grant can request a
stop. A controller advertising `cooperative_cancel` to the worker accepts
`cooperative: true` on claim. Existing workers keep queued-only semantics.
Cancellation before the journal commits prevents launch and records
`cancelled` with `not_needed`. After journal commit the request records
one event with `cancel_request: true`. The task stays running with
`cancel_requested: true`. Repeating the request adds no event.

The executor checks between operations, including transfers and script
probes. Reads are throttled and best effort. An operation can complete
before the stop takes effect. The executor preserves partial results, skips
further work and deletes the Cell. Only a report with `cancelled: true`,
a recorded request and verified run and delete operations can confirm
cancellation after launch. Missing evidence leaves the outcome unconfirmed.
A normal completion keeps its actual result even if a request arrived late.
Use the task state and cleanup together. Drain active claims before rolling
back the controller or worker.

Every 30 seconds the controller processes bounded batches. Expired queued
work becomes cancelled. A claim past its lease plus 180 seconds becomes
unconfirmed. Its original worker can still finish that claim. A pending
ownership reservation for an unconfirmed cleanup blocks new claims by that
runner. Restore the executor journal and reconcile operation keys before
reusing the slot. A timeout alone never frees an allocation.

With a current grant, a running task's detail may include `live_log`, the
latest script output excerpt. Treat it as untrusted guest data. List
responses, event history and metadata-only MCP responses exclude the text.
A progress update may include `sample` with the zero-based script `index`,
unsigned 32-bit `probe` number and `log` (at most 1,024 Unicode scalars,
no NUL). Use probe zero to announce a step with an empty log. The controller
checks the script at that index and accepts only increasing (index, probe)
pairs on the journaled claim. A later probe can recover a lost announcement.
Only a step transition adds an event. Older workers can send just the step
on claims without samples.

The controller withholds live output after grant expiry or the claim deadline.
An existing claim can report step transitions until its deadline and submit
its final report separately. A terminal state clears the task's sample in
PostgreSQL. Replicas, WAL, database snapshots and backups can retain older
versions. Keep secrets out of project output and disable SQL parameter
logging on the controller database.

Task details include `events` with state, step, cleanup and Unix time `at`.
Reports include up to eight log tails, four declared results, hashes and
inline text up to 4 KiB per file. After seven days the read path hides the
report immediately and sets `report_expired`. Maintenance clears stored
report bodies. Task IDs, identity, metadata, event history and replay hashes
persist. Plan capacity and archival before high-volume use. The executor's
private files and database backups need separate retention policies.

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
- If an upload reply is lost, send the same body and original key to
  `POST /v1/cells/{id}/put-receipt` once. This read-only lookup never
  forwards a command or creates another operation. It returns the confirmed
  `id`, `request_id`, next `offset` and `complete` flag only for the original
  actor and current assignment. The controller checks a SHA-256 digest over
  the key and canonical upload command including generation and bytes. It
  stores the digest with a successful operation, without retaining the
  payload. A receipt describes the original write. It does not establish
  that the file still exists or the generation is still running.
  Absent, in-flight, unconfirmed, mismatched and pre-upgrade receipts
  return 403, as does loss of access. On any lookup failure, stop the
  transfer. Never repeat a write. Leave the nullable `put_digest` column in
  place when rolling back after draining active work.
- `POST /v1/cells/{id}/get` returns `size`, base64 `data` and the full
  `sha256` on the first chunk. Check the Cell ID, request ID, stable size,
  exact byte count and digest before accepting a result. The same request
  key cannot be replayed to recover a missing body. A lost reply permits
  one new read of that offset with a fresh key. Verify the whole file
  before making it available.

The [project launcher](https://github.com/bitop-cells/cells-mcp#pinned-project-jobs)
wraps these calls in a local journal. Its task IDs are local to the prepared
directory. A controller operation ID identifies only one request.

## Agent placement preview

Standard `POST /v1/placements/preview` requests take a size class, image and lease in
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

Ordinary previews inspect private AMD64 sites. In the disposable
`templates` build a dedicated service runner can include `arch`, either
`amd64` or `arm64`, with `nano` or `micro`. This restricts inspection to
that architecture. The standard build rejects this field. The launcher
checks the reviewed catalog locally. No template file, name or digest
is sent to the controller.

```json
{"class":"nano","image":"ubuntu","ttl":300,"arch":"arm64"}
```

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

## Extended offline task leases

A plan may add `max_lease_seconds: 7200` as the last manifest field.
It is part of the plan hash and mutually exclusive with `service_port`.
Omit it for the original digest and one-hour ceiling. The submitter
discovers the value in `task_plan`. Only the assigned runner sees the
top-level limit in `/me` while this grant is active. Its claims must
include both `cooperative: true` and `extended_lease: true`, even for a
shorter task. Other workers omit the latter flag.

For a TTL over 3600 seconds, both submission and claim require more
than TTL plus 30 seconds left on the grant. A queued request that can
no longer fit is cancelled with cleanup `not_needed`. Replaying an
identical submission returns the existing task. The exception to the
ordinary runner limit applies only to an immediate offline AMD64 run
for a live, cooperative task. It requires the exact journaled key,
generated name, owner, agent, runner, plan digest and requested resources.
At authorization the requested lease must still fit inside the original
grant, the current grant and the claim deadline. Dispatch and boot can
delay the start of the worker's relative lease. Grant expiry cuts off
the agent's access and does not guarantee that a guest has been deleted.

Size, quota and placement preview policy stay unchanged. A task can
finish early or be stopped. The executor requests deletion and reports
cleanup separately. There is no renewal or reuse across tasks.

The executor settles a saved claim before checking the longer limit
for new work. Keep its credentials valid and allow shutdown time for
the full lease, cleanup and report delivery. Before a downgrade, stop
submissions, drain all work, confirm there is no pending journal and
remove extended grants. Older controllers reject the entire grant file
if any plan contains the new field.

## Roles and quotas

Viewer can see fleet metadata, not execute. Runner is restricted to its own
API allocations, 1 vCPU, 1024 MiB RAM, 4 GiB disk, 3600 seconds per
Cell by default, private-trust hosts and network none. The [extended
lease](#extended-offline-task-leases) requires separate plan approval. Network access requires either
a [one-use task service](#one-use-task-service) or a dedicated
[compute runner approval](#internet-access-for-interactive-compute). Account quotas count both running
and stopped allocations, including uncertain pending creates. Ownership and
quota reservations are durable and claimed before dispatch. Verified delete
or a complete owning-host inventory refresh normally releases confirmed
allocations. A worker's inventory must agree with its authenticated host.
An unconfirmed ordinary or member deletion keeps its reservation even
if a refreshed list is empty. A different host reporting the same ID
cannot inherit the original runner's authority or release its charge.
Check the operation record and verify removal of both the unit and the
disk before resolving the reservation. A known pre-dispatch refusal or
stale generation records `delete-refused`. It leaves the allocation in
place and allows a later complete inventory to establish expiry.
A create that loses its reply before confirmation can require manual
reconciliation. Never free its reservation on timeout. An authenticated
worker refusal before allocation (name, capacity or admission) can release
the quota claim. Lost replies and boot failures remain uncertain. The operator is
unrestricted by account quota but still subject to host admission limits.

A manager can stop or delete any Cell and drain or resume any enrolled
host. Starting an internet Cell, an inherited clone or a Cell with
unconfirmed assignment requires additional authority. Managers cannot
execute guest commands. New placements require a site map and private trust.
They use the normal host resource and lease bounds, excluding internet. The 1–8 allocation cap counts the manager's own creates and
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


## Runner policy in the administration lab

The optional `policy` feature adds one private controller operation,
`POST /v1/admin/runner-policy`. Only the test portal calls it. The
controller requires a named human manager on a separate administrator
list and a proof from the portal for that principal, login, request ID
and operation. The proof expires within five seconds. An operator
credential, manager certificate or claimed group alone cannot authorize
this operation. The signed proof carries the request ID. This endpoint
rejects the `Idempotency-Key` header.

In the test portal, `GET /api/admin/runner-policy` returns the observation
time, up to 32 linked compute runners and the latest 20 changes. The
response identifies the runner, linked member, network profile, configured
maximum, effective quota, reserved count, pause state and revision.
No worker command runs. A same-origin administrator with CSRF protection
can send `POST` to the same path with the exact `observed_at`, reviewed
`runner` row, desired `quota` and `paused` boolean. A review lasts 30
seconds and belongs to a single login. The portal consumes it before
submission. The `X-Cells-Policy-Attempts` response header counts private
write attempts on this login so a reloaded page can prompt for review.

The controller checks the current row again under the PostgreSQL lock
used for reservations. The new quota must cover all unreleased allocations
and stay between one and the configured ceiling. A stale row returns
409. Do not retry a write after a timeout. Inspect the current settings
and history. Successful updates store the previous and new values, actor,
runner, request ID, usage, revision and time privately. They do not
appear in shared fleet activity. A restore is another reviewed change.

`GET /v1/me` and the member workspace show the effective quota. A pause
returns `runner_policy` on launch preview and HTTP 429 on a new reservation,
including when a slot is free. Existing Cells keep their leases. The
standard installation omits the runner-policy endpoints and editor.
Existing fleet administration is configured separately. See the
[isolated checks](VERIFICATION.md#administrator-quotas-rc41).

## Shared team budgets

In an isolated installation, the controller's optional `budgets` feature
applies an additional limit to named dedicated runners. Operators bind
each runner to its existing member and one team in
[a private policy file](https://github.com/bitop-cells/cells-controller#shared-team-budgets-in-a-disposable-installation).
There is no new route or request field. `GET /v1/me` and
`GET /v1/workspace` still report individual limits. Membership grants
no rights to another runner's assignments, files or operation history.

`POST /v1/placements/preview` returns `blocked` with `quota_exceeded`
when a team limit would be exceeded. The optional architecture selector
uses the same check. A preview neither reserves resources nor discloses
another member's usage. At launch, an administrator pause takes precedence.
An exhausted team or runner returns HTTP 429. A denied launch spends
the request key, even if no matching site is available.

Admission serializes team and runner checks in PostgreSQL. Each
unreleased reservation consumes one Cell, its vCPUs, the requested
memory plus 256 MiB and the scratch allocation. Clones made by the
agent count as new Cells. Restarting one keeps its existing charge.
An unconfirmed launch counts even before it has a Cell ID. A confirmed
refusal releases its reservation. An uncertain delete stays charged
after an empty inventory. See [the verification record](VERIFICATION.md#shared-team-budgets-rc47).

## Recurring checks

The optional `schedules` build binds a single operator approval to a
disposable PostgreSQL ledger. See the [controller setup](https://github.com/bitop-cells/cells-controller#approve-a-recurring-check-in-the-disposable-lab).
Use a dedicated service runner linked to a member, with no task grant
or enabled network. The approval pins an existing, running Ubuntu 24.04
Cell with network `none` on a private ARM64 worker. The runner cannot
supply an executable, command, owner or host through the API.

| Request | JSON body |
| --- | --- |
| `GET /v1/compute/schedule` | Empty |
| `POST /v1/compute/schedule/start` | Only `plan`, copied exactly from the approved response |
| `POST /v1/compute/schedule/cancel` | Only `schedule_id` and the original `start_request_id` |

Each POST needs its own fresh 32-character lowercase hex
`Idempotency-Key`. Do not send a key on a GET. Omit queries, `Origin`
and `Last-Event-ID`. A successful request returns HTTP 200 and a
non-cacheable JSON object containing `plan`, `state`, `start_request_id`,
`cancel_request_id`, `started_at` and `runs`. Unset scalar fields are
explicitly null. The [launcher example](site/content/docs/agents/compute.mdx#run-checks-after-disconnecting)
shows every plan field. Times are Unix seconds. The command digest
covers the exact UTF-8 bytes.

Approval alone has state `approved` and no runs. Start changes the
state to `active`. It records 2–8 checks, with `due_at` equal to
`started_at + number * interval_seconds`. Numbering starts at 1.
The interval is 10–3,600 seconds and the final due time must precede
the lease expiry by at least ten seconds. Each run also includes
`state`, `operation_id`, `admitted_at` and `exit_code`. The operation ID
identifies the runner's ledger `exec`. Event subscribers see the
feed-specific projection of that ID.

| Run state | Meaning |
| --- | --- |
| `pending` | Awaiting the approved window |
| `running` | Admission committed and the slot is spent |
| `passed` or `failed` | Verified exit code of zero or 1–255 respectively |
| `missed` | No admission before the window closed |
| `cancelled` | No future admission for this run |
| `blocked` | The required authority or target could no longer be verified |
| `unconfirmed` | The command may have run and its outcome is uncertain |

Admission closes at the earliest of the next interval, 15 seconds
after the due time and the original expiry. Missed checks stay skipped.
An ordinary nonzero exit permits later checks. A series of final results
or missed windows ends as `completed`. An uncertain outcome or an
invalidated target blocks the series and cancels later slots.
Cancellation changes the series to `cancelled` and leaves any already
admitted check to settle. No operation extends the lease or restarts
the guest.

On a rejected or missing POST response, read the current schedule.
Require the same plan and matching original request ID. HTTP 409
indicates conflicting state. HTTP 503 leaves the outcome uncertain.
Preserve the journal and never resubmit an uncertain change with
either the same key or a new one. The enrolled runner can still read
the receipt after guest deletion. Withdrawal ends that access.

## Runner event delivery

The optional `events` build adds one private PostgreSQL-backed read.
An operator enrolls a dedicated service runner, its linked member and
the initial certificate pins on a disposable ledger. Use a fresh
32-character lowercase hex feed ID for each enrollment. The member,
other runners and task workers cannot read the feed. The runner still
cannot reach fleet `/v1/events`.

Send `GET /v1/compute/events/<feed_id>.<position>/<limit>` over the
existing pinned API connection. Use `0` for the first position and then
the complete cursor returned by the previous page. Positions and limits
are canonical decimal integers. Positions stop at 9007199254740991 and
limits range from 1 to 32. Omit the query, body, `Origin`,
`Last-Event-ID` and `Idempotency-Key`.

```json
{
  "cursor": "40e45eb64898411c88a12fca19ebaa59.1",
  "more": true,
  "events": [
    {
      "cursor": "40e45eb64898411c88a12fca19ebaa59.1",
      "at": 1797329100,
      "operation_id": "09a318818ebc4b05a2a58fbcbf2ef112",
      "action": "run",
      "state": "pending",
      "cell_id": null
    }
  ]
}
```

The example requests one event. `more` reflects the same database
snapshot. An empty page preserves the supplied cursor and sets `more`
to false. Events are contiguous within the feed in audit commit order.
`at` is Unix time in seconds and can move backwards. `operation_id`
pairs transitions within this feed. It cannot recover a launch or
replace a request key. A Cell ID may be unavailable during a launch.

Actions are `create`, `run`, `exec`, `put`, `get`, `start`, `stop` and
`delete`. States are `pending`, `ok`, `refused` and `unconfirmed`.
`pending` means the controller recorded intent. A local refusal can
follow it in the same transaction. `unconfirmed` can mean the worker
completed an action and the confirmation was lost. Follow the
operation's recovery procedure. Keep deletion receipts independently.

Malformed pages or requests never advance a server checkpoint. Bad
cursor syntax or limits return 400. Foreign, retired, unknown and
future positions return 403. Ledger failures and missing indexed
events return 503. Persist progress in the consumer and deduplicate
by cursor. A lost reply can be read again from the same position.
See the [two SDK examples](site/content/docs/agents/sdk.mdx#follow-one-runners-events)
and the [signed lab](VERIFICATION.md#runner-event-delivery-rc52).

## Agent handoff

The default-off `handoff` feature requires PostgreSQL and one
[operator enrollment](site/content/docs/operators/management.mdx#hand-off-a-running-cell).
Two distinct pinned client certificates identify the sender and
recipient. They cannot use ordinary API routes. The linked member
authorizes one binding. The dedicated runner retains the original
ownership row, quota, lifecycle and guest access.

Use the private mTLS API. Send POSTs with `Content-Type: application/json`
and one fresh `Idempotency-Key` of 32 lowercase hex digits. Each body
must be a single named object containing exactly the listed fields.
GETs take no body or request key. Omit Origin and query strings.

| Caller | Method and path | Fields |
| --- | --- | --- |
| Member | `POST /v1/compute/handoff/bind` | `cell_id`, `generation` (1), `expires_at`, `sender`, `recipient` |
| Member | `POST /v1/compute/handoff/revoke` | `binding_id`, `revision` |
| Member | `GET /v1/compute/handoff` | Current status |
| Member | `GET /v1/compute/handoff/results/{id}` | Own bind or revoke receipt |
| Either agent | `GET /v1/handoff` | Current status |
| Either agent | `GET /v1/handoff/results/{id}` | Own receipt |
| Current agent | `POST /v1/handoff/exec` | `binding_id`, `revision`, `command` |
| Sender | `POST /v1/handoff/offer` | `binding_id`, `revision`, `offer_until` |
| Sender | `POST /v1/handoff/cancel` | `binding_id`, `revision`, `offer_id` |
| Recipient | `POST /v1/handoff/accept` | `binding_id`, `revision`, `offer_id` |

`sender` and `recipient` are the enrolled SHA-256 leaf fingerprints.
Bind the exact running first boot of an offline Ubuntu Cell on the
approved private ARM64 worker. Use its existing Unix expiry. The bind
key becomes `binding_id`. Both certificates and the launch are single
use for enrollment. Keep the pair configured through reconciliation.

Status includes `binding_id`, `cell_id`, `generation`, `expires_at`,
`role`, `revision`, `state`, `blocked` and nullable `offer_id` and
`offer_until`. The binding begins in `sender` at revision 1. An offer
changes state to `offered` and freezes agent commands. Its ID is the
offer request key. Set the deadline 1–120 seconds ahead and no later
than the Cell lease. Acceptance before that deadline changes state to
`recipient`. Cancellation returns control to the sender and remains
available after offer expiry. Expiry alone does not resume commands.
The member can change state to `revoked` even while a command is pending.
These transitions increment the revision. Execution preserves it.

A command is nonblank UTF-8 up to 1,024 bytes without NUL. A successful
execution response contains `receipt` and `untrusted_output`. Other
mutations return the receipt directly. Receipts bind the original
`request_id`, `binding_id`, `cell_id`, `generation`, `expires_at`,
`role`, `action`, `revision` and `outcome`. They include nullable
`offer_id`, `offer_until`, `command_sha256` and `exit_code`. Result
lookup returns metadata only. The command digest covers the UTF-8 bytes.

Use the original key for read-only recovery. `confirmed` can include a
nonzero exit code. `not_sent` proves local cancellation before dispatch.
`unconfirmed` preserves the command fence. An absent result (404),
conflict (409) or unavailable response (503) gives no permission to
replay. Check the original revision even after a later withdrawal.
Withdrawal prevents new admissions. Previously admitted work can still
finish. Stop and delete through the original runner.

## Project-specific credentials

The optional `project-reader` build uses the existing private mutual
TLS listener. Its reader certificates are separate from roster accounts.
The [disposable issuer](https://github.com/bitop-cells/cells-controller/blob/main/deploy/project_reader.py)
creates a fresh key, a 30-minute client leaf and the public trust files.
Keep the issuer and all runner credentials away from the reader.

The operator registers one to sixteen distinct leaf fingerprints in
`STATE_DIRECTORY/project-readers.json`, an owner-only regular file with
mode `0600`. The example fingerprint below stands for the lowercase
SHA-256 of the DER client certificate. The service runner must be
explicitly linked to the named member. Current and scheduled operator,
worker and roster identities are ineligible.

```json
{"version":1,"readers":[{"credential_id":"abababababababababababababababababababababababababababababababab","owner":"alice","runner":"builder","project":"store"}]}
```

Only the linked member can manage a registered reader. Use
`/v1/compute/project-readers/<credential_id>` as the base path. Each
POST requires a fresh `Idempotency-Key` of 32 lowercase hexadecimal
characters. Record the key before sending the request.

| Request | Meaning |
| --- | --- |
| `POST /issue` | Approve one exact nonempty project revision for this certificate. Send the grant as `application/json`. |
| `GET` at base | Look up the original receipt without a key or body. |
| `POST /revoke` | Withdraw the grant. Send no body. Withdrawal remains available after expiry or project edits. |

An illustrative grant follows. Use the complete one-to-eight member
list ordered by member name and a real Unix deadline more than zero
and at most 900 seconds ahead. One certificate can receive one grant.

```json
{"credential_id":"abababababababababababababababababababababababababababababababab","project":{"name":"store","revision":1,"members":[{"name":"db","cell_id":"c-11111111111111111111111111111111"}]},"expires_at":1800000000}
```

The member receives `grant`, `issued_by`, `revoked_by` and `state`.
The two IDs identify the issuing and withdrawing requests. The latter
is null before withdrawal. States are `active`, `changed`, `expired`
and `revoked`. After a lost response, compare the exact grant and
original keys. HTTP 404 means no receipt was found in this scope. A
missing, mismatched or unavailable receipt leaves the result uncertain.
Do not resend on that evidence. Require a confirmed withdrawal before
assuming access ended. A read authorized earlier can still finish.

The reader can only call `GET /v1/project/cells` with no query, body
or key. HTTP 200 returns the exact active grant. The controller checks
the revision, member names, Cell IDs, assignments and unreleased
ownership together. A missing Cell invalidates the entire grant even
when the revision has not changed. The result describes recorded
assignments. It carries no command, file, network or lifecycle access.
Readers cannot use `/v1/me` or the general project API.

## One-use synthetic checks

This private lab uses the `secrets` feature, an isolated PostgreSQL
ledger and a dedicated ARM64 test worker. The standard API omits these
routes. The controller reads `STATE_DIRECTORY/secret-check.json` from
an owner-only regular file with mode `0600`. The worker must use the
same policy. The fixture uses this example.

```json
{"version":1,"owner":"compute-owner","runner":"compute-one","host":"worker","workload":"verify-synthetic-v1"}
```

All paths below are relative to `/v1/compute/secret-check`. The pinned
client certificate identifies the caller. Only the named runner and its
linked member can participate. GET requests have no body or key.

| Method and suffix | Caller | Effect |
| --- | --- | --- |
| GET at base | Runner | Read `runner` and `workload` before enabling the tools. |
| POST `/approve` | Member | Approve one check on the first boot. Use the approval ID as `Idempotency-Key`. |
| POST `/revoke` | Member | Withdraw an unused approval with a fresh key. |
| POST at base | Runner | Spend the approval with a fresh key and request one verification. |
| GET `/<approval_id>` | Member or runner | Read the original approval, its state and its verification request ID. |

All three POSTs take the same closed object with `approval_id`, `runner`,
`workload`, `cell_id`, `generation`, `expires_at` and `valid_until`.
IDs for approvals and requests are 32 lowercase hexadecimal characters.
Use generation 1 and the exact lease expiry in Unix seconds. Approval
must expire within 60 seconds and leave at least 10 seconds on the
lease. Allow more than five seconds for the worker clock check.
The supervisor generates the test value locally. The caller cannot
supply a secret, script, path or destination.

Each launch can receive at most one approval. The controller rechecks
the original launch, ownership, assignment and worker connection at
the queue, then commits consumption before dispatch. A revocation that
commits first prevents delivery. Once consumed, the check cannot be
recalled. Replacing the link or restarting the controller invalidates
unused approvals. A positive verification reply has `approval`,
`outcome: "verified"` and `request_id`.

For recovery, preserve both IDs and the launcher journal. The lookup
returns `approval`, `state` and `request_id`. The last field is null for
`approved`, `revoked` and `expired`. Both `verified` and `unconfirmed`
carry the original verification key. Accept success only for `verified`
with the exact approval and key. HTTP 404 means the approval is unknown
in this scope. HTTP 503 means the record could not be read. Never
repeat an uncertain check under any key. Reconcile the original record
and verify Cell deletion separately.

## Interactive runner inventory

RC21 adds `GET /v1/sandboxes` for a service runner with a quota of 1–8 and
no delegated task grant. Send neither a body nor an idempotency key.
An example response with fictional identifiers follows.

```json
{"cells":[{"id":"c-11111111111111111111111111111111","name":"sandbox-0123456789ab","request_id":"0123456789abcdef0123456789abcdef"}]}
```

Each row ties a successful launch, its original operation ID, the current
assignment and unreleased ownership to the authenticated runner. Read the
individual Cell to check the live generation and expiry. An unconfirmed
operation may consume quota without appearing in this list. An empty list
cannot authorize another launch after a lost reply. Inventory returns 503
on ledger failure or overflow. No additional lifecycle rights are granted.
The MCP client derives the controller key from the principal and the
agent's launch ID and only returns the Cell ID and name in its list.

## Experimental persistent volumes

The disposable ARM64 test stack reserves one 64 MiB disk for one
dedicated runner on one enrolled private worker. The controller and
supervisor must agree on the runner, linked member, worker and volume
ID. Standard installations omit these routes. The linked member, other
runners and managers cannot use this runner's volume API.

`GET /v1/compute/volume` takes no body or request key. It reads the
worker's current state without changing the attachment or the ledger.

```json
{
  "volume_id": "v-44444444444444444444444444444444",
  "size_mib": 64,
  "revision": 1,
  "clean": true,
  "attached_to": null,
  "last_request_id": null
}
```

Send `POST /v1/compute/volume/attach` or `POST /v1/compute/volume/detach`
once with a fresh `Idempotency-Key`. The following example uses the
target Cell's current generation and original lease deadline.

```json
{
  "volume_id": "v-44444444444444444444444444444444",
  "revision": 1,
  "cell_id": "c-55555555555555555555555555555555",
  "generation": 1,
  "expires_at": 1900000000
}
```

Only a stopped, unexpired Ubuntu 24.04 Cell with `network` set to `none`
on that worker qualifies. Attach requires a clean, free disk. Detach
requires a clean disk attached to that exact Cell. The supervisor checks
the revision under its store lock. A successful response contains
`request_id` and the new `volume` object. No client selects a filesystem
path, format, host or new owner.

Treat a lost reply or 409 as uncertain. Compare a fresh GET with the
original intent. Require the same disk, `last_request_id` equal to the
request key, `revision` exactly one greater, `clean` true and
`attached_to` equal to the requested Cell ID or null for detach. A
subsequent boot, halt or deletion can advance the revision while leaving
the same last key. Preserve the original journal and reconcile any
discrepancy with the operator. Never resend the change automatically.

An acknowledged halt makes the disk reusable only after confirmed
unmount and VM exit. A forced exit leaves it quarantined. Deleting the
Cell removes scratch and releases the attachment after verified VM
absence. The separate disk remains allocated. An unconfirmed deletion
keeps the Cell quota charged pending independent cleanup verification.

## Experimental agent snapshots and clones

The [snapshot lab](https://github.com/bitop-cells/cells-web#verify-agent-snapshots-and-clones)
reserves one scratch image for one dedicated runner, linked member and
enrolled private ARM64 worker. Only the configured runner can call these
routes. Another runner for the same member has no access. Standard builds
omit the routes. Keep sensitive material off the entire disk.

`GET /v1/compute/snapshot` takes no body or request key. A new reservation
returns an empty slot.

```json
{
  "snapshot_id": "s-66666666666666666666666666666666",
  "revision": 1,
  "source": null,
  "last_request_id": null
}
```

Every POST takes a fresh `Idempotency-Key` of 32 lowercase hex digits.
Send `POST /v1/compute/snapshot/save` once for a stopped, unexpired,
isolated nano Ubuntu Cell with a verified clean halt. Detach any volume
first. Use the source Cell's exact generation and original lease deadline.

```json
{
  "snapshot_id": "s-66666666666666666666666666666666",
  "revision": 1,
  "cell_id": "c-55555555555555555555555555555555",
  "generation": 2,
  "expires_at": 1900000000
}
```

A successful save returns `request_id` and the updated `snapshot`. It
advances the revision by one. The `source` records `cell_id`, `generation`,
`sha256`, `size_mib`, `created_at` and `expires_at`. The copy is 1024 MiB.
Its 1,800-second launch window starts when the image is created. Deleting
the source leaves that image in place.

Use only the reviewed ID and revision for `POST /v1/compute/snapshot/launch`
or `POST /v1/compute/snapshot/delete`.

```json
{"snapshot_id": "s-66666666666666666666666666666666", "revision": 2}
```

A launch consumes one ordinary runner allocation and leaves the snapshot
unchanged. The result is a new running ARM64 Ubuntu 24.04 Cell with
`network` set to `none`, one vCPU, 512 MiB RAM, its own 1 GiB disk,
generation 1 and a 300-second lease. The launch response includes
`request_id`, `snapshot_id`, `revision` and `sha256`. HTTP 429 means
the runner is paused or out of capacity. A delete advances the revision
and returns `request_id` and the new `snapshot` with `source: null`.
Expiry blocks new launches. Explicit deletion releases snapshot space.

After an uncertain response stop issuing mutations. For save and delete,
check the original key in `last_request_id`, the exact successor revision
and the expected source or empty slot. For launch, check the full request
key against runner inventory. An empty result cannot prove failure. Keep
the journal and [check the operation and its receipt](https://github.com/bitop-cells/cells-controller#reconcile-a-snapshot-in-the-disposable-stack)
before proceeding. Never replay an uncertain operation.

## Experimental browser access

The isolated `member` build lets a linked runner grant one OIDC login
temporary access to a running Ubuntu Cell with network `none`. All
endpoints in this section are absent from standard builds. Use the
[disposable Firecracker fixture](VERIFICATION.md#browser-terminal-and-files-rc38)
with a fresh disk. A terminal can change the guest as root.

| Caller | Private endpoint | JSON body |
| --- | --- | --- |
| Linked runner | `POST /v1/compute/access` | `cell_id`, `generation`, `access`, `ttl_seconds` |
| Same runner | `POST /v1/compute/access/revoke` | `access_id` |
| Portal with the member credential | `POST /v1/workspace/access` | Authenticated login proof containing one typed operation |

The runner supplies a new 32-character lowercase hexadecimal
`Idempotency-Key` for each operation. The corresponding MCP tools are
`share_cell_access` and `revoke_cell_access`. Share accepts `files` or
`terminal` and 15 to 120 seconds. The reply includes the Cell, generation,
access mode, `expires_at` and the key as both `request_id` and `access_id`.
Revocation returns the new request ID, access ID and `revoked: true`.
Reused keys fail. There is at most one grant per Cell and eight per member.

The browser uses the existing `/api/workspace` path with
`X-Cells-View: access`, the personal session and CSRF header. GET lists
offers without claiming them. An offer identifies the agent, Cell,
generation, mode, access ID, expiry and whether this login is attached.
POST accepts a single JSON object up to 8 KiB with an `action`, the
`access_id`, a fresh per-attachment 32-character hex identifier and the
fields below. The portal supplies the principal internally and signs
each operation with a separate test key, a login nonce, a fresh request
ID and time bounds. The controller checks both the member credential
and proof. Browser calls cannot supply a proof, select a recipient or
submit the portal's internal list and logout commands.

| Action | Additional fields | Effect |
| --- | --- | --- |
| `connect_files` | None | Claim read-only access |
| `connect_terminal` | `rows`, `cols` | Open a shell and enable file reads |
| `resume` | None | Take over in the same login with a fresh attachment |
| `entries` | `path` | List up to 128 safe names, using an empty path for the root |
| `file` | `path` | Read the first 32 KiB of a regular file |
| `read` | `cursor` | Read up to 16 KiB of terminal output |
| `input` | `sequence`, `data` | Send 1 to 4096 bytes in standard padded base64 |
| `resize` | `sequence`, `rows`, `cols` | Set 2–200 rows and 10–400 columns |
| `close` | None | Withdraw the session and request guest cleanup |

Paths are relative to the guest's `/work`. Each of up to eight components
is 1–96 ASCII letters, digits, dots, underscores or hyphens. A component
cannot start with a dot or hyphen. The total limit is 384 bytes.
Traversal, links, device files and mount crossings fail closed.

The first connection binds a login. Expiry is bounded by the original
grant, lease and login. Keep the attachment through subsequent requests.
Input and resize share an increasing sequence starting at one. A read
starts at zero, then uses the returned `next_cursor`. After an uncertain
result, resume to inspect the existing channel. Never resend input
automatically. A new login cannot resume it. Stop, reassignment, loss
of the worker session and controller restart invalidate the grant.
Cancellation prevents further delivery. It cannot undo dispatched
commands. Guest cleanup has its own deadline even if the link fails.

## Experimental member app snapshots

The isolated `previews` build lets a dedicated runner offer a single
application image to its linked member. Pilot builds omit these routes.
The runner needs an owned, running Ubuntu 24.04 Cell with network
`none`. The server derives the recipient from the account mapping.
No request accepts an owner, URL, method, path or HTTP header override.

| Caller | Request | Body |
| --- | --- | --- |
| Linked runner | `POST /v1/compute/previews` | `cell_id`, `generation`, `port`, `ttl_seconds` |
| Same runner | `POST /v1/compute/previews/revoke` | `preview_id` |
| Linked member | `GET /v1/workspace/previews` | Empty |
| Linked member | `POST /v1/workspace/previews/open` | `preview_id` |

Use the existing private mTLS connection. Runner operations require
a new 32-character lowercase hex `Idempotency-Key`. The launcher uses
`request_id` for that header. A successful share returns that key as
both `request_id` and `preview_id`, plus the Cell ID, generation, port
and Unix `expires_at`. Use the original key to revoke a share after a
lost reply. Revocation requires its own fresh key. No operation retries.

Choose port 1024–65535 except 3128 and a lifetime of 5–60 seconds.
The lease can shorten the offer. One Cell can have one offer. A member
can have eight, with 64 total per controller. The controller allows
eight issue attempts per runner in ten seconds. Revocation does not
spend that budget.

Member calls omit the idempotency header. Listing exposes the agent
name, Cell ID, generation, port, expiry and preview ID. Listing never
fetches the application. The first authorized selection consumes the
offer before the guest makes one loopback `GET /`. The response carries
the selected metadata, observation time and a base64 RGB PNG. The
personal portal verifies the upstream owner and strips `task_owner`.
Browser requests use the workspace path with `X-Cells-View: previews`,
the same-origin member session and CSRF token. The UI never receives
the application markup, response headers or a forwarding URL.

Any failure after selection can consume the offer. A busy worker,
expired lease, missing renderer, revoked offer or stale assignment can
produce 409. Worker link replacement, a lifecycle or project change on
the worker, and controller restart invalidate grants. Revocation can
withhold a read already in flight. It cannot undo a guest GET or recall
an image already delivered. Only offer a read-only service root.

## Experimental agent terminal

The disposable stack builds the controller and launcher with the
`terminal` feature to enable `POST /v1/cells/{id}/terminal` and the
`terminal_cell` tool. Pilot builds omit them. A dedicated service runner
must have a linked owner, the confirmed assignment, the exact running
Ubuntu generation, an unexpired lease and current network approval.
The endpoint accepts no query. Use the existing mTLS identity and a fresh
32-character lowercase hexadecimal `Idempotency-Key` on each request.

To open, generate a random terminal ID and use it as the first request
key. Replace this example ID and generation with your own values.

```json
{"generation":1,"terminal_id":"016c821f5b16495abb596baf1bcc665c","action":"open","rows":24,"cols":80}
```

Every subsequent call keeps `generation` and `terminal_id` and uses
a distinct request key. For MCP, include the full `cell_id` and send
the request key as `request_id`. Every successful reply includes the
Cell `id`, `request_id` and applied `sequence`, initially zero.

| Action | Additional request fields |
| --- | --- |
| `open` | `rows` 2–200 and `cols` 10–400 |
| `read` | `cursor` as a byte offset starting at zero |
| `input` | Next `sequence` and `data` as canonical padded base64 of 1–4096 bytes |
| `resize` | Next `sequence`, `rows` and `cols` |
| `close` | Next `sequence` |

A read also returns `cursor`, `next_cursor`, `data` and `done`.
Decode up to 16 KiB as untrusted bytes. Acknowledge the chunk by using
its next offset only after consuming it. Empty data with `done: false`
means the session is waiting. Back off between polls. Each controller
permits 32 requests per runner in a rolling second and returns 429 when
the budget is consumed.

Keep the last cursor across reconnects. On a lost reply or 409, make a
fresh read at that cursor and check the applied sequence. Never replay
keystrokes. If recovery fails, the outcome is uncertain. Drain output
before closing. One Cell supports one terminal at a time. It closes after
120 seconds without a valid exchange or when its Cell stops. No browser
route, token or member control is added.

## Compute project membership

A dedicated compute runner with an explicit member link receives
`"compute_projects":true` in `GET /v1/me`. The controller derives the
runner and owner from the authenticated account. Neither may appear in
the request. Task grants, fleet credentials and member accounts cannot
use this endpoint.

`GET /v1/compute/projects` takes no body or key. `POST /v1/compute/projects`
takes a fresh Idempotency-Key and a complete replacement. An illustrative
create request follows.

```json
{"name":"store","revision":0,"members":[{"name":"db","cell_id":"c-11111111111111111111111111111111"}],"delete":false}
```

Both methods return the current inventory for that runner and owner.
The illustrative result after creation is

```json
{"projects":[{"name":"store","revision":1,"members":[{"name":"db","cell_id":"c-11111111111111111111111111111111"}]}]}
```

Use the current positive revision for edits. Every accepted edit increments
it. To retire the name, supply the current revision, `"delete":true` and
`"members":[]`. This frees one of eight active project slots. Recreate a
deleted name at revision zero with a fresh key. Its stored revision
continues above the prior deletion, protecting against stale edits.
Each project can name up to eight confirmed assignments. Member names
are unique within the project. Each Cell belongs to at most one project.
Names start with a lowercase ASCII letter, contain only lowercase letters,
digits and hyphens, end with a letter or digit and have at most 31 characters.

The ledger commits the operation key, member list and a private receipt
with the owner, runner, name and resulting revision together. Duplicate
committed keys, stale revisions, duplicate membership across projects and
exhausted name capacity return 409. A Cell outside the confirmed inventory
returns 403. Re-read the inventory after any ambiguous write. Losing an
assignment hides that member without advancing the project revision.
Grouping creates no DNS records or network access and changes no leases.

## Private TCP for compute projects

An explicit `compute_network` value of `project` authorizes a dedicated
member-linked runner to request the project profile. It is mutually
exclusive with `internet`. The default remains isolated on this runner.
Use `network: "project"` at launch for each member. AMD64 Ubuntu on a
worker that advertises the matching project alias is required. The scheduler
tries the first eligible host in alias order. It cannot guarantee capacity
for a whole group. The caller cannot select the host.

`GET /v1/compute/connections` accepts no parameters, body or idempotency
key. A linked runner can read its own grants even after project network
approval is withdrawn. The controller uses one primary snapshot and makes
no worker calls. It returns `observed_at` in Unix seconds and up to eight
`connections` sorted by project name. Each contains `name`, `revision`,
`rules`, `expires_at` and `state`. A `confirmed` open received a worker
acknowledgment. An `unconfirmed` open has no confirmed outcome. Neither
proves the worker or service is still running.

An unconfirmed close leaves the original opening state visible. A stopped
or released member can leave a grant visible for withdrawal. A confirmed
close or the grant deadline removes it. The five-second hold on edits
after expiry is separate. A failed read is never an empty inventory.

`GET /v1/compute/streams` takes no parameters, body or key. It lists the
linked runner’s own unexpired and unclosed project grants in name order.
The controller samples idle, authenticated worker links for confirmed,
current grants only while the runner has project network approval. It
checks assignment, generation, policy digest and grant identity again
before returning the result. This read creates no operation or guest command.

An illustrative response follows. Times are Unix seconds.

```json
{"observed_at":1798761700,"projects":[{"name":"store","revision":1,"expires_at":1798761720,"rules":[{"from":"api","to":"db","port":5432,"open":2}]}]}
```

Each rule counts established TCP streams, including idle ones. Handshakes
and DNS queries do not count. Zero means a successful observation found
no streams. Missing, unsupported, busy, stale or inconsistent readings
give `open: null` for all rules of that project. This also applies to an
unconfirmed grant or withdrawn network approval. For a split project,
both workers must agree. One stream appears once. Never use counts to
infer that access has ended. Use the receipt and withdrawal endpoints.

`POST /v1/compute/connections` requires the current project revision and
a new Idempotency-Key. A sample request follows.

```json
{"name":"store","revision":1,"seconds":60,"rules":[{"from":"api","to":"db","port":5432}]}
```

Each of 1 to 32 distinct rules names two different current members
and one TCP port from 1024 to 65535 except 3128. The source can resolve
`db.store.cells.internal` and reach the destination service on loopback.
The destination and other members receive no reciprocal authority. The
default placement is one worker. A separately enabled two-worker trial
allows exactly two members and one directed rule. The controller can read
the relayed bytes, and a lost worker control session cuts the stream.
Every assignment must be running with a lease covering the full grant of
5 to 300 seconds. Both workers must confirm a split withdrawal.

A 200 response contains exactly `name`, `revision`, `rules` and
`expires_at` in Unix seconds. It confirms installation. Applications must
still check service readiness. To disconnect use a fresh key, the same
name and revision, zero seconds and an empty list of rules. A confirmed
withdrawal returns zero expiry. The linked runner may still withdraw after
network approval is removed. Removing approval alone does not revoke an
active grant. The controller reserves one second inside the requested
lifetime for clock differences. Use the returned expiry. Grants do not renew.

A committed dispatch holds the membership until confirmed withdrawal or
expiry plus five seconds of clock margin. Invalid inputs return 400,
unauthorized actors return 403, and unsupported split placement, stale revisions, used
keys or conflicting grants return 409. Treat missing replies and 5xx as
unconfirmed. Never replay. Request withdrawal with a fresh key or await
expiry. The worker independently checks each VM generation, socket and
lease. Stop or delete a member to cut communication immediately if
the runner has lost project authority. Removing the worker marker cuts
all grants there. No UDP application traffic, client forwarding, public
route or cross-host transport is provided by this endpoint.

## Internet access for interactive compute

Only a dedicated runner with an explicit member owner and an approved
`compute_network` receives `"compute_network":"internet"` in `GET /v1/me`.
The multi-Cell MCP chooses internet by default for that runner's AMD64
Ubuntu launches. `network: "isolated"` requests loopback only. All other
defaults stay offline. Passing null or an unknown choice is an error.

The private API still defaults to `none`. For internet access the client
sends an explicit `"network":"internet"` with `"start":true`, a private
AMD64 Ubuntu target and the sandbox name derived from the operation key.
The controller records the launch name and network with the intent.
The worker must independently approve the whole lease. The guest can
request a public hostname on TCP 443 through its loopback proxy.
The worker checks the destination addresses. It does not authenticate
the service behind a shared IP or inspect tunnel contents.

Removing the runner approval denies start, execution and file transfer
after controller restart. It leaves status, stop and deletion available.
Stop or delete the Cell to end existing connections. For immediate
worker-wide withdrawal remove the worker policy. Confirm deletion of
all internet Cells before downgrading any component. See the
[worker policy](https://github.com/bitop-cells/cells-runtime#trusted-compute-internet-profile).
