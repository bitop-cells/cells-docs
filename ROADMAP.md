# Cells delivery roadmap

Updated December 15, 2026. The [product direction](DIRECTION.md) explains
the agent workflow. The [initial proposal](PLAN.md) records the original
design. This page separates live evidence from work still to do.

To run a cloud on your own hardware, [install the controller](site/content/docs/operators/installation.mdx),
[register a worker](site/content/docs/operators/hosts.mdx) and connect the
agent launcher. The public source comes with a tested set of component
revisions. [Installation checks](VERIFICATION.md#self-hosted-installation-and-walkthrough)
describe where the disposable test substitutes for physical hardware.

## First priority — on-demand compute for agents

A local coding agent should be able to request a VM and keep using it
across many commands, failures and client reconnects. [Product direction](DIRECTION.md#first-experience)
defines the end-to-end goal. The existing task executor remains available
for approved jobs.

All eight Interactive compute checks, nine Connectivity checks, nine
Human access checks, six Reusable environments checks, seven Teams
and agents checks, seven Automation checks and ten Capacity and
durability checks (56/56 Phase 1 milestones) have passed engineering
verification. Optional Phase 1 features remain default-off in standard
builds until promoted into the unified Cloud Platform release.

## Second priority — self-hostable Cloud Platform (RC62–RC77)

Building on the verified 56-milestone foundation, Phase 2 turns Bitop
Cells into a complete self-hostable cloud platform for both AI agents
and humans across four stages:

- **Stage 08 — Dynamic control plane & policies (RC62–RC65):** Move
  teams, users, pools, agents, platform policies, storage catalog
  (volumes, snapshots, caches, orphan reclamation), VM/containerd image
  and template catalogs, egress policies, project topologies and alerts
  from static JSON files into PostgreSQL-backed APIs with mTLS pinning
  and audit triggers.
- **Stage 09 — Cloud Admin Console (RC66–RC69):** Redesign the Admin
  Console across Monitor, Compute, Storage, Networking, Catalog and
  Identity & Policies (live fleet metrics, alerts, hosts/pools,
  volumes/snapshots, meshes/egress, images/templates, users/teams,
  policies/quotas, credentials and backups).
- **Stage 10 — User Portal (Human + Agent parity, RC70–RC73):** Redesign
  **My work** so humans can directly launch microVM or containerd Cells,
  use an interactive browser terminal, file browser/editor, live logs
  and metrics, compose Projects and manage personal Storage, Templates
  and self-service AI Agents with MCP/SDK/CLI setup snippets.
- **Stage 11 — Easy install & WireGuard multi-region fleet (RC74–RC77):**
  Add k3s/Tailscale-style `cells init` and `cells join` with
  Admin Console host approval, WireGuard L3 node mesh and direct
  host-to-host project routing across regions, S3/RustFS portable
  snapshots and live Cloud Platform rollout.
- **Stage 12 — Long-running services & Gateway ingress (RC78–RC81):**
  Add indefinite long-running service mode with auto-restart and reboot
  recovery, shared multi-Cell RWX volumes across project services,
  Kubernetes-Gateway-style reverse-proxy HTTPS ingress routes with TLS
  and Portal OIDC/team/mTLS auth, custom TCP/UDP egress, project VPN
  gateway Cells, optional GPU/iGPU passthrough and multi-service stack
  acceptance.

All 12 stages (76/76 milestones) have passed engineering verification.

### Interactive terminal RC35

All eight Interactive compute milestones have passed their engineering
checks. Seven are available in the pilot. The [agent terminal](VERIFICATION.md#interactive-terminal-rc35)
passed all six checks in isolation, including a real ARM64 Firecracker VM
with Ubuntu, vsock, Ctrl-C, resize, reconnect, lost replies, automatic
cleanup and a retained file across restart.

The standard launcher still has 24 tools. Pilot availability requires
a compatible signed worker image, a feature-enabled controller and
launcher, and rollout verification. The AMD64 guest tests ran natively
without a Firecracker boot. A browser terminal for people is a separate
Human access milestone.

### Container Cells RC36

All seven [container provider checks](VERIFICATION.md#container-cells-rc36)
passed without Docker using `containerd 2.3.8`, `runc 1.6.0` and a
dedicated `cells-containerd` worker. Real ARM64 Ubuntu containers ran as
UID 65534 with zero capabilities, seccomp, loopback-only networking, a
read-only rootfs and a preallocated 1 GiB ext4 `/work` scratch volume
(reaching `ENOSPC` at 1,003,892,736 usable bytes and surviving worker
crash and restart). The signed controller (`--features containers`),
native PostgreSQL 18.6 ledger and `cells-mcp` verified preview, launch,
exec, file transfer, PTY terminal, stop/start generation increment,
worker and controller restarts, fresh-client reconnect, verified
zero-leak deletion and all four mixed provider networking pairs.
MicroVM requests never land on the container worker, and container
requests never fall back to microVMs. Standard builds keep `containers`
disabled.

### Capacity and durability RC56–RC61

- **Policy-bounded lease renewal (RC56).** Behind the default-off
  `renewal` feature, explicit renewal policies bind runner, owner, host,
  Cell ID, generation, bounded step duration and a hard end ceiling.
  PostgreSQL claim/settle requires verified worker acknowledgement before
  committing an extended expiry; ambiguous replies settle blocked without
  replay, and stop, delete or revocation take strict precedence.
  Verified in [live PostgreSQL 18 tests](VERIFICATION.md#capacity-and-durability-rc56-rc61).
- **Suspend and wake idle environments (RC57).** Behind the default-off
  `suspend` feature, explicit or idle suspend releases active compute
  while PostgreSQL triggers keep scratch storage charged and preserve
  the original hard lease expiry. Waking increments boot generation and
  refuses expired, deleted, revoked or stale targets. Verified in live
  PostgreSQL 18 tests.
- **Offsite encrypted backup restore (RC58).** `cells-controller/deploy/offsite_restore_drill.py`
  dumped a synthetic PostgreSQL 18.6 ledger, encrypted it with
  AES-256-GCM, signed the manifest with Ed25519, stored it in an
  isolated content-addressed offsite layout separate from recovery keys,
  destroyed the source cluster, refused tampered ciphertext, tampered
  manifests, wrong keys and replayed backup IDs, and restored exact row,
  schema and trigger parity into a fresh non-superuser PostgreSQL 18.6
  cluster.
- **Operator failure and capacity alerts (RC59).** Behind the default-off
  `alerts` feature, deterministic control-plane evaluation flags
  unavailable hosts, capacity pressure, stalled cleanups and repeated
  operation failures with deduplicated PostgreSQL state, immutable audit
  events and operator/manager-only endpoints.
- **Recovery under sustained load (RC60).** `cells-controller/tests/sustained_load.rs`
  executed 2,124 multi-threaded operations across mixed AMD64/ARM64
  fleets and SQLite ledgers with 16 injected faults and 5 mid-burst
  controller restarts, passing 54 invariant checks with zero capacity
  drift, zero leaked slots and release p99 dispatch latency under 5.3 ms.
- **GPU placements and additional providers (RC61).** Behind the
  default-off `gpu-eval` feature in `cells-core`, discrete 1:1 GPU
  accounting (separate from CPU multipliers), fail-closed accelerator,
  VRAM, driver and provider-version checks, GPU-pool protection and
  local-before-remote provider ranking passed unit and boundary tests.

### Member project streams RC34

RC34 is deployed. Members can check one total for each project under
**My work → Agents**.
The member sees the opening receipt even if a worker reading is unavailable.
The runner retains the [per-rule view](API.md#member-project-streams).
The [verification record](VERIFICATION.md#member-project-streams-rc34)
covers isolation, stale readings, reconnect and expiry.

### Continuous file sync RC33

The [signed foreground helper](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.33)
copies selected working files, including uncommitted changes, to a running
Ubuntu Cell for up to five minutes. Each change gets a new guest directory.
Earlier copies survive local removal. A conflicting guest edit stops the
session. The helper runs locally and uses the current compute launcher.
See the [acceptance record](VERIFICATION.md#file-sync-rc33).

### Project stream visibility RC32

The deployed `list_project_streams` tool reports the number
of established TCP streams for each directed rule. Receipt discovery
stays separate so a runner can find and withdraw a grant even when the
worker is unavailable. See the
[verification record](VERIFICATION.md#project-streams-rc32).

### Member status and leases RC31

[RC31](VERIFICATION.md#member-status-rc31) is deployed. My work shows
power state and remaining lease time. Open a Cell to see generation,
expiry and sample time. An assignment stays visible if readings lapse.
The member view is read-only. The lifecycle test used a simulated worker.

### Local forwarding and previews RC30

All three forwarding checks passed. The [isolated Firecracker test](VERIFICATION.md#private-http-on-firecracker)
ran a real Ubuntu service behind a private interface and used the CLI
over an encrypted worker link. It verified an authenticated loopback
forward, one-use browser link, offline document interaction and refusal
of stale reads. The new generation served the full 64 KiB response.
Operator access remains local. This feature does not publish an app.

### Authenticated application previews RC37

All five [snapshot checks](VERIFICATION.md#member-app-snapshots-rc37)
passed in isolation. A linked member signed in with OIDC, opened the
Cells view and saw a fresh image of an app running in a Firecracker VM.
Two concurrent opens produced one guest GET. Revocation before dispatch
prevented the GET. Withdrawal during rendering withheld the image.

The pilot still has no member previews. The lab returns a single static
image. Interactive applications, multiple files and a production renderer
remain open.

### Browser terminal and files RC38

All five [browser access checks](VERIFICATION.md#browser-terminal-and-files-rc38)
passed in isolation. An agent offered either read-only files or a root
terminal on one offline Ubuntu Cell. A linked member accepted the offer,
resized the terminal, interrupted a command and reconnected after a lost
reply. Revocation, logout, expiry and reassignment blocked late responses.
The guest ended the shell after loss of the worker link. The pilot stays
read-only. Production isolation and worker certification remain open.

### Cell logs and metrics RC39

The isolated portal showed a linked member up to 20 recent operations,
CPU time since boot, memory use and a task count. It hid guest output,
other members’ assignments and expired readings. Two Firecracker boots
and a worker reconnect passed. An older worker kept history visible
without sampling. A stop queued during a stalled measurement succeeded,
and the next boot returned fresh readings. [Test details](VERIFICATION.md#cell-activity-rc39)
explain the limits of the worker measurements. The standard portal
keeps the activity panel disabled.

### Member lifecycle controls RC40

In the [disposable stack](VERIFICATION.md#member-lifecycle-controls-rc40),
a linked member confirmed an agent's one-use approval for a specific
Cell, action and generation. Stopping retained the disk and quota slot.
A second Ubuntu boot recovered the file with the original expiry.
Deletion required a stopped Cell, the typed name and evidence that the
unit and disk had gone. A lost response caused no automatic repeat.
The standard portal stays read-only for member compute.

### Administration RC41

In the [disposable installation](VERIFICATION.md#administrator-quotas-rc41),
an administrator reviewed a quota change, paused new allocations and
restored the original policy. A paused runner could still use its existing
Cell and recover its files after restart. A lost response required a
history check before the next change. The standard installation still
takes runner limits from its controller configuration.

### Reproducible development images RC42

Four [offline builds](VERIFICATION.md#reproducible-development-images-rc42)
produced identical disks and manifests. An agent built and tested a Go
program in an isolated ARM64 Ubuntu microVM. Restart preserved the program
and input. A second Cell started with the compiler and neither the project
nor the build cache. Standard installations still offer Ubuntu and BusyBox.

### Reusable launch templates RC43

In the [template test](VERIFICATION.md#reusable-launch-templates-rc43)
a runner reviewed the image, architecture, resources, lease and network
before launch. A changed catalog or unavailable architecture blocked
launch. A new launcher recovered a lost result by request ID. Two
successful launches got independent disks and both released quota.
Standard installations still take explicit launch settings.

### Private dependency caching RC44

In the [cache test](VERIFICATION.md#private-dependency-caching-rc44),
an agent saved a verified utility, deleted the source Cell and restored
the utility in a clean one. A second runner with the same file approval
could use only its own copy. Expiry, corruption, removal and recovery
after two lost replies passed. The cache remains off by default.

### Persistent volumes RC45

In the [volume test](VERIFICATION.md#persistent-volumes-rc45), a
runner moved one 64 MiB disk between isolated Ubuntu Cells on the same
private worker. The second Cell read the original bytes and started with
fresh scratch. Only one competing attachment succeeded. After an abrupt
exit the supervisor quarantined the disk, even after deleting its Cell.
The standard installation does not expose volume tools.

### Agent snapshots and clones RC46

In the [snapshot test](VERIFICATION.md#agent-snapshots-and-clones-rc46),
two new Ubuntu Cells started from the same saved scratch disk after
the source was deleted. Changes in the first stayed out of the second.
Both launches traced back to the original save. A separately attached
volume retained its own marker. The test recovered three lost client
replies without replaying a change and released all test storage.
Snapshot tools remain disabled in standard installations.

### Shared team budgets RC47

In the [isolated budget test](VERIFICATION.md#shared-team-budgets-rc47),
two runners competed for the last GiB of scratch. One launch succeeded.
The other runner stayed blocked through a stop, controller restart and
another guest boot. Verified deletion returned capacity. An independent
team could launch throughout the first team's reservation. The limits
also apply to agent clones. Standard builds keep individual quotas.

### Scoped secrets RC48

In the [isolated synthetic check](VERIFICATION.md#scoped-secrets-rc48),
a member approved one fixed verifier. The agent received only the
result. Revocation, expiry and controller restart prevented delivery
of unused approvals. The test recovered a lost reply without repeating
the work and removed all seven test Cells. Standard installations have
no secret-check tools.

### Project-specific credentials RC49

The [project reader](VERIFICATION.md#project-specific-credentials-rc49)
listed one approved revision through a separate certificate. Other
projects and general runner commands stayed inaccessible. Deleting a
member Cell ended access even without a revision change. Withdrawal,
expiry and independent credentials passed in the isolated stack. The
standard launcher does not expose the reader.

### Agent handoff RC50

Two independently authenticated agents [handed off a live job](VERIFICATION.md#agent-handoff-rc50).
The recipient answered a fresh challenge through the original process
after a controller restart. Acceptance stopped the sender from issuing
new commands. The original runner kept the lease and quota charge and
verified deletion. The feature is off by default.

### Python and TypeScript SDKs RC51

The [Python and TypeScript clients](site/content/docs/agents/sdk.mdx)
use a dedicated runner through the existing compute launcher. Each
[recovered the other's lost launch reply](VERIFICATION.md#python-and-typescript-sdks-rc51),
verified files across a guest restart and confirmed teardown. Both
packages install from source. No new controller permissions are needed.

### Event delivery RC52

The [two clients](site/content/docs/agents/sdk.mdx#follow-one-runners-events)
can follow an enrolled runner's operations and resume at the same
checkpoint. The [signed lab](VERIFICATION.md#runner-event-delivery-rc52)
verified lost-page recovery, separate runner histories and delivery
after a real guest was removed. Both ends require explicit opt-in.

### Recurring work RC53

An enrolled runner can [start approved checks](site/content/docs/agents/compute.mdx#run-checks-after-disconnecting)
and close the launcher. The [disposable lab](VERIFICATION.md#recurring-checks-rc53)
verified three checks across a controller restart. Cancellation,
withdrawal and an uncertain result each prevented further execution.
One guest kept the same generation, lease and quota charge. The feature
is off by default.

### Multi-Cell applications RC54

The [Python example](site/content/docs/agents/project-app.mdx) deployed
a frontend, API and PostgreSQL database with one approved project
runner. A changed row reached the frontend through two directed links.
Four lost replies required no repeated actions. Withdrawal closed a
live database session and cleanup released all three reservations.

The [signed lab](VERIFICATION.md#multi-cell-applications-rc54) used
isolated Ubuntu containers and simulated VM placement. The standard
two-CPU worker is too small. The optional dedicated three-CPU profile
still needs a three-VM run on a separate AMD64 KVM host.

### Cross-worker networking RC29

[RC29](VERIFICATION.md#two-worker-relay-rc29) passed a live trial with
two VMs on separate workers. One directed rule carried repeated requests
through the controller. Withdrawal and expiry each closed an open stream.
Both Cells were deleted and the original one-Cell HTTPS policy was restored.

### Interactive compute release

[RC21](VERIFICATION.md#interactive-compute-rc21) is live in the private
pilot. A dedicated runner can launch and recover offline Cells by ID.
The installed Mac client uses the existing one-Cell quota. A separate
isolated stack verified concurrent Cells and cross-runner separation.
The [agent guide](https://docs.cells.bitop.dev/docs/agents/compute) lists
the supported images, resource limits and recovery steps.

[RC22](VERIFICATION.md#interactive-tools-rc22) adds background commands,
incremental output, a reconnectable shell, binary transfers, directory
and Git snapshots, resource inspection and loopback port checks. The shell accepts
line input. For ongoing edits, use the RC33 helper.

[RC23](VERIFICATION.md#personal-and-fleet-consoles-rc23) separates member assignments, agent quota and task history from
fleet operations. Ownership is explicit. RC31 adds recent power and lease
readings. Use the agent to confirm state before a lifecycle change.

[RC24](VERIFICATION.md#trusted-outbound-compute-rc24) adds public IPv4
CONNECT on port 443. One approved runner defaults to internet for
AMD64 Ubuntu. Explicit isolation, restart and live worker withdrawal
passed. Approval lives on the controller and worker. The Mac can
disconnect. Supervisor restarts preserved both profiles. The installed
worker link passed a rotation drill with disposable keys. The project link trials are recorded below. Rotation of enrolled fleet keys remains open.

### Compute projects

[RC25](VERIFICATION.md#compute-projects-rc25) is live for the linked
pilot runner. It adds `list_projects` and `set_project`. The
isolated stack verified two Cells in a group, recovery in a fresh
client, separation between runners with the same owner, release,
name reuse and refusal of stale edits. A project is a list of named
assignments. It has no network effects.

[RC27](VERIFICATION.md#private-project-connections-rc27) fixed the second
connection failure seen in RC26. Two real Cells on one worker verified
directed private DNS, repeated TCP requests, a reply after write shutdown,
explicit withdrawal and automatic expiry. The test approval was removed.

[RC28](VERIFICATION.md#connection-discovery-rc28) lets the runner recover
outstanding grants after reconnect. Open receipts do not measure service
health or active streams. RC29 moved the two-worker data path to the controller.

### December 14 pilot checkpoint

Four acceptance checks passed with disposable Firecracker guests. The fifth has read-only coverage.
The first used the sandbox MCP client. The next three required the trusted
operator on a Mac. The checks measure pilot capability, not availability
to every agent. [Live verification](VERIFICATION.md#live-compute-and-project-network)
records the restrictions and cleanup.

| Check | Result |
| --- | --- |
| Interactive VM | Passed. Ubuntu booted in 3.13 s and completed the first command in 3.67 s from the create request. Reconnect, file transfer, stop, restart, unchanged expiry, stale generation denial and deletion passed. A disconnected Cell expired and released its quota. |
| Protected outbound access | Passed for the explicit CONNECT proxy. The guests downloaded signed Ubuntu packages over HTTPS. Private destinations and other ports were refused. There was no default route. |
| Project DNS and private connections | Passed across two workers. Only the allowed names resolved. The frontend could not reach PostgreSQL directly. Withdrawal closed both paths and removed DNS answers while the VMs were still running. |
| Three-Cell application | Passed. The web server called the API, which queried PostgreSQL using a read-only application role. The offline browser preview showed the change from one order to two. |
| Personal cloud console | Partial. My work shows agent assignments, quota, a map, a searchable list and task history. RC31 adds power state and remaining leases. Terminal, files, logs, lifecycle and lease controls remain open. |

The operator Mac is still required for the three-Cell private network
trial. Its preview displays one fetched document. The client-independent
outbound profile in RC24 is a separate capability.
The trial installed packages into temporary guests. RC42 later verified a
preinstalled toolchain in a separate, offline lab.

## Running in the private pilot

1. **Compute.** Four Firecracker workers accept leased Cells. The three
   AMD64 hosts handle [default placements](FLEET.md#reading-hosts-and-pools).
   The [RC13 controller](https://github.com/bitop-cells/cells-controller/releases/tag/v0.2.0-rc.13)
   requires explicit ARM64 placement for the [Spark worker](https://github.com/bitop-cells/cells-agent/releases/tag/v0.2.0-rc.8).
   Local KVM checks on Spark covered Ubuntu and BusyBox, file transfers,
   clone boot, restart, expiry and cleanup. The controller refused a pinned
   launch without an architecture and placed an explicit offline Ubuntu
   guest on Spark. The guest reported aarch64, loopback only and no GPU
   device. Deletion restored capacity. See [fleet usage](FLEET.md#arm64-placement).
   [RC9](https://github.com/bitop-cells/cells-agent/releases/tag/v0.2.0-rc.9)
   raised the Spark pool to 8 vCPU and 24 GiB with the same 48 GiB store.
   Concurrent BusyBox and Ubuntu guests consumed 4 vCPU and 6.5 GiB
   including overhead. Both reported only loopback and released their
   disks and units. The admin host page shows Linux hardware readings
   separately from the Cells allocation.
2. **Control plane.** One controller schedules work and fences operations
   through PostgreSQL. The deployment uses pinned mutual TLS, signed
   releases, Flux, replication, local snapshots and encrypted restore drills.
3. **Human access.** The public product and documentation sites are separate
   from the authenticated portal. My work shows linked agents, assignments,
   power and lease readings, quota and the owner’s task history.
   Administration has a separate manager identity and journal. The private
   controller, worker links and storage have no public application routes.

4. **Agent execution.** Placement preview, pinned archives, task submission,
   queued cancellation, status, events, reports and verified cleanup use the
   [task protocol](API.md#delegated-tasks). A one-off executor ran a real
   BusyBox task after the submitter disconnected. A separate supervised
   executor subsequently passed live authentication, polling and restart
   on the same volume. The isolated stack also covers termination during a
   task, denied claims, failed journal writes and owner isolation.

   The [signed executor release](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.1)
   ran Offline-checks on a disposable, network-disabled BusyBox microVM
   after the submitter exited. The member and submitter got the same SHA-256
   and gzip verification report. The controller recorded verified cleanup
   and zero active allocations. The old task stayed in member history and
   was inaccessible to the new project grant.

   [Executor RC2](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.2)
   observes steps for up to five minutes within the remaining lease budget.
   Both BusyBox and Ubuntu microVMs passed the short reviewed project with
   verified cleanup on this path. The isolated stack covered a 12-second
   script and a timeout. A T3 Code agent submitted the pinned Git project
   using only the five scoped MCP tools. A fresh agent read the same task
   by ID and confirmed the expected result and cleanup without resubmission.

   [RC4](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.4)
   adds bounded status waits, metadata-only reads and temporary running
   output to the agent workflow. My work shows up to 1,024 characters
   of the current script. The isolated stack verified owner isolation,
   repeated steps and sample removal. The signed rollout passed a fresh
   short BusyBox task after disconnect with verified cleanup.

   [RC5](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.5)
   lets the original agent explicitly request a stop during execution.
   The live check stopped a journaled run before its first script. Both
   the owner and submitter saw cancellation and verified deletion. All
   three hosts resumed with no allocations. The isolated stack interrupted
   a running script and verified that the next script never started.
   My work shows the outcome and remains read-only.

   [RC6](https://github.com/bitop-cells/cells-mcp/releases/tag/v0.2.0-rc.6)
   recovers a lost response to a confirmed upload with a read-only receipt
   lookup. A lost artifact response allows one bounded read with a fresh
   key. The isolated stack dropped two upload replies and one download
   reply and verified the exact bytes without repeating a write. A separate
   simulated run transferred 855 chunks with four verified artifacts. The
   live offline task recorded one upload and one receipt digest, returned
   the same report to the member and agent and released the Cell.
   Neither a lost guest acknowledgement nor a crash permits upload replay.

   The isolated stack verified two projects for one owner using separate
   submitters and runners. The owner could read both histories. Neither
   agent could read or stop the other project's tasks. The second agent
   stopped its own observation script before verification began. The
   controller recorded one stop request and verified cleanup.

   Under a temporary offline grant, a real BusyBox microVM completed a
   12-second observation followed by SHA-256 and gzip checks. The agent
   stopped a real Ubuntu microVM during observation. One stop request
   was recorded. Verification never ran and no artifact was produced.
   Both runs exposed matching progress to the owner and submitter. Lists,
   events and metadata-only responses omitted it. Both Cells had matching
   launch and deletion receipts, released ownership and cleared live output.
   After restoring Offline-checks, the owner retained both results and
   the original agent could no longer read the temporary project's tasks.

   The [RC7 planner](https://github.com/bitop-cells/cells-cli/releases/tag/v0.2.0-rc.7)
   ran once on RC6 in a network-disabled Ubuntu microVM. Two independent
   Linux builds produced identical bytes. Both signatures and the downloaded
   release matched the archive used in the 17 isolated checks. The guest ran
   the prebuilt CLI against fictional hosts, verified the placement and
   rejected oversized and malformed requests. All 12 source chunks had
   receipts. The 357-byte plan matched the committed fixture exactly.
   Deletion, quota release, restoration of Offline-checks and owner-only
   access to the temporary result were verified.

   Two live projects for the same owner ran concurrently on separate
   network-disabled BusyBox microVMs. The permanent Kubernetes executor
   ran Offline-checks. A temporary signed Mac executor ran Offline-timeout
   with a separate submitter, journal and quota of one. From the later
   successful launch receipt to the earlier delete request, the Cells
   overlapped for 2.06 seconds. Both submitters saw their own results.
   Cross-project reads were denied, including a read during the active
   observation. After the runs, cross-project cancel requests returned 404.
   Only the isolated stack tested cross-project cancellation during a run.

   Offline-checks passed. The temporary executor reached its 11-second
   deadline during a 12-second observation. It retained the initial log,
   skipped the verification step and collected no artifact. The result
   was `unconfirmed` because the script returned no exit code to the
   executor. Both tasks had verified deletion and released ownership.
   The temporary executor stopped with no pending claim. Restoring the
   original policy denied fresh connections from both temporary identities.
   The owner retained both results, and the permanent submitter could
   still read only its own project. The temporary credentials and cluster
   configuration were removed.

## Networking status

Live means installed on the fleet. Verified trials used temporary
permissions and disposable Cells. Their test routes have been removed.

| Capability | Pilot status |
| --- | --- |
| Controller to host | Live. Authenticated, encrypted worker links. |
| Host to host | Verified private connectivity in both directions on AMD64 workers 01 and 02. |
| Isolated private Cell networking | Live on AMD64 by explicit request. Spark stays offline. |
| Project stream visibility | Agents can check established TCP streams per rule. Members see one total for each project. Neither view measures bandwidth or application health. |
| Agent project networking | RC27 and RC29 verified repeated connections, withdrawal and expiry on one and two workers. Temporary access removed. |
| Operator same-host Cell to Cell | Verified in a temporary two-Cell HTTP trial on worker 01. |
| Operator cross-host Cell to Cell | Verified in a temporary HTTP trial from 01 to 02. |
| Private DNS and service discovery | Prototype verified with temporary grants, including withdrawal. |
| Client to Cell | One-use text preview verified with an HTTP client and then Chromium on private AMD64 Cells. |
| Agent to Cell | RC21–22 provide interactive commands, processes and file transfers. One GET of the service root on port 8080 verified in RC13. The temporary permission was retired. |
| Automatic service registration and removal | RC15 derives task service access from the current assignment and withdraws it on cancellation, completion or expiry. RC27 registers peer names for the duration of each directed grant. Application readiness is separate. |
| Network visibility in the admin console | RC14 service inventory shows the Cell, host, request, usage and expiry. RC20 adds agent and operator requests among the latest 20 fleet operations. Bandwidth and peer traffic remain open. |
| Interactive application previews | RC20 operator CLI renders one reviewed document offline. RC37 verifies a one-use static image in the member workspace in isolation. Interactive member previews and multi-file applications remain open. |
| Scoped port forwarding | RC20 operator CLI supports 1–8 authenticated GETs of the service root via loopback. No TCP tunnel. |
| Configurable network policies | RC20 allows one reviewed HTTP port (1024–65535) per service plan. Task egress and caller overrides remain disabled. RC24 enables a separate approved compute proxy. |

## Remaining work and verification history

5. **Networking.** Keep existing offline grants isolated. Existing private
   worker links and the opt-in package proxy do not provide a general Cell
   network. Prove each connection type with allowed and denied tests.
   - **Host to host.** Private encrypted probes passed in both directions
     between AMD64 workers 01 and 02. Both peers agreed on node identity
     and unexpired keys before and after. [Loopback tests](VERIFICATION.md#worker-transport)
     verified rotation of distinct worker keys against controller pins.
     [RC24](VERIFICATION.md#trusted-outbound-compute-rc24) repeated this
     on a live worker with disposable keys. Enrolled pins stayed unchanged.
   - **Cell to Cell.** The [RC10 diagnostic](https://github.com/bitop-cells/cells-runtime/releases/tag/v0.2.0-rc.10)
     passed on worker 01 and from 01 to 02 using real private BusyBox
     Cells. The [test grant](VERIFICATION.md#private-service-diagnostic)
     used synthetic project and task identities. Two named GETs succeeded
     in each trial. Unknown names, direct IP and the wrong port failed.
     Destination revocation returned HTTP 403 and removing the source grant
     returned NXDOMAIN. All four Cells, temporary units and credentials
     were removed. RC27 verified controller-issued grants and automatic DNS for
     same-worker compute projects. RC29 added one directed rule across two
     workers for an opted-in runner. RC32 added per-rule stream counts for agents.
     RC34 adds read-only totals for linked members.
     A subsequent [isolated controller test](VERIFICATION.md#paired-task-policy)
     checks two task approvals against PostgreSQL and withdraws DNS
     visibility on use. Worker observations and dispatch are simulated.
   - **Client to Cell.** The [RC11 Mac CLI](https://github.com/bitop-cells/cells-cli/releases/tag/v0.2.0-rc.11)
     served a one-use loopback text preview from one private AMD64 Cell.
     A wrong token, foreign Host, Origin and cookie were refused. The
     controller recorded one successful fetch. The listener closed and
     the Cell was deleted. The [trial](VERIFICATION.md#local-operator-preview)
     used an HTTP client. The signed [RC12 patch](https://github.com/bitop-cells/cells-cli/releases/tag/v0.2.0-rc.12)
     adds expiry across sleep, bounded writes, stricter navigation checks
     and local error reporting. It passed local tests without repeating
     the live trial. The [RC16 browser trial](VERIFICATION.md#local-operator-preview)
     verified cookie refusal, literal text rendering and refusal of a
     second visit on a disposable Cell. [RC20 fixtures](VERIFICATION.md#bounded-http-and-app-previews)
     exercise bounded forwarding and an interactive offline document.
     RC30 also verifies the controller and worker link in isolation.
     Both new operator commands still need a live trial.
   - **Agent to Cell.** The [one-use task service](API.md#one-use-task-service)
     passed a [live RC13 trial](VERIFICATION.md#agent-to-cell-service)
     on two private AMD64 microVMs. The approved agent retrieved the
     root on port 8080 once. The controller refused a duplicate and
     revoked unused access on the second task when it was stopped.
     Both Cells and the temporary access were removed. The permanent
     plan stays offline. The [RC14 service inventory](VERIFICATION.md#service-inventory-and-project-navigation)
     gives administrators a read-only view of access and expiry.
     [RC15](VERIFICATION.md#task-service-discovery) adds automatic
     discovery on the submitting agent's task status. The isolated
     test covered cancellation with both used and unused access.
     RC20 binds the service port to the plan. An isolated stack test
     verified a request on port 3001 and denial of overrides and replay.
   - **Long offline tasks.** RC17 adds an [opt-in two-hour ceiling](API.md#extended-offline-task-leases)
     for one supervised task. Approval applies to a specific offline plan.
     Existing grants keep their limits. A [virtual clock test](VERIFICATION.md#extended-offline-tasks)
     exercises 90-minute completion and a timeout with 30 seconds reserved
     for cleanup. This covers the executor timing logic only.
   - **Long-running environments (planned).** Separate the
     [environment lease](DIRECTION.md#environments-that-outlive-a-task)
     from task completion. First prove a two-hour private test server
     survives agent disconnect, a second check and executor restart.
     Then prove a 48-hour test with policy-bounded renewal, explicit stop,
     rejected late renewal, controller outage, host loss, quota accounting
     and verified cleanup. Keep one-shot execution available for task plans.
6. **Artifacts.** Connect [private object storage](REMOTE.md) with scoped
   credentials, encryption, digest verification, owner-only downloads,
   retention and quotas. Test access after expiry and from another account.
7. **Workspaces.** Build on the RC42 image and RC43 templates with private
   dependency caches. An image catalog for managed workers remains open.
8. **My work.** RC14 groups runs by project and attention level. RC18 adds
   [cross-page history search](VERIFICATION.md#cross-page-history-search)
   across up to 2,000 recent summaries. RC23 adds the agent map and Cell list.
   RC31 adds power state and remaining lease time. Add cancellation
   and artifact downloads. Verify keyboard access and phone
   layouts as well as desktop.
9. **Administration.** RC23 prioritizes host availability, capacity, lease expiry and recent activity. Expand project and user policy, quota controls,
   network visibility and audit tools. Preserve the compact fleet layout.
10. **Operations.** Complete alert delivery, centralized logging, offsite
    backups, restore tests and deployment automation. Measure queue delay,
    execution, cleanup and recovery under load.
11. **Deferred expansion.** Revisit cloud providers, GPU capacity and hosted
    service plans once the private workflow is reliable.
12. **Live data-plane execution (RC82–RC86).** Wire the PostgreSQL control-plane
    catalogs into real worker execution: host ext4/ZFS/VirtioFS/NFS persistent
    volumes, shared RWX mounts and S3/RustFS snapshots (`RC82`); a background
    controller reconciler for long-running services with probes, crash-loop
    backoff and host-reboot recovery (`RC83`); dynamic Gateway/reverse-proxy
    HTTPS ingress with TLS and Portal OIDC auth over `wg-cells` (`RC84`);
    dynamic egress policy sync and VPN gateway Cell routing on workers (`RC85`);
    and unified dynamic Identity/Policy auth with downloadable self-service AI
    agent mTLS certificate bundles (`RC86`).
13. **Fleet, runtimes and hardware (RC87–RC90).** Enable production `containerd`
    Cells (`isolation: container`) on live workers (`RC87`); ship a ready-to-deploy
    catalog of Firecracker microVM rootfs images (`ubuntu-dev:24.04` with
    `python3`, `curl`, `wget`, `git`, `nc`, build tools) and pinned `containerd`
    OCI images/starter templates with controller-to-worker image sync (`RC88`);
    wire automated host join approvals, enroll `bitop-spark` into `wg-cells`
    and report live WireGuard RTT (`RC89`); and enable live GPU/iGPU discovery
    and exclusive passthrough on `bitop-spark` (`RC90`).
14. **Human + Admin console parity (RC91–RC93).** Enable policy-checked direct
    browser Cell launch, terminal, files, lease renewal (`RC56`) and suspend/wake
    (`RC57`) for members in `/work` (`RC91`); add remaining Cloud CRUD views
    (Services, Ingress, Snapshots, Compute Pools, Pending Host Approvals) and
    unify MCP compute projects with `cp_project_meshes` (`RC92`); and unify
    `/work` and `/admin` design, add in-place session renewal, align delete
    workflows and complete keyboard/mobile accessibility polish (`RC93`).
15. **Agent and developer experience (RC94).** Split generic MCP state errors
    into distinct `stale_generation`, `cell_stopped`, `cell_not_found` and
    `lease_expired` responses, return specific `preview_cell` refusal codes,
    add optional human-friendly `name` on `create_cell`, report termination
    reasons on `stop_process`, and add bounded per-Cell queueing or retry
    guidance instead of raw `Sandbox busy`.
16. **Cells CNI & L3 overlay networking (RC95–RC96).** Enable users and agents
    to create isolated multi-host Software-Defined Networks (SDNs) over
    `wg-cells` with per-host Cell IPAM CIDRs (`10.96.<n>.0/24`), unified
    Firecracker TAP and containerd veth plumbing, zero-trust directed or opt-in
    private-LAN mode, and default-deny `nftables`/eBPF firewalls blocking host
    LAN, IMDS and cross-tenant traffic (`RC95`); plus per-host
    `*.cells.internal` DNS with stable service routing across restarts and host
    migrations (`RC96`).
17. **Policy engine, instant fork, IDE access and agent security (RC97–RC100,
    RC105).** Embed an AWS IAM/Cedar-style Cloud Policy Engine in `cells-core`
    and `cells-controller` with schema-validated `Permit`/`Forbid`/`RequireApproval`
    rules, org guardrails (SCPs), agent permission boundaries, resource policies,
    explainable denials and an Admin Policy Simulator (`RC105`); add
    Firecracker RAM checkpoint/fork, warm standby pools and HTTP-triggered
    auto-wake (`RC97`); infrastructure-enforced Human-in-the-Loop (HITL)
    approval gates via Portal/Slack/Discord/ntfy (`RC98`); egress-proxy
    credential brokering, outbound DLP scanning and replayable agent session
    flight recording (`RC99`); and `cells-ctl ssh` / `port-forward` tunnels for
    VS Code Remote-SSH, Cursor and Zed (`RC100`).
18. **App deploys, integrations and control-plane HA (RC101–RC104).** Ship a
    curated one-click multi-service Stack Catalog alongside declarative
    `cells.yaml` / Compose-style stacks, Git webhook deploys and ephemeral PR
    previews (`RC101`); integrate VictoriaLogs/Loki centralized logs, OTLP
    telemetry, alert webhooks and per-tenant usage metering (`RC102`); integrate
    external secrets managers (Infisical/OpenBao) plus a private OCI registry
    (Zot/Harbor) and sandboxed BuildKit image builder (`RC103`); and deliver
    PostgreSQL-backed portal sessions, HA leader-elected controllers, rolling
    host maintenance and automated weekly DR restore drills (`RC104`).

For each release, review the affected backend and UI, address findings,
record the [verification](VERIFICATION.md) evidence and distinguish offline
tests from live checks. Verify the signed artifacts and running digests,
then verify the affected workflow and rollback path before moving on.
