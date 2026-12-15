# Enrolling a compute host

For a new fleet, [install the controller](site/content/docs/operators/installation.mdx) and [register a worker](site/content/docs/operators/hosts.mdx). Use the local signer and the generic service templates for your own installation.

Hosts only dial out. They need a private route to the worker gateway and
no inbound management port, Kubernetes access, operator credential or SSH
key for controller operation. A Tailscale address is not a protocol requirement.
The member can use a routed private network, an existing site VPN or a
separately approved TCP relay. TLS must pass through without termination.
There is no public endpoint, discovery or anonymous enrollment service.

## ARM64 prerequisites

Follow the [dedicated worker installation](https://github.com/bitop-cells/cells-agent/blob/main/deploy/arm64/README.md).
Verify the ARM worker manifest and controller release separately. Use an
empty store and keep the link disabled until local checks pass. Confirm
the host-specific gateway allowlist, agent socket isolation, boot hashes,
disk reservation, clone, expiry and teardown. The launcher permits only
offline guests. A mixed fleet requires the site map and public worker
roster to change together. Preserve the existing server identity and
client pins when adding a worker. Check that a pinned request without an
architecture fails before resuming the new host.

## Prepare the identity

1. Prepare a trusted x86-64 or ARM64 Linux KVM host with the matching signed guest
   and agent bundle. Validate actual CPU, virtualization support, capacity,
   guest image and storage locally. No automatic container fallback.
2. As the link user run `bash deploy/enroll.sh key` in cells-agent. Only
   host.pub leaves the host. Independently verify the displayed SHA-256 of
   the DER public key; do not trust a digest received alongside the file.
3. On the signing workstation use the controller tools with a trusted public
   roster and the separate owner-only issuer key. For example:

```sh
python3 -B deploy/roster.py CURRENT --issuer CA_KEY --out NEXT \
  --enroll worker-east worker-east.pub VERIFIED_SHA256
```

4. Add the exact enrolled alias and operator-verified region, zone, pool,
   arch and trust to the site inventory. An unspecified trust selector
   defaults to private. Do not mark a third-party host private. These
   labels are declarations, not measured boot or residency attestation.
5. Prepare a new controller identity and public schedules from NEXT. The
   pilot publisher is hard-scoped to its Kubernetes context and namespace.
   Use a fresh immutable Secret name. Omitting --publish-secret is a
   rehearsal and does not retain the new server key.

```sh
python3 -B deploy/schedule.py NEXT CA_KEY OUTPUT --accounts accounts.json \
  --publish-secret cells-control-identity-vNUMBER
```

This creates new API client keypairs locally. Protect those directories.
**Never copy the whole output directory to a worker.** For each worker
only distribute its own public folder. Compute the SHA-256 of the raw
concatenation ca.der, cert.der, server.der, rotation.json in that order;
convey it over a separate authenticated channel. To stage on the new worker:

```sh
bash deploy/enroll.sh activate PUBLIC_FOLDER gateway.example:7445 VERIFIED_BUNDLE_SHA256
```

6. Restrict the systemd connector to the gateway address. For a new route,
   clear inherited IPAddressAllow entries and set an exact destination,
   retaining IPAddressDeny=any. Prefer a literal fixed IP. A DNS hostname
   also needs explicit resolver access. Keep the existing SSH management
   boundary independent. Allow only this worker's source on the relay.
7. Coordinate a maintenance window. Verify empty placements and no
   in-flight operations. Stage all public calendars, update the roster and
   Secret reference in the same rollout, activate new client pins and
   reconnect the links. Confirm hybrid TLS, old-role refusal, site filters,
   drain and an expiring test allocation before admitting real work.
   Do not let an old writer or a revoked key back into the fleet.

## Renewal and revocation

The offline signer pre-issues leaves on the existing peer key. The first
client refresh is 30 minutes after issuance; subsequent rotations occur
every 60 days. Validity is capped at 90 days and at the CA horizon. New
sessions select the due leaf automatically. Peer pins accept only the active
leaf and its immediate predecessor for at most one hour of overlap; normal
CA validity and usage checks still apply. Keep clocks synchronized. Links
reauthenticate periodically. The calendar does not rotate the underlying
private key or renew its own CA. Record the printed cutoff and provision a
replacement **before** the last scheduled leaf expires.

A suspected compromise requires removing the pin, replacing the credential
set, terminating existing connections and accounting for any allocations
that can no longer be observed. Use roster.py CURRENT --out NEXT --revoke
HOST to prepare a removal. Do not grant a grace period to a compromised key.
The prepared files alone do not revoke an active credential.

Run tests/test_roster.py for offline changes and tests/rotate.py after
building a debug controller and release CLI. The latter uses disposable
loopback identities to test listener separation and pin rollover, without
modifying the live CA or changing any system clock.
