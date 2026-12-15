export type PacketTone = 'control' | 'traffic' | 'storage' | 'security';

export interface DiagramNode {
  id: string;
  x: number;
  y: number;
  w: number;
  h: number;
  title: string;
  subtitle: string;
  zone: 'client' | 'control' | 'infra';
  badge?: string;
  tone?: 'default' | 'active' | 'success' | 'warn' | 'muted';
  chips?: string[];
}

export interface DiagramEdge {
  id: string;
  d: string;
  tone: PacketTone;
  label?: string;
  labelX?: number;
  labelY?: number;
  dashed?: boolean;
  active?: boolean;
  packet?: boolean;
  reverse?: boolean;
}

export interface DiagramStep {
  name: string;
  title: string;
  copy: string;
  why: string;
  calls: string[];
  result: string;
  statusBanner: string;
  nodes: DiagramNode[];
  edges: DiagramEdge[];
}

export interface DiagramSpec {
  id: string;
  eyebrow: string;
  heading: string;
  summary: string;
  leftZoneLabel: string;
  rightZoneLabel: string;
  rightZoneTag: string;
  legend: Array<[PacketTone, string]>;
  steps: DiagramStep[];
}

export const DIAGRAMS: Record<string, DiagramSpec> = {
  'cell-lifecycle': {
    id: 'cell-lifecycle',
    eyebrow: 'Interactive walkthrough',
    heading: 'One platform. MicroVMs and container Cells.',
    summary:
      'Step through how an AI agent or human launches isolated compute, connects private services, suspends idle resources, and verifies cleanup.',
    leftZoneLabel: 'YOUR CLIENT',
    rightZoneLabel: 'YOUR INFRASTRUCTURE',
    rightZoneTag: 'PRIVATE BY DEFAULT · LEASE ENFORCED',
    legend: [
      ['control', 'Control / MCP call'],
      ['traffic', 'Private mesh traffic'],
      ['storage', 'Files & scratch disk'],
      ['security', 'Policy & lease gate'],
    ],
    steps: [
      {
        name: 'Launch',
        title: 'Validate policy and boot two Cells',
        copy: 'Your agent (via MCP) or human (via My work) requests two Cells. The controller checks quotas, pinned image digests, and schedules them on an accepting worker.',
        why: 'Every launch is gated by PostgreSQL advisory locks and explicit idempotency keys before any worker allocates CPU, RAM, or disk.',
        calls: ['preview_cell', 'create_cell'],
        result: '2 Cells running · gen 1',
        statusBanner: 'Quota 2 / 4 slots · TLS 1.3 X25519MLKEM768',
        nodes: [
          { id: 'client', x: 24, y: 54, w: 190, h: 112, title: 'Agent / Portal', subtitle: 'MCP stdio or OIDC session', zone: 'client', badge: 'runner', tone: 'active', chips: ['create_cell', 'idempotency-key'] },
          { id: 'ctrl', x: 280, y: 54, w: 196, h: 112, title: 'cells-controller', subtitle: 'PostgreSQL 18 ledger', zone: 'control', badge: '2 / 4 slots', tone: 'active', chips: ['advisory lock', 'quota ok'] },
          { id: 'w1', x: 542, y: 34, w: 230, h: 68, title: 'web · MicroVM', subtitle: 'Firecracker · own kernel', zone: 'infra', badge: 'running', tone: 'success', chips: ['/work 4 GiB', 'gen 1'] },
          { id: 'w2', x: 542, y: 120, w: 230, h: 68, title: 'api · Container Cell', subtitle: 'containerd + runc · no Docker', zone: 'infra', badge: 'running', tone: 'success', chips: ['ro-rootfs', 'gen 1'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 110 L 280 110', tone: 'control', active: true, packet: true, label: 'POST /v1/cells', labelX: 247, labelY: 98 },
          { id: 'e2', d: 'M 476 92 C 508 92, 510 68, 542 68', tone: 'security', active: true, packet: true },
          { id: 'e3', d: 'M 476 128 C 508 128, 510 154, 542 154', tone: 'security', active: true, packet: true },
          { id: 'e4', d: 'M 657 102 L 657 120', tone: 'traffic', dashed: true, label: 'no route', labelX: 696, labelY: 115 },
        ],
      },
      {
        name: 'Run',
        title: 'Upload code and start processes',
        copy: 'The client streams chunked archives into /work and starts background processes. Grouping Cells into a project still grants zero network access between them.',
        why: 'Files are verified by SHA-256 and stay isolated on each Cell’s dedicated scratch volume. Nothing opens on the network until explicitly approved.',
        calls: ['set_project', 'upload_file', 'start_process', 'check_port'],
        result: 'web :3000 · api :8000',
        statusBanner: 'Project: store · Both ports listening locally',
        nodes: [
          { id: 'client', x: 24, y: 54, w: 190, h: 112, title: 'Agent / Portal', subtitle: 'Chunked SHA-256 upload', zone: 'client', badge: 'uploading', tone: 'active', chips: ['upload_file', 'start_process'] },
          { id: 'ctrl', x: 280, y: 54, w: 196, h: 112, title: 'cells-controller', subtitle: 'Routes commands by Cell ID', zone: 'control', badge: 'project: store', tone: 'default', chips: ['gen 1 fence', 'no grant'] },
          { id: 'w1', x: 542, y: 34, w: 230, h: 68, title: 'web · :3000', subtitle: '/work/app unpacked', zone: 'infra', badge: 'ready', tone: 'success', chips: ['loopback only'] },
          { id: 'w2', x: 542, y: 120, w: 230, h: 68, title: 'api · :8000', subtitle: '/work/api listening', zone: 'infra', badge: 'ready', tone: 'success', chips: ['loopback only'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 110 L 280 110', tone: 'storage', active: true, packet: true, label: 'chunks', labelX: 247, labelY: 98 },
          { id: 'e2', d: 'M 476 92 C 508 92, 510 68, 542 68', tone: 'storage', active: true, packet: true },
          { id: 'e3', d: 'M 476 128 C 508 128, 510 154, 542 154', tone: 'storage', active: true, packet: true },
          { id: 'e4', d: 'M 657 102 L 657 120', tone: 'traffic', dashed: true, label: 'blocked', labelX: 696, labelY: 115 },
        ],
      },
      {
        name: 'Connect',
        title: 'Open a directed private mesh rule',
        copy: 'The runner requests one directed rule: web → api on TCP 8000. Only that exact port opens inside the private project mesh, with live stream visibility.',
        why: 'Rules are one-directional, port-scoped, and time-bounded (or policy-bound for long-running stacks). Neither service is exposed publicly.',
        calls: ['connect_project', 'list_project_streams', 'exec_cell'],
        result: 'web → api · TCP 8000',
        statusBanner: 'Direct private route active · 1 open TCP stream',
        nodes: [
          { id: 'client', x: 24, y: 54, w: 190, h: 112, title: 'Agent / Portal', subtitle: 'Verifies live stream count', zone: 'client', badge: '1 stream', tone: 'default', chips: ['connect_project', 'exec_cell'] },
          { id: 'ctrl', x: 280, y: 54, w: 196, h: 112, title: 'cells-controller', subtitle: 'Issues signed mesh grant', zone: 'control', badge: 'grant active', tone: 'active', chips: ['web → api:8000'] },
          { id: 'w1', x: 542, y: 34, w: 230, h: 68, title: 'web · :3000', subtitle: 'Dials api.store:8000', zone: 'infra', badge: 'tx', tone: 'success', chips: ['10.200.0.2'] },
          { id: 'w2', x: 542, y: 120, w: 230, h: 68, title: 'api · :8000', subtitle: 'Accepts rule traffic', zone: 'infra', badge: 'rx', tone: 'success', chips: ['10.200.0.3'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 110 L 280 110', tone: 'control', active: true, label: 'grant', labelX: 247, labelY: 98 },
          { id: 'e2', d: 'M 476 92 C 508 92, 510 68, 542 68', tone: 'control', dashed: true },
          { id: 'e3', d: 'M 476 128 C 508 128, 510 154, 542 154', tone: 'control', dashed: true },
          { id: 'e4', d: 'M 657 102 L 657 120', tone: 'traffic', active: true, packet: true, label: 'TCP 8000', labelX: 698, labelY: 115 },
        ],
      },
      {
        name: 'Suspend / Wake',
        title: 'Release idle CPU/RAM while keeping /work',
        copy: 'Idle Cells can suspend to release host CPU and RAM while retaining /work scratch storage and the original hard lease. Waking bumps generation from 1 to 2.',
        why: 'Generation fencing prevents stale delayed commands from an earlier boot from executing after wake, and leases never silently extend past policy ceilings.',
        calls: ['suspend_cell', 'wake_cell', 'sandbox_status'],
        result: 'CPU freed · woke at gen 2',
        statusBanner: 'Idle suspend releases compute · /work retained · gen 1 → 2',
        nodes: [
          { id: 'client', x: 24, y: 54, w: 190, h: 112, title: 'New Chat / Portal', subtitle: 'Reconnects by Cell ID', zone: 'client', badge: 'gen 2', tone: 'active', chips: ['wake_cell', 'sandbox_status'] },
          { id: 'ctrl', x: 280, y: 54, w: 196, h: 112, title: 'cells-controller', subtitle: 'Fences stale gen 1 calls', zone: 'control', badge: 'gen 1 → 2', tone: 'active', chips: ['same expires_at'] },
          { id: 'w1', x: 542, y: 34, w: 230, h: 68, title: 'web · Woke', subtitle: '0 → 1 vCPU restored', zone: 'infra', badge: 'gen 2', tone: 'success', chips: ['/work intact'] },
          { id: 'w2', x: 542, y: 120, w: 230, h: 68, title: 'api · Suspended', subtitle: '0 vCPU · 0 MiB RAM', zone: 'infra', badge: 'suspended', tone: 'warn', chips: ['/work retained'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 110 L 280 110', tone: 'security', active: true, packet: true, label: 'wake gen 1', labelX: 247, labelY: 98 },
          { id: 'e2', d: 'M 476 92 C 508 92, 510 68, 542 68', tone: 'security', active: true, packet: true },
          { id: 'e3', d: 'M 476 128 C 508 128, 510 154, 542 154', tone: 'storage', dashed: true },
        ],
      },
      {
        name: 'Release',
        title: 'Save results and verify zero-leak cleanup',
        copy: 'The client downloads artifacts, closes project routes, and deletes both Cells. Quota slots return only after workers confirm both unit and scratch disk removal.',
        why: 'Uncertain or partial deletions stay charged until reconciled against the worker—capacity never drifts and orphan disks are never silently forgotten.',
        calls: ['download_file', 'disconnect_project', 'delete_cell'],
        result: '0 slots used · disk_removed=true',
        statusBanner: 'disk_removed=true · unit_removed=true · 100% capacity free',
        nodes: [
          { id: 'client', x: 24, y: 54, w: 190, h: 112, title: 'Agent / Portal', subtitle: 'Artifacts saved locally', zone: 'client', badge: 'clean', tone: 'success', chips: ['download_file', 'delete_cell'] },
          { id: 'ctrl', x: 280, y: 54, w: 196, h: 112, title: 'cells-controller', subtitle: 'Releases quota after proof', zone: 'control', badge: '0 / 4 slots', tone: 'success', chips: ['verified cleanup'] },
          { id: 'w1', x: 542, y: 34, w: 230, h: 68, title: 'web · Removed', subtitle: 'Unit & disk destroyed', zone: 'infra', badge: 'deleted', tone: 'muted', chips: ['disk_removed'] },
          { id: 'w2', x: 542, y: 120, w: 230, h: 68, title: 'api · Removed', subtitle: 'Unit & disk destroyed', zone: 'infra', badge: 'deleted', tone: 'muted', chips: ['unit_removed'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 110 L 280 110', tone: 'storage', active: true, packet: true, reverse: true, label: 'receipt', labelX: 247, labelY: 98 },
          { id: 'e2', d: 'M 476 92 C 508 92, 510 68, 542 68', tone: 'control', active: true, packet: true, reverse: true },
          { id: 'e3', d: 'M 476 128 C 508 128, 510 154, 542 154', tone: 'control', active: true, packet: true, reverse: true },
        ],
      },
    ],
  },

  'long-running-stack': {
    id: 'long-running-stack',
    eyebrow: 'Service stack architecture',
    heading: 'Persistent services, shared RWX volumes & Gateway Ingress.',
    summary:
      'See how multi-service stacks run indefinitely with restart policies, atomic shared storage, TLS Gateway Ingress routes, and kill-switch VPN egress.',
    leftZoneLabel: 'CLIENTS & INGRESS',
    rightZoneLabel: 'LONG-RUNNING SERVICE STACK',
    rightZoneTag: 'INDEFINITE LIFETIME · AUTO-RECOVER',
    legend: [
      ['control', 'Reconciler & probes'],
      ['traffic', 'TLS Ingress / HTTPS'],
      ['storage', 'Shared RWX /data'],
      ['security', 'Kill-switch VPN egress'],
    ],
    steps: [
      {
        name: 'Shared RWX',
        title: 'Mount one POSIX RWX volume across Cells',
        copy: 'Multiple services attach the same VirtioFS or NFS ReadWriteMany volume under a common /data root with uniform UID/GID mapping for instant atomic renames and hardlinks.',
        why: 'Single-filesystem hardlinks move gigabytes in milliseconds without copying disk blocks, while host paths stay strictly confined under /srv/cells/shared/.',
        calls: ['POST /v1/workspace/storage/volumes', 'validate_shared_attachments'],
        result: 'RWX /data mounted · hardlinks ok',
        statusBanner: 'Shared backend: virtiofs · uid=1000 gid=1000 · same-fs atomic rename',
        nodes: [
          { id: 'gw', x: 24, y: 66, w: 185, h: 92, title: 'Portal / Agent', subtitle: 'Declares stack blueprint', zone: 'client', badge: 'member', tone: 'active', chips: ['rwx 200 GiB'] },
          { id: 'ctrl', x: 266, y: 34, w: 205, h: 68, title: 'app-web · Service', subtitle: 'Mounts /data (rwx)', zone: 'infra', badge: 'running', tone: 'success', chips: ['uid 1000'] },
          { id: 'wrk', x: 266, y: 120, w: 205, h: 68, title: 'worker · Service', subtitle: 'Mounts /data (rwx)', zone: 'infra', badge: 'running', tone: 'success', chips: ['uid 1000'] },
          { id: 'vol', x: 540, y: 58, w: 232, h: 108, title: 'Shared Volume · RWX', subtitle: '/srv/cells/shared/stack-data', zone: 'control', badge: 'virtiofs', tone: 'active', chips: ['atomic rename(2)', 'quota checked'] },
        ],
        edges: [
          { id: 'e1', d: 'M 209 112 L 266 68', tone: 'control', active: true },
          { id: 'e2', d: 'M 209 112 L 266 154', tone: 'control', active: true },
          { id: 'e3', d: 'M 471 68 L 540 94', tone: 'storage', active: true, packet: true, label: '/data', labelX: 505, labelY: 70 },
          { id: 'e4', d: 'M 471 154 L 540 130', tone: 'storage', active: true, packet: true, label: '/data', labelX: 505, labelY: 154 },
        ],
      },
      {
        name: 'Auto-Restart',
        title: 'Health probes, backoff, and reboot recovery',
        copy: 'The controller runs TCP/HTTP health probes and reconciles unhealthy or exited services using capped exponential backoff (5s → 300s) and automatic post-reboot recovery.',
        why: 'Long-running services outlive short ephemeral leases while preserving strict crash-loop ceilings and immutable PostgreSQL audit trails.',
        calls: ['POST /v1/workspace/services', 'plan_reconcile'],
        result: 'Healthy · backoff 5s..300s',
        statusBanner: 'RestartPolicy: always · HTTP /healthz 200 OK · auto_recover_on_reboot=true',
        nodes: [
          { id: 'gw', x: 24, y: 56, w: 196, h: 110, title: 'Service Reconciler', subtitle: 'cells-controller + PG 18', zone: 'control', badge: 'watching', tone: 'active', chips: ['HTTP /healthz', '5s→300s'] },
          { id: 's1', x: 290, y: 34, w: 215, h: 68, title: 'app-web · Healthy', subtitle: 'Indefinite lease · gen 3', zone: 'infra', badge: '200 OK', tone: 'success', chips: ['restart: always'] },
          { id: 's2', x: 290, y: 120, w: 215, h: 68, title: 'worker · Recovering', subtitle: 'Restarting after crash', zone: 'infra', badge: 'backoff 10s', tone: 'warn', chips: ['attempt 2/5'] },
          { id: 'vol', x: 562, y: 58, w: 210, h: 108, title: 'Shared /data', subtitle: 'Survives restarts & reboots', zone: 'infra', badge: 'retained', tone: 'success', chips: ['zero data loss'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 90 L 290 68', tone: 'control', active: true, packet: true, label: 'probe', labelX: 255, labelY: 68 },
          { id: 'e2', d: 'M 220 132 L 290 154', tone: 'control', active: true, packet: true, label: 'restart', labelX: 255, labelY: 156 },
          { id: 'e3', d: 'M 505 68 L 562 94', tone: 'storage', active: true },
          { id: 'e4', d: 'M 505 154 L 562 130', tone: 'storage', dashed: true },
        ],
      },
      {
        name: 'Gateway Ingress',
        title: 'Expose HTTPS subdomains with TLS & auth',
        copy: 'Bind a subdomain under your allowed_domains suffix to a service port. The Gateway terminates TLS and enforces Portal OIDC, Team-only, mTLS, or Public access before forwarding.',
        why: 'PostgreSQL enforces UNIQUE (hostname, path_prefix) to stop cross-tenant subdomain hijacking, and deleting a service referenced by an active route is refused (409).',
        calls: ['POST /v1/workspace/ingress', 'validate_route_hostname'],
        result: 'https://app.home.example.org',
        statusBanner: 'TLS: edge · Auth: portal-oidc · Anti-hijack UNIQUE(host, path)',
        nodes: [
          { id: 'usr', x: 24, y: 56, w: 185, h: 110, title: 'Human Browser', subtitle: 'HTTPS request', zone: 'client', badge: 'TLS 1.3', tone: 'active', chips: ['app.home.example'] },
          { id: 'gw', x: 274, y: 56, w: 205, h: 110, title: 'Gateway Ingress', subtitle: 'TLS + Portal OIDC check', zone: 'control', badge: 'auth ok', tone: 'active', chips: ['suffix allowlist', 'UNIQUE host'] },
          { id: 's1', x: 546, y: 34, w: 226, h: 68, title: 'app-web · :8080', subtitle: 'Receives proxied HTTP', zone: 'infra', badge: 'routed', tone: 'success', chips: ['private IP only'] },
          { id: 's2', x: 546, y: 120, w: 226, h: 68, title: 'worker · Internal', subtitle: 'No ingress route bound', zone: 'infra', badge: 'private', tone: 'muted', chips: ['mesh only'] },
        ],
        edges: [
          { id: 'e1', d: 'M 209 111 L 274 111', tone: 'traffic', active: true, packet: true, label: 'HTTPS', labelX: 241, labelY: 98 },
          { id: 'e2', d: 'M 479 92 C 510 92, 514 68, 546 68', tone: 'traffic', active: true, packet: true, label: ':8080', labelX: 512, labelY: 66 },
          { id: 'e3', d: 'M 659 102 L 659 120', tone: 'control', dashed: true },
        ],
      },
      {
        name: 'VPN & Egress',
        title: 'Route selected Cells through a kill-switch VPN gateway',
        copy: 'Services that need custom TCP/UDP egress or VPN isolation route exclusively through a dedicated WireGuard/OpenVPN gateway Cell with mandatory kill_switch: true.',
        why: 'If the VPN tunnel drops, traffic fails closed immediately—never leaking onto the host LAN or private RFC1918/IMDS addresses.',
        calls: ['validate_stack_blueprint', 'validate_egress_rule'],
        result: 'Kill-switch armed · IMDS blocked',
        statusBanner: 'VPN Gateway: WireGuard · kill_switch=true · Private CIDRs blocked',
        nodes: [
          { id: 'wrk', x: 24, y: 56, w: 196, h: 110, title: 'worker · Service', subtitle: 'egress_gateway_cell=vpn-gw', zone: 'infra', badge: 'client', tone: 'active', chips: ['no direct WAN'] },
          { id: 'vpn', x: 288, y: 56, w: 204, h: 110, title: 'vpn-gw · Gateway Cell', subtitle: 'WireGuard tunnel', zone: 'control', badge: 'kill-switch', tone: 'active', chips: ['allowed clients', 'no RFC1918'] },
          { id: 'wan', x: 556, y: 34, w: 216, h: 68, title: 'Encrypted Tunnel', subtitle: 'Allowed TCP/UDP ports', zone: 'infra', badge: 'egress ok', tone: 'success', chips: ['UDP 51820'] },
          { id: 'lan', x: 556, y: 120, w: 216, h: 68, title: 'Host LAN / IMDS', subtitle: '10.0.0.0/8 · 169.254.169.254', zone: 'infra', badge: 'denied', tone: 'warn', chips: ['fail-closed'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'security', active: true, packet: true, label: 'mesh', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 92 C 522 92, 526 68, 556 68', tone: 'security', active: true, packet: true, label: 'WG', labelX: 522, labelY: 66 },
          { id: 'e3', d: 'M 492 130 C 522 130, 526 154, 556 154', tone: 'control', dashed: true, label: 'drop', labelX: 522, labelY: 156 },
        ],
      },
    ],
  },

  'container-suspend-gpu': {
    id: 'container-suspend-gpu',
    eyebrow: 'Runtime & placement mechanics',
    heading: 'Strict isolation across microVMs, containerd, and 1:1 GPUs.',
    summary:
      'Explore how Bitop Cells keeps Firecracker microVMs, containerd Container Cells, lease renewals, suspend/wake, and discrete GPUs cleanly separated.',
    leftZoneLabel: 'PLACEMENT REQUEST',
    rightZoneLabel: 'HETEROGENEOUS WORKER FLEET',
    rightZoneTag: 'NO DOCKER · 1:1 GPU ACCOUNTING',
    legend: [
      ['control', 'Scheduler decision'],
      ['traffic', 'OCI / containerd op'],
      ['storage', 'Retained /work ext4'],
      ['security', 'Hardware boundary'],
    ],
    steps: [
      {
        name: 'Containerd',
        title: 'Strict separation from Firecracker microVMs',
        copy: 'Container Cells run on containerd + runc with read-only rootfs and dedicated ext4 /work loopback disks—never Docker. Container and microVM requests never silently cross-schedule.',
        why: 'Isolation guarantees stay explicit: a microVM request never falls back to a containerd host, and unsupported architectures fail closed with HTTP 409.',
        calls: ['preview_cell', 'create_cell(isolation="container")'],
        result: 'containerd-v1 · uid 65534',
        statusBanner: 'Zero Docker · Read-only rootfs · Dedicated ext4 /work mount',
        nodes: [
          { id: 'req', x: 24, y: 56, w: 190, h: 110, title: 'Scheduler', subtitle: 'isolation="container"', zone: 'client', badge: 'strict', tone: 'active', chips: ['arm64 / amd64', 'pinned digest'] },
          { id: 'ctd', x: 286, y: 34, w: 224, h: 68, title: 'ctd-worker · containerd', subtitle: 'runc + cells-containerd', zone: 'infra', badge: 'selected', tone: 'success', chips: ['ro-rootfs', '/work ext4'] },
          { id: 'vm', x: 286, y: 120, w: 224, h: 68, title: 'vm-worker · Firecracker', subtitle: 'KVM microVM pool only', zone: 'infra', badge: 'skipped', tone: 'muted', chips: ['0 container ops'] },
          { id: 'cell', x: 564, y: 34, w: 208, h: 154, title: 'Container Cell', subtitle: 'uid=65534 · net=lo', zone: 'control', badge: 'running', tone: 'success', chips: ['exec_cell', 'terminal_cell', 'upload_file'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 90 C 248 90, 252 68, 286 68', tone: 'traffic', active: true, packet: true, label: 'admit', labelX: 250, labelY: 66 },
          { id: 'e2', d: 'M 214 132 C 248 132, 252 154, 286 154', tone: 'control', dashed: true, label: 'refused', labelX: 250, labelY: 156 },
          { id: 'e3', d: 'M 510 68 L 564 88', tone: 'traffic', active: true, packet: true },
        ],
      },
      {
        name: 'Lease Renewal',
        title: 'Policy-bounded monotonic extensions',
        copy: 'With an explicit renewal policy pinned to runner, owner, host, cell_id, and generation, a runner can extend a live lease by step_seconds up to max_renewals and max_end_at.',
        why: 'The controller commits pending claims before worker I/O and advances current_expires_at only after a verified worker acknowledgement.',
        calls: ['cell_renewal_status', 'renew_cell_lease', 'revoke_cell_renewal'],
        result: '+1800s · ceiling enforced',
        statusBanner: 'step_seconds=1800 · renewal 1 of 4 · hard max_end_at enforced',
        nodes: [
          { id: 'run', x: 24, y: 56, w: 190, h: 110, title: 'Pinned Runner', subtitle: 'Journaled claim before POST', zone: 'client', badge: 'policy ok', tone: 'active', chips: ['current_expires_at'] },
          { id: 'ctrl', x: 282, y: 56, w: 206, h: 110, title: 'Renewal Ledger', subtitle: 'Lock 438496305003', zone: 'control', badge: '1 / 4 steps', tone: 'active', chips: ['claim → settle'] },
          { id: 'wrk', x: 552, y: 56, w: 220, h: 110, title: 'Worker Supervisor', subtitle: 'Verifies expiry & acks', zone: 'infra', badge: '+30 min', tone: 'success', chips: ['max_end_at cap'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 111 L 282 111', tone: 'control', active: true, packet: true, label: 'renew', labelX: 248, labelY: 98 },
          { id: 'e2', d: 'M 488 111 L 552 111', tone: 'security', active: true, packet: true, label: 'extend + ack', labelX: 520, labelY: 98 },
        ],
      },
      {
        name: 'Suspend / Wake',
        title: 'Free compute while PostgreSQL retains storage',
        copy: 'Suspending transitions active → suspending → suspended, releasing CPU/RAM on confirmed stop while DB triggers keep scratch_gib charged until verified deletion.',
        why: 'Waking checks capacity, lease expiry, and revocation status, then restores compute with generation + 1 so stale pre-suspend commands fail closed.',
        calls: ['suspend_cell', 'cell_suspend_status', 'wake_cell'],
        result: '0 vCPU suspended → gen 2 active',
        statusBanner: 'DB trigger suspend_retain_storage protects /work until delete',
        nodes: [
          { id: 'act', x: 24, y: 56, w: 196, h: 110, title: 'Active · gen 1', subtitle: '1 vCPU · 512 MiB · 4 GiB', zone: 'infra', badge: 'running', tone: 'default', chips: ['idle timeout'] },
          { id: 'sus', x: 288, y: 56, w: 204, h: 110, title: 'Suspended · gen 1', subtitle: '0 vCPU · 0 MiB · 4 GiB held', zone: 'control', badge: 'CPU freed', tone: 'warn', chips: ['DB trigger held'] },
          { id: 'wak', x: 556, y: 56, w: 216, h: 110, title: 'Woke · gen 2', subtitle: 'Compute restored · same TTL', zone: 'infra', badge: 'gen 2', tone: 'success', chips: ['gen 1 fenced'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'storage', active: true, packet: true, label: 'suspend', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'security', active: true, packet: true, label: 'wake +1', labelX: 524, labelY: 98 },
        ],
      },
      {
        name: 'GPU 1:1',
        title: 'Discrete GPU accounting & verified providers',
        copy: 'GPU placement evaluates integer discrete devices (1:1 exclusive), VRAM, verified passthrough readiness, driver versions, and local-before-remote provider spillover.',
        why: 'GPUs are never approximated as CPU multipliers, unverified providers fail closed, and sharing requests fail explicitly unless supported.',
        calls: ['evaluate_placement', 'PoolPolicy'],
        result: '1x NVIDIA discrete · exclusive',
        statusBanner: 'Local host preferred over remote provider · Verified passthrough required',
        nodes: [
          { id: 'spec', x: 24, y: 56, w: 190, h: 110, title: 'GpuCellSpec', subtitle: '1x NVIDIA · ≥24 GiB VRAM', zone: 'client', badge: 'exclusive', tone: 'active', chips: ['passthrough'] },
          { id: 'loc', x: 286, y: 34, w: 224, h: 68, title: 'spark · Local GPU Host', subtitle: 'Verified passthrough · 1/1 free', zone: 'infra', badge: 'chosen', tone: 'success', chips: ['driver verified'] },
          { id: 'rem', x: 286, y: 120, w: 224, h: 68, title: 'cloud-gpu · Spillover', subtitle: 'Used only when local full', zone: 'infra', badge: 'standby', tone: 'muted', chips: ['remote class'] },
          { id: 'bind', x: 564, y: 56, w: 208, h: 110, title: 'PlacementBinding', subtitle: 'Deterministic 1:1 grant', zone: 'control', badge: 'bound', tone: 'success', chips: ['0 fractional'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 90 C 248 90, 252 68, 286 68', tone: 'security', active: true, packet: true, label: 'local 1st', labelX: 250, labelY: 66 },
          { id: 'e2', d: 'M 214 132 C 248 132, 252 154, 286 154', tone: 'control', dashed: true, label: 'spillover', labelX: 250, labelY: 156 },
          { id: 'e3', d: 'M 510 68 L 564 98', tone: 'security', active: true, packet: true },
        ],
      },
    ],
  },

  'cloud-control-plane': {
    id: 'cloud-control-plane',
    eyebrow: 'Admin control plane',
    heading: 'Dynamic PostgreSQL governance without redeploying configs.',
    summary:
      'Walk through how platform administrators manage policies, teams, storage pools, pinned catalogs, networking, and alerts live through the Admin Console.',
    leftZoneLabel: 'ADMIN CONSOLE',
    rightZoneLabel: 'DYNAMIC CONTROL PLANE',
    rightZoneTag: 'CSRF-BOUND · ADVISORY LOCKED · AUDITED',
    legend: [
      ['control', 'Admin HTTPS API'],
      ['storage', 'Catalog & storage'],
      ['traffic', 'Network & WireGuard'],
      ['security', 'Audit & alerts'],
    ],
    steps: [
      {
        name: 'Policies & Teams',
        title: 'Live quotas, teams, users, and AI agents',
        copy: 'Administrators update global default caps, create multi-tenant teams, bind human members, enroll AI compute runners, and approve new pools in PostgreSQL.',
        why: 'Role isolation is enforced end-to-end: /v1/admin/* accepts only Operator and human Manager identities, rejecting members, runners, and service managers with 403.',
        calls: ['PUT /v1/admin/policies', 'POST /v1/admin/teams', 'POST /v1/admin/agents'],
        result: 'Live policy · 0 restarts',
        statusBanner: 'Role check: Operator | human Manager · Every write audited',
        nodes: [
          { id: 'ui', x: 24, y: 56, w: 190, h: 110, title: 'Admin Console', subtitle: 'Identity & Policies view', zone: 'client', badge: 'OIDC + CSRF', tone: 'active', chips: ['Teams', 'Agents', 'Pools'] },
          { id: 'px', x: 282, y: 56, w: 204, h: 110, title: 'cells-portal Proxy', subtitle: '/api/admin/cloud/*', zone: 'control', badge: 'mTLS', tone: 'active', chips: ['allowlisted routes'] },
          { id: 'pg', x: 550, y: 56, w: 222, h: 110, title: 'Controller + PG 18', subtitle: 'cp_policies · cp_teams · cp_audit', zone: 'infra', badge: 'committed', tone: 'success', chips: ['lock 438496305003'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 111 L 282 111', tone: 'control', active: true, packet: true, label: 'PUT policy', labelX: 248, labelY: 98 },
          { id: 'e2', d: 'M 486 111 L 550 111', tone: 'security', active: true, packet: true, label: 'mTLS + key', labelX: 518, labelY: 98 },
        ],
      },
      {
        name: 'Storage & Orphans',
        title: 'Pool reservations and verified orphan disk reclamation',
        copy: 'Inspect storage pool capacity, volumes, snapshots, and build caches across the fleet. Orphan disks are path-validated and reclaimed idempotently with full audit records.',
        why: 'Attached volumes cannot be deleted (409), pool capacity updates atomically under lock, and orphan reclamation refuses any path outside /var/lib/cells/ or /srv/cells/.',
        calls: ['GET /v1/admin/storage', 'POST /v1/admin/storage/orphans/reclaim'],
        result: 'Orphans reclaimed · 0 drift',
        statusBanner: 'Path traversal refused · Idempotent reclamation · Pool GiB exact',
        nodes: [
          { id: 'ui', x: 24, y: 56, w: 190, h: 110, title: 'Admin · Storage', subtitle: 'Pools, volumes & orphans', zone: 'client', badge: 'reclaim', tone: 'active', chips: ['orphan check'] },
          { id: 'ctrl', x: 282, y: 56, w: 204, h: 110, title: 'Storage Catalog', subtitle: 'Quota & path guard', zone: 'control', badge: 'validated', tone: 'active', chips: ['/var/lib/cells/*'] },
          { id: 'pg', x: 550, y: 56, w: 222, h: 110, title: 'cp_storage_* + Audit', subtitle: 'Atomically updates reserved_gib', zone: 'infra', badge: 'reclaimed', tone: 'success', chips: ['cp_storage_audit'] },
        ],
        edges: [
          { id: 'e1', d: 'M 214 111 L 282 111', tone: 'storage', active: true, packet: true, label: 'reclaim', labelX: 248, labelY: 98 },
          { id: 'e2', d: 'M 486 111 L 550 111', tone: 'storage', active: true, packet: true, label: 'audit + free', labelX: 518, labelY: 98 },
        ],
      },
      {
        name: 'Catalog & Templates',
        title: 'Pinned digests and deterministic launch resolution',
        copy: 'Publish microVM and OCI images pinned strictly by sha256:<64hex> digest (no :latest) and define reusable global or team templates with secret-free env_keys.',
        why: 'ON DELETE RESTRICT blocks removing any image still referenced by active templates, and resolving a template verifies runtime, arch, pool capacity, and policy caps.',
        calls: ['POST /v1/admin/images', 'POST /v1/admin/templates'],
        result: 'sha256 pinned · 0 floating tags',
        statusBanner: 'Rejects :latest & KEY=VALUE secrets · Referential integrity enforced',
        nodes: [
          { id: 'img', x: 24, y: 56, w: 200, h: 110, title: 'Pinned Image Catalog', subtitle: 'sha256:<64hex> only', zone: 'client', badge: 'immutable', tone: 'active', chips: ['microvm', 'container'] },
          { id: 'tpl', x: 288, y: 56, w: 204, h: 110, title: 'Launch Templates', subtitle: 'Global / Team / Personal', zone: 'control', badge: 'FK guarded', tone: 'active', chips: ['secret-free env_keys'] },
          { id: 'res', x: 556, y: 56, w: 216, h: 110, title: 'Resolved Spec', subtitle: 'Checked against live pool', zone: 'infra', badge: 'ready', tone: 'success', chips: ['caps verified'] },
        ],
        edges: [
          { id: 'e1', d: 'M 224 111 L 288 111', tone: 'storage', active: true, packet: true, label: 'FK image_id', labelX: 256, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'control', active: true, packet: true, label: 'resolve', labelX: 524, labelY: 98 },
        ],
      },
      {
        name: 'Alerts & Audit',
        title: 'Deterministic alerting with zero guest data leakage',
        copy: 'The alert evaluator monitors host links, capacity, reconciliation stalls, and cert expiry using control-plane metadata only. Operators acknowledge firing alerts with audit trails.',
        why: 'Acknowledged warnings that escalate to critical automatically resurface as firing, and every alert transition is recorded in operator_alert_events.',
        calls: ['GET /v1/alerts', 'POST /v1/alerts/ack', 'GET /v1/admin/audit'],
        result: 'firing → ack → resolved',
        statusBanner: 'Metadata only · Never inspects guest files or secrets',
        nodes: [
          { id: 'ev', x: 24, y: 56, w: 196, h: 110, title: 'Alert Evaluator', subtitle: 'Control-plane signals only', zone: 'control', badge: 'deterministic', tone: 'active', chips: ['deduped', 'sorted'] },
          { id: 'st', x: 288, y: 56, w: 204, h: 110, title: 'operator_alerts', subtitle: 'firing → ack → resolved', zone: 'infra', badge: '1 critical', tone: 'warn', chips: ['auto-escalate'] },
          { id: 'ops', x: 556, y: 56, w: 216, h: 110, title: 'Admin · Alerts', subtitle: 'Idempotent ack + history', zone: 'client', badge: 'audited', tone: 'success', chips: ['alert_events'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'security', active: true, packet: true, label: 'reconcile', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'control', active: true, packet: true, reverse: true, label: 'POST /ack', labelX: 524, labelY: 98 },
        ],
      },
    ],
  },

  'multi-region-mesh': {
    id: 'multi-region-mesh',
    eyebrow: 'Easy install & multi-region mesh',
    heading: 'Bootstrap in one command. Connect workers anywhere.',
    summary:
      'Follow the full flow from single-command cluster bootstrap to Tailscale-style worker approval, direct WireGuard routing, and cross-host S3 snapshots.',
    leftZoneLabel: 'OPERATOR & WORKERS',
    rightZoneLabel: 'MULTI-REGION MESH & BACKUPS',
    rightZoneTag: 'HMAC-SIGNED JOIN · DIRECT WIREGUARD',
    legend: [
      ['control', 'Bootstrap & approval'],
      ['traffic', 'Direct WireGuard UDP'],
      ['security', 'NAT relay fallback'],
      ['storage', 'Encrypted S3 snapshot'],
    ],
    steps: [
      {
        name: 'Init Bundle',
        title: 'Generate hardened systemd or Kubernetes configs',
        copy: 'Run cells-ctl init to emit a 0700/0600 bundle with bootstrap.json (TLS 1.3 X25519MLKEM768), PostgreSQL mTLS SQL, systemd/k8s manifests, and a short-lived HMAC join token.',
        why: 'Eliminates manual YAML assembly and refuses world-writable, symlinked, or existing non-empty output directories fail-closed.',
        calls: ['cells-ctl init --mode systemd|k8s'],
        result: 'cells_jt_v1.* minted',
        statusBanner: '0700/0600 output · RFC 2104 HMAC-SHA256 join token',
        nodes: [
          { id: 'cli', x: 24, y: 56, w: 196, h: 110, title: 'cells-ctl init', subtitle: '--domain cells.example.org', zone: 'client', badge: 'offline', tone: 'active', chips: ['HMAC-SHA256', '0700 dir'] },
          { id: 'bun', x: 288, y: 56, w: 204, h: 110, title: 'Bootstrap Bundle', subtitle: 'bootstrap.json + PG SQL', zone: 'control', badge: 'verified', tone: 'success', chips: ['systemd/', 'k8s/'] },
          { id: 'tok', x: 556, y: 56, w: 216, h: 110, title: 'Join Token', subtitle: 'cells_jt_v1.<payload>.<sig>', zone: 'infra', badge: 'TTL 900s', tone: 'active', chips: ['constant-time'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'control', active: true, packet: true, label: 'generate', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'security', active: true, packet: true, label: 'mint', labelX: 524, labelY: 98 },
        ],
      },
      {
        name: 'Join & Approve',
        title: 'Automatic preflight and Tailscale-style host approval',
        copy: 'Run cells-ctl join on any Linux host. It probes KVM, Firecracker, containerd, runc, cgroup v2, and disk space, then submits a pending enrollment for one-click Admin approval.',
        why: 'No host receives workloads until an operator inspects its detected capabilities, region/zone tags, and Curve25519 WireGuard key and approves it.',
        calls: ['cells-ctl join', 'POST /v1/admin/hosts/{host}/approve'],
        result: 'Host approved · Accepting',
        statusBanner: 'Preflight: KVM + containerd + cgroup v2 detected · Pending → Accepting',
        nodes: [
          { id: 'hst', x: 24, y: 56, w: 196, h: 110, title: 'New Linux Worker', subtitle: 'cells-ctl join --token ...', zone: 'client', badge: 'preflight ok', tone: 'active', chips: ['KVM', 'containerd', 'WG pubkey'] },
          { id: 'ctrl', x: 288, y: 56, w: 204, h: 110, title: 'Pending Queue', subtitle: 'Awaiting operator click', zone: 'control', badge: 'pending', tone: 'warn', chips: ['us-east-a', 'pool: default'] },
          { id: 'adm', x: 556, y: 56, w: 216, h: 110, title: 'Admin · Hosts', subtitle: 'Approves host into pool', zone: 'infra', badge: 'Accepting', tone: 'success', chips: ['1-click approve'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'control', active: true, packet: true, label: 'enroll', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'traffic', active: true, packet: true, reverse: true, label: 'approve', labelX: 524, labelY: 98 },
        ],
      },
      {
        name: 'Direct WG Mesh',
        title: 'Unlimited project meshes with NAT relay fallback',
        copy: 'The mesh planner prefers CoLocated → lowest-RTT SameRegion → CrossRegion placement and routes peer-to-peer over direct WireGuard UDP, falling back cleanly to controller relay behind strict NAT.',
        why: 'No private keys ever leave a host: render_wg_peer_config emits only public keys, /32 or /128 AllowedIPs, and PersistentKeepalive = 25.',
        calls: ['select_mesh_host', 'plan_project_routing', 'render_wg_peer_config'],
        result: 'Direct WG · NAT fallback ready',
        statusBanner: 'Unlimited project members · Direct WireGuard UDP + Relay fallback',
        nodes: [
          { id: 'e1n', x: 24, y: 34, w: 212, h: 68, title: 'us-east-01 · Public UDP', subtitle: '10.90.0.1/32 · 14 ms', zone: 'infra', badge: 'Direct WG', tone: 'success', chips: ['Keepalive 25'] },
          { id: 'w1n', x: 24, y: 120, w: 212, h: 68, title: 'eu-west-01 · Public UDP', subtitle: '10.90.0.2/32 · 82 ms', zone: 'infra', badge: 'Direct WG', tone: 'success', chips: ['No privkeys'] },
          { id: 'ctrl', x: 304, y: 56, w: 184, h: 110, title: 'Controller Relay', subtitle: 'Fallback only for NAT peers', zone: 'control', badge: 'relay', tone: 'default', chips: ['zero config'] },
          { id: 'nat', x: 554, y: 56, w: 218, h: 110, title: 'home-01 · Behind NAT', subtitle: 'No public UDP endpoint', zone: 'infra', badge: 'NAT Relay', tone: 'warn', chips: ['outbound link'] },
        ],
        edges: [
          { id: 'e1', d: 'M 130 102 L 130 120', tone: 'traffic', active: true, packet: true, label: 'Direct WG', labelX: 176, labelY: 115 },
          { id: 'e2', d: 'M 236 68 L 304 96', tone: 'security', active: true, packet: true },
          { id: 'e3', d: 'M 488 111 L 554 111', tone: 'security', active: true, packet: true, label: 'fallback', labelX: 521, labelY: 98 },
        ],
      },
      {
        name: 'S3 Snapshot',
        title: 'Portable AES-256-GCM + Ed25519 cross-host restore',
        copy: 'Snapshots upload to any HTTPS S3/RustFS bucket using content-addressed ciphertext objects, KMS/alias key references, and Ed25519 signed manifests, restoring safely onto compatible hosts.',
        why: 'Cross-host restore verifies arch (amd64/arm64), runtime (microvm/container), disk headroom, and signature integrity—refusing cleartext HTTP or silent arch mismatches.',
        calls: ['plan_cross_host_restore_from_target', 'offsite_restore_drill.py'],
        result: 'Verified restore on target host',
        statusBanner: 'HTTPS only · AES-256-GCM + Ed25519 · Arch & runtime verified',
        nodes: [
          { id: 'src', x: 24, y: 56, w: 196, h: 110, title: 'Host A · Snapshot', subtitle: 'Encrypt + Ed25519 sign', zone: 'infra', badge: 'amd64', tone: 'default', chips: ['AES-256-GCM'] },
          { id: 's3', x: 288, y: 56, w: 204, h: 110, title: 'S3 / RustFS Store', subtitle: '<prefix>/<id>/<sha256>.enc', zone: 'control', badge: 'HTTPS only', tone: 'active', chips: ['KMS alias only'] },
          { id: 'dst', x: 556, y: 56, w: 216, h: 110, title: 'Host B · Restore', subtitle: 'Checks sig, arch & free GiB', zone: 'infra', badge: 'verified', tone: 'success', chips: ['amd64 match'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'storage', active: true, packet: true, label: 'upload', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'storage', active: true, packet: true, label: 'verify + restore', labelX: 524, labelY: 98 },
        ],
      },
    ],
  },

  'user-portal-workspace': {
    id: 'user-portal-workspace',
    eyebrow: 'Human + Agent Portal',
    heading: 'My work: self-service cloud workspace for humans and agents.',
    summary:
      'See how a signed-in member launches Cells, manages persistent projects and Gateway Ingress, provisions personal storage, and wires up AI agents.',
    leftZoneLabel: 'MY WORK (/work)',
    rightZoneLabel: 'TENANT-SCOPED WORKSPACE',
    rightZoneTag: 'SCOPED TO YOUR IDENTITY · ZERO SPOOFING',
    legend: [
      ['control', 'Workspace API'],
      ['traffic', 'Projects & Ingress'],
      ['storage', 'Volumes & Templates'],
      ['security', 'Agent runner link'],
    ],
    steps: [
      {
        name: 'Launch Wizard',
        title: 'Launch microVMs or container Cells from the browser',
        copy: 'Pick a pinned image or template in the Launch Cell Wizard, choose microVM or containerd runtime, set TTL and network profile, and preview capacity before launching.',
        why: 'Humans can spin up and inspect environments directly without losing the policy caps, quota enforcement, or audit trails applied to AI agents.',
        calls: ['GET /v1/workspace/images', 'POST /v1/workspace/templates/{id}/resolve'],
        result: 'Cell launched from /work',
        statusBanner: 'Member scoped · Policy caps & live pool capacity verified',
        nodes: [
          { id: 'wiz', x: 24, y: 56, w: 196, h: 110, title: 'Launch Cell Wizard', subtitle: 'Runtime, template & TTL', zone: 'client', badge: 'browser', tone: 'active', chips: ['microvm', 'container'] },
          { id: 'px', x: 288, y: 56, w: 204, h: 110, title: 'Workspace Proxy', subtitle: '/api/workspace/cloud/*', zone: 'control', badge: 'CSRF ok', tone: 'active', chips: ['owner pinned'] },
          { id: 'cell', x: 556, y: 56, w: 216, h: 110, title: 'Your Cell', subtitle: 'Appears live in Cells tab', zone: 'infra', badge: 'running', tone: 'success', chips: ['gen 1', 'quota ok'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'control', active: true, packet: true, label: 'resolve', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'control', active: true, packet: true, label: 'launch', labelX: 524, labelY: 98 },
        ],
      },
      {
        name: 'Projects & Ingress',
        title: 'Topology, long-running services, and HTTPS routes',
        copy: 'Inspect private project meshes, pause or resume long-running services, and bind HTTPS Gateway Ingress subdomains under operator-approved domain suffixes.',
        why: 'Cross-tenant hostnames and foreign service IDs are rejected with 403/409 so each team member manages only their own stack.',
        calls: ['GET /v1/workspace/network/meshes', 'POST /v1/workspace/services', 'POST /v1/workspace/ingress'],
        result: 'Service + HTTPS route live',
        statusBanner: 'Own meshes, services & ingress routes only · Anti-hijack protected',
        nodes: [
          { id: 'prj', x: 24, y: 56, w: 196, h: 110, title: 'Projects Tab', subtitle: 'Meshes, Services, Ingress', zone: 'client', badge: 'self-service', tone: 'active', chips: ['pause/resume'] },
          { id: 'svc', x: 288, y: 56, w: 204, h: 110, title: 'Long-Running Service', subtitle: 'Health probes + restart', zone: 'infra', badge: 'healthy', tone: 'success', chips: ['indefinite'] },
          { id: 'ing', x: 556, y: 56, w: 216, h: 110, title: 'Gateway Route', subtitle: 'https://app.home.example', zone: 'control', badge: 'TLS + OIDC', tone: 'active', chips: ['UNIQUE host'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'traffic', active: true, packet: true, label: 'configure', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'traffic', active: true, packet: true, label: 'bind route', labelX: 524, labelY: 98 },
        ],
      },
      {
        name: 'Personal Storage',
        title: 'Volumes, snapshots, caches, and custom templates',
        copy: 'Provision persistent RWO/RWX volumes within your personal GiB quota, snapshot datasets, browse build caches, and save personal launch templates for reuse.',
        why: 'Attached volumes cannot be accidentally deleted, host orphan inventory stays admin-only, and global/team templates stay read-only to members.',
        calls: ['POST /v1/workspace/storage/volumes', 'POST /v1/workspace/templates'],
        result: 'Volume + template saved',
        statusBanner: 'Per-owner GiB quota enforced · Attached disks protected',
        nodes: [
          { id: 'st', x: 24, y: 56, w: 196, h: 110, title: 'Storage & Templates', subtitle: 'Personal GiB quota bar', zone: 'client', badge: 'member', tone: 'active', chips: ['volumes', 'snapshots'] },
          { id: 'vol', x: 288, y: 34, w: 204, h: 68, title: 'Persistent Volumes', subtitle: 'rwo / rwx / rox', zone: 'infra', badge: 'available', tone: 'success', chips: ['409 if attached'] },
          { id: 'tpl', x: 288, y: 120, w: 204, h: 68, title: 'Personal Templates', subtitle: 'Pinned digest + env_keys', zone: 'infra', badge: 'reusable', tone: 'success', chips: ['1-click launch'] },
          { id: 'q', x: 556, y: 56, w: 216, h: 110, title: 'Quota Ledger', subtitle: 'Tracks owner GiB atomically', zone: 'control', badge: 'exact', tone: 'active', chips: ['no host leak'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 90 L 288 68', tone: 'storage', active: true, packet: true },
          { id: 'e2', d: 'M 220 132 L 288 154', tone: 'storage', active: true, packet: true },
          { id: 'e3', d: 'M 492 68 L 556 96', tone: 'storage', active: true },
        ],
      },
      {
        name: 'Agents & Tasks',
        title: 'Copy MCP / SDK snippets and monitor linked runners',
        copy: 'Open Agents to see every linked AI runner’s live slot usage and project stream counts, and copy ready-to-paste MCP, Python SDK, TypeScript SDK, or CLI snippets.',
        why: 'Private certificate paths stay on your workstation—never exposed in the browser—while both humans and agents share real-time visibility into the same Cells.',
        calls: ['mcp.json', 'Python SDK', 'TypeScript SDK', 'cells-ctl'],
        result: 'Agent connected · streams visible',
        statusBanner: 'Zero private keys in browser · Live slot & stream telemetry',
        nodes: [
          { id: 'ag', x: 24, y: 56, w: 196, h: 110, title: 'Agents Tab', subtitle: 'MCP / Python / TS / CLI', zone: 'client', badge: 'snippets', tone: 'active', chips: ['copy config'] },
          { id: 'run', x: 288, y: 56, w: 204, h: 110, title: 'Linked Runner', subtitle: 'Local mTLS cert bundle', zone: 'control', badge: '2 / 4 slots', tone: 'active', chips: ['1 open stream'] },
          { id: 'tsk', x: 556, y: 56, w: 216, h: 110, title: 'Tasks & Cells', subtitle: 'Live status + 7-day reports', zone: 'infra', badge: 'verified', tone: 'success', chips: ['cleanup check'] },
        ],
        edges: [
          { id: 'e1', d: 'M 220 111 L 288 111', tone: 'security', active: true, packet: true, label: 'configure', labelX: 254, labelY: 98 },
          { id: 'e2', d: 'M 492 111 L 556 111', tone: 'control', active: true, packet: true, label: 'telemetry', labelX: 524, labelY: 98 },
        ],
      },
    ],
  },
};

export function diagramToMarkdown(id: string): string {
  const spec = DIAGRAMS[id];
  if (!spec) return '';
  const lines = [
    `### ${spec.heading}`,
    '',
    spec.summary,
    '',
  ];
  spec.steps.forEach((step, idx) => {
    lines.push(
      `${idx + 1}. **${step.name} — ${step.title}**: ${step.copy} *Why it matters:* ${step.why} (${step.calls.map(c => '`' + c + '`').join(', ')} -> ${step.result})`,
    );
  });
  return '\n\n' + lines.join('\n') + '\n\n';
}
