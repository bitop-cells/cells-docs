# Controller pilot: private, outbound, hybrid TLS

The controller is a separate Rust service on coder-02, **not yet on Kubernetes**.
A service on each coder opens a persistent connection to the controller over
the existing Tailscale (WireGuard) network. The Mac opens one authenticated
connection per request. Neither needs an inbound port on a worker. The controller
listens only on its tailnet IP, not on the LAN or public Internet.

```text
cells-ctl ── mTLS ──► cells-controller ── SQLite placement ledger
                             ▲
              outbound mTLS  │  (one per host)
                         cells-link ── Unix socket ── cells-agent ── Firecracker
```

The host identifiers still end in -lan for compatibility. They are certificate
registry labels, not SSH destinations in controller mode. No SSH key, home
directory or KVM device is mounted into the controller. The unprivileged
connector relays only bounded requests to the local agent. The local agent
remains responsible for admission, the authoritative expiry time, disk cleanup
and service ownership. The controller serializes placement and persists
intent before dispatch. Lost replies are not automatically replayed. Check
inventory before retrying. There is no multi-tenant boundary or distributed
exactly-once protocol yet.

## Cryptography, version 1

- Dedicated CA. TLS 1.3 only, ALPN bitop-cells/1. Full handshake with
  **X25519MLKEM768** required, not merely preferred. Both sides reject
  classical-only negotiation. No 0-RTT or TLS tickets. Heartbeat every five
  idle seconds; periodically reconnect to reauthenticate.
- Hybrid X25519 and ML-KEM-768 (FIPS 203) protects session key establishment
  against passive recording for later decryption, assuming the security of
  at least one component and the TLS integration. We use the library's
  implementation, never our own combiner. This is not a FIPS certification.
- The server certificate must validate for controller.cells.internal and
  match the exact pinned leaf. Client roles and host identity come from exact
  leaf pins after mutual CA validation, not from peer-supplied names. Hosts
  cannot issue operator commands. The operator has full fleet control.
- Ed25519 signatures are **classical**. Certificate authentication, software
  supply chain, disk contents and backups are not made quantum-safe by this
  exchange. Tailscale provides reachability and defense in depth, not the
  post-quantum guarantee. A compromised endpoint still sees plaintext.
- Next: inventory every key, test parallel classical and ML-DSA (FIPS 204)
  authentication with supported interoperable protocols, add bounded dual-pin
  rollover and revocation, signed artifacts, key rotation drills and protected
  backup encryption. Never silently drop to a weaker policy for older nodes.

## Operating the pilot

```sh
cells-ctl hosts | jq '.[] | {host, transport, accepting, cells}'
cells-ctl demo --image ubuntu
cells-ctl list
```

The Mac uses ~/.config/bitop-cells/link/{enabled,endpoint,ca.der,cert.der,key.der,server.der}.
The marker selects controller mode. A controller failure does **not** fall back
to SSH. Without this marker the old transport is available for separate
standalone deployments. Never switch modes or use two writers against the
same fleet during provisioning or uncertain cleanup. To migrate, drain the
old writer, reconcile every agent and verify no active allocations before
enabling a new writer.

On Linux check bitop-cells-controller.service on the controller host and
bitop-cells-link.service and bitop-cells-agent.service on each host. The
controller needs its own persistent /var/lib/bitop-cells-controller directory
and credential files under /etc/bitop-cells. Agents keep their own identities
under ~/.config/bitop-cells/link. Do not print or copy private keys. The Mac
holds an owner-only pilot CA; use an offline signer or dedicated issuer before
wider enrollment. Leaf lifetime is 90 days; renewal is currently manual.
Replace compromised pins and restart the controller to terminate old sessions.
A new host must be admitted to the private network and pre-enrolled with
a verified public key. No token enrollment, public relay or dynamic discovery.

## Kubernetes target

First validate non-public reachability through a dedicated tailnet endpoint
with end-to-end TLS passthrough. Move only the controller, then migrate
SQLite to backed-up PostgreSQL before scaling. Use restricted pods without
host networking, KVM, SSH secrets or privileged access. Keep one writer and
test recovery and certificate rotation before cutover. Keep all hypervisors
and local lease enforcement off-cluster.
