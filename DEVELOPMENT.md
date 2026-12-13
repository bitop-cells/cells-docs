# Development Cells

Use a trusted guest. The PTY forwards raw terminal control sequences. Do not
run unknown software in this pilot, copy secrets into templates, or treat it
as hostile multi-tenancy. The VM supervisor is separate from the UI and does
not mount any workstation directory or Docker socket.

```sh
cell=$(cells-ctl run dev-01 --image ubuntu --ttl 1800 --pool coders)
id=$(jq -er .id <<<"$cell")
owner=$(jq -er .host <<<"$cell")
cells-ctl upload "$id" ./fixture.json input.json
cells-ctl terminal "$id"     # interactive guest /dev/pts; exit or Ctrl-]
cells-ctl exec "$id" 'wc -c input.json > report.txt'
cells-ctl download "$id" report.txt ./report.txt
cells-ctl export "$id" report.txt
```

The terminal has a persistent shell, job control and initial dimensions. Only
one PTY per VM. Disconnect closes it; if interrupted, a subsequent request
can reclaim a session after 120 seconds of inactivity. No session recording,
live resize or terminal multiplexing. The old shell command remains a simple
line prompt. A PTY is not a replacement for a durable job runner.

Upload/download handle regular files up to 8 MiB, one non-hidden filename in
/work, not paths. Neither side overwrites an existing destination. Transfer
uses generation checks, 48 KiB chunks and SHA-256 verification. Interrupted
uploads can leave guest-owned temporary files until deletion. Export writes
an independent, owner-only file under ~/.local/share/bitop-cells/artifacts/
named by its SHA-256. The caller owns retention, backup and removal. A
checksum is not an attestation of guest behavior.

## Custom images and templates

```sh
cells-ctl stop "$id"
cells-ctl image capture "$id@1" dev-base
cells-ctl image custom
cells-ctl delete "$id@1"
printf '{"host":"%s","image":"dev-base","cpu":"2","memory":"2Gi","ttl":"300"}\n' "$owner" > dev.json
copy=$(cells-ctl template dev.json dev-02 | jq -er .id)
cells-ctl start "$copy"
cells-ctl exec "$copy" 'wc -c input.json'
cells-ctl delete "$copy"
cells-ctl --host "$owner" image delete dev-base
```

Image capture is a named, cold disk copy on the owning host. It uses the
snapshot namespace (img- prefix) and consumes the same disk budget. BusyBox
persists /work, not its initramfs; Ubuntu also persists its root. A template
references a captured disk and sets CPU, memory, network and TTL (strings).
It never changes the OS or disk size, and produces a new stopped Cell with
a fresh ID and lease. Network defaults to none even if capture used packages.
This is not a remote registry or an arbitrary kernel/OCI importer.

## Network policies

- none (default): no guest NIC or internet broker.
- private: one TAP in the VM's private namespace, no route off that link.
- packages: no guest NIC or host routing changes. Loopback DNS and an HTTPS
  CONNECT proxy use a per-VM vsock path. HTTPS_PROXY and https_proxy point
  to http://127.0.0.1:3128. The broker resolves and checks literal public
  IPv4 addresses and accepts only port 443 on archive.ubuntu.com,
  security.ubuntu.com, pypi.org, files.pythonhosted.org, registry.npmjs.org,
  index.crates.io and static.crates.io. Only A records for these names are
  resolved. Fresh Ubuntu guests have distribution Mozilla roots and HTTPS
  archive sources for APT. Packages mode adds a non-routed /32 on loopback
  for glibc address detection. No host trust store or LAN DNS is mounted.
  No arbitrary HTTP, NAT or LAN access. A destination allowlist is not
  content filtering or a guarantee against exfiltration to a shared origin.
  The broker never terminates package TLS.
