# Managed compute pilot

One operator Mac, three Linux hosts. No Kubernetes resources required.
The [private controller](CONTROL-PLANE.md) uses persistent outbound hybrid
TLS sessions. The older standalone mode runs the same placement library
inside cells-ctl and uses SSH. Do not combine writers. Each agent has a
private Unix socket, durable records and its own expiry loop. The lifecycle
simulator is not used for real placements.

## Quickstart

Install [the agent](https://github.com/bitop-cells/cells-agent) on each host
and the [CLI](https://github.com/bitop-cells/cells-cli) locally. Set
`~/.config/bitop-cells/fleet` to one verified SSH alias per line. This
installation uses bitop-coder-03-lan, bitop-coder-02-lan and bitop-coder-01-lan,
in that order. Never add a host just because it has an SSH alias.

```sh
cells-ctl hosts | jq
cells-ctl demo --image ubuntu          # boot, write, restart, verify, delete
cells-ctl demo --image ubuntu --shell  # temporary prompt; exit deletes
cells-ctl image list
```

With controller mode enabled, plain demo and unnamed create also use the managed
fleet. The old single-slot limits below only concern standalone SSH mode.

The image is Ubuntu Base 24.04.5 amd64, not a full cloud VM. Preparation checks
the signed Ubuntu SHA256SUMS and pinned archive. The guest unpacks from a
read-only drive into the Cell's own ext4 disk, then runs commands in a chroot
inside the VM. No guest systemd, package downloads, or external network.
BusyBox uses an ephemeral initramfs and persistent /work. Both prompts issue
separate short shell commands, not a PTY. No secrets or untrusted workloads.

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
the deadline. A stopped snapshot is an independent sparse disk copy, not a
memory checkpoint. It consumes disk budget until explicitly deleted. Clones
start stopped on the same host with a new ID and a fresh lease of the original
duration. No named detachable volumes, cross-host migration or live snapshots.

| Class | vCPU | RAM MiB | Disk GiB |
| --- | ---: | ---: | ---: |
| nano | 1 | 512 | 1 |
| micro (default) | 1 | 1024 | 4 |
| small | 1 | 2048 | 8 |
| medium | 2 | 4096 | 20 |
| large | 2 | 5120 | 32 |

Use --class or override specific dimensions. Per host the managed budget
is 2 vCPU, 6144 MiB including 256 MiB overhead per running Cell, and 48 GiB
logical disks. Explicit CPU and memory ceilings, no planned overcommit.
Disk accounting is not a filesystem quota. Legacy unnamed demo/create use
a separate slot, outside this accounting; do not use them to bypass drain.

## Private guest HTTP

```sh
id=$(cells-ctl run web-test --network private --class nano | jq -er .id)
cells-ctl exec "$id" 'mkdir /www; echo hello >/www/index.html; httpd -h /www -p 8080'
cells-ctl fetch "$id" 8080 | jq -r .body
cells-ctl delete "$id"
```

Default network is none. Private adds a point-to-point TAP in a new systemd
network namespace per VM. Each independent link uses 192.0.2.1/30 on the
host side and 192.0.2.2 on the guest. No default route, LAN, DNS, NAT,
inter-Cell connectivity or public listener. Fetch is a bounded HTTP GET of /
to a chosen guest port, not an arbitrary proxy.

## Operations and recovery

Use `cells-ctl host drain ALIAS` to reject managed starts and placements;
existing workloads are not evicted. Use `cells-ctl host resume ALIAS` after
maintenance. The controller ranks live eligible hosts by available CPU, RAM
and disk, breaking ties by configured order. A local lock serializes placement;
this is not a distributed scheduler. An unavailable host is not a candidate.
On uncertain dispatch or cleanup, inspect `cells-ctl list` (or pin --host
for one reachable host); do not force replacement. A boot failure may leave
a stopped allocation. Never remove placement records to claim capacity.
Generation is informational today; the ID is checked on every operation but
the protocol does not yet fence a stale caller within a generation.

## Kubernetes boundary (proposed, not deployed)

1. The private pilot already uses outbound, mutually authenticated host
   sessions. Add durable operation IDs, generation fencing and recovery
   after lost acknowledgements before cluster cutover.
2. Put the controller Deployment, internal ClusterIP and a backed-up CNPG
   PostgreSQL database on Talos. Use a dedicated namespace, restricted pods,
   deny-by-default networking, scoped OpenBao secrets and a dedicated Flux
   child. No host SSH keys, KVM devices, privileged pods or host mounts.
3. Keep systemd agents, Firecracker, guest disks and TAPs on Linux hosts.
   Test partitions, controller restarts, database recovery and capacity
   reconciliation before switching authority. A controller outage must never
   extend a lease. Do not run two independent writers during cutover.
