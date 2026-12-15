# Bitop Cells

Bitop Cells is a self-hosted cloud for coding agents. A local agent can launch a
leased Linux VM, run services, exchange files and reconnect by Cell ID.
An approved task is a separate workflow for repeatable checks.

- **Run it yourself** with [Install Bitop Cells](https://docs.cells.bitop.dev/docs/operators/installation)
  and [Register a worker](https://docs.cells.bitop.dev/docs/operators/hosts). You supply the Linux servers, PostgreSQL and keys.
- **Use a Cell** with the [first launch guide](https://docs.cells.bitop.dev/docs/first-cell)
  and [application walkthrough](https://docs.cells.bitop.dev/docs/agents/apps).
- **Deploy the platform** with the [control plane](CONTROL-PLANE.md),
  [worker enrollment](ENROLLMENT.md) and [portal](REMOTE.md) guides.
- **Manage the fleet** with the [operations guide](FLEET.md#operations-and-recovery)
  and [verification records](VERIFICATION.md).

The [Fumadocs site](site/README.md) contains the public guides for developers,
agents and operators. Build and publish from `site/` only. This public repository also contains engineering
records and test fixtures. They are separate from the site export.

Run the [private progress tracker](progress/README.md) on your laptop for current work, milestones and GitHub checks.

See the [delivery roadmap](ROADMAP.md) and [product direction](DIRECTION.md) for how coding
agents, people following their work and platform admins use the same system.

The controller manages placement and the fleet. A host agent
runs Linux microVMs on KVM. The [compute contract](COMPUTE.md)
keeps the hypervisor choice out of the Cell request and leaves room for
containers and other providers later.

**Start here: [managed fleet](FLEET.md), [terminals, files and packages](DEVELOPMENT.md),
[private API](API.md), [enrollment](ENROLLMENT.md).**
Named Cells use a Rust supervisor on each enrolled host. A [dedicated
controller](CONTROL-PLANE.md) schedules them over outbound hybrid
TLS and records assignments and operations in PostgreSQL 18.
The legacy Mac scheduler and the offline simulator are separate modes.

**Try the [standalone compute pilot](https://github.com/bitop-cells/cells-cli#standalone-pilot-real-microvm).**
It boots a Linux microVM on a prepared x86-64 KVM host. The [original release
plan](PLAN.md) records the early design and demo.

For a reproducible source build, use [sources.lock](sources.lock) at a
saved documentation revision. The [installation guide](site/content/docs/operators/installation.mdx)
checks out all seven code repositories at those commits. Check the set
with `./cells-docs/check pins`. Update the lock alongside any coordinated
release after verifying each repository on GitHub.

For development, start with the [verification guide](VERIFICATION.md).
Run `./check all` here for engineering docs and the seven code repositories.
Use `./check release` to include exact sibling pins and both public sites.

## Project map

Each sibling has independent Git history. The managed runtime uses the private
controller. The offline lease simulator has its own SQLite database.

| Project | Responsibility |
| --- | --- |
| [cells-core](https://github.com/bitop-cells/cells-core) | Cell specification, validation, pure placement decisions |
| [cells-cli](https://github.com/bitop-cells/cells-cli) | Scriptable `cells-ctl` client, JSON input and output |
| [cells-controller](https://github.com/bitop-cells/cells-controller) | Authoritative API, policy, reservations, leases and reconciliation |
| [cells-agent](https://github.com/bitop-cells/cells-agent) | Per-host inventory, admission and execution supervision |
| [cells-runtime](https://github.com/bitop-cells/cells-runtime) | Local workload isolation and runtime adapters |
| [cells-mcp](https://github.com/bitop-cells/cells-mcp) | On-demand agent compute, project tools, task submission and execution |
| [cells-web](https://github.com/bitop-cells/cells-web) | Loopback console and authenticated [personal and admin portal](REMOTE.md) |
| cells-docs | Engineering contracts, experiments and public guides under `site/` |
| [cells-website](https://github.com/bitop-cells/cells-website) | Static product site and interactive examples |

## Try the planner

From an empty parent folder, use Rust, Cargo and Git.

```sh
for repo in core controller runtime cli; do
  git clone "https://github.com/bitop-cells/cells-$repo.git"
done
(cd cells-core && cargo test --locked)
(cd cells-controller && cargo test --locked)
(cd cells-cli && cargo test --locked)
cd cells-cli
cargo run --quiet --locked -- plan ../cells-core/examples/cell.json ../cells-core/examples/fleet.json
```

The fixture requests a two-hour microVM. Only coder-02 fits. The inventory is
synthetic; the planner never inspects or changes real machines. Try increasing
`memory_mib` to 8192: the container-only host has enough RAM but cannot satisfy
the isolation requirement.

## First milestone: one leased Cell

1. **Plan** (implemented locally). Explain placement, including rejection reasons.
2. **Reserve** ([local simulator](https://github.com/bitop-cells/cells-cli#try-the-lifecycle-locally)). Use a simulated host and a fake clock. Give each create
   request an idempotency key. Charge capacity exactly once, even on a retry.
3. **Run**. Bind one allocation to one host and generation. Report readiness
   separately from acceptance. Limit commands to that Cell.
4. **Expire**. Revoke access, release disposable storage and capacity, and verify
   cleanup. Never expire persistent volumes as a side effect of compute deletion.
5. **Prove it**. Start a Cell, disconnect the client, restart the controller,
   and show that a retry neither duplicates the Cell nor extends its lease.

A standalone KVM pilot is available independently of those integration steps.
A container adapter is a later milestone.
Measure start latency, peak memory, build time, storage growth and clean teardown.
Forks and checkpoints should be capability-gated, not implied by the Cell API.

Read the [stop, delete and expiry contract](LIFECYCLE.md) before implementing a runtime.

## Principles

- The CLI, MCP and UI must share the same operations and authorization checks.
- Distinguish the human/organization paying for a Cell from the agent acting for them.
- A plan is advisory. Recheck identity, quotas, isolation and capacity at admission.
- Preserve headroom for the host's interactive coding sessions. Never treat all
  free memory or CPU as allocatable.
- Agents receive scoped, short-lived access. No host shell, host Docker socket
  or inherited operator credentials. Deny network access unless policy permits it.
- Report desired state, observed state, expiry, and actionable error codes.
  Destructive operations must name an immutable resource ID and generation.
