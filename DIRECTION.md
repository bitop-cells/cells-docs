# Cells product direction

**Give a coding agent a Linux VM on demand.** A Cell is the computer.
The agent runs on the developer's machine and uses MCP to create a Cell,
run commands, move files, start services and return to the same computer.
The agent can decide what to do next from the previous result. A task is
an optional workflow for repeatable, preconfigured work.

## First experience

Ask the agent to build an app, seed PostgreSQL and leave a running preview.
The agent starts with one machine. It runs a database, API and web server
there, changes the code after a failed test and checks the fix against the
same database. It disconnects and later resumes by Cell ID. The developer
can inspect the same VM through a browser terminal, files, logs and an
authenticated application preview. Measure time from the agent's request
to the first successful command, including placement and boot.

Keep the lifecycle explicit. Disconnect leaves processes running. Stop ends
processes and retains the disk. Start boots the retained disk with a new
generation and the original expiry. Explicit deletion or lease expiry
removes the disk. Durable storage beyond that boundary is future work.
The guest privilege model is undecided.

For a split deployment, the agent creates three Cells in a project.
The web service can call the API by its private DNS name. The API holds
the database credentials and connects to PostgreSQL over TCP. Only the
frontend needs a human preview URL. Every connection needs an explicit
source, destination and port policy. Project names alone convey no access.

## Network profiles

| Profile | Intended behavior |
| --- | --- |
| Internet | Default for trusted development. Outbound internet plus authorized project connections. Protect the host, control plane, metadata endpoints and private infrastructure. |
| Private | Authorized project connections and private DNS only. |
| Isolated | Local processes can talk over loopback. No external traffic. |

The [operator trial](VERIFICATION.md#live-compute-and-project-network)
verified public HTTPS downloads through a proxy and private project TCP
connections on three disposable VMs. [RC24](VERIFICATION.md#trusted-outbound-compute-rc24) moved approved
public CONNECT access to the controller and workers. [RC29](VERIFICATION.md#two-worker-relay-rc29)
verified two Cells on separate workers with the controller relaying one
directed TCP rule. The controller can read those bytes. The three-Cell
workflow with automatic placement and a human preview is still a goal.

Internet access does not publish a listener. Preview links and forwarding
have their own audience, ports, expiry and revocation. The legacy single sandbox and ordinary tasks stay isolated. Never silently relax an existing project's network policy.

## Environments that outlive a task

Consider a developer asking an agent to start a test server, run checks
every hour for two days and leave time to inspect a failure. Keep one
environment under a stable ID. Record each check as a separate task.
The server continues between checks, even while the agent is disconnected.
This is a proposed workflow. Today the operator can request a Cell for up
to 24 hours. Standard delegated tasks have a one-hour limit. An explicitly
approved offline plan can allow two hours for a single task. The executor
requests deletion when the task ends. Restarting a Cell does not extend it.

Start with a fixed multi-hour lease. The controller must persist the
owner, project, allowed actions, Cell generation, resource charge, expiry
and hard end time separately from individual checks. Reconnect by ID
without launching again. Check access on every action. Keep network
permissions separate and short-lived, even for a long-running server.
An agent should never need an open chat or a continuously polling client.

For multi-day use, make renewal an explicit policy decision. A trusted
controller can renew on a schedule within a pre-approved window while
the owner is away. Require an active grant, available quota and a matching
worker acknowledgement. An ambiguous acknowledgement needs reconciliation.
The worker must enforce its last confirmed expiry during an outage.
Stop and revocation take precedence over renewal. Never silently recreate
a lost guest or claim its memory and scratch disk survived host failure.

The [interactive environment example](design/environments.html) uses simulated data.
In **My work**, show active environments per project with last confirmed
health, time remaining, associated tasks and a stop action. Distinguish
stopping one check from releasing the environment. Show cleanup separately
and retain the resource charge until release is confirmed.

## One task, three perspectives

Consider a developer asking an agent to run gateway integration tests on
a specific revision and return a report.

- **The agent** checks whether the request fits policy, obtains a bounded
  lease, runs the tests, collects the report and confirms cleanup. It can
  disconnect and resume by task ID. Each step uses a typed operation.
- **The developer** opens **My work** to see what needs attention, what is
  running and what finished. A failed test links to the relevant result.
  An unavailable worker shows when the task was last verified. They should
  never have to interpret CPU reservations to understand test progress.
- **The platform admin** uses the existing compact console to inspect the
  fleet, trace requests, manage leases and control host admission. Keep the
  inventory tree, resource tabs, capacity views and task history here.

## Personal view

Start with a read-only, mobile-friendly list grouped around the person's
work. Use plain language, a short summary and optional details. Show the
project, agent, latest verified step, time and result when available. Put
Cell IDs, lease details and diagnostic references behind a disclosure.
Keep reports available only for their authorized retention period.

The [interactive concept](design/my-work.html) uses illustrative records
and no network requests. It can be opened locally in a browser. It does
not grant access or describe a deployed service.

## Build order

1. **Interactive compute.** Prove rapid launch, repeated commands, file
   exchange, reconnect, stop, start, deletion, expiry and recovery. Keep
   credentials in a trusted launcher. Preserve the existing task path.
2. **Connectivity.** Deliver the three network profiles, private DNS,
   service-to-service TCP, local forwarding and revocable HTTPS previews.
3. **Human access.** Put active Cells first in My work and add terminal,
   file browser, logs, metrics and previews alongside task history.
4. **Reusable environments.** Templates, verified development images,
   snapshots, clones, persistent volumes and storage independent of a VM.
5. **Teams and agents.** Project-scoped credentials, secrets, resource
   budgets, audit history and explicit handoff between agents.
6. **Automation.** Use the same controller for CLI, MCP, API and SDKs.
   Support events, scheduling and reproducible multi-Cell deployments.
7. **Capacity and durability.** Evaluate automatic suspension, wake on
   demand, durable identities, GPU capacity and additional providers.

Enforce identity, isolation, quota and expiry at every stage. See the
[delivery roadmap](ROADMAP.md) for the status of each pilot.

## What the controller must know

Today the [private API](API.md) records the acting principal and allocation
ownership. Its fleet viewer has broad visibility. A runner can look up an
owned Cell but cannot list a person's delegated tasks. An operation marked
`ok` can still contain a failing test exit code.

- Bind the authenticated **owner**, the delegated **agent identity** and
  the allowed scope and expiry in the controller. Record those identities
  with a stable task ID. Correlate it with individual request IDs, Cell ID
  and generation. Never trust an owner supplied by a browser or agent.
- Authorize list, detail, updates and artifact reads separately on the
  server. A person must never receive another person's tasks, even by
  directly requesting a known ID. Never send fleet inventory to a personal
  client for filtering. A shared service identity alone cannot prove ownership.
- Track task outcome, lease state and cleanup independently. A test failure
  can have a valid report and successful cleanup. An unreachable host leaves
  cleanup unconfirmed. An interrupted request must be reconciled before retry.
- Require the same authorization and audit checks across interfaces.
  No host credentials, unrestricted operator proxy or browser session
  should be necessary for an agent to complete the demo.

## Current application checkpoint

The [controller task protocol](API.md#delegated-tasks), MCP submitter and
separate executor passed an isolated integration test. The submitting
process exited before execution and recovered the verified result later.
The test used PostgreSQL and a simulated worker. The [personal portal](REMOTE.md)
read that result after a signed OIDC login with a temporary provider.
Two owners and three agents exercised isolation. One owner could see both
projects while each agent could see only its own tasks. Each submitter
has one approved plan with a dedicated runner and executor.

In the December 13, 2026 private pilot, a separately started executor
completed a submitted task on a real BusyBox microVM. The controller kept
the report and verified deletion. This was a one-off run. The supervised
executor now runs in Kubernetes and completed a separate offline project. The personal and administrative views
use OpenID Connect with separate controller identities. See the
[delivery roadmap](ROADMAP.md) for verification status and remaining work.
