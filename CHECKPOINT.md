# Bitop Cells — Pause & Resume Checkpoint (2026-12-15)

Work on the expanded self-hosted Cloud Platform roadmap was paused cleanly at this checkpoint so the project can be resumed (or torn down) cleanly at any time.

## Repository HEADs Pushed to GitHub (`main`)

| Repository | HEAD Commit | Latest Features Included (Verified Locally & Pushed) |
| --- | --- | --- |
| `cells-core` | `0385ea97042c8f9b2d191831802e0e941ecfbae3` | `RC94` preview `PolicyReason`, `RC95–RC96` SDN/IPAM/nftables/`*.cells.internal` DNS contracts (`sdn` feature), `RC105` AWS IAM/Cedar Cloud Policy Engine (`policy-engine` feature) |
| `cells-runtime` | `7cb1d33eb6a3e781f0c8d6526fb6768bc887c78a` | `RC82` host volume/RWX/snapshot/orphan dataplane, `RC85` egress policy sync, `RC88` worker image cache sync + `deploy/build-ubuntu-dev-rootfs.sh`, `RC89` live WireGuard handshake age & RTT, `RC90` NVIDIA/iGPU discovery & 1:1 exclusive locking, `RC95–RC96` scoped `*.cells.internal` UDP DNS responder |
| `cells-controller` | `eb1ecd8511b73c5b7ebe8801ff07a3320a25631b` | `RC82` storage dataplane Hub dispatch, `RC83` background long-running service reconciler, `RC84` Gateway ingress (Traefik/Caddy renderer + opt-in HTTP/WS reverse proxy), `RC85` egress sync, `RC86` dynamic identity & self-service agent mTLS cert bundles, `RC88` curated starter catalog seeding & image sync, `RC89` dynamic host join tokens & CSR/mTLS approval, `RC90` GPU scheduling (`gpu-eval`), `RC91` policy-checked `POST /v1/workspace/cells`, `RC94` specific preview policy reasons, `RC95–RC96` SDN/host-subnet/DNS APIs (`sdn`), `RC105` IAM Policy Engine & Simulator APIs (`policy-engine`) |
| `cells-web` | `4b60b84d7a7f9eb6136fddecfef0a3c92e10917e` | `RC86` self-service agent MCP bundle download, `RC89` Admin "Add Host" join-command generator & pending host approvals, `RC91–RC93` Member direct launch wizard (presets + image picker), Member Services/Ingress/Snapshots/RWX CRUD, Admin Compute Pools CRUD, unified live MCP + control-plane Projects, `POST /api/session/renew` in-place session renewal & mobile/theme polish, `RC105` Admin Policy Editor & interactive Policy Simulator |
| `cells-mcp` | `cc5e0b13b90033871864d405c30599e810fe65dd` | `RC94` distinct MCP error states (`cell_not_found`, `cell_stopped`, `stale_generation`, `lease_expired`, `configuration_changed`), bounded async per-Cell lock queueing (`cell_busy`), optional human-friendly `name` on `create_cell`, `exit_code`/`signal`/`exit_reason` on `stop_process`, and specific `preview_cell` refusal reasons |
| `cells-cli` | `3bd261d12b650e02934abab4320806e178be1ddc` | `RC89` 1-command worker installer (`deploy/install-worker.sh`) & `cells-ctl join --enroll` |
| `cells-agent` | `e205db0187c28b8836e1effd5fec57ffb42fc43f` | Stable enrolled worker link/agent |

All sibling CI workflows (`cells-mcp`, `cells-runtime`, `cells-controller`, `cells-web`) pin `cells-core` at `0385ea97042c8f9b2d191831802e0e941ecfbae3`.

## Roadmap Status at Pause

- **Implemented, unit/integration-verified, and pushed to `main` (not yet deployed live):**
  - **Stage 13 (`RC82–RC86`)**: Complete (storage dataplane, service reconciler, Gateway ingress, dynamic egress sync, dynamic identity & agent cert minting).
  - **Stage 14 (`RC88`, `RC89`, `RC90`)**: Complete in Git (`RC87` production `containerd` worker pool rollout remains).
  - **Stage 15 (`RC91–RC93`)**: Complete (Member launch/workspace, complete Cloud CRUD UIs, in-place session renewal & polish).
  - **Stage 16 (`RC94`)**: Complete (MCP error specificity, per-Cell queueing, named Cells, specific preview reasons).
  - **Stage 17 (`RC95–RC96`)**: Complete (User/project SDNs over WireGuard, per-host IPAM, default-deny nftables, scoped `*.cells.internal` DNS).
  - **Stage 18 (`RC105`)**: Complete (AWS IAM/Cedar-style Cloud Policy Engine & Admin Policy Simulator).

- **Queued / Not Started (9 milestones remaining):**
  - `RC87`: Promote `--features containers` and `containerd` pools onto live workers.
  - `RC97`: Firecracker RAM checkpoint/fork, warm standby pools & HTTP auto-wake.
  - `RC98`: Human-in-the-Loop (HITL) approval gates (Portal/Slack/Discord/ntfy).
  - `RC99`: Egress-proxy credential brokering, outbound DLP & session flight recorder.
  - `RC100`: Direct human IDE & CLI tunnels (`cells-ctl ssh` & `port-forward`).
  - `RC101`: Curated Stack Catalog, declarative `cells.yaml` deploys & PR previews.
  - `RC102`: Centralized logs (VictoriaLogs/Loki), OTLP telemetry, webhooks & metering.
  - `RC103`: External secrets manager (Infisical/OpenBao) & private OCI registry + BuildKit builder.
  - `RC104`: Control-plane HA, PostgreSQL portal sessions, rolling host maintenance & automated DR drills.

## Live Cluster State (Untouched at Pause)

- Kubernetes namespace `bitop-cells` on `admin@bitop-talos` (GitOps repo `~/homelab/bitop-talos-cells` at `2bb2880`) is still running the pre-Wave-1 Cloud Platform builds:
  - `cells-controller`: `ghcr.io/ncecere/bitop-cells-controller@sha256:120272eaf118d474dfe29b2e2ae5e9de25b6a7fde84db4a559b5a49420e370be`
  - `cells-web`: `ghcr.io/ncecere/bitop-cells-portal@sha256:e18f53b53e2c26e439f7ac995559317524a56725659a7e3e9af4238b67f85871`
  - All 6 deployments (`cells-controller`, `cells-docs`, `cells-executor`, `cells-monitor`, `cells-web`, `cells-website`) were `1/1 Running` with 4/4 workers connected and 0 active Cells.
- None of the Wave 1 / Wave 2 commits (`RC82–RC86`, `RC88–RC96`, `RC105`) have been dual-signed or deployed to Kubernetes or the worker hosts yet.

## How to Resume Later

1. Verify GitHub Actions CI is green across `cells-core`, `cells-mcp`, `cells-runtime`, `cells-controller`, `cells-web`, `cells-cli`, and `cells-docs`.
2. Build and dual-sign (Ed25519 + ML-DSA-65) Linux `amd64` releases for `cells-controller` (enabling `--features pg,alerts,control-plane,storage-catalog,catalog,net-plane,long-services,gpu-eval,sdn,policy-engine` and optionally `containers`), `cells-web`, and `cells-runtime`/`cells-agent`.
3. Update `~/homelab/bitop-talos-cells` manifests and deploy `cells-controller` via Kustomize (`kubectl --context admin@bitop-talos apply -k ~/homelab/bitop-talos-cells/kubernetes/platform/bitop-cells/controller/`) plus `cells-web` (`workload.yaml`).
4. Pick up the remaining queued milestones (`RC87`, `RC97–RC104`) or clean up scratch directories under `/home/nick/.t3/projects/bitop-cells-verification` on `bitop-coder-00..03`.
