# Verifying Cells changes

Start with the behavior someone should observe. Reproduce a failure locally,
make the smallest change that fixes it, then run the same check again.
The [discussion of verification](https://www.youtube.com/watch?v=7_kbBlaCQ9k&t=1944s)
and [Lauren Tan's checklist](https://x.com/poteto/status/2130046873268334977)
inform this approach. Put repeated corrections into shared types, lint checks
or executable examples. Keep the short project guides for context that needs judgment.

## Self-hosted installation and walkthrough

On December 15, anonymous HTTPS checkouts reproduced all seven code
commits in the first [source lock](sources.lock). The controller, operator
CLI, worker link, compute launcher and personal portal built from those
checkouts on macOS. The public build workflows no longer need sibling
deploy keys.

The [installation](site/content/docs/operators/installation.mdx) and
[registration](site/content/docs/operators/hosts.mdx) examples passed
these isolated checks.

- Ubuntu 24.04 with systemd 255 parsed the three unit templates. A
  separate unprivileged container generated a worker key and accepted
  only the matching four-file bundle after offline signing. A wrong
  digest and a second activation were refused.
- A disposable PostgreSQL 18 primary used a database owner without
  superuser privileges. The example account and site maps, local
  schedule, hybrid TLS worker link and operator profile returned
  `worker-east` with the expected site and capacity.
- The demo agent discovered 24 tools. The console showed its one used
  slot after a signed test OIDC login. A new client read the saved
  marker, deleted the Cell and verified assignment and quota release.
  This exercise simulated the worker's VM operations. It did not
  install the systemd units on a physical KVM host.
- Chromium rendered all 18 pages in the documentation site
  at 320, 768 and 1440 pixels, checked keyboard search and followed
  the installation links. The website passed six widths and reduced
  motion. The five steps played through at normal speed at 390 and
  1440 pixels, including the blocked service attempt, private replies,
  file transfer and two cleanup receipts.

## Expanded self-hosted manual

The December 15 export includes 26 guides and a landing page. Chromium
checked all 27 routes at 320, 768 and 1440 pixels, including keyboard
search, language tabs, numbered steps, four screenshot zoom controls,
gallery navigation, copying a page and opening the plain text index.
`site/check` verifies each code block against the MDX source and both
spellings of the index and full manual. See [the export guide](site/content/docs/reference/agent-docs.mdx).

The [CLI](site/content/docs/reference/cli.mdx) and [private API](site/content/docs/reference/api.mdx)
examples ran against a disposable signed controller, a real worker link
and a simulated VM supervisor. A previous worker link and one assignment
survived an upgrade, a rollback and a second upgrade. The original lease,
reservation and operation history stayed intact. A separate database
restored the encrypted PG18 dump with the [backup guide](site/content/docs/operators/backup.mdx)
and a non-superuser owner. Assignment, ownership, operation and activity
rows matched. This drill used an isolated database on the same machine.

## Capacity and durability RC56–RC61

On December 15 all remaining Capacity and durability engineering checks
passed locally on macOS (Rust 1.98.1) with native PostgreSQL 18.6 and no
Docker dependency. Optional features remain off in standard builds.

- **Container Cells (RC36, containerd).** Real ARM64 diskless Linux lab
  booted `containerd 2.3.8`, `runc 1.6.0`, `cells-containerd` and
  `cells-guest` (`UID 65534`, zero capabilities, seccomp, loopback-only,
  read-only rootfs, 1 GiB preallocated ext4 `/work` reaching `ENOSPC` at
  1,003,892,736 usable bytes). Full crash recovery passed across 13
  interruption checkpoints. Signed `cells-controller --features containers`,
  native PostgreSQL 18.6, hybrid TLS 1.3 (`X25519MLKEM768`) worker links
  and `cells-mcp --features containers` verified preview, launch, exec,
  file transfer, PTY terminal, stop/start generation increment, stale
  generation refusal, worker and controller restarts, fresh-client
  reconnect and zero-leak deletion (0 containers, tasks, mounts, loops,
  cgroups or journal charges). Mixed provider tests (`tests/providers`)
  verified all four provider pairs across one and two workers.
- **Policy-bounded lease renewal (RC56).** `cells-core`, `cells-controller`
  and `cells-mcp` passed default and `--features renewal` unit, Clippy and
  live PostgreSQL 18.6 `isolated_postgres_quota_recovery` checks covering
  bounded steps, hard ceiling, worker ack verification, blocked ambiguous
  replies without replay, and stop/delete/revocation precedence.
- **Suspend and wake idle environments (RC57).** `cells-core`,
  `cells-controller` and `cells-mcp` passed default and `--features suspend`
  unit, Clippy and live PostgreSQL 18.6 tests verifying compute release,
  trigger-enforced storage charge retention, immutable expiry, wake
  generation increment and stale/expired/revoked refusal.
- **Offsite encrypted backup restore (RC58).**
  `cells-controller/deploy/offsite_restore_drill.py` passed 13/13
  self-tests and a live synthetic PostgreSQL 18.6 drill (AES-256-GCM +
  Ed25519 signed manifest, isolated offsite store separate from recovery
  keys, source cluster destroyed before verification, all 5 negative
  tamper/wrong-key/replay checks refused fail-closed, exact row/schema/
  trigger parity restored into a non-superuser `cells` database).
- **Operator alerts (RC59) & GPU/provider placement (RC61).** `cells-core`
  (`--features alerts,gpu-eval`) and `cells-controller` (`--features alerts`)
  passed unit, Clippy and live PostgreSQL 18.6 checks covering
  deduplicated firing/acknowledged/resolved alert lifecycles, admin-only
  authorization, discrete 1:1 GPU accounting, fail-closed capability
  verification, GPU-pool protection and local-before-remote ranking.
- **Recovery under sustained load (RC60).**
  `cargo test --release --test sustained_load` in `cells-controller`
  passed all 3 multi-threaded suites (2,124 combined operations, 16
  injected faults, 5 mid-burst controller restarts, 54 invariant checks,
  0 capacity drift, 0 leaked slots, 0.89 s on macOS / 0.60 s on Linux).

## Multi-Cell applications RC54

On December 15 the [three-Cell example](site/content/docs/agents/project-app.mdx)
ran twice with a disposable signed controller, PostgreSQL 18 ledger,
the standard 24-tool launcher and an existing project runner. No
per-application operator action was needed.

1. In `cells-mcp` run `./sdk/check`. The installed wheel tests covered
   interrupted writes, strict receipt validation, mismatched samples,
   changed grants and cleanup with incomplete evidence. Both Python
   versions, the packaged Node client and the TypeScript consumer passed.
2. Follow the sample guide to build the two offline archives. Two builds
   produced identical bytes. The Ubuntu Base 24.04.5 AMD64 test received
   the archives through binary uploads. The database ran as UID 65534.
   A separate slow-start check verified that the application role could
   read the sample but could not delete it or use the local bootstrap
   role over TCP.
3. In `cells-web` follow the `project-app` prerequisites in its README.
   Set `CELLS_APP_BUNDLE`, `CELLS_TEST_APP_REGISTRY` and
   `CELLS_TEST_APP_UBUNTU`, then run `./check project-app`. The worker
   simulated capacity, placement and VM identities. Three network-disabled
   containers ran the AMD64 workloads under emulation. Native ARM64
   helpers ran guest DNS and the runtime connection policy. Unix streams
   carried the protocol in place of vsock.
4. Before authorization, connectivity failed. With both rules active,
   a changed PostgreSQL row reached the frontend through the API. Direct
   database traffic from the frontend, reverse access and a wrong port
   with a real listener failed. A fresh client saw the same grant.
   Withdrawal closed an established SQL session. A relay dropped one
   successful launch, membership, connection and disconnection response
   apiece. Inspection recovered each without another mutation. The
   project was retired and all three assignments and charges cleared.
   The standard `./check stack` regression passed separately.

The optional AMD64 worker profile keeps the existing host reserves.
Linux builds and unit tests covered effective cgroup limits and capacity.
Ubuntu systemd 255 parsed the slice and service drop-in. Through the
real supervisor socket, a missing slice blocked new work, stale deletion
failed and current-generation deletion and expiry removed stopped disks.
This last test simulated the absence of VM units. A live systemd slice
and three simultaneous Firecracker guests remain unverified.

## Recurring checks RC53

The optional [schedule API](API.md#recurring-checks) ran in a disposable
installation on December 15. The signed fixture uses an isolated ARM64
Ubuntu 24.04 Firecracker guest. Run `./check schedules` in cells-web
with the same environment and matching lifecycle fixture as RC52.

- The PostgreSQL tests raced two admissions for the same occurrence.
  Only one succeeded. They exercised cancelled work, missed windows,
  stale assignments, a rolled-back admission, restart with an outstanding
  command, and retention of the original launch charge.
- The runner saved a start key. A relay dropped the encrypted response.
  The launcher recovered the plan and key by reading the receipt.
  After all submitting clients exited, the controller continued
  independently. The fixture observed the ledger directly. Three checks
  returned 0, 7 and 0 across a controller restart.
- Another series retained its first outcome through cancellation and
  restart. A damaged response after an actual guest write led to an
  unconfirmed check. The test deliberately rolled back its first
  settlement transaction. The second write recorded the result without
  executing the command again. No later check ran in that series.
- Withdrawing the approval while the controller ran blocked the next
  check. A stopped guest blocked another series. The guest recorded
  five admitted commands across the trial. The test checked its boot
  ID, marker and uptime against the worker's calls, the runner's event
  history and the PostgreSQL receipts. No command text or test output
  appeared in the schedule journals, operations, activity or receipts.
- One launch used one quota slot and its original 300-second lease.
  The runner verified removal of the disk and unit, then read the last
  receipt after restart. The fixture checked empty supervisor inventory,
  zero active ownership and no remaining approval.

This verifies the bounded lab controller. The operator must still
approve the command and exact target. It confers no recurring access
to production, secret checks or a new Cell after expiry.

## Runner event delivery RC52

The disposable check uses the [private page contract](API.md#runner-event-delivery).
Start with matching source checkouts, PostgreSQL, the hybrid TLS test
client and a fresh isolated ARM64 lifecycle fixture. Follow the
[SDK setup](#python-and-typescript-sdks-rc51). Run `./check events` in
`cells-web` with that fixture selected by `CELLS_TEST_FIRECRACKER`.

- The PostgreSQL test reverses sequence allocation and commit order,
  rolls back an indexed change and removes a checkpoint. It also
  retires an enrollment before the original command finishes. A new
  enrollment cannot adopt pending allocation charges or a late result.
- The installed clients passed 23 Python and 21 Node tests. Both check
  event schema compatibility, page order when timestamps regress,
  corrupt replies, idle waits and explicit resumption. The SDK guide
  examples passed a separate scripted checkpoint from Python to Node.
- The signed stack compared the projected rows to the original activity
  log for three runners across two members. It covered refusal, file
  transfers, lost pages in both directions and an offline worker. Reads
  left the operations, assignments, ownership and worker calls unchanged.
- Python and Node alternated through 20 transitions on one real isolated
  ARM64 Cell. The marker and lease survived a controller restart and
  a guest restart. The second boot had a new boot ID. The last page
  remained available after verified removal, release of quota and a
  second controller restart.
  Withdrawal blocked a connected reader and a new feed started empty.

This is bounded pull delivery. The caller owns its checkpoint. A
database rollback, retention cleanup or live deployment was outside this
check. Placement inspection used simulated capacity.

## Python and TypeScript SDKs RC51

On December 15 the [local SDK packages](site/content/docs/agents/sdk.mdx)
passed the package tests and the signed disposable stack in both
directions. The packages use an ordinary multi-Cell `cells-mcp` binary
built with `sandbox`. No new runner, transport or production API is required.

- Run `./sdk/check` in cells-mcp after installing the compiler with
  `npm ci --prefix sdk/tooling --ignore-scripts`. The temporary wheel
  install needs pip, setuptools and wheel. With mypy 1.18.2,
  `SDK_MYPY=1 ./sdk/check` also checks the Python 3.9 type surface.
  Python 3.9 and 3.12 passed 14 tests each. Node 22 passed 13 tests
  and TypeScript 6.0.3 compiled a strict consumer against the package.
  The stdio peer exercises partial frames, duplicate fields, child exit,
  interrupted writes, lease expiry in the queue and conflicting receipts.
- Both guide examples and their read-only recovery snippets ran against
  a local test peer using the installed packages. The call log showed
  one launch per run. An existing ID record blocked a second invocation.
- For the separate guest check, use the signed PostgreSQL stack with
  hybrid curl and the isolated ARM64 `--with-lifecycle` lab. Run
  `CELLS_TEST_FIRECRACKER=/absolute/path/to/lab ./check sdk` in cells-web.
  Each SDK used its source entry point and started its own launcher.
  Both received a positive AMD64 preview on simulated inventory without
  adding an operation. The controller then used an ARM64 test site.
- Four offline Ubuntu Cells booted in turn under one quota slot. In
  two cases a local relay withheld a successful launch reply. The other
  language recovered the exact Cell through the original key and a
  fresh journal. Each of those two cases verified ARM64, loopback-only
  networking, a UTF-8 file and its digest, a nonzero guest exit, a
  controller restart and a guest restart with the original lease.
  A stale generation was refused and its marker was absent.
- Both other launches returned directly. All four cases checked the
  ID, initial 300-second lease, resources, isolation from another
  runner, quota denial and one successful run. Each required confirmed
  disk and unit removal, empty supervisor inventory, no assignments
  and no outstanding reservation.

Placement inventory was simulated. The guest commands, transfers and
six boots used nested Firecracker on ARM64. The dropped replies were
between the launcher and SDK. The test establishes no recovery guarantee
for a missing worker acknowledgement. Packages are available from the
checkout. No registry release or live fleet change was part of this check.

## Agent handoff RC50

On December 15 the signed disposable stack transferred command access
between two independent mTLS agents. The first began a background job
in a real, isolated ARM64 Firecracker guest. The second accepted an
explicit offer and recovered the acceptance after a lost reply and a
controller restart. A fresh challenge matched the job's earlier
commitment. Its heartbeat advanced with the same process ID, start
time and boot ID. The Cell retained its generation, expiry, assignment
and single charge to the original runner.

Use `./check handoff` in cells-web with the ordinary isolated
`--with-lifecycle` fixture, hybrid client and disposable PostgreSQL
image. The placement report is simulated. The signed stack exercises
the actual controller, worker link, two stdio launchers and nested
guest. It does not certify independent OS accounts, adversarial guest
containment or production delegation.

- The sender and recipient had separate certificates and journals.
  Neither could reach ordinary runner tools. A pending command excluded
  an offer. An offer expired during acceptance and the sender cancelled
  it. A successful acceptance then fenced new sender commands.
- Delayed queue admission proved one command was never sent. A separate
  test interrupted the launcher after the guest had executed, reopened
  the same journal and recovered the matching receipt. Reusing the key
  from a new journal caused no second execution.
- Three more Cells exercised withdrawal during the status check, after
  execution and with a damaged reply. Restart preserved withdrawal in
  each case. The first recorded no guest command. The second kept the
  command's original revision. The third remained blocked and unconfirmed.
  The runner verified unit and disk removal and returned quota.
- The isolated PostgreSQL tests raced two acceptances, rejected changed
  assignments and forced a receipt update to fail. The rolled-back
  confirmation left the command unconfirmed and blocked new agent work.
  The ordinary stack exposed neither the routes nor the launcher.

The member and original runner remain trusted. Withdrawing access
cannot recall an admitted command or terminate an existing process.
Only metadata survives in the handoff receipts. See the
[recovery instructions](site/content/docs/operators/management.mdx#withdraw-and-recover).

## Project-specific credentials RC49

The [signed reader test](https://github.com/bitop-cells/cells-web#verify-project-specific-credentials)
passed on December 15 using disposable certificates, the private
controller API and isolated PostgreSQL. The dedicated launcher exposed
one tool. The two ordinary launchers retained their 24 compute tools.

- With three simulated Cells, the reader saw only the approved member.
  It could access neither a sibling project nor the same project name
  on another runner linked to the same owner. Direct API requests to
  ordinary routes failed. The read checks left the recorded worker
  operations, assignment count, activity and reservations unchanged.
- The owner recovered an issuance receipt after discarding the reply.
  Only one of two competing withdrawals succeeded. Access remained
  withdrawn after controller restart and issuance to another leaf.
  A live deadline, project edit, retirement and recreation also denied
  existing readers. Separate database tests refused partial membership
  after one of two Cells was released.
- The offline ARM64 phase booted a real nested Firecracker guest,
  checked a private scratch marker and restarted the controller.
  The reader retained the same recorded assignment through stop and
  a second boot with a different boot ID. The marker and lease stayed
  intact. Deletion closed access before the project revision changed.
  Unit and disk removal, empty inventory, quota release and withdrawal
  of all test grants passed.

The launcher identities were independent processes under a trusted
lab account. Placement and service management used test substitutes.
This establishes API and launcher scope. It does not establish OS
isolation between clients with access to the same private files.

## Scoped secrets RC48

On December 15 the [one-use check](https://github.com/bitop-cells/cells-web#verify-a-one-use-synthetic-check)
ran on seven disposable ARM64 Firecracker Cells. The first exercised
the supervisor directly. Six more ran through the signed stack with
mutual TLS, PostgreSQL and the agent launcher. Placement and service
management used test substitutes. The guest boots, private vsock
exchange, verifier process and scratch disks were real.

- The linked member approved the first boot of a specific isolated
  Ubuntu Cell. Only its runner could request verification. The worker
  generated a 32-byte synthetic value in memory. A fixed guest process
  read the challenge from an anonymous pipe and reported its result by
  exit status. Ordinary guest commands, file access and restart failed.
- While the worker held a successful reply, a duplicate request and a
  late revocation both failed. Revocation before consumption, expiry
  and controller restart each prevented an unused approval from
  delivering anything. A delayed greeting reduced the remaining
  four-second delivery window in the supervisor tests.
- A new client recovered a lost successful reply by approval ID. An
  unexpected field in a worker reply left the attempt `unconfirmed`.
  Neither case repeated verification. Damaged ledger data returned
  HTTP 503 and an unknown approval returned 404.
- The fixture checked the stopped scratch disks and serial output
  for the synthetic marker. It also checked the signed flow's recorded
  requests, results, journals and ledger. The scans covered the raw
  marker and hexadecimal and Base64 representations. All seven Cells
  were removed. The six controller allocations released their quota.

This exercise trusts the supervisor, guest kernel and fixed verifier.
It used no live secret provider or user-supplied workload. Marker scans
cannot prove the absence of every possible encoding. Standard builds
keep the ordinary 24 compute tools and omit the check routes.

## Shared team budgets RC47

On December 15 the [signed budget tests](https://github.com/bitop-cells/cells-web#verify-shared-team-budgets)
used isolated PostgreSQL databases, disposable credentials and the
private controller API. This is an optional controller build. The
standard portal and MCP tool set are unchanged.

- Two runners belonging to different members requested the last GiB
  of team scratch concurrently. One succeeded and one received HTTP
  429. Both placement previews reported `quota_exceeded` while full.
  Neither preview inspected a worker or recorded a reservation.
  A denied request key stayed spent after capacity returned.
- With a simulated worker, unmatched placement, explicit sizes, memory
  overhead, independent teams, an ungrouped runner and approved project
  and internet profiles passed. These checks opened no guest networks.
  The losing runner could neither read the winning operation nor inspect,
  execute in, upload to or delete the Cell. Each member's workspace
  showed only their own linked runners and assignments.
- Two independent PostgreSQL sessions waited on the same accounting
  lock before either allocated an operation sequence. Only one reserved
  capacity. A failed charge rolled back the intent. A failed release
  retained it. Empty inventory preserved an unconfirmed launch and an
  outstanding deletion. Tests covered a runner pause, missing or changed
  policy, database identity, an older writer omitting the charge and a
  drained reset. Simulated late confirmations tested accounting only.
- On a RAM-only ARM64 test host, a real Firecracker guest retained its
  file and original lease through stop, controller restart and a fresh
  boot. The other runner received an empty disk only after verified
  deletion. A separate run denied an agent clone with a free individual
  slot and a full team budget. It then charged each of two successful
  clone launches exactly once. Both tests checked cleanup.

Run `./check` in `cells-controller` for the isolated database tests. In
`cells-web` run `./check budgets` with the lifecycle lab and
`./check budget-snapshots` with the snapshot lab. Placement reports
and service management are simulated. These tests exclude host
failure, recovery from an outdated backup and a live fleet rollout.

## Agent snapshots and clones RC46

On December 15, the [isolated snapshot test](https://github.com/bitop-cells/cells-web#verify-agent-snapshots-and-clones)
used the local MCP launcher, a PostgreSQL primary, the controller, an
authenticated worker link and real ARM64 Firecracker guests. The outer
test host ran in RAM with a 4 GiB filesystem. The test verified both
signatures and four base boot assets. Placement reports and a local
process supervisor stood in for a fleet scheduler and systemd.

1. A dedicated runner wrote a 294,912-byte binary file and a marker on
   scratch, and a different marker on a separate 64 MiB volume. A save
   failed while the volume was attached. After a clean stop and detach,
   the runner saved the entire 1 GiB scratch disk. A second runner for
   the same member could neither inspect the image nor launch a copy.
2. A stopped source still consumed the runner's one slot. After verified
   deletion, changing one byte of the image prevented launch. The fixture
   restored that byte, then refused the first boot of a freshly copied
   disk. It verified immediate rollback before any later reconciliation.
   A Linux unit test also expired the image between publication and boot
   and confirmed that a normal start could not revive the allocation.
3. Two consecutive clones started at generation 1 with new IDs, five-minute
   leases and the saved bytes. The first rewrote every block of the test
   file. The second still matched the original hashes and file modes.
   The volume marker appeared only after a separate attachment and restart.
4. The fixture withheld successful save, launch and deletion replies
   from the launcher. After each controller restart a fresh client recovered
   the result without repeating the write. Two later saves raced for one
   revision. Exactly one succeeded. The four stored change receipts and
   both clone records still matched the original operations after deletion.
5. The test verified three released allocations, empty inventory, removal
   of the saved image and reserved volume, and restored free space. The
   separate volume regression passed again, including real lease expiry
   and quarantine after an interrupted guest.

These tests assume a trusted guest shutdown signal and a disposable
worker. They cover a lost client reply after controller confirmation.
A lost worker acknowledgement still requires [operator reconciliation](https://github.com/bitop-cells/cells-controller#reconcile-a-snapshot-in-the-disposable-stack).
The standard installation has no agent snapshot tools. The test provides
no evidence of recovery from an outer host failure.

## Persistent volumes RC45

On December 15 the [volume fixture](https://github.com/bitop-cells/cells-web#verify-a-persistent-volume)
ran in three disposable ARM64 test hosts. Each reserved a separate
64 MiB ext4 disk. The test checked the signed base inputs before
assembling its own guest and initrd. No pilot workers were enrolled.

1. A process held a working directory on the volume. Shutdown failed
   and the disk stayed attached. After that process exited, a second
   process held scratch busy. The guest unmounted the volume, rejected
   further commands with exit code 125 and completed a later halt. The
   worker then allowed clean detachment.
2. A stopped Cell's 30-second lease expired. Reconciliation removed the
   Cell and released its clean attachment. Terminating a later running
   Firecracker process left the disk unclean. Restart, detach and
   attachment to a fresh Cell failed, including after the original
   Cell's verified deletion.
3. The authenticated [agent flow](https://github.com/bitop-cells/cells-mcp#test-a-persistent-volume)
   used two Cells and six boots. The launcher exposed 24 ordinary
   tools and three additional tools for the configured runner. Other
   runners, including one linked to the same member, could not inspect
   or change its disk. A quota refusal with the same launch name kept
   the original assignment usable.
4. The launcher lost a successful attach reply. After controller restart
   the agent recovered the exact revision, target and request ID without
   another mutation. The guest checked that `/volume` was a distinct
   drive and verified a 106,496-byte binary file by SHA-256. A restart
   retained both scratch and volume data at the original lease deadline.
   After deletion, a new Cell saw the volume contents and fresh scratch.
5. Two attachment requests raced at the same revision. Exactly one
   succeeded. Reusing an older key failed even with a new local journal.
   An inconsistent detach receipt stayed unconfirmed in PostgreSQL.
   A fresh read established the worker's state. A separate attach and
   detach returned valid acknowledgements. Both Cells released quota.

Each host checked that no Cell, running VM, derived boot configuration
or attachment remained before removing its own test disk. The full
reserved space returned. The nested guests, encrypted link, controller,
launcher and ledger ran real code. The fixture supplied placement and
tracked child processes in place of systemd. The outer hosts used RAM.
Persistence across a physical worker restart, filesystem repair,
backups and a production worker service remain unverified. Standard
deployments keep this feature disabled.

## Private dependency caching RC44

On December 15 the [cache fixture](https://github.com/bitop-cells/cells-web#verify-a-private-dependency-cache)
used three independent ARM64 Ubuntu guests in the disposable Firecracker
stack. The [experimental launcher](https://github.com/bitop-cells/cells-mcp#test-a-private-dependency-cache)
added four tools to the dedicated runner's 24. Incomplete configuration,
a task grant, another runner's approval and policy drift were refused.
Without the configuration, all four tools were absent.

1. A runner rejected incorrect bytes of the approved size. It then saved
   the 67,960-byte `wc` binary from the pinned Ubuntu Base archive in
   two chunks. The first Cell was deleted before the next launch.
2. A second runner used the same directory, scope, name, size, digest
   and approval lifetime. Its own Cell could neither restore nor remove
   the first copy. The second runner saved and removed a separate copy.
   With a shorter approval, expiry blocked new reads and writes while
   still allowing removal.
3. The original runner opened a new journal and a clean third Cell.
   A single changed byte in the cache blocked restoration. With the
   verified bytes restored, the test proxy dropped each successful PUT
   reply. Two launcher reconnects recovered the receipts. The guest
   received exactly two writes at offsets 0 and 49,152. Its SHA-256
   matched and the restored program counted three words offline.
4. An attempted overwrite failed. Editing the destination invalidated
   a previously completed restore. Removing the cached copy left the
   edited guest file intact. Each deletion returned both removal flags,
   an empty supervisor inventory and zero assignments and reservations.

Separate tests checked identity and policy changes, interrupted writes,
private file modes, the eight-file and 4 MiB limits, and expiry during
local publication. The worker link and PostgreSQL ledger were real.
Placement and systemd management were simulated. The cache is private
to a trusted launcher account. Expiry prevents reuse but does not
erase bytes or recall a previously dispatched write. The test used the
original journal for recovery. No pilot launcher enabled this feature.

## Reusable launch templates RC43

On December 15, the [template fixture](https://github.com/bitop-cells/cells-web#verify-reusable-launch-templates)
ran with a disposable PostgreSQL ledger, the controller, the encrypted
worker link and the ordinary ARM64 Ubuntu lifecycle image. The launcher
read a [versioned catalog](https://github.com/bitop-cells/cells-mcp#test-a-reusable-launch-template)
from a trusted directory. The digest covered the exact catalog bytes.
The three additional tools required both a configured catalog and a
dedicated runner. The standard multi-Cell set remained at 24 tools.

1. The runner reviewed the image, architecture, size, lease and isolated
   network. With one private ARM64 site available, the ARM64 template
   fit and the AMD64 template did not. A direct private API request
   with an explicit architecture required a dedicated service runner.
   The standard controller rejected the field. Replacing the file or supplying
   overrides failed before a reservation or launch journal entry.
2. The test transport withheld a successful launch result from the MCP
   client. The controller restarted. A second launcher with an empty
   journal recovered the only assignment using the original request ID.
   A different runner could neither see the Cell nor read its status,
   execute a command, stop it or delete it. Both launch tools refused
   duplicates, including after deletion from separate fresh journals.
3. The first Cell used one vCPU, 512 MiB of memory and 1 GiB of scratch.
   Stopping it kept the only quota slot occupied. The kernel boot ID
   changed at restart. The next boot retained
   the random file, Cell ID and original lease. Deletion freed the slot.
4. The same template with a fresh request ID created a different Cell
   with no marker file. In total the worker ran exactly two launches.
   After each deletion the supervisor was empty, the disk and unit had
   removal receipts and no assignment or active reservation remained.

The three guest boots ran under nested Firecracker. The guest checked
ARM64 and loopback-only networking. The fixture supplied capacity reports
and simulated the systemd unit manager. It exercised a lost client result
after controller success. It did not test recovery of an unconfirmed
worker launch. No pilot runner or deployment enabled templates.

## Reproducible development images RC42

On December 15, four independent runs of the
[offline image recipe](https://github.com/bitop-cells/cells-runtime/tree/main/managed/development)
produced the same compressed 1 GiB ext4 disk and the same manifest.
Each build ran without network access, checked both input archives,
populated a new filesystem and passed `e2fsck -fn`.

| Input or result | SHA-256 |
| --- | --- |
| Ubuntu 24.04.5 ARM64 archive | `a91d5a93010193712d346d761372b7c9db6dfcf093893161c64ca107f05914f2` |
| Signed worker's padded Ubuntu drive | `672643f937e6ac868f103f54a1db28da06da53ef494567d906c15cc1b60f75fc` |
| Go 1.27.4 Linux ARM64 archive | `3392582988a273a87ab5043ee1b2c9c17a2c3c00580bf9326c47a2e0aaaeac92` |
| Combined root archive | `c6dd0728065b32ad740ef3dc550d4d9b8fad56de44fa83942d706930214fecc0` |
| Compressed scratch disk, 110,406,908 bytes | `04b9f0c1640cc4f31ac5969d2289e6fb2691addabad52648d18afc49542ffd06` |
| Recipe and input manifest | `5d27417b7bdab0c9b1a1f9d6d6dd48e1acde91b071d1066cf90bc7f3489507a4` |

Changing either input, the Ubuntu drive padding or the disk failed
verification. A forged manifest describing a modified disk also failed.
The lab refused a substituted symlink, stale recipe and mismatched
fixture mode. A forced builder timeout left no container behind.

The first design unpacked the toolchain during boot and missed the
existing 12-second guest readiness deadline. The final lab prepares the
root on a new scratch disk before boot. The signed Ubuntu drive and the
worker timeout stay unchanged. The fixture checks both worker signatures
and all four boot hashes before building its test initrd.

The [development stack](https://github.com/bitop-cells/cells-web#verify-an-offline-development-image)
used PostgreSQL, the controller, an encrypted worker link, the 24-tool
MCP launcher and a nested ARM64 Firecracker guest. Each Cell had one
vCPU, 512 MiB, a 300-second lease and only loopback. We observed the following on the final run.

- The managed host launched the first Cell in 9.8 seconds. The agent
  formatted a text filter, compiled it, ran an uncached unit test and
  checked the executable against a random input. The build and test
  finished in 114.2 seconds with 554,536 KiB free on the work disk.
- Stop retained one reservation. Generation two kept the original expiry
  and ran the same binary on the same data without rebuilding.
- A second Cell launched from the same image with a different ID.
  Go was present. The first project's directory and Go cache were absent.
  After each deletion, disk and unit receipts, an empty supervisor list,
  zero assignments and zero unreleased reservations agreed.

The test host substituted placement and service management. The
Firecracker process, Ubuntu guest, compiler, work disk and guest commands
were real. This verifies one experimental ARM64 image. It does not certify
an installed worker, a general image catalog or cross-architecture builds.

## Administrator quotas RC41

On December 15, the [policy fixture](https://github.com/bitop-cells/cells-web#verify-administrator-quotas)
ran against a disposable PostgreSQL ledger, controller, encrypted worker
link, launcher, signed OIDC sessions and Chromium. Both the portal and
controller required the opt-in `policy` feature. No pilot account changed.

- A member and a fleet operator could not open the controls. A manager
  certificate alone and a correctly signed request for a manager outside
  the allowlist failed. A second login for the same administrator could
  not consume the first login's review.
- A reduction from two slots to one agreed across runner identity,
  workspace, preview and launch. A changed reservation count or stale
  revision invalidated a pending change. PostgreSQL tests queued policy
  and launch transactions in both orders, then repeated that check with
  inventory expiry. An uncertain delete held quota across an empty list
  and a different worker reporting the same ID.
- After a successful update the test withheld the response from the UI.
  The page reloaded, required history review and sent no automatic retry.
  Restore recorded a separate revision. The intercepted browser test
  covered 320, 390, 768 and 1440 pixels in light and dark modes.
- A second phase used the ordinary 24 tools and an isolated ARM64 Ubuntu
  Firecracker guest. A pause survived controller restart. The agent
  read its marker and recovered it after stop and start with a new
  generation and the original expiry. Deletion required unit and disk
  receipts. With the slot free, the pause still blocked dispatch. A
  reviewed restore left seven policy events and zero active reservations.

The first phase simulates worker operations. The second uses the real
managed supervisor in a private outer VM with a test service manager
and filesystem image. Neither phase changes live authorization, exercises
production systemd or certifies a rolling downgrade.

## Member lifecycle controls RC40

The [approval test](https://github.com/bitop-cells/cells-web#verify-approved-cell-actions)
used a signed, disposable OIDC provider, a real browser and launcher,
PostgreSQL 18, the encrypted worker link and the managed supervisor in
a diskless ARM64 VM. It launched Ubuntu 24.04 under nested Firecracker
with no network interface beyond loopback.

- A second member with fleet privileges could neither list nor spend the
  first member's approval. A member certificate without a portal proof
  failed. The wrong action, ID or generation left the approval unused.
- Revocation and logout during status preflight stopped dispatch.
  Expiry, a replacement worker link and a controller restart invalidated
  earlier offers. Two confirmations raced. Only one reached the worker.
- The first stop retained the quota slot and scratch disk. The member
  restarted the Cell in the browser. Generation 2 read the original
  marker file and had the same lease expiry. A separate direct run
  confirmed that a busy guest stayed running and refused deletion.
- The fixture withheld a successful stop reply before the UI received
  it. The browser reported uncertainty and issued no second stop.
  The member had to type the exact name to confirm deletion. The worker
  reported removal of the unit and disk. Both the assignment and the
  unreleased reservation were gone at teardown.
- PostgreSQL tests rejected stale bindings and partial receipts. A
  missing inventory record after an uncertain member deletion left quota
  charged. A confirmation that never went on the wire consumed its key
  without changing the generation history.

The outer VM supplies a test service manager, a prepared filesystem
image and simulated placement capacity. It runs a real Firecracker
process and checks its exit and removal of the in-memory disk. Physical
host storage, systemd integration and live member authority remain
outside this proof. The [protocol](API.md#one-use-member-actions)
is disabled in standard builds.

## Cell activity RC39

The [activity fixture](https://github.com/bitop-cells/cells-web#verify-cell-activity)
uses two signed OIDC identities, pinned controller credentials, PostgreSQL
and an encrypted worker link. Only the linked member sees their Cell’s
operation history. The simulated worker checks a genuine zero, missing
data, a delayed reply and a changed assignment. The test checks the
20-event cutoff and compares the ledger before and after reads.

On December 15 the nested ARM64 Firecracker test displayed the same
Cell across a worker reconnect, stop and second boot. Ubuntu, the scratch
disk and the Firecracker processes were real. The diskless outer VM
uses process CPU time, resident memory and thread count as substitutes
for systemd cgroup measurements. Placement and the example command and
file operations use a simulator. Deletion left no assignment or quota
reservation. Browser tests covered both themes at four widths, rejected
invalid replies and removed stale data after a failed refresh.

The final activity case exercised 24 signed reads. A delayed measurement
held the simulated supervisor for more than five seconds. The link closed
its sample socket after 1.2 seconds, so stop reached the supervisor queue
and completed once the delay ended. A third generation then booted.
Switching to an older worker link preserved the log and sent no sample
request. Replacing it with a capable link produced a new zero reading.

Seven Linux supervisor tests covered exact target selection, invalid
properties, oversized output and timeout cleanup, including reaping a
stalled child while leaving another process running. The controller
kept one place for lifecycle work before and after taking the sample
from the queue. Browser regressions covered a repeated inventory
timestamp, changing tabs and a failed stream refresh. None extended
an expired lease. The standard portal has no activity selector.

## Browser terminal and files RC38

The [temporary access protocol](API.md#experimental-browser-access)
passed five checks in isolation on December 15. The
[browser access fixture](https://github.com/bitop-cells/cells-web#verify-browser-access)
used the signed OIDC flow, personal credentials, PostgreSQL, the MCP
launcher, controller, encrypted worker link and an offline ARM64
Firecracker VM. Placement and service management were simulated.

1. The linked agent approved one mode on the current Ubuntu generation.
   A foreign login, a different runner and a member credential without
   the portal proof could not claim access. Concurrent claims produced
   one attachment. A second login for the same member could not resume it.
2. The browser opened a PTY, typed Unicode, resized at phone width and
   recovered a lost input acknowledgement. The guest saw one write.
   Ctrl-C stopped a foreground job with exit status 130. Losing the
   open reply still left just one shell. Resume recovered that shell.
3. Files-only access could not open a PTY. The test read nested text,
   binary data and a 32 KiB prefix, and rejected links and a FIFO.
   A lost resume response before dispatch left the prior tab usable.
4. Revocation, logout, expiry and reassignment during delivery withheld
   file contents. Restoring the assignment did not revive the grant.
   After the worker link changed, a guest deadline ended the shell
   and a background job that ignored hangup, without a controller drop.
   Stop with a live shell, reboot, controller restart and deletion left
   no old access or assignments. The terminal and file markers stayed
   out of the audit record.
5. Chromium checked light and dark layouts at 320, 390, 768 and 1440
   pixels. The tests exercised split UTF-8 and escape sequences, inert
   links and markup, clipboard and storage isolation, malformed file
   responses, stale acknowledgements and automatic clearing on expiry.
   Both ARM64 and AMD64 ran 84 Linux guest tests. ARM64 also exercised
   stalled supervisor reads. Only ARM64 booted the disposable microVM.

The pilot remains read-only. A root shell can change shared guest state.
Jobs that deliberately create another session can survive terminal cleanup.
Always destroy the disposable VM and verify disk removal. Production use
would require a separate isolation and deployment review, including real
worker supervision, credential provisioning and teardown. No live key,
network route, role or guest image changed.

## Member app snapshots RC37

The [snapshot protocol](API.md#experimental-member-app-snapshots) passed
all five lab checks on December 15. Both the standard launcher and the
deployed member portal omit it. Use the
[Firecracker snapshot fixture](https://github.com/bitop-cells/cells-web#verify-member-app-snapshots)
with disposable identities and its fixed HTML service.

1. A dedicated launcher shared one port on a running, offline Ubuntu
   Cell with its linked member. Other runners, members and a fleet
   credential could not open it. Listing triggered no guest request.
2. Withdrawing an offer while the status reply was paused prevented
   the service read. An expired offer and repeated keys also produced
   no read. A second offer for the same Cell failed.
3. After signed OIDC login, two concurrent selections produced one
   loopback GET, one image and one refusal. A fresh offer displayed
   changed application pixels in the Cells view. Guest cookies, markup
   and script stayed out of the portal.
4. Revocation, logout, worker reconnection and expiry during rendering
   each withheld the image. Redirects failed. Stop and restart invalidated
   the old generation. Restarting the controller discarded outstanding
   grants. Deletion left zero assignments and no unreleased ownership.
5. The browser tests checked light and dark layouts at 320, 390, 768 and
   1440 pixels, including session loss, reassignment, malformed replies
   and expiry. The default bundle omitted the snapshot controls.

The test used PostgreSQL, the controller, an encrypted worker link, a
real ARM64 Firecracker guest and a loopback-only service. The fixture
simulates placement and service units. The guest uses its boot clock
because the VM can lack a real-time clock. A delayed second request
consumes the original budget. Guest tests passed on native ARM64 and
AMD64 Linux. The supervisor socket tests checked both expiry with data
already buffered and a stalled peer.

Each render ran in a fresh network-disabled container with no host
mounts or credentials. The test bridge bounded the RGB scanlines and
encoded a new PNG. The Docker profile required disabling Chromium's
inner sandbox. Keep this renderer confined to the fixture. Production
needs an independently isolated renderer and a reviewed rollout.
Revocation cannot recall pixels already delivered or undo a GET already
sent. This test did not open a public route or change pilot permissions.

## Container Cells RC36

On December 14, the [provider tests](tests/providers/Cargo.toml) passed
with the current core planner and project networking code. Managed
workers still offer only microVMs. No controller, agent or MCP feature
flag enables the prototype.

From this checkout, run the portable tests alongside the core and runtime
repositories with the Rust dependencies cached locally.

```sh
cargo test --offline --locked --manifest-path tests/providers/Cargo.toml --target-dir target/providers
```

`./check release` also checks formatting and Clippy for this crate. The
placement tests verify that only omission defaults to a microVM, that
another isolation type cannot silently replace a request, and that
approval, image pins, capacity and overhead are rechecked at admission.
The lifecycle model rejects changed owners, allocations, workers,
provider identities, versions, image digests and generations. It retains disk
charges while stopped and requires complete
absence evidence before releasing a deletion charge. Recovery in this
model is a round trip through JSON.

The project tests use the actual `Window`, `RemoteWindow` and framed TCP
protocol. Each direction of a mixed pair, two containers and two microVMs
use the same policy. Unix sockets stand in for the provider attachments
and the cross-worker link. Tests cover DNS, directed ports, half-close,
repeated use, stream counts, cached addresses, interrupted links,
reconnection, grant expiry and unilateral withdrawal.
They do not exercise Linux network namespaces or a live mixed pair.

### Optional Ubuntu container exercise

The real container check is opt-in. Use a local Docker Unix socket,
a Linux engine with cgroup v2, a native AMD64 or ARM64 CPU, and the
matching unmodified Ubuntu Base 24.04.5 archive used for guest preparation.
Pass the original archive before disk padding. The [driver](tests/providers/run.py)
checks its pinned SHA-256 digest before building a temporary local image
from scratch with networking disabled. The test needs no registry access.

```sh
python3 -B tests/providers/run.py /path/to/ubuntu-base-24.04.5-base-arm64.tar.gz
```

On ARM64, the container ran as UID 65534 without Linux capabilities,
host mounts or a published port. The test verified one CPU, 512 MiB
memory, no swap, a 64-process limit and no active non-loopback interface.
It compared a binary file's digest across stop and start. At the original
15-second deadline the fixture removed the still-running container,
checked the container and its anonymous volume were absent from Docker,
then cleared the modeled reservation. A separate interruption check
verified removal of the container, volume and temporary image tag.

The fixture owns the clock and cleanup. The engine does not enforce
the modeled scratch budget. Crash recovery, host-level cleanup proof,
multi-tenant isolation, real mixed networking and managed API parity
remain prerequisites for a rollout.

### Two-container application test

The [guest fixture](tests/providers/apps/stage.py) appends test entry
points to a separate copy of the guest sources. Use an offline Linux
builder with the Rust dependencies cached and a native GNU target
matching the local Linux engine. From the docs checkout, stage the
sources in a new temporary directory outside all nine repositories.
For an AMD64 engine substitute `x86_64-unknown-linux-gnu` and the AMD64
archive. Only ARM64 has been exercised with this adapter.

```sh
tmp=$(mktemp -d)
python3 -B tests/providers/apps/stage.py .. "$tmp/src"
target=aarch64-unknown-linux-gnu
RUSTFLAGS="-C target-feature=+crt-static" cargo build --frozen --target "$target" \
  --manifest-path "$tmp/src/cells-runtime/Cargo.toml" --target-dir "$tmp/target" \
  --bin cells-provider-lab
python3 -B tests/providers/run.py /path/to/ubuntu-base-24.04.5-base-arm64.tar.gz \
  --apps "$tmp/target/$target/debug/cells-provider-lab"
```

Pass only a test binary you built from the reviewed sources. The driver
checks the architecture and base archive, then creates two disposable
containers using the same pinned image. They have no published ports,
host mounts or external network. Each runs with UID and GID 65534, all
capabilities dropped, a read-only root and a private writable volume.

On December 14, both containers passed binary upload and readback,
duplicate upload refusal, a real PTY at 24 rows by 80 columns, resize to
33 by 117, and recovery from lost input and output replies. The observed
file contained exactly one byte after duplicate, stale and skipped
sequences. Both helpers reaped their shells and verified closed sessions.

The [host test](tests/providers/apps/app_host.rs) inspected allocation
IDs, image, labels and network mode. It connected the guest
`serve_outbound` and `serve_inbound` handlers through the same-host
`Window`. The web client received a 40,001-byte binary HTTP body after
a write half-close on TCP 8000. Port 8001 failed before a destination
dial. A second request to 8000 succeeded. The stream count returned
to zero after each exchange. The driver removed both containers, their
anonymous volumes and the temporary image tag. Five isolated runs
passed, including a fresh build from the checked-in fixture sources.

The bridge uses Docker exec pipes and Unix sockets as temporary
attachments. The guest loopback TCP sockets, policy, framing, counters,
shells and file transfers are real. Identity assignment, private IP
selection and the initial connection handshake are supplied by the
fixture. This exercise does not prove managed launch, live DNS
discovery, a mixed microVM and container pair, or cross-worker TLS.

### Temporary storage and interrupted cleanup

Use the staged ARM64 helper from the preceding test and run the separate
[scratch exercise](tests/providers/scratch.py) from the docs checkout.

```sh
python3 -B tests/providers/run.py /path/to/ubuntu-base-24.04.5-base-arm64.tar.gz \
  --scratch "$tmp/target/$target/debug/cells-provider-lab"
```

On December 14 two unprivileged containers each filled an independent
8 MiB tmpfs. Both refused one extra byte with `ENOSPC`. The guest checked
every byte before and after replacing a 5 MiB file. A fresh cleanup
process resumed from a synced deletion record after interruption before
removal and again after removal. It refused a different generation or
allocation ID and verified absence before marking the allocation released.
A second pass left the other allocation intact. The driver checked
container and test image removal.

The parent process supplied the expected allocation. No worker restarted
and tmpfs does not survive a stop. The earlier volume test covered
retention separately. A single managed allocation still needs both a
retained storage limit and recovery after worker failure.

## Interactive terminal RC35

The optional [terminal API](API.md#experimental-agent-terminal) and
MCP tool passed the encrypted disposable stack on December 14, 2026.
The standard 24-tool launcher and deployed guest remain unchanged.
All six implementation checks have passed in isolation. Live terminal
access remains disabled.

### Firecracker guest and terminal interrupts

The [Firecracker fixture](https://github.com/bitop-cells/cells-web#verify-agent-terminals-in-firecracker)
booted an ARM64 Ubuntu 24.04 microVM inside a disposable Linux KVM host.
The host and guest had no external NIC. The lab verified the two base
release signatures and all four boot hashes, then built a test initrd
with the current init and static guest helper. The scratch disk was a
1 GiB ext4 file in the host's RAM. The test used the real managed boot
configuration, Firecracker, BusyBox, guest modules, mounts, Bash and
vsock port 8000. Worker placement, roster, service management and
network approval were fixture data.

The first boot exposed a bug absent from the container test. BusyBox
started the helper in the background. Its foreground jobs inherited
ignored SIGINT and echoed Ctrl-C without interrupting `sleep`. Resetting
SIGINT and SIGQUIT inside the Ubuntu chroot before Bash starts fixed it.
The regression test waited for `sleep` to be in the foreground, sent
Ctrl-C, observed exit status 130 and continued in the original shell.
All 59 guest tests passed on native AMD64 and ARM64 Linux.

The feature-enabled MCP and controller suite ran through the encrypted
link and managed dispatcher to the VM. It verified output recovery,
replay refusal, resize, binary output, runner isolation, restart and
withdrawal. Generation two read a file written by generation one.
The guest unmounted cleanly and the test removed the disk. A separate
128-second pause with no terminal traffic verified that the 120-second
idle deadline stopped the shell and a hangup-resistant background job.
The operator reclaimed the slot and resized a new terminal. The tests
did not boot an AMD64 microVM or change a pilot worker.

### Reproduce the integrated test

Follow [the terminal fixture guide](https://github.com/bitop-cells/cells-web#verify-agent-terminals-in-isolation)
to stage a fresh Linux test binary, then run `./check terminal` from
cells-web. The test uses real PostgreSQL, mTLS worker links, the
feature-enabled controller and MCP client, the managed supervisor's
terminal dispatch and a network-disabled Linux shell. A Unix listener
answers `CONNECT 8000` in place of Firecracker. VM lifecycle, storage
receipts and network mode are simulated.

Three runs passed with the managed dispatch. The fixture verified a
17,000-digit result with NUL and non-UTF-8 bytes, Ctrl-C, window resize,
lost input, output and close replies, duplicate refusal, a fresh launcher
directory, a controller restart and stale generation rejection. A separate
runner and direct API attempts were refused. Removing the disposable
runner's network approval blocked further terminal access while stop and
delete succeeded without guest execution. The fixture checked the ledger,
MCP stderr and launcher journals for test payloads. It finished with no
active ownership or assignments.

A successful guest write can still lose its reply on a later hop. The
helper now closes the PTY immediately and keeps the last sequence and
cursor until idle expiry or the next open. A repeated read cannot extend
this deadline. Linux can reset a connection if a final byte arrives
during a timed-out read. The trickle test accepts reset or EOF only after
verifying the timeout and absence of a response.

The 58 guest tests passed in 12 consecutive native ARM64 runs. Five
additional shell probes brought the total to 63 on each of native AMD64
and ARM64. Both runs waited the full 120 seconds for idle cleanup.
Static GNU guest builds had no ELF interpreter or shared library
dependencies. ARM64 emitted glibc linker warnings about runtime lookups.
Check each target kernel and image before release. Processes that start
an independent session are outside terminal cleanup.

A separate ARM64 test took the Ubuntu startup branch of the same guest
code in a disposable, network-disabled container. Bash started in
`/work` inside the Ubuntu chroot. Both terminal protocols passed resize and
cleanup of background jobs. Ctrl-C interrupted the foreground job in
the operator shell. The agent also observed EOF
after the shell exited. The test used a regular file to select the disk
path, util-linux and GNU tools for session and chroot setup, and Unix
sockets for the protocol.

A further test extracted BusyBox 1.37.0 from the verified signed RC32
AMD64 initrd. Its applets ran with the native ARM64 test helper in three
consecutive offline terminal and file tests. Three additional runs used
those same `setsid` and `chroot` applets with the Ubuntu disk fixture.
Each run started interactive Bash with a controlling terminal, resized it,
interrupted the foreground job and removed background jobs on close.
The Ubuntu fixture used a read-only root, a temporary work directory,
no network and only the chroot capability. The mixed-architecture test
exercised applet behavior on the local Linux engine.
The emulated AMD64 helper refused to open a terminal because
`pidfd_open` returned `ENOSYS`. The process safety check stayed enabled.
These tests do not boot the initrd or verify the guest mounts, Firecracker
kernel or vsock.

### Earlier guest experiments

The starting guest accepted Ctrl-C but rejected a resize. A shell left
idle for 121 seconds stayed alive until another request arrived.

A separate disposable build used `rustix` to set the PTY to 36 rows by
119 columns. The shell reported that size. A readiness check using a
Unix socket detected input, then timed out when idle. Dropping the
session reaped the shell without a subsequent request. This prototype
did not test vsock readiness or cleanup of child process groups. The
shipped runtime is unchanged.

A follow-up patch in a disposable Linux build added a resize request
and a listener timeout. All 28 guest tests passed, including eight
terminal tests. Adding two guest shell probes produced 30 passes on
each of three runs. A foreground Bash job received SIGWINCH and
reported 38 rows by 126 columns. A second shell recovered from Ctrl-C
and reported 30 rows by 100 columns after resize. A further test waited
the full two minutes without sending another request. The session closed
in 120.05 seconds, reaped its shell and stopped the foreground sleep.
The readiness test used a Unix socket. A second test drained the
listener after it reported readiness. A nonblocking accept returned
promptly and preserved the original idle deadline.

Closing only the shell left a background job alive in the first
cleanup test. A revised prototype held the session leader’s identity
until cleanup and signalled other session members through Linux process
descriptors. Six runs on native ARM64 Linux checked close, idle timeout
and loss of the input acknowledgement. Two job groups stopped each time.
A second terminal and an unrelated process kept running. A separate test
received all 44,000 bytes queued before shell exit.

All 34 tests passed on native ARM64 Linux. Under AMD64 emulation the
kernel returned `ENOSYS` for `pidfd_open`. The prototype refused to start
a shell there. This checks the failure path only. The subsequent native AMD64 run and launcher recovery tests are recorded above.

The combined prototype also bounds reads and writes across an entire
frame. A partial reply to an output poll retains up to 16 KiB for the
next poll. A failed acknowledgement after input closes the terminal so
the same session cannot accept duplicate input. The existing protocol
cannot prove the client received a frame once both local writes succeeded.

A concurrent test exposed a second way for a terminal to stay open.
Another shell could inherit its slave descriptor. The revised build opens
both ends with `O_CLOEXEC`. All 49 short tests passed in ten consecutive
native ARM64 Linux runs. They covered partial replies, output ordering,
a trickling request, a stalled reader, cleanup and a second active shell.

## Member project streams RC34

The controller reads every linked runner in one read-only PostgreSQL
snapshot, asks idle authenticated workers for eligible grants, then checks
the ledger and session again before returning totals. Tests cover
unconfirmed opens, a changed generation, a moved assignment, replaced
sessions, unrelated owners, expired and closed receipts, revoked approval,
invalid per-source and aggregate counts, and more than eight keys on a
single link. No new ledger column, worker command or runner tool is needed.

The portal checks the owner, session and CSRF header, drops receipts that
expired in transit and refuses extra fields. Browser fixtures at 320, 390,
768 and 1440 pixels distinguish zero, positive, unknown and no grants.
A failed refresh, stale reading or changed roster hides counts while the
separate inventory stays visible. The expiry test advances without a
manual refresh. Agent and fleet credentials cannot select a member.

Run `./check stack` in `cells-web` with the disposable PostgreSQL image
and hybrid curl described in the cells-web README.
The fixture uses a signed OIDC login, a real controller and worker link,
and simulated guest records and stream counts. Two members made 30
direct reads. A fresh browser displayed one established stream. The other
member saw no receipt. Withdrawing approval retained the receipt with
an unknown count and no worker call. Disconnecting removed it. Ledger
counts, assignments, quota and guest records stayed unchanged during
reads. No live private networking trial was run for this release.

The first portal build requested a workspace subpath and the gateway
returned 404. The corrected build uses `GET /api/workspace` with
`X-Cells-View: streams`. The signed-in test exercises both responses
on that path. A browser fixture drops the selector and checks that
assignment data cannot be displayed as stream counts. On the live
gateway, no selector or a valid selector returned 401 when signed out.
An invalid selector returned 400, cross-origin access returned 403 and
the subpath stayed unavailable. No public route changed.

Signed controller `2210ccb`, portal `cc47119` and guide `5462eb1` images
rolled out on December 14 with the controller first. The post-deployment check
found no assignments. The live member saw only the linked runner with
no projects. Seven unrelated identities were denied. The original
workspace and agent reads still worked, all four workers were accepting
and the existing single-Cell HTTPS quota was unchanged. The public
checks verified the OIDC provider and client, PKCE, signed-out denials,
the portal assets and all 18 guide and two website routes. Positive
counts and ownership isolation with active streams were tested in the
disposable stack. Both GitHub prerelease manifests matched the deployed
copies byte for byte.

## File sync RC33

On December 14, all 30 checks in `cells-web/check stack` passed. With a
fresh dedicated runner, the local sync command used the real MCP binary,
encrypted controller, PostgreSQL and authenticated worker link. The
supervisor was simulated. The guest ran in a network-disabled container.
No live VM, runner policy change or new host access was needed.

- A 60,000-byte binary file and an empty file arrived in two separate
  versions. A same-size edit with its original modification time triggered
  the second copy. Unchanged polls wrote nothing. An unselected file stayed
  local. A guest edit blocked the third copy. The prior versions survived.
- A different runner and a stale generation could not upload. Teardown left
  zero assignments and no unreleased ownership. The same stack verified
  member visibility over 20 workspace reads, including a restart, and
  distinguished zero open streams from unknown counts after withdrawal.
- Local tests covered descriptor-relative reads, denied paths and links,
  replaced parents, cancelled writes, uncertain replies, time and byte
  budgets, and child process cleanup. Two matching scans are required for
  each publication. No new upload starts in the last two seconds.
- Separate Linux container tests exercised the Bash commands used by
  Ubuntu. A hard link, symbolic link, FIFO, additional directory, modified
  file or existing destination blocked publication. All six cases passed.
- Run `./check` in `cells-mcp` for unit and signing tests and
  `./check stack` in `cells-web` with the stack prerequisites below.
  The signatures bind the four source modules and the exact commit to a
  deterministic Python archive. Verify both signatures before use.

The RC33 archive was built from `cells-mcp` revision `c3eef10` and signed
with Ed25519 and ML-DSA-65. The packaged client ran the same encrypted
sync scenario, including all three client processes. The two artifacts
downloaded from GitHub matched the signed originals. The installed copy
passed source and signature verification. The client still offers 24
compute tools. The separate two-worker relay fixture verified agreeing
counts, unknown counts on disagreement and zero remaining assignments.

The signed guides and website rolled out on December 14. All 18 public
documentation routes and both website routes matched their packaged
bytes. Only static site images changed in the cluster.

## Project streams RC32

Check that only an acknowledged TCP stream increments its rule and that
close, expiry and withdrawal release it. A confirmed grant with a healthy
idle worker must report zero. A missing worker, stale policy, withdrawn
approval or disagreement between workers must leave counts unknown.
Verify that a different runner cannot request another runner’s readings.
Exercise both paths in isolated stacks. Keep live checks read-only under
the existing pilot policy.

On December 14, all 35 Linux AMD64 runtime library tests passed, followed
by three more runs with 64 test threads. Multi-worker tests share the same
process pool and now take turns so they cannot consume each other’s slots.
In cells-runtime, `python3 -B tests/project_app.py` used disposable
PostgreSQL and simulated guest sockets. One idle API-to-database stream
appeared under the right rule, disappeared on withdrawal and returned
only after an explicit reissue.

In cells-web, `./check stack` passed 29 scenarios, including controller
restart, fresh runner discovery, missing and malformed observations,
and approval removal with no further worker probe. Run `./check relay`
separately with the same local database image. The encrypted two-link
fixture transferred 40 kB in both directions, counted matching readings
once, marked disagreement unknown and finished with zero holds and
assignments. It uses simulated supervisors. No new live VM trial.

The December 14 release suite passed. Both signed GitHub prereleases
matched their downloaded assets. All three AMD64 supervisors accepted
the read-only probe. All four workers returned to service with zero
assigned Cells. The live API denied seven unrelated identities and
rejected a query string. A fresh client discovered 24 tools and read an
empty stream listing. The pilot retained its one-Cell HTTPS policy.
The public guides matched all 18 packaged routes. The encrypted backup
restored with zero assignments and 1,003 operations.

## Member status RC31

Run `./check` in cells-controller for worker session, ownership, invalidation
and freshness checks. The PostgreSQL fixture checks that only the assigned
worker can supply a reading and that the worker identity stays private.
Run `./check` and `./check stack` in cells-web for the responsive workspace
and the signed member flow. Compare the member response to the simulated
worker after launch, stop, restart and deletion. Check the second member's
response and verify that reading status changes no assignment or operation.

The December 14 isolated run passed 20 workspace reads with two member
identities, a temporary OIDC issuer, PostgreSQL, a real encrypted worker
link and a simulated supervisor. The owner saw generation 1 running and
stopped, generation 2 after restart and an empty assignment list after
deletion. The other member saw no Cell ID or name. Reads changed no guest,
operation, assignment, ownership record or activity count. Browser fixtures
also checked unknown power, stale observations, expiry and invalid replies
at widths from 320 to 1440 pixels.

The signed controller passed a live check on both member endpoints.
The linked member saw the existing one-Cell quota with no assignments.
Each endpoint refused seven other identities. All four workers reconnected
and the existing HTTPS approval was unchanged. No VM was launched.
The Linux release builds passed all 19 portal tests and three worker
observation tests.

The [controller release](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.31)
preceded the [portal release](https://github.com/bitop-cells/cells-web/releases/tag/v0.2.0-rc.31).
Both downloaded manifests matched the signed originals. The live login
redirect kept its provider endpoint, client and S256 challenge. Logged-out
API reads were denied. Both portal shells, all packaged assets and 18
documentation routes matched the deployed images. The production check
used no personal browser session.

## OpenID Connect sign-in

The portal uses the configured OIDC issuer. The Rust suite exercises a
root issuer. The disposable portal stack uses a tenant path without a
trailing slash and publishes authorization, token and signing key URLs
outside that path. It checks the code flow, S256 PKCE, client authentication,
signed group claims, owner isolation, role switching and logout. Run
`./check stack` in cells-web with the prerequisites below. This test uses
a local issuer and temporary keys. A deployment still needs its own issuer
and member mappings.

## Two-worker relay RC29

On December 14, 2026 the signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.29)
and [worker binaries](https://github.com/bitop-cells/cells-agent/releases/tag/v0.2.0-rc.29)
passed a trial with two disposable Ubuntu Firecracker VMs on separate
AMD64 workers. The guest image stayed at RC27. The runner received one
directed rule for TCP 5432. Four consecutive connections succeeded, followed
by a complete HTTP response after a client write shutdown. The service was
a test responder. Real PostgreSQL traffic was tested separately in isolation.

Reverse DNS and a different port were denied. Explicit withdrawal and
automatic expiry each ended an established stream. The old DNS name and
address stopped working while the service stayed healthy. Both disk and
unit deletions were confirmed. The project was retired, the relay setting
and worker markers removed and the original one-Cell HTTPS policy restored.
The ledger showed zero assignments, outstanding ownership and live holds.
Encrypted backup restores passed before and after deployment. All 28
regular stack checks and the separate two-worker stack passed.

The integration suite uses disposable certificates and a private
PostgreSQL database. From the workspace root run
`python3 -B cells-docs/tests/relay/run.py` for application traffic and
`python3 -B cells-docs/tests/relay/links.py` for real worker connectors.
The latter repeated three streams, then verified withdrawal and control
loss with simulated supervisor sockets.

In a separate disposable stack, `CELLS_TEST_RELAY=1` selects the two-host
phase of `cells-web/tests/stack.py`. The real controller, MCP and both
links transferred 40 kB in each direction with simulated supervisors.
Both workers acknowledged the close. No assignment or live hold remained.
These checks do not cover Firecracker or deployed systemd units.

## Connection discovery RC28

On December 14, 2026 the signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.28)
and [Mac launcher](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.28)
added read-only grant discovery. A fresh project client listed 23 tools
and returned an empty grant inventory. The one-Cell HTTPS policy stayed
in place. No live project network or new assignment was needed.

All 28 isolated stack checks passed. The original and reconnected clients
could still discover the grant after a controller restart removed project
approval. The other runners could not see it. Listing contacted no worker
and recorded no operation. Withdrawal from the new client removed the
entry. Disposable PostgreSQL tests also covered a lost opening reply,
expiry without the accounting margin, malformed rows and a released member.

## Private project connections RC27

On December 14 the signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.27)
and [AMD64 worker bundle](https://github.com/bitop-cells/cells-agent/releases/tag/v0.2.0-rc.27)
shipped together. The RC26 Mac launcher remained unchanged. Framed
guest streams now carry TCP half-close across Firecracker 1.18.0.
Upgrade the supervisor and guest together with project guests drained.

The 28 isolated stack checks passed, including withdrawal across a
controller restart. Two additional Linux hosts each passed 19 guest
and 11 worker project tests. The isolated PostgreSQL application exercised
the framed path with simulated VM endpoints.

A single authorized retest used two real Ubuntu VMs on one worker with
a serial test server on port 5432. Four consecutive calls succeeded.
The client then sent an HTTP request, shut down writes and received
the full response. The reverse name and port 5433 were unavailable.
Disconnect and a separate 14-second grant expiry each ended a held stream.
The source could no longer reach the old name or address. The destination
still accepted local connections after each cutoff.

The harness then omitted the required `command_id` on `stop_process`.
The launcher rejected that call and the harness exited nonzero.
Its cleanup path verified both disks, units and assignments removed
and retired the group. The original quota and HTTPS policy were restored,
and the worker marker and temporary Secret were removed. The primary
reported zero assignments, unreleased ownership rows, active projects,
connection holds and dispatched operations. No additional trial was run.

## Private project connections RC26

On December 14, 2026 the pilot deployed the signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.26),
[AMD64 supervisor and guest](https://github.com/bitop-cells/cells-agent/releases/tag/v0.2.0-rc.26)
and [Mac launcher](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.26).
The downloaded assets matched the builds. All 27 isolated stack checks passed.

For one trial the operator temporarily changed the linked runner to quota two
and project networking, then enabled a single worker. Two real Ubuntu Cells
ran there. The source resolved its peer and read one TCP greeting on port
5432. The reverse name was hidden and port 5433 was closed. The destination
was a test service. The next stream timed out waiting for its greeting.
Withdrawal was requested during cleanup. The RC27 trial above covered
stream teardown and the second connection.

Both deletions confirmed disk and unit removal. The project was retired,
the worker marker and temporary policy removed, and the original roster
restored. The verified identity reported quota one and internet approval.
All four hosts were empty and accepting, the ledger had no pending work or
active ownership, and an encrypted backup restored in isolation.

Follow-up source checks are separate from the signed builds. The Linux
guest test `sequential_server_first_streams_release_and_withdraw` exercises
both guest relays and the worker using Unix socket pairs in place of vsock.
It passes, including EOF on withdrawal. From cells-runtime, run
`python3 -B tests/project_app.py` for the separate web, API and PostgreSQL
test. It requires PostgreSQL 17 and local network isolation.

## Compute projects RC25

On December 14, 2026 the signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.25)
and [Mac client](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.25)
deployed in the trusted pilot. Both downloaded artifacts matched the
verified builds. The worker binaries, credentials, approval, quota and
public ingress stayed unchanged.

- All local sibling checks and 26 isolated stack checks passed with
  controller `5a4da91`, MCP `84214fd` and web `e492942`. Two runner
  identities sharing one owner could use the same request ID independently.
  Each could group only its own confirmed assignments. Editing membership
  did not call a worker. The PostgreSQL test covered eight active projects,
  freeing slots, revision history and the audit receipt.
- Hosted checks for core, guides and product site passed. Hosted controller,
  MCP and web stopped at the private sibling token check.
- The live client grouped one isolated Ubuntu VM and recovered its project
  from a fresh directory. A duplicate operation failed. Deleting the group
  preserved the VM. Recreating it advanced the revision to 3 and a stale
  delete failed. Deleting the Cell removed the assignment from the group.
  All four edits had matching operation receipts. No active project,
  member, assignment, pending work or charge remained.
- Seven other identities were refused. A separate agent saw 20 tools and
  an empty project list. All four hosts resumed admission. Encrypted restore
  checks passed before and after deployment. The public guide and product
  page matched the signed site images byte for byte.

For rollback, restore the RC24 project launcher before the controller,
retaining the additive project tables and the original network policy.
Membership has no DNS or connectivity effect.

## Trusted outbound compute RC24

On December 14, 2026 the signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.24),
[AMD64 supervisor](https://github.com/bitop-cells/cells-agent/releases/tag/v0.2.0-rc.24)
and [Mac MCP](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.24)
deployed in the trusted pilot. One existing member-linked runner has
quota one and a separate internet approval. The worker policy expires
December 21 at 15:18:13 UTC. A lease must fit entirely within that
window. If the policy lapses, request explicit isolation until renewal.

- All sibling checks passed. Ten Linux runtime tests covered connected
  subnets, policy replacement, capacity, expiry, generation changes,
  withdrawal during DNS and both ends of an open tunnel.
- The full disposable stack passed 25 checks on web `4516394`,
  controller `f832bdf` and MCP `774bc6d`. Set `CELLS_TEST_COMPUTE=1`
  and point `CELLS_TEST_HYBRID_CURL` at a curl with X25519MLKEM768
  support to include direct API refusals. Restarting the controller
  without the approval denied exec, upload and start to existing and
  fresh clients. Status, stop and deletion still worked. This fixture
  simulates the worker. An earlier parallel run missed an offline
  task completion assertion. The unchanged rerun passed.
- The live isolated Ubuntu guest had only loopback and no proxy. A
  separate default launch established a public CONNECT tunnel and
  downloaded Ubuntu Noble InRelease over HTTPS. The guest verified it
  against the Ubuntu archive keyring. Loopback, metadata, a protected
  name and port 80 were refused. Restart kept the original expiry.
  Withdrawing all three worker policies reset a fresh connection
  while the Cell stayed running. The proof checked the reset separately
  from a timeout. A new guest repeated the checks under the final policy.
- Verified disk and unit removal, four empty accepting hosts, zero
  retained quota or pending work and the original offline task grant.
  Seven other identities lacked the new permission. A fresh local
  agent discovered all 18 tools, the two network choices and zero Cells.
  The encrypted restore drill passed and both public sites matched
  their signed image exports.
- On two separate disposable Cells, the worker supervisor restarted
  with a different process ID. The guest kept its Cell ID, generation,
  lease and network mode. The isolated guest had no proxy. The approved
  guest still allowed public CONNECT and refused metadata access.
  Both deletions were verified and the fleet returned to empty.
- On one AMD64 worker, the installed link binary matched the signed
  digest. A temporary copy used a separate home, CA and three distinct
  worker keys. Fresh handshakes accepted only the old key before the
  switch, both during overlap and only the new key afterward. The test
  rejected an unrelated key, a mismatched key and an unpinned controller.
  It used a loopback SSH forward and only the link hello. Cleanup removed
  the test directory. Enrolled fleet credentials stayed unchanged.
  To repeat, set `CELLS_LINK_WORKER` to the test alias accepted by
  `cells-controller/tests/link_worker.py` and `CELLS_LINK_SHA256` to the
  signed binary digest, then run that script from the controller checkout.

No project DNS, inbound connections or unfiltered Internet are enabled
by this profile. Replacing the worker policy changes the pin. Drain
internet guests before renewal. See [API behavior](API.md#internet-access-for-interactive-compute).

## Personal and fleet consoles RC23

The signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.23)
and [portal](https://github.com/bitop-cells/cells-web/releases/tag/v0.2.0-rc.23)
deployed on December 14, 2026. An isolated PostgreSQL restore verified
the encrypted backup. The member saw no agents with the original roster.
After one explicit link the same member saw a quota of one. Seven other
principals were refused. A disposable Ubuntu Cell launched in 3.11 seconds.
Its assignment, creation time and charge remained visible after stop.
Deletion removed the unit, disk, assignment and quota charge. Four hosts
accepted launches again. The standing task plan was unchanged.

The only added gateway path was GET /api/workspace. Anonymous, foreign
origin, query, method, subpath and direct controller requests were
refused. The live scripts and styles matched the signed portal. Public
documentation and site content matched their packaged versions.

The authenticated UI was exercised in the isolated browser and OIDC
fixtures, including two members, project history and fleet role
separation. The live checks used member mTLS plus anonymous HTTPS.
No interactive sign-in to a real account was performed. The local
repository suites and 22 stack checks passed. Hosted controller and
web runs stopped at the private sibling access check. They still need
the read-only sibling repository credential.

## Interactive tools RC22

The [signed Mac client](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.22)
passed a live offline Ubuntu trial on December 14, 2026. A command outlived
the short exec window. A shell survived a client reconnect and returned
separate output streams. Inspection, a closed loopback port, process stop
and a 50,242-byte Git snapshot round trip passed. Stopping with an active
shell and restarting preserved the original expiry. Stale operations were
refused. Deletion removed the disk and unit. All four hosts accepted
launches and no reservation remained. A fresh project agent discovered
18 tools and listed zero assignments.

The separate encrypted stack fixture used an isolated container to
start PostgreSQL, query it and check that stopping it closed the port.
It also verified ordered, digest-checked binary chunks. This exercise
did not enable any network for a compute runner.

## Interactive compute RC21

The signed [controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.21)
and [Mac client](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.21)
were deployed on December 14, 2026. The existing dedicated service runner
has quota one. Only the intended local project received the launcher.
Guest commands run as root inside a disposable, single-trust-domain VM.
Do not share a runner between mutually untrusted agents or put host
credentials inside a Cell. The client never needs host shell access.

The live Ubuntu Cell launched in 3.02 seconds and completed its first
command in 3.75 seconds from the create request. It had loopback only.
Three additional client processes with empty journals demonstrated lookup
by original request ID, refusal of a repeated create and command, file
transfer, stop and restart with the same expiry, refusal of a stale
delete and cleanup. The disk, unit, assignment and ownership were removed.
Six other identities could not list the runner's inventory. A fresh coding
agent discovered ten tools and read the empty list. A missing entry does
not rule out an unconfirmed launch. Never issue a replacement launch until
the original operation has been reconciled.

For simultaneous Cells, run the [web stack fixture](https://github.com/bitop-cells/cells-web/blob/6a2e9c9/README.md#exercise-a-reusable-mcp-sandbox)
with `CELLS_TEST_COMPUTE=1`. The real controller, database and MCP clients
managed three simulated guests across two identities. The suite verified
quota refusal, cross-runner isolation, stale generations, duplicate command
IDs across empty journals and zero remaining assignments. It did not
simulate losing a reply in transit.

The rollout verified a fresh encrypted backup by restoring it in isolation.
All four hosts resumed after 80 seconds. The standing task plan stayed
unchanged. Rollback disables the project launcher first, accounts for any
outstanding Cells, then restores the signed RC20 controller digest. No
database migration was needed.

## Cross-page history search

Run the web checks for the five-page batch, 20-page and 2,000-task
limits, repeated cursors and duplicate IDs. The browser fixture verifies
keyboard navigation, phone layout, restoration of filters, session changes
and denial while loading older tasks. Search must fetch only summaries.

With the portal and task stack enabled, the isolated PostgreSQL fixture
adds 501 archived summaries for one account. Search for the last project,
load page six and check for one match. Sign in as a second account and
check that its history stays empty. These rows represent past tasks and
do not launch guests.

## Extended offline tasks

Use the controller's isolated PostgreSQL test to check grant time at
submission, claim and launch. Cover idempotent replay, queue ageing,
a shorter replacement grant, exact resource matching, cooperative stop
and an unconfirmed finish without receipts. The executor tests check
the unchanged legacy digest, service exclusion, tool schema and step
limit. The paused-clock test `long_observation_survives_one_lost_probe_and_preserves_cleanup_time`
starts the script once, loses a probe after an hour, completes a
90-minute observation and separately hits the 7,170-second cutoff.
It uses simulated guest replies. In the isolated stack the fifth
project requests a 7,200-second lease and runs a short script. Check
for a single offline launch, verified deletion, no replay after restart
and rejection at 7,201 seconds. This uses a simulated worker and does
not demonstrate two hours of wall time in a live microVM.

Before activating an extended grant,
allow a full lease plus cleanup time for supervisor shutdown, review
credential lifetimes and test the pinned project in isolation.

## Worker transport

The ordinary documentation check includes [offline peer cases](tests/test_worker_links.py).
The full cells-core check uses OpenSSL and a disposable CA on loopback.
It tests fresh mutual TLS handshakes with distinct worker keys before,
during and after the pin overlap. Activating a new certificate requires
the matching private key. This exercises core transport primitives only.

For an approved homelab check, use the operator Mac with the release CLI,
pinned SSH aliases and existing Tailscale access. Run
`python3 -B cells-docs/tests/worker_links.py --live` from the workspace.
The [probe](tests/worker_links.py) checks the two enrolled AMD64 workers
01 and 02, compares both views of current node identities, expiry and
addresses, then requires TSMP replies both ways and unchanged snapshots.
Record the source commit and UTC output. A mismatch requires investigation.
No keys, listeners, ACLs or guest routes change. This confirms encrypted
host reachability only. A relayed path also qualifies. The check cannot
establish that an application port is open or that guests can connect.

## Local loop

Run these from the directory containing the nine separate checkouts.

```sh
./cells-mcp/check fast       # example for a single code repository
./cells-mcp/check            # include Clippy and all feature combinations
./cells-docs/check           # local documentation links and JSON examples
./cells-docs/site/check      # separate Fumadocs export, search and links with Node 22
./cells-docs/check fast --affected runtime    # runtime, agent and CLI
./cells-docs/check fast --affected controller mcp
./cells-docs/check fast      # dependency boundaries and fast checks across code
./cells-docs/check all       # full local suite, including PostgreSQL and Chromium
./cells-docs/check pins     # match sources.lock and workflow pins to local commits
./cells-docs/check release  # full code checks, exact pins, both sites and their browser tests
python3 cells-docs/tests/mutations.py
```

Use `--affected` with `fast` or `all` and one or more names. The dependency
graph selects downstream consumers. Select `core` for every code repository.
The runner checks the graph, pin format and project connection examples
across the workspace even on a focused run. The pin check compares commit
IDs and cannot detect uncommitted changes or verify remote availability.
The release check installs locked npm dependencies for both public sites
and rebuilds their exports. It does not publish, contact the fleet or run
the separate Docker stack. Use disposable checkouts for release builds.

The workspace commands check direct Cargo dependencies, including Linux-only
ones, against the allowed project graph and sibling checkout pins. They report
times per repository and stop at the first error with a reproduction command.
Run the affected repositories directly when testing a single change.

- Use Rust 1.98.1 with rustfmt, Clippy, a C toolchain and CMake. Cargo uses
  committed lockfiles. Use `CARGO_NET_OFFLINE=true` after caching dependencies.
  Linux x86-64 exercises the actual worker and runtime compilation paths.
- In cells-web use Node 22.23.0 and `npm ci --ignore-scripts`. Install
  `playwright==1.60.0` and `cryptography==50.0.1` in a Python environment and
  run `python3 -m playwright install chromium` for the full suite.
- Put PostgreSQL's `initdb` and `pg_ctl` on PATH. The controller
  also checks pg_config or an installed Nix PostgreSQL 17. Run as an ordinary user.
  The database test creates its own cluster on a private Unix socket.
  The console test uses a temporary production build with intercepted HTTP.
  No live controller, worker, browser session or production credentials are needed.

For changes spanning compute, identity or task handling, use
`./cells-web/check stack` with a trusted local PostgreSQL 18 image and
a curl that supports X25519MLKEM768. The [stack prerequisites](https://github.com/bitop-cells/cells-web#verify-the-combined-compute-stack)
include Docker, cached Cargo dependencies and Chromium. This exercises
both API authorization and the MCP client after a policy change.

For project transfer changes, also run the [isolated project stack](https://github.com/bitop-cells/cells-web#include-a-pinned-project)
with `CELLS_TEST_PROJECT=1` and a local PostgreSQL 18 image. The normal
checks include snapshot packaging, transfer validation and journal tests.
The separate Docker fixture covers the complete path through MCP, the
controller, PostgreSQL and the worker link with a simulated supervisor.

For task and portal changes also run the [disconnected submission and login fixture](https://github.com/bitop-cells/cells-web#verify-durable-tasks-and-personal-login).
It uses two owners, four agents, a temporary signed HTTPS provider and
an isolated controller. Check that the shared owner can page through both
projects while each submitter can read and stop only its own tasks. Verify
the stop during observation skips the next step and releases the Cell.
The fourth agent then tests a separate service plan under the first owner.
An HTTP server and client use only loopback inside a network-disabled
container. Check the single GET, audit transitions, replay refusal and
revocation on a second task before any GET. Require both deletions and no
remaining ownership. The worker is simulated. This does not test a TAP or
a microVM.
Set `CELLS_TEST_LARGE_PROJECT=1` alongside the project fixture to exercise
855 chunks across a source upload and four artifact downloads.
The normal suite tests report expiry, deterministic
pagination, rejected delivery, damaged journals and mobile layouts.

## What each check protects

| Project | Example regression caught |
| --- | --- |
| cells-core | A host with exactly enough capacity is incorrectly rejected. Compare admission with checked subtraction across 1,000 ordered cases. |
| cells-controller | Stopping a Cell leaks CPU. Replay all 64 three-step traces over stop, start, delete and reopen in the SQLite simulator. Test PostgreSQL quota, transfer ownership, duplicate keys and release separately. |
| cells-agent | The real client changes a request in transit. Verify bytes and the reply against a temporary Unix peer. Test a full chunk with a counting reader to catch byte-at-a-time reads. |
| cells-runtime | A valid 128-byte filename is rejected. Exercise transfer path rules without booting a VM. |
| cells-cli | An unschedulable plan changes its JSON contract. Inspect stdout, stderr and status from the executable. |
| cells-mcp | Building a feature silently enables a write tool. Check launcher discovery and reject a corrupted final chunk even when its length is correct. |
| cells-web | A component bypasses session handling. Check TypeScript syntax and run seeded keyboard, input and width variations in the viewer. |
| cells-docs | A local guide disappears or a JSON example breaks. Check without fetching external sites. |

The optional mutation suite makes temporary source copies and requires a
passing baseline followed by a specific failure for each seeded defect.
It never edits the original checkouts. Run it after warming the caches.
The current cases cover 16 defects, including expiry, withdrawal,
personal-to-fleet imports, direct browser requests and stored workspace
data. The core model enumerates all 64 directed graphs over three members
and compares DNS, listener routes and access on both sides of the grant
boundaries. The model uses one port per edge. The examples also exercise
multiple ports per pair.
When a refactor moves a mutation site, update the example to test the same
behavior. These finite cases cover selected invariants. They cannot establish
all possible production outcomes.

## Hosted checks

Each repository's Verify workflow runs its local entry point on Ubuntu.
Consumers check out each public dependency at a reviewed commit using
`actions/checkout` with read-only contents permission and credential
persistence disabled. No deploy key, personal token or fleet identity
is needed. This lets forks run the same verification. Check the pinned
commit and path if a checkout fails. Older runs that stopped at the
private sibling access check never reached the test suite.

When a change requires new sibling code, publish that dependency first,
then update the consumer's pinned revision and test both together.

## Evaluating agent guidance

For a proposed instruction, choose a concrete past mistake and a nearby
valid change. Compare fresh runs with and without the instruction on the
same revision, model, inputs and time budget. Record check outcomes,
unneeded edits, elapsed time and any human intervention. Remove a rule
that adds cost without improving results. Use the seeded defects above to
evaluate checks themselves. Human review still owns product intent, UX,
authorization changes and rollout decisions.

## Private service diagnostic

The full sibling check includes the [disposable identity and release
tests](tests/test_private_service.py), using cryptography 50.0.1. The core
suite checks DNS and HTTP decisions on loopback, with a different
CA-valid client, changed action, withdrawn assignment, expired grant
and cancellation during a request. These checks need no homelab access.

The [live diagnostic](tests/private_service.py) requires separate approval.
Use the operator Mac and matching core and runtime checkouts. Verify that
the workers have no other work and that TCP port 8080 is free. The probe
accepts only the signed Linux AMD64 runtime example, verified against both
local release keys. Run with `--live same` on worker 01 first. After
confirming cleanup, use `--live cross` for worker 01 to 02. Supply
`--binary PATH --release PATH` for the binary and detached JSON release.

The operator supplies synthetic task IDs and a project pinned to the probe
digest. These are disposable operator Cells. The controller does not issue
the service grant. Guest DNS and HTTP listeners run inside the source
Cell's TAP namespace. An authenticated relay carries a fixed request and
one boolean. Only the known marker can reach the client. The destination
checks the same grant before and after reading its guest.

The grant lasts 120 seconds. Each service role stops within 140 seconds,
and a separate transient systemd unit owns the private runtime directory
for up to 180 seconds. The Cell leases last 210 seconds. On interruption,
check both hosts for remaining `cells-svc-*` units and runtime directories.
Match exact names to the run before intervening. Verify disk and unit
removal, an empty assignment ledger and no remaining listeners. Do not
retry a launch whose outcome is unknown.

## Local operator preview

The CLI tests use loopback and a simulated controller. They cover wrong
hosts, headers, token and request framing, a slow controller, changed
generation, denied access and reuse after the one allowed GET. The
planner build has no preview command. Run the
[Chromium check](https://github.com/bitop-cells/cells-cli/blob/3d2321b/README.md#check-the-preview-with-chromium)
separately. It starts the real listener with a simulated response, refuses
a request with a cookie and accepts a direct navigation in a clean context.
It checks the response headers, literal text, absence of script execution
and image requests, one fetch and refusal of a second navigation.

For a separately approved Mac trial, use the [test harness](tests/client_preview.py)
with `--live --binary PATH --release PATH` and matching CLI, core, runtime
and controller checkouts. The harness checks both detached signatures
against pinned public keys. It stages a private copy, starts one disposable
AMD64 Cell, checks denied requests and one successful text response,
then verifies that the listener closed and removes the Cell. With specific
approval for a browser test, add `--chromium` to use the browser fixture
from the signed CLI revision for the one successful read. Do not save
the URL in logs. Confirm a single fetch in the controller ledger and
verified disk and unit removal before recording success.

The December 13, 2026 browser trial used the signed
[RC16 Mac CLI](https://github.com/bitop-cells/cells-cli/releases/tag/v0.2.0-rc.16)
and one private BusyBox microVM on AMD64. An invalid token, a foreign
Host or Origin and a cookie all failed before the read. A clean Chromium
profile showed the literal markup. The listener closed and a second
navigation failed. The ledger recorded exactly one successful run,
exec, fetch and delete. The worker confirmed disk and unit removal.
All four hosts were accepting with no remaining assignments, active
ownership or pending work. This was a single test with a short response.
The fixture's four-second navigation timeout does not test slow services.

## Agent to Cell service

The December 13 RC13 trial used the signed controller and macOS MCP
client with two successive private BusyBox microVMs on one AMD64 worker.
The temporary project allowed one running Cell. The only service action
was [a single GET of the root on port 8080](API.md#one-use-task-service)
of the submitter's own running task.

The first task returned the expected text. The controller denied the
member, the ordinary offline submitter and the executor. It rejected
port and path overrides and refused a duplicate request. Cancelling the
second task revoked access before its first GET. The ledger showed one
service dispatch and completion across both tasks. Both had successful
deletion receipts, released ownership and no remaining VM unit or disk.

After the controller returned to its original access policy, fresh
connections from both temporary identities failed before expiry. The
original submitter and executor still authenticated. The temporary pins,
keys and grant were removed. The signed controller update remains live.
Any repeat requires a newly approved project and fresh identities.

## Service inventory and project navigation

The signed [RC14 controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.14)
and [RC14 portal](https://github.com/bitop-cells/cells-web/releases/tag/v0.2.0-rc.14)
shipped together. The isolated 14-check stack exercised unused, consumed and
withdrawn service permissions without extra guest reads. It also verified
portal administrator access, operator denial and owner isolation using
a test issuer. Phone and desktop tests covered project navigation and
status filters. Project counts apply to the current page.

The rollout verified the encrypted backup by restoring it in isolation.
Both running images matched the signed releases. All four workers resumed
empty. The private API returned an empty list to the manager and operator
and denied the viewer, member, submitter and both tested runners. The
live portal assets matched the package. Anonymous reads were denied,
including requests with forged identity headers. Only GET on the exact
service inventory path was added at ingress. No temporary project was
reopened. A fresh signed-in browser session was tested only in isolation.

## Task service discovery

The [RC15 controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.15)
and [Mac submitter](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.15)
expose the [service window](API.md#one-use-task-service) to the original
submitter on a single task read. The 15-check isolated stack compared
normal and metadata-only status with administrator inventory before and
after the one allowed GET. A second task was stopped before its GET.
Both service windows disappeared on cancellation. The worker was simulated.
The HTTP service ran inside a network-isolated container. Exactly one
service request reached it, and both deletions were verified.

The signed controller is deployed. Four workers resumed empty after the
encrypted restore check and rollout. The executor and original offline
plan remained unchanged. The live inventory was empty and five unauthorized
identities were denied. This rollout did not re-enable the temporary
service plan. The signed public website and guides passed HTTPS checks
for navigation, search and the synthetic workspace screenshots.

## Environment experiments

The offline [lease model](https://github.com/bitop-cells/cells-core/blob/805579c/tests/environment_lease.rs)
uses simulated time. It exercises two-hour and 48-hour policies, a dropped
renewal acknowledgement, cancellation and lost contact. Its cleanup proof
is simplified. Production requires a verified release, and a disconnected
host can keep running until its local expiry. These tests do not extend
the one-hour agent limit.

A separate network-disabled container experiment ran
[workerd](https://github.com/cloudflare/workerd) 2026-12-10. Two named
objects recorded task IDs in SQLite. Duplicate IDs counted once per
object, including after a process restart with the same data directory.
This is evidence for local persistence only. No cross-host recovery or
production integration was tested. The controller remains authoritative
for permissions, deadlines, quotas and cleanup.

## Bounded HTTP and app previews

For the RC30 integration test, set `CELLS_TEST_PG_IMAGE` to the trusted
local PostgreSQL 18 image and run `./check forward` in cells-web. The real
CLI, controller and worker link use temporary credentials. A container
serves the application and the supervisor is simulated. Invalid credentials,
a different path and a browser cookie all fail before a guest request.
Two authorized reads and one browser visit succeed. Replaying the browser
link fails. A fourth fetch reaches the service but the CLI withholds the
response after a simulated restart. Stopping the Cell prevents another
fetch. The test verifies four ledger receipts and zero remaining assignments.
The December 14 rerun passed. The operator forward remains limited to
one through eight HTTP reads on IPv4 loopback.
The expiry test now checks the original queued client for closure without
data, avoiding a race with another test reusing the port.

### Private HTTP on Firecracker

On December 14, the [optional VM path](https://github.com/bitop-cells/cells-web#exercise-a-service-inside-firecracker)
passed with `CELLS_TEST_FIRECRACKER` set and the lab built with
`--with-forward`. The test booted Ubuntu 24.04 on Firecracker inside a
diskless Linux KVM host. A guest process bound the service to its private
interface. A TAP joined only these two machines. The outer host had no
external adapter, default route, shared filesystem or IP forwarding.

The CLI, controller, PostgreSQL and encrypted worker link ran with
disposable identities. Six successful fetches appeared in the ledger.

1. Two authenticated reads reached the service. It checked the request
   line and curl headers. Bad tokens, an alternate path and a browser
   cookie were refused before dispatch.
2. Chromium consumed a text link once. Replay failed. The fourth read
   delivered a self-contained page. The offline viewer rendered it in
   an opaque frame, handled a click and made no external request.
3. The guest halted after the fifth fetch. The CLI withheld the body
   when its final status check failed. After restart the original listener
   refused another read without dispatch. A new listener received 64 KiB
   from generation two under the same lease.
4. Stopping the Cell before a read prevented dispatch. The guest unmounted,
   the test removed its scratch disk and no assignments remained.

The test machine runs ARM64 with a fixture placement record. The test
build uses the private network configuration directly. Managed ARM64
admission still requires networking off. The isolated host runs pinned
curl as an unprivileged user with the same arguments as the worker.
It substitutes for systemd, namespace entry and service unit receipts.
The TAP lives until the outer VM exits. This proves the bounded HTTP
path in isolation and does not certify a fleet rollout.

### Other preview checks

RC20 uses a reviewed nonprivileged HTTP port per task service. The
isolated stack uses port 3001 with a simulated worker and container
HTTP server. It checks a single audited GET, denied overrides, sibling
isolation, replay denial, cancellation and deletion. The controller's
PostgreSQL fixture also lists grants with different ports together.
The Services browser fixture checks recent requests and hides the sample
if either the inventory or fleet data goes stale.

Run `./check` in cells-cli for loopback authorization, limits and
generation checks. With Playwright Chromium installed, run
`python3 -B tests/app_preview.py` and
`cargo test --locked --bin cells-ctl preview::app:: -- --include-ignored`
there for the offline document and deadline. These use local fixture
content. The VM test calls the embedded viewer headlessly with a document
from the authenticated forward. The separate CLI tests cover viewer
startup and shutdown. No pilot application was published.

## Paired task policy

Run `./check` in cells-controller with PostgreSQL tooling available.
Only the isolated database fixture installs the peer approval table.
Each runner can hold one running task, so two concurrent tasks need
distinct runners and independently verified plan digests. A trusted
caller approves one direction between two exact tasks in the same
project with the same owner, revision and archive. The permit lasts at
most 300 seconds and cannot outlive either assignment or grant.

The fixture exercises same-host and cross-host ledger entries, zero-TTL
DNS replies, stale boots, missing observations, reader exhaustion, denial
of direct-IP requests, competing reads, cancellation, loss of assignment,
expiry during dispatch and explicit revocation. The destination agent and
the peer share one read. The receipt binds the two task IDs to the
existing consumption key. A revoked destination cannot be paired again.
A failed response after dispatch still consumes the read.

Runtime observations and guest dispatch are simulated. No wire method,
host listener, controller grant file or public route enables this policy.
Production integration still needs a trusted source TAP observation, a
bounded request rate and an approved deployment of the separate table.

## Interactive sandbox

Use the isolated management integration setup in the cells-web README,
including the local PostgreSQL image. Build the sandbox client and run
the sandbox fixture from the workspace root.

```sh
(cd cells-mcp && cargo build --locked --features sandbox)
(cd cells-web && CELLS_TEST_SANDBOX=1 python3 -B tests/stack.py)
(cd cells-mcp && cargo build --locked)
```

The test starts one isolated container as the worker's guest substitute.
It starts PostgreSQL, uploads SQL and a small Perl app, seeds a row and
starts a web process and API on loopback. The first HTTP response shows
one order. The client closes the MCP process and connects again. The
second client checks the database start time, reads the first value and
chooses the next insert from that result. The same frontend now serves
two orders. A failed insert leaves both rows intact. The fixture checks file digests, rejects
duplicate commands and verifies the original expiry across a simulated
stop and boot. A third client rejects the old generation, reads a file,
deletes the Cell and checks the ledger for released ownership.

The controller, mTLS, worker link, MCP processes and SQL are real. The
worker simulates VM state and deletion receipts. The fixture tears down
its containers separately. This exercise does not measure Firecracker
boot time, prove persistence on physical storage or validate internet
access. No live runner or task grant is involved.

## Live compute and project network

On December 14, 2026, the signed Mac sandbox build from cells-mcp
`d39b21d` requested a 240-second offline Ubuntu 24.04 microVM with a
dedicated quota-one identity. One run took 3.13 seconds from the create
request to a running reply and 3.67 seconds to the first completed
command. These are individual observations. A second MCP process
reconnected, rejected a duplicate command and read back an uploaded
file. Stop and start changed the generation while preserving the disk
and original expiry. The third client rejected deletion using the old
generation, verified both files and obtained disk and unit receipts.

A separate 35-second Cell continued running after the client exited.
On reconnect after expiry the client refused status. Inventory showed
the Cell gone 1.6 seconds after expiry. The controller had zero assignments,
pending operations and unreleased ownership records.

The separate operator trial uses the signed RC20 CLI and the source
helper in cells-cli `792dc6a`. Run the offline checks with `./check` in
cells-cli. The live command below requires an approved empty pilot,
a verified CLI, a public CA bundle, worker SSH access and a sandboxed
Chromium installation. It creates three private VMs with ten-minute
leases and uses outbound network access.

```sh
python3 -Bu tests/project_live.py --live --ctl "$CLI" --ca "$PUBLIC_CA_PEM"
```

1. Provision Ubuntu on two AMD64 hosts. Download packages through the
   proxy and check signature verification. Verify denial of loopback,
   private IPs, metadata, a protected name and a non-443 port. Remove the
   proxy and check refusal from all three VMs.
2. Attach a private network with just web to API on port 8000 and API
   to PostgreSQL on 5432. Verify short-lived DNS answers, hidden names in a
   different project, no reverse access and no direct web to database
   connection. Both links cross hosts through the operator Mac.
3. Fetch only the frontend and render the exact response in offline
   Chromium. Verify one order, insert another on the database VM, then
   fetch again and verify two. This checks a fresh page per read.
4. Remove the network before deleting any VM. Verify failed lookups
   and TCP connections from the running guests. Check each transient
   unit and runtime directory is gone, require all three disk and unit
   receipts, then check empty inventory and the controller ledger.

The operator stages the temporary helpers. The launcher checks Cell
identity and generation, and workers monitor local VM state and a short
heartbeat. The project name supplies a DNS suffix. It is not tenant
authorization. No standing task plan, MCP identity, public route or
worker installation gains these permissions.
