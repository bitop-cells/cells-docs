# Private controller: Talos and PostgreSQL

One Rust controller runs in a restricted Talos pod. The operator makes a
new connection per request. Each enrolled Linux host connects out and stays
connected. The private relay forwards TCP without terminating TLS. The -lan
suffixes are enrolled labels, not SSH hops. No pod SSH credentials, KVM
device, host mounts, public ingress or privileged controller.

    cells-ctl  ─┐
                ├─ private relay ─ controller ─ PostgreSQL 18
    cells-link ─┘                    (one writer)
        │
    Unix socket ─ cells-agent ─ Firecracker, TAP, local disks and timers

The old systemd controller is disabled. Never launch it as a failover while
the cluster controller can issue commands. The relay and the selected Talos
node are single points of failure. Losing either interrupts management,
not already-running VMs or their deadlines.

## How a coding agent gets a Cell

The deployed [interactive compute pilot](VERIFICATION.md#interactive-compute-rc21)
uses a local MCP launcher with a dedicated service runner. It calls the
existing owned-Cell endpoints for repeated commands and file transfers.
A disconnect leaves the VM under its original lease. There is no task
submission or executor in this path. The dedicated runner can recover
assignments by ID. [Compute projects](VERIFICATION.md#compute-projects-rc25)
group assignments. [Private project networking](VERIFICATION.md#private-project-connections-rc27)
passed a temporary two-VM trial on one worker. It requires separate approval.

For the deployed task workflow, a coding agent calls the local `cells-mcp` submitter over standard input
and output. A separate executor holds the runner credential and project
files. The host daemon called `cells-agent` runs on the physical worker.

1. The agent reads `cell_task_info` and submits a task ID, approved plan
   digest and resource request with `submit_cell_task`.
2. The controller authenticates the submitter and records the request
   in PostgreSQL. The agent can disconnect. A separate `task-worker`
   claims the task, journals its intent and requests a new Cell.
3. The controller selects a host and sends commands over its authenticated
   worker link. The host uses the guest serial console for commands and
   Firecracker vsock for file transfers. These channels work on an
   offline Cell without an IP address accessible to the coding agent.
4. The executor runs the reviewed steps, reports progress, collects
   results and requests deletion. The agent calls `cell_task_status`
   with the saved ID to read the result and cleanup status. A disconnect
   never authorizes resubmission under a new ID.

An approved service plan also offers a single `fetch_task_service` read.
The submitter supplies the task ID alone. The controller finds the exact
private Cell, boot and approved port. The host reads the service root
inside the private network namespace. A requesting agent receives at most
4 KiB of untrusted text. This capability is absent from the standing
offline plan. See the [MCP guide](site/content/docs/agents/mcp.mdx).

## Operator interface

Run these with a provisioned operator identity, not a general-purpose web client.

```sh
cells-ctl overview | jq
cells-ctl hosts | jq '.[] | {host, site, accepting, available, transport}'
cells-ctl events 0
cells-ctl demo --image ubuntu
```

The Mac uses ~/.config/bitop-cells/link/{enabled,v2,endpoint,ca.der,cert.der,key.der,server.der}.
The enabled marker selects the controller with no automatic SSH fallback.
The v2 marker adds a random 128-bit request key for mutations. For unattended
calls persist a fresh lowercase 32-hex ID **before** sending the command:

```sh
# Use a unique name and persist the request ID in your job record.
cells-ctl request "$request_id" run "$name" --ttl 300 --pool coders --arch amd64
cells-ctl operation "$request_id"
cells-ctl list
```

Region, zone, pool, architecture and trust are exact operator-declared host
attributes. They filter create/run before capacity ranking, including when
using --host. They are not hardware attestation, proof of residency, or a
multi-tenant access policy. Use only trusted hosts. A remote site needs an
authenticated private route and its own approved pins and inventory entry.
Do not expose the relay publicly.

## Reading state and recovering requests

- Overview v2 includes authority, hosts, cells, inventory_error, recent
  operations and last_seq. When inventory is incomplete, cells is null, not
  an empty fleet. Host-specific list is useful for diagnosis, not proof
  that other hosts have no allocations. Observations are not atomic.
- `events AFTER_SEQ` returns up to 100 operation records in ascending
  sequence order. Sequences may have gaps. The records change in place,
  not an append-only feed of transitions. Refresh outstanding IDs via
  `operation ID`; do not rely on the cursor alone for concurrent commits.
- The ledger records intent before dispatch and keeps metadata only, not
  commands, credentials, guest output or request bodies. Duplicate IDs are
  rejected even if the arguments differ. An ok result acknowledges the
  operation, not necessarily a successful guest exit. Check exit_code.
- A dispatched or unconfirmed record may indicate a rejected command, a lost
  reply, or partial completion. Do not retry with a new ID until reconciled.
  Check placement and poll the owning host. A refresh from a complete host
  inventory reconciles reservations; disappearance from a disconnected host
  is not deletion. This is not distributed exactly-once execution.
- Use ID@generation for conditional operations such as stop and delete.
  Bare IDs remain compatible and are **not fenced**. Starting a stopped
  Cell increments its generation, not its expiry. The host checks bounds
  under its local lifecycle lock. Named snapshots survive Cell deletion.
- The controller uses a database session lock for writer exclusion and a
  separate placement lock. It checks its writer connection on operator
  requests and exits on detected loss. One replica, Recreate deployment.
  No fallback database or cross-cluster leader election. An in-flight
  dispatch remains uncertain across a transport or database failure.

## Cryptography and enrollment

The operator transport, outbound-only host gateway and [REST API](API.md)
use separate listeners. The host ingress cannot dispatch operator commands.
The framed control protocol requires TLS 1.3, ALPN bitop-cells/1, mutual
CA validation, exact leaf pins and X25519MLKEM768 as the only key agreement.
No sessions resumed, no early data. Clients require controller.cells.internal.
The controller derives roles from certificate pins, not names in JSON.
The operator can manage the entire fleet. Never put this key in a browser.
The controller also requires hybrid TLS and verifies the CNPG CA and service
name on its database connections. This does not describe all replication,
Kubernetes, storage or other network traffic.

Ed25519 certificate authentication remains classical. Release manifests
require **both** Ed25519 and ML-DSA-65 signatures over the platform, source
revisions, binary hashes and image digest. Verify before installation against
separately pinned public keys. This is not automatic admission enforcement,
a FIPS certification or quantum protection for plaintext disks. Logical
backup drills use hybrid age encryption and isolated PostgreSQL restore.

For [enrollment and renewal](ENROLLMENT.md), the offline issuer prepares
a finite calendar of overlapping, pre-signed leaves. Peers activate them
automatically on new connections. Keep the signer off-cluster and replace
the calendar and CA before the planned horizon. No public registration,
automatic CA renewal or rollback to revoked keys.

## Local console boundary

The [console](https://github.com/bitop-cells/cells-web#readme) has separate
loopback modes. The viewer on 127.0.0.1:7840 has no lifecycle routes.
Management on 127.0.0.1:7841 requires a named human [manager](API.md),
an interactive terminal and one paired tab. The server owns the API
credential. Only the controller decides the actor, role and quota from
the pinned certificate. The console accepts a fixed set of lifecycle
requests and provides no shell access.

Keep both modes private to a trusted workstation. Never expose either
through a tunnel or reverse proxy. Provisioning a manager requires the
updated controller and a planned issuer and roster rollout. Building the
console alone grants no additional access.
