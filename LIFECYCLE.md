# Stop preserves a Cell. Delete reclaims it.

A Cell has a stable ID and an allocation generation. Stop, start and delete
require both. The name is a label, never a destructive selector. Restarting
a stopped Cell increments its generation, fencing delayed commands.

| Operation | CPU and RAM | Writable root and scratch | Can restart? |
| --- | --- | --- | --- |
| Stop | Released after stop | Kept and charged | Yes, if capacity is available before expiry |
| Start | Readmit on the same host | Reuse the existing allocation | Same lease deadline |
| Delete or lease expiry | Hold remaining reservations during cleanup | Remove Cell-owned data | No |
| Verified deleted | Zero | Zero | No; a new request needs a new key |

## When can the controller report success?

1. Record deletion intent and revoke access. Reject new work and renewals.
2. Terminate the guest and its processes. Remove Cell-specific networking,
   mounts, temporary credentials, writable disks and disposable caches.
3. Check for leftovers by immutable allocation identity. A host outage,
   partial cleanup or unknown resource means **deleting**, not **deleted**.
   Do not reuse the outstanding allocation.
4. Once absence is verified, release reservations exactly once and retain
   only the control record needed for audit and safe retries. Do not take
   an implicit final snapshot. A failed or repeated call must not credit the
   host twice or affect a replacement Cell.

The guarantee covers resources owned exclusively by the Cell. Shared base
images, explicitly exported reports, and future independently retained volumes
or named snapshots have their own lifecycle. Deleting a clone releases its
private writes and references; it must not destroy blocks used by another
clone. Returning a 20 GiB thin disk reservation is not the same as freeing
20 GiB of physical blocks. Report the two quantities separately.

## Current evidence

Stage 1 models the VM, network, access grant and two disks as SQLite rows.
The simulator intentionally keeps the request and Cell record for replay.
Expiry runs on the next command, not on a timer. Tests cover restart, slot
contention, stale generations, duplicate delete, orphaned objects and offline
hosts. They do not demonstrate cleanup on a real hypervisor.

Before enabling a real provider, interrupt deletion at every step, restart
both sides, and check actual processes, interfaces, mounts, files and open
file descriptors. A lost heartbeat alone must never free capacity.

The [standalone runtime](https://github.com/bitop-cells/cells-runtime) has a
separate real-host smoke test. It checks a private ext4 disk across restart,
deletion of the running guest, disappearance of the process, systemd unit,
cgroup and slot, and rejection of the wrong ID. This version uses one slot,
a full random ID and a local lock, not controller generations. Only /work
persists; the root is an initramfs. The per-boot safety stop is **not**
automatic lease cleanup. Explicit delete or the demo's cleanup is required.

## Related product

[Boat's CLI](https://docs.boat.dev/cli-reference) distinguishes resumable
sandboxes from permanent deletion and preserves snapshot data still in use.
Its normal TTL stops a sandbox. For Cells the lease is a hard lifetime:
expiration requests deletion, even when the Cell was previously stopped.
