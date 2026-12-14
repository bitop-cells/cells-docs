# Cells product direction

The primary user of the Cells API is a coding agent. A person should be
able to ask their agent to run a task and come back for the result without
opening a console. A **Cell** is a leased Linux environment. A **task**
is work performed there. A report can outlive the Cell. A developer may
also want the Cell to stay available after a task finishes.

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

1. **Validate the admin pilot.** Coordinate the signed controller and
   named manager rollout, then exercise an approved disposable Cell.
   Verify denial paths, audit attribution and recovery. Keep the viewer
   read-only and preserve existing workloads.
2. **Prove the agent workflow.** Start with placement preview through
   MCP. Add scoped execution of one reviewed test fixture, a durable
   task ID, status, a bounded report and cleanup. Check that reconnecting
   cannot duplicate execution or extend the lease. Reuse controller
   operations for CLI, MCP and web clients.
3. **Connect My work.** Expose an owner-scoped task list and details from
   the controller. Test isolation with two owners and their agents before
   connecting the personal view. Ship a readable task summary before
   adding user actions. Keep a browser terminal optional for debugging.
4. **Expand access and operations.** Add richer workspace tools, fleet
   operations and shared sign-in as separate capabilities. Keep private
   controller and worker listeners behind the authenticated service.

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
are live through Authentik with separate controller identities. See the
[delivery roadmap](ROADMAP.md) for verification status and remaining work.
