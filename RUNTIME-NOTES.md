# Runtime notes: supervising a Cell

The current pilot deliberately uses one transient systemd unit per running
microVM. Calling the CLI again discovers the slot from disk and inspects the
unit. This lets the CLI exit while the guest continues to run. It is not yet
a durable distributed runner.

## Ideas from HashiCorp Nomad

Reviewed [hashicorp/nomad, main at d7d6b9c](https://github.com/hashicorp/nomad/tree/d7d6b9c2844222284be750cc647d8c363498c5b4).
These are design references only. Nomad is not a dependency and no Nomad code
is vendored. Consult the upstream [license](https://github.com/hashicorp/nomad/blob/d7d6b9c2844222284be750cc647d8c363498c5b4/LICENSE)
before considering any code reuse.

- [Driver capabilities and operations](https://github.com/hashicorp/nomad/blob/d7d6b9c2844222284be750cc647d8c363498c5b4/plugins/drivers/driver.go#L50-L68):
  report actual health separately from advertised capabilities. A binary on
  disk does not prove KVM access or that a guest can boot. Keep stop and
  destroy separate operations.
- [Versioned recovery handle](https://github.com/hashicorp/nomad/blob/d7d6b9c2844222284be750cc647d8c363498c5b4/plugins/drivers/task_handle.go#L13-L35):
  persist provider version, allocation generation, unit invocation ID and disk
  identity. On restart, reconcile those against observed resources before
  accepting work. Never treat a PID alone as ownership.
- [Allocation runner](https://github.com/hashicorp/nomad/blob/d7d6b9c2844222284be750cc647d8c363498c5b4/client/allocrunner/alloc_runner.go#L1205-L1285):
  shutting down a supervisor is distinct from terminating the workload.
  Serialize conflicting transitions. A duplicate delete should join the
  existing operation rather than launch another cleanup.
- [Garbage collection](https://github.com/hashicorp/nomad/blob/d7d6b9c2844222284be750cc647d8c363498c5b4/client/gc.go#L216-L240):
  use an explicit retry queue for incomplete cleanup. Unlike deferred history
  pruning, reclamation of Cell-owned disks is part of a successful delete.

## Next compute-only experiment

Record a versioned local handle and durable deletion intent. Interrupt the
supervisor between each teardown step, restart it, and verify no double boot,
no damage to another generation and no writable artifacts left behind.
Keep the experiment on one host before adding a fleet scheduler.
