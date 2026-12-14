# Managed compute pilot

One operator Mac, four Linux hosts and a Talos controller with PostgreSQL 18.
The [private controller](CONTROL-PLANE.md) uses persistent outbound hybrid
TLS sessions. The older standalone mode runs the same placement library
inside cells-ctl and uses SSH. Do not combine writers. Each agent has a
private Unix socket, durable records and its own expiry loop. The lifecycle
simulator is not used for real placements.

## Quickstart

Install [the agent](https://github.com/bitop-cells/cells-agent) on each host
and the [CLI](https://github.com/bitop-cells/cells-cli) locally. Provision
the private link and enroll the host pins before allowing work. This
installation uses three AMD64 coders and one ARM64 Spark. Never add a host just because it has an SSH alias.

```sh
cells-ctl hosts | jq
cells-ctl demo --image ubuntu          # boot, write, restart, verify, delete
cells-ctl demo --image ubuntu --shell  # temporary prompt; exit deletes
cells-ctl image list
```

With controller mode enabled, plain demo and unnamed create also use the managed
fleet. The old single-slot limits below only concern standalone SSH mode.

The Ubuntu image uses Ubuntu Base 24.04.5 for the selected architecture. Preparation checks
the signed Ubuntu SHA256SUMS and pinned archive. The guest unpacks from a
read-only drive into the Cell's own ext4 disk, then runs commands in a chroot
inside the VM. No guest systemd. The default has no external network.
BusyBox uses an ephemeral initramfs and persistent /work. The demo and shell
prompts issue short independent commands. Use `cells-ctl terminal ID` for a
real PTY. See [development](DEVELOPMENT.md) for opt-in package egress,
transfers, exports, custom images and templates. No secrets or untrusted workloads.

## Reading Hosts and Pools

The sidebar groups hosts by region, then shows the zone and pool together.
In `homelab`, the `lan / coders` group contains three AMD64 workers.
`lan / spark` contains one ARM64 worker. The operator assigns each enrolled
host its region, zone, pool, architecture and trust level in the controller
inventory. The Pools page adds up available capacity across accepting hosts.
Each Cell must fit on one host. Two hosts with 1 vCPU free each cannot
accept a single 2 vCPU Cell.

For an ordinary launch the controller starts with private AMD64 hosts,
applies any requested placement filters, then checks admission and capacity.
It prefers the host with the most free vCPU, then free memory, then free
scratch space. Configured host order breaks a final tie. The controller
records the assignment so later commands reach the same host. Draining a
host prevents new placements and leaves its existing Cells in place.
An offline console shows the last snapshot until it reconnects.

## ARM64 placement

Unqualified creates, runs, clones and project previews use AMD64. A host
pin or pool name alone does not opt in to ARM64. In the admin console
look under Hosts for `bitop-spark`. Use the CLI or the [API](API.md)
to select the architecture explicitly.

```sh
id=$(cells-ctl --json run arm-check --arch arm64 --pool spark --network none --image ubuntu --class micro --ttl 120 | jq -er .id)
cells-ctl exec "$id" 'uname -m && ls /sys/class/net'
cells-ctl delete "$id"
```

Use `--arch arm64` on clones as well. Spark runs network-disabled guests.
The optional signed Spark profile allows 8 vCPU and 24 GiB across its VMs.
The host hardware row reports online CPUs, Linux usable RAM and primary
NVMe capacity. Only the Cells allocation is schedulable. Admission reserves
16 GiB plus the running VM commitments against available host memory.
The 48 GiB dedicated
filesystem had 45 GiB available for guests when empty after formatting
and the log reserve. The runtime reserves the full space for each disk,
clone and snapshot before publication. Serial output is capped at 8 MiB
per boot. If exhausted, exec and clean stop can fail. Inspect state and
verify deletion before reusing capacity. GPU devices stay outside Cells.

## Sizing and storage

```sh
cell=$(cells-ctl run dev-01 --cpu 2 --memory 4Gi --disk 20Gi --image ubuntu --ttl 3600)
id=$(printf '%s' "$cell" | jq -er .id)
owner=$(printf '%s' "$cell" | jq -er .host)
cells-ctl exec "$id" 'echo hello > greeting'
cells-ctl stats "$id"
cells-ctl stop "$id"
cells-ctl snapshot "$id" baseline
cells-ctl start "$id"
cells-ctl shell "$id"                 # exit leaves a named Cell running
cells-ctl delete "$id"                # destructive; baseline survives
copy=$(cells-ctl --host "$owner" clone baseline dev-02 | jq -er .id)
cells-ctl start "$copy"
cells-ctl exec "$copy" 'cat greeting'
cells-ctl delete "$copy"
cells-ctl --host "$owner" snapshot delete baseline
```

Named create reserves disk and leaves the Cell stopped; run also boots it.
Lease seconds start at creation (15–86400, default 3600). Stop does not pause
the deadline. A stopped snapshot copies the disk independently and excludes memory. It consumes disk budget until explicitly deleted. Clones
start stopped on the same host with a new ID and a fresh lease of the original
duration. No named detachable volumes, cross-host migration or live snapshots.

| Class | vCPU | RAM MiB | Disk GiB |
| --- | ---: | ---: | ---: |
| nano | 1 | 512 | 1 |
| micro (default) | 1 | 1024 | 4 |
| small | 1 | 2048 | 8 |
| medium | 2 | 4096 | 20 |
| large | 2 | 5120 | 32 |

Use --class or override specific dimensions. The default managed budget
is 2 vCPU, 6144 MiB including 256 MiB overhead per running Cell, and 48 GiB
logical disks. Explicit CPU and memory ceilings, no planned overcommit.
The AMD64 hosts account for logical disk sizes on shared storage. Legacy unnamed demo/create use
a separate slot, outside this accounting; do not use them to bypass drain.

## Private guest HTTP on AMD64

```sh
id=$(cells-ctl run web-test --network private --class nano | jq -er .id)
cells-ctl exec "$id" 'mkdir /www; echo hello >/www/index.html; httpd -h /www -p 8080'
cells-ctl fetch "$id" 8080 | jq -r .body
# Optional operator commands, each with a 60-second ceiling
# cells-ctl forward "$id" 8080 3
# cells-ctl preview-app "$id" 8080
cells-ctl delete "$id"
```

Use `forward` for 1–8 authenticated loopback reads of `GET /`. Keep the
token out of logs. Use `preview-app` only for reviewed, self-contained
HTML. It runs inline scripts in an offline browser. Both require a running
private Cell and the v2 controller. The [networking guide](site/content/docs/networking.mdx)
covers prerequisites and limits.

Default network is none. Private adds a point-to-point TAP in a new systemd
network namespace per VM. Each independent link uses 192.0.2.1/30 on the
host side and 192.0.2.2 on the guest. No default route, LAN, DNS, NAT,
inter-Cell connectivity or public listener. Fetch is a bounded HTTP GET of /
to a chosen guest port, not an arbitrary proxy.

## Operations and recovery

Use `cells-ctl host drain ALIAS` to reject managed starts and placements;
existing workloads are not evicted. Use `cells-ctl host resume ALIAS` after
maintenance. The controller ranks live eligible hosts by available CPU, RAM
and disk, breaking ties by configured order. A PostgreSQL advisory lock serializes placement;
this is not a distributed scheduler. An unavailable host is not a candidate.
On uncertain dispatch or cleanup, inspect `cells-ctl list` (or pin --host
for one reachable host); do not force replacement. A boot failure may leave
a stopped allocation. Never remove placement records to claim capacity.
Append @GENERATION to the immutable ID to reject stale commands after a
restart, e.g. `cells-ctl stop "$id@1"`. Bare IDs do not check generation.
Use `cells-ctl overview` and `cells-ctl operation REQUEST_ID` to reconcile.

## Kubernetes boundary

Talos runs the controller, PostgreSQL, executor and web services. The private TCP relay
does not terminate TLS. Host services, Firecracker, writable storage and
lease enforcement stay on the four Linux workers. See [control plane](CONTROL-PLANE.md).
