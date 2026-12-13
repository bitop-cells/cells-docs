# Bitop Cells — first release plan

This is the original proposal. Use [product direction](DIRECTION.md) for
current priorities and [managed compute](FLEET.md) for pilot capabilities.

**Target design.** For the current single-operator implementation and its limits see [managed compute](FLEET.md). The offline planner and [local lease simulator](LIFECYCLE.md) work today. A separate [Firecracker pilot](https://github.com/bitop-cells/cells-runtime) boots a real Linux guest. It does not yet enforce controller leases. This is a proposed sequence, not a deployment runbook.

## What the first user can do

From a T3 session, ask: “Run the gateway integration tests against a fresh PostgreSQL database. Give it two shared vCPUs, 4 GiB of guest memory, 20 GiB of scratch space and at most two hours. Bring back the test report.”

The session stays on its current machine. The work can run on any eligible host. The agent gets a Cell ID, a deadline and an explanation of the placement. It can disconnect and return with the same identity to collect results. An operator can see who requested the work, what it consumes and when it will be reclaimed.

**Start with one Cell per task, not one VM per agent.** A Cell can support several commands and services over its lease. Ending the client session does not destroy it; renewing a lease is explicit. A failed test is a result, not a failed Cell.

## First release boundaries

- **Compute:** one Linux microVM per Cell, bounded scratch space and a fixed maximum lifetime. See the [compute contract](COMPUTE.md) for resource accounting, provider boundaries and future container support.
- **Workload:** start with one reviewed, prebuilt test fixture and a pinned source revision. Keep the application and its test database inside the same isolation boundary. No arbitrary host mounts, Docker socket, agent credentials or public endpoints.
- **Data:** disposable root and scratch storage. Export only requested, size-limited artifacts to a separate store before teardown. A report gets its own access policy and expiry. Persistent volumes, memory snapshots and forks come later.
- **Interfaces:** the CLI and MCP server use the same controller operations. The web console starts with inspection, audit history and an authorized stop action. No interface bypasses admission checks.

## How the projects fit together

```text
Coding agent → cells-mcp ─┐
Developer   → cells-cli ──┼→ cells-controller → durable state
Operator    → cells-web ──┘         ↑
                           outbound authenticated connection
                                   │
                              cells-agent → cells-runtime → Cell
```

`cells-core` is a Rust library, not a service. It owns the shared types, validation and deterministic decisions. `cells-controller` owns policy, leases and allocation records. `cells-agent` owns local supervision and independently enforces deadlines. `cells-runtime` adapts an existing execution engine. Keep the first deployment to one controller and one agent process per host; the other projects need not become daemons.

## Build order and exit tests

| Stage | Build | Proof required before moving on |
| --- | --- | --- |
| 0. Plan — working | `cells-core`, `cells-cli` | Synthetic inventory yields a proposed host or explains every rejection. No resources are reserved. |
| 1. Lease — simulated | `cells-core`, `cells-controller`, `cells-cli` | With a fake clock and durable local state, two clients race for one slot. Only one wins. Restart the controller and replay the winning request: same Cell ID, same deadline, one reservation. |
| 2. Supervise — next | `cells-agent`, `cells-runtime` with a fake backend | Disconnect the controller during a lease. The agent stops the workload at expiry. Reconnect, reconcile and release capacity once. A stale command cannot destroy a newer allocation. |
| 3. Execute | One approved Linux pilot host, one reviewed fixture | Boot a KVM-backed Linux microVM, run the test, export a report, destroy the Cell and verify no orphan processes, mounts, network devices or scratch files. |
| 4. Delegate | `cells-mcp`, `cells-cli` | A coding agent completes the demo without SSH or host credentials. Another principal cannot inspect, run commands in, or stop that Cell. |
| 5. Operate | `cells-web`, then additional hosts | An operator can explain placement, inspect a lease, drain a host and stop a Cell. No new placement on stale or draining hosts. |

## The first API contract

Proposed operations, not implemented commands:

| Operation | Contract |
| --- | --- |
| `plan` | Evaluate against trusted inventory. Return eligible hosts and rejection codes. No reservation. |
| `create` | Authenticate the caller, check quota and reserve atomically. Scope the idempotency key to the principal and project. Same key and different input is a conflict. Return ID, generation, expiry and current state. |
| `get` / `events` | Return desired and observed state plus a resumable event cursor. Accepted does not mean ready. |
| `run` / `result` | Submit a task only to a ready Cell. Return an operation ID, exit status, bounded logs and artifact references. A retry must not start another copy. |
| `renew` / `delete` | Require authority, ID and generation. Cap extensions by policy. Repeating a completed delete is harmless. |

**Failure rule:** expiry revokes access immediately. If a host is unreachable, mark cleanup unconfirmed and hold its capacity until the host proves teardown. Do not start a replacement that could overlap a still-running allocation. Never interpret a missing heartbeat as proof of deletion.

## Pilot decisions

- **Proposed starting stack:** Rust, Tokio, Axum and SQLite for a single-controller prototype. Keep the database behind the controller. Revisit PostgreSQL before running multiple controller replicas.
- **Runtime experiment:** the standalone pilot uses Firecracker on KVM; container execution is outside the first release. Measure cold start, peak memory, test duration, disk writes, time to reclaim and impact on an interactive session. Start with one concurrent Cell. Hardware support is not proof of usable performance.
- **First fixture:** use a small, deterministic integration test with a disposable database and no outbound network. Move to a real repository once resource limits, dependency delivery and cleanup are proven.
- **Operator approval:** no changes to a live coder until the pilot host, limits and test window are agreed. No public publishing or untrusted workloads in the first pilot.

## Next coding session

Move the simulated object inventory behind a fake host agent. Test independent lease enforcement during a controller outage, teardown interruption and replay. A real provider must not return capacity based on the controller's own metadata alone.
