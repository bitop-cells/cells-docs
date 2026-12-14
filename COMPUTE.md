# Compute contract: microVMs first

**Decision:** the first executable Cell is a KVM-backed Linux microVM. Firecracker is the first implementation, not a public API dependency. Containers come later. The [managed pilot](FLEET.md) implements named Cells, real host admission and cold copies. Ratios and budgets below describe the longer-term policy, not guarantees.

`cells-ctl plan` only compares a request with synthetic inventory. Separately,
`cells-ctl demo` runs a fixed 1-vCPU, 512 MiB, 256 MiB disk microVM on a
prepared Linux host. It does not yet implement the configurable budgets below.
See [runtime research](RUNTIME-NOTES.md) for the next steps.

## What does an agent get?

The existing example requests `vcpu: 2`, `memory_mib: 4096`, `scratch_gib: 20`, `lease_seconds: 7200`. PostgreSQL and the application share this budget. The request is not for two dedicated physical cores, and PostgreSQL does not get a second allocation.

| Resource | Guest view | Host accounting for the pilot |
| --- | --- | --- |
| CPU | Two virtual processors. Both can run when scheduled. | Shared CPU time. No core pinning or minimum throughput implied. Charge two slots against the pool's vCPU budget. Enforce an aggregate host-side CPU budget for Cell processes. |
| Memory | 4 GiB of configured guest RAM. Guest Linux, caches, PostgreSQL and the application share it. | Reserve all 4096 MiB **plus** the provider's host-side overhead. This is admission accounting, not pre-faulting or locking all pages. No credit for swap, idle memory, ballooning or deduplication. |
| Scratch | A disposable 20 GiB virtual disk. Usable space after formatting is smaller. | A sparse file can start small. Budget its full possible growth, plus writable root/metadata overhead. Shared read-only bases are accounted separately. |
| Lease | Access for at most two hours without renewal. | No CPU-hours prepayment. Capacity stays charged until teardown is confirmed. |

Keep **configured**, **reserved** and **currently used** separate in every operator view. A sleeping database may use little CPU without freeing its memory or storage reservation. Never subtract both actual usage and the full reservation for the same resource.

## Who controls oversubscription?

The operator sets policy per host pool, not the requesting agent. Start at 1:1 for all three dimensions. After measuring contention, allow a shared development pool to try **2:1 CPU**, keeping **1:1 memory and disk**. A 1:1 CPU ratio is still shared scheduling, not dedicated cores. Dedicated CPUs would need a separate placement and enforcement capability.

1. Deduct protected host capacity first, including the OS, interactive coding sessions and a safety margin. Enforce those boundaries, not just scheduler arithmetic. Reject stale inventory and hosts under pressure.
2. Compute the shared vCPU slot budget as `floor(allocatable_cpu × cpu_ratio)`. Compare this with already committed slots plus the new request. Cap the aggregate CPU time available to the Cell pool independently of guest vCPU count.
3. Charge guest RAM plus runtime overhead and budget full disk growth. Require an enforceable storage boundary for other writers or a dedicated pool before claiming guaranteed backing. On an unmanaged shared filesystem, an accounting reservation alone cannot prevent another process filling the disk.
4. Check all dimensions together on one host. Reserve atomically at the controller, then recheck locally before starting. Never multiply the offline planner's already-available capacity by a ratio again.

**Example, not a benchmark:** a four-core host sets aside one core-equivalent and offers three to Cells. A 2:1 policy admits up to six shared vCPUs. If the Cell pool also has 10 GiB RAM and 80 GiB scratch, three 2-vCPU / 4-GiB / 20-GiB Cells fit the CPU and scratch budgets before overhead, but require 12 GiB RAM. At most two fit, assuming their combined overhead fits in the remaining 2 GiB. One busy Cell may run fast; simultaneous builds compete for time. Start the pilot with one Cell.

Thin provisioning is not disk overcommit. Later, a burstable pool could advertise more logical storage than physical capacity, but only with quotas, low-space admission stops and a tested policy for existing writers. RAM overcommit likewise needs explicit reclaim and failure semantics. Neither is part of the pilot.

## Provider boundary

A request states the required isolation and resources. A provider is an implementation, not an isolation guarantee by name. The trusted host agent advertises only verified capabilities. The controller selects one provider that can satisfy **all** requirements together. Bind its identity, version, cost and limits to the allocation generation. Unknown capabilities fail closed.

| Layer | Stable responsibility | Example |
| --- | --- | --- |
| Cell | Intent, lease, ownership, guest-facing budget | Linux, microVM, two vCPUs, 4 GiB |
| Operator policy | Allowed isolation, quotas, headroom, sharing | Shared CPU pool, no RAM overcommit |
| Provider | Resource translation, overhead and execution | KVM with a VMM, later an OCI runtime |
| Host agent | Local admission, supervision and verified teardown | Enforce limits and reconcile after a crash |

The minimum provider contract is `describe`, `quote`, `prepare`, `start`, `inspect`, `stop`, `destroy` and `verify_absent`. Operations are keyed by allocation ID and generation and must tolerate retries. A failed boot must leave a discoverable allocation for cleanup. Snapshots, suspend, forks and dedicated devices are optional capabilities, not lifecycle assumptions.

For a later container provider, CPU is a time quota, not a guest CPU topology; memory is a cgroup limit, not guest RAM. Return the effective limits in the plan. Do not reinterpret a microVM request as permission to run in a shared kernel. Additional compute types may need new resource units; version the contract rather than forcing every device into a CPU multiplier.

## Container Cell parity

The proposed launch and preview field is `isolation`. Omitting it
preserves `microvm`. An explicit `container` request needs approval
for that isolation type and an enrolled worker with a verified OCI
provider. Return the selected isolation and effective limits on preview,
create, status and reconnect. A failed placement must never switch
isolation. The field is a design proposal. Current launch tools do not
accept it.

A container shares the host kernel. Keep its writable layer and scratch
space private to the allocation. Start with an unprivileged runtime,
pinned image digests, a restricted system call profile, resource and
process limits, no host mounts or runtime socket, and networking off.
Bind the provider and immutable allocation identity to every generation.
Refuse any worker that cannot enforce a requested limit. Run these checks
in the same disposable suite as the microVM provider.

| Area | Required result for either provider |
| --- | --- |
| Placement | Preview predicts the selected worker's cost. Reject an unsupported type or exhausted shared pool without creating an allocation. |
| Ownership | The same runner and member rules apply to IDs, inventory, events and quota. A second runner cannot attach. |
| Interactive tools | Commands, processes, file transfer, sync and PTY sessions work through the existing interfaces. A fresh client recovers by Cell ID. |
| Lifecycle | Stop preserves the allocation. Start advances generation. Old requests fail. Expiry and deletion remove processes, mounts, writable storage and any network attachments. Release quota only on proof of removal. |
| Recovery | Restart the worker and controller during creation and deletion. Reconcile by allocation ID without double charging or losing cleanup work. |
| Networking | Verify offline behavior first. Advertise internet, project DNS, private streams and previews only after the corresponding denial, expiry and withdrawal scenarios pass. |

The pure planner models both types today. The [provider exercises](VERIFICATION.md#container-cells-rc36)
use its placement result and recheck the exact quoted provider, version,
image digest, limits and cost before charging a shared in-memory pool.
The [two-container test](VERIFICATION.md#two-container-application-test)
also routes real loopback HTTP through both guest handlers and one
worker policy. It uses a disposable adapter over process streams.
The managed launch request, controller placement filter and worker
implementation still require changes. A successful Docker exercise
does not enroll a provider or grant access to a runner.

### Networking across providers

Keep one project namespace and one policy engine. An agent should use
the same project tools, directed TCP grants, private names, deadlines
and withdrawal calls for any provider pair. Reuse the authenticated
worker links, cross-worker relay, receipt history and stream counts.
An unavailable observation must stay unknown. Report each relayed
stream once when the two sides agree.

Firecracker uses guest vsock sockets. A container adapter should attach
a private network namespace to the worker proxy and bind its identity
to the allocation and generation. The workload must never select its
own identity or receive a host network, a runtime socket or a published
port. Keep egress behind the same approval and destination checks.
A provider that cannot enforce a requested network mode must refuse it.

Test container to container and both directions between a container
and a microVM, on one worker and across workers. Verify permitted DNS,
repeated connections, TCP half-close, denial of reverse paths and wrong
ports, and prompt shutdown on withdrawal, expiry, restart and worker
disconnect. Confirm cached addresses and stale generations cannot
restore a grant. Repeat the proxy and loopback preview checks separately.

## Tests before a live rollout

- Refuse a microVM on a container-only host even if it has spare capacity.
- With identical demand, verify that changing only the CPU ratio cannot admit a RAM- or storage-bound Cell.
- Refuse placement when provider overhead breaks an otherwise exact fit.
- Retry concurrent creates, failed boots and interrupted teardown without double-charging or early release.
- Benchmark interactive host responsiveness during simultaneous builds before increasing CPU sharing. Confirm storage limits and expiry under load.
