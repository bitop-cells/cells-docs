//! Same project policy across simulated worker attachments. Socket pairs
//! stand in for both the provider adapters and the cross-worker transport.
//! No guest can select its own source identity.
use cells_core::{
    Isolation::{self, Container, Microvm},
    project::{
        Member, Project,
        network::{Endpoint, Policy, Rule},
    },
};
use cells_provider_acceptance::{admission::Provider, lifecycle::Binding};
use cells_runtime::project::{Window, framing::Framed, remote::RemoteWindow};
use std::{
    io::{self, ErrorKind, Read, Write},
    os::unix::net::UnixStream,
    sync::Mutex,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const TIMEOUT: Duration = Duration::from_secs(2);
const PORT: u16 = 8000;
const OPEN: &[u8] = &[b'F', 127, 64, 0, 2, 31, 64];
const PAIRS: [[Isolation; 2]; 4] = [
    [Microvm, Microvm],
    [Container, Microvm],
    [Microvm, Container],
    [Container, Container],
];

fn pair() -> (UnixStream, UnixStream) {
    let p = UnixStream::pair().unwrap();
    for s in [&p.0, &p.1] {
        s.set_read_timeout(Some(TIMEOUT)).unwrap();
        s.set_write_timeout(Some(TIMEOUT)).unwrap();
    }
    p
}

fn query() -> Vec<u8> {
    let dns =
        b"\x01\x23\x01\0\0\x01\0\0\0\0\0\0\x03api\x05store\x05cells\x08internal\0\0\x01\0\x01";
    [&[b'D', 0, dns.len() as u8][..], dns].concat()
}

enum Workers {
    Local(Box<Window>),
    Split(Box<[RemoteWindow; 2]>),
}
struct Fixture {
    policy: Policy,
    workers: Workers,
    bound: [Binding; 2],
    live: Mutex<[Binding; 2]>,
}

impl Fixture {
    fn new(kinds: [Isolation; 2], split: bool, now: u64) -> Self {
        let bound = [0, 1].map(|i| Binding {
            owner: "alice".into(),
            cell_id: format!("c-{:032x}", i + 1),
            allocation_id: format!("allocation-{i}"),
            provider: Provider {
                id: if kinds[i] == Container {
                    "oci"
                } else {
                    "firecracker"
                }
                .into(),
                version: "1".into(),
                isolation: kinds[i],
                image: "ubuntu".into(),
                digest: format!("sha256:{}", "0".repeat(64)),
                network_none: true,
                max: cells_core::Resources {
                    vcpu: 1,
                    memory_mib: 512,
                    scratch_gib: 1,
                },
                overhead_mib: 256,
            },
            host: if split && i == 1 { "west" } else { "east" }.into(),
            generation: 1,
        });
        let policy = Policy {
            owner: "alice".into(),
            runner: "runner".into(),
            project: Project {
                name: "store".into(),
                revision: 1,
                members: ["web", "api"]
                    .into_iter()
                    .zip(&bound)
                    .map(|(name, b)| Member {
                        name: name.into(),
                        cell_id: b.cell_id.clone(),
                    })
                    .collect(),
            },
            endpoints: bound
                .iter()
                .map(|b| Endpoint {
                    cell_id: b.cell_id.clone(),
                    host: b.host.clone(),
                    generation: b.generation,
                    expires_at: now + 180,
                })
                .collect(),
            issued_at: now,
            expires_at: now + 120,
            rules: vec![Rule {
                from: "web".into(),
                to: "api".into(),
                port: PORT,
            }],
        };
        let workers = if split {
            assert!(Window::new(policy.clone(), "east").is_err());
            Workers::Split(Box::new([0, 1].map(|idx| {
                RemoteWindow::new(policy.clone(), &bound[idx].host).unwrap()
            })))
        } else {
            Workers::Local(Box::new(Window::new(policy.clone(), "east").unwrap()))
        };
        Self {
            policy,
            workers,
            live: Mutex::new(bound.clone()),
            bound,
        }
    }

    // A worker can attest only the attachments it owns. The peer checks its own.
    fn current(&self, idx: usize, p: &Policy) -> bool {
        let live = self.live.lock().unwrap();
        p == &self.policy
            && self.bound.iter().zip(&*live).all(|(expected, actual)| {
                expected.host != self.bound[idx].host || expected == actual
            })
    }

    fn count(&self, idx: usize) -> io::Result<Vec<usize>> {
        let current = |p: &Policy| self.current(idx, p);
        match &self.workers {
            Workers::Local(w) => w.stream_counts(current),
            Workers::Split(w) => w[idx].stream_counts(current),
        }
    }

    fn serve(&self, idx: usize, peer: UnixStream, link: Option<UnixStream>) -> io::Result<()> {
        let from = &self.policy.endpoints[idx];
        let current = |p: &Policy| self.current(idx, p);
        let dial = |dest: &Endpoint| {
            assert_eq!(dest, &self.policy.endpoints[1]);
            assert!(current(&self.policy));
            Ok(link.expect("denied request reached dial"))
        };
        match &self.workers {
            Workers::Local(w) => w.handle(peer, from, current, dial),
            Workers::Split(w) => w[idx].source(peer, from, current, |src, dest, port| {
                assert_eq!((src, port), (from, PORT));
                dial(dest)
            }),
        }
    }

    fn request(&self, idx: usize, msg: &[u8]) -> io::Result<Vec<u8>> {
        let (peer, mut client) = pair();
        client.write_all(msg)?;
        self.serve(idx, peer, None)?;
        let mut out = vec![];
        client.read_to_end(&mut out)?;
        Ok(out)
    }

    fn destination(
        &self,
        relay: UnixStream,
        port: u16,
        guest: Option<UnixStream>,
    ) -> io::Result<()> {
        let Workers::Split(w) = &self.workers else {
            unreachable!()
        };
        let ep = &self.policy.endpoints;
        w[1].destination(
            relay,
            &ep[0],
            &ep[1],
            port,
            |p| self.current(1, p),
            |dst| {
                assert_eq!(dst, &ep[1]);
                assert!(self.current(1, &self.policy));
                Ok(guest.expect("refused arrival reached guest"))
            },
        )
    }

    fn exercise(&self, change: Option<(usize, Change)>) {
        thread::scope(|scope| {
            let (peer, mut a) = pair();
            let (remote, mut b) = pair();
            let (outbound, dest) = match self.workers {
                Workers::Local(_) => (remote, None),
                Workers::Split(_) => {
                    let (near, far) = pair();
                    (
                        near,
                        Some(scope.spawn(move || self.destination(far, PORT, Some(remote)))),
                    )
                }
            };
            let interrupt = matches!(change, Some((_, Change::Disconnect)))
                .then(|| outbound.try_clone().unwrap());
            let src = scope.spawn(move || self.serve(0, peer, Some(outbound)));
            a.write_all(OPEN).unwrap();
            let mut intro = [0; 13];
            b.read_exact(&mut intro).unwrap();
            assert_eq!(&intro, b"CONNECT 8002\n");
            b.write_all(b"OK 72\n").unwrap();
            let mut port = [0; 2];
            b.read_exact(&mut port).unwrap();
            assert_eq!(u16::from_be_bytes(port), PORT);
            let mut ack = [0];
            a.set_nonblocking(true).unwrap();
            assert_eq!(a.read(&mut ack).unwrap_err().kind(), ErrorKind::WouldBlock);
            a.set_nonblocking(false).unwrap();
            b.write_all(&[1]).unwrap();
            a.read_exact(&mut ack).unwrap();
            assert_eq!(ack, [1]);
            let (mut a, mut b) = (Framed::new(a), Framed::new(b));
            a.write_all(b"ping").unwrap();
            let mut buf = [0; 4];
            b.read_exact(&mut buf).unwrap();
            assert_eq!(&buf, b"ping");
            for idx in [0, 1] {
                assert_eq!(self.count(idx).unwrap(), [1]);
            }

            if let Some((idx, change)) = change {
                let mut live = self.live.lock().unwrap();
                match change {
                    Change::Disconnect => interrupt
                        .unwrap()
                        .shutdown(std::net::Shutdown::Both)
                        .unwrap(),
                    Change::Expire => {
                        for stream in [&a, &b] {
                            stream
                                .get_ref()
                                .set_read_timeout(Some(Duration::from_secs(5)))
                                .unwrap();
                        }
                    }
                    Change::Version => live[idx].provider.version.push('2'),
                    Change::Image => {
                        live[idx].provider.digest = format!("sha256:{}", "1".repeat(64))
                    }
                    Change::Generation => live[idx].generation += 1,
                    Change::Allocation => live[idx].allocation_id.push_str("-other"),
                    Change::Isolation => {
                        live[idx].provider.isolation = if live[idx].provider.isolation == Container
                        {
                            Microvm
                        } else {
                            Container
                        }
                    }
                    Change::Withdraw => match &self.workers {
                        Workers::Local(w) => w.revoke(),
                        Workers::Split(w) => w[idx].revoke(),
                    },
                }
                drop(live);
                // Retain both guest descriptors. Revocation must terminate the
                // relays without a forged end marker or a guest-initiated close.
                for stream in [&mut a, &mut b] {
                    assert!(matches!(
                        stream.read(&mut buf).unwrap_err().kind(),
                        ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset
                    ));
                }
            } else {
                a.finish().unwrap();
                assert_eq!(b.read(&mut buf).unwrap(), 0);
                b.write_all(b"pong").unwrap();
                b.finish().unwrap();
                a.read_exact(&mut buf).unwrap();
                assert_eq!(&buf, b"pong");
                assert_eq!(a.read(&mut buf).unwrap(), 0);
                // Let the worker forward the raw close after both framed FINs.
                // Dropping both sockets together races shutdown on macOS.
                a.get_ref().shutdown(std::net::Shutdown::Write).unwrap();
                assert_eq!(b.get_ref().read(&mut buf).unwrap(), 0);
                if matches!(self.workers, Workers::Local(_)) {
                    b.get_ref().shutdown(std::net::Shutdown::Write).unwrap();
                    assert_eq!(a.get_ref().read(&mut buf).unwrap(), 0);
                }
            }
            let end = Instant::now() + TIMEOUT;
            while !src.is_finished() || dest.as_ref().is_some_and(|d| !d.is_finished()) {
                assert!(Instant::now() < end, "worker retained a slot");
                thread::sleep(Duration::from_millis(4));
            }
            let source = src.join().unwrap();
            let destination = dest.map(|d| d.join().unwrap());
            if matches!(change, Some((_, Change::Disconnect))) {
                // One lost transport ends this stream, not the grant.
                for idx in [0, 1] {
                    assert_eq!(self.count(idx).unwrap(), [0]);
                }
            } else if matches!(change, Some((_, Change::Expire))) {
                assert!(now() >= self.policy.expires_at);
                for idx in [0, 1] {
                    assert!(self.count(idx).is_err());
                }
            } else if let Some((idx, _)) = change {
                let rejected = match (idx, destination) {
                    (1, Some(result)) => result,
                    _ => source,
                };
                assert_eq!(rejected.unwrap_err().kind(), ErrorKind::PermissionDenied);
                assert!(self.count(idx).is_err());
                if matches!(self.workers, Workers::Split(_)) {
                    assert_eq!(self.count(1 - idx).unwrap(), [0]);
                }
            } else {
                source.unwrap();
                if let Some(d) = destination {
                    d.unwrap();
                }
                assert_eq!(self.count(0).unwrap(), [0]);
                assert_eq!(self.count(1).unwrap(), [0]);
            }
        });
    }

    fn deny_cached_address(&self, idx: usize) {
        if idx == 0 || matches!(self.workers, Workers::Local(_)) {
            for msg in [b"L".as_slice(), &query(), OPEN] {
                assert_eq!(
                    self.request(0, msg).unwrap_err().kind(),
                    ErrorKind::PermissionDenied
                );
            }
        } else {
            // The source still trusts its own attachment. A stale peer must
            // refuse before dial. The source only observes a transport failure.
            let (near, far) = pair();
            let (peer, mut a) = pair();
            a.write_all(OPEN).unwrap();
            assert_eq!(
                self.destination(far, PORT, None).unwrap_err().kind(),
                ErrorKind::PermissionDenied
            );
            assert!(self.serve(0, peer, Some(near)).is_err());
            assert_eq!(a.read(&mut [0]).unwrap(), 0);
        }
    }
}

#[derive(Clone, Copy)]
enum Change {
    Disconnect,
    Expire,
    Isolation,
    Version,
    Image,
    Allocation,
    Generation,
    Withdraw,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[test]
fn shared_policy_for_each_provider_pair() {
    for split in [false, true] {
        let t = now();
        let baseline = Fixture::new(PAIRS[0], split, t);
        let wire = serde_json::to_value(baseline.policy).unwrap();
        for kinds in PAIRS {
            let f = Fixture::new(kinds, split, t);
            assert_eq!(serde_json::to_value(&f.policy).unwrap(), wire);
            let reply = f.request(0, &query()).unwrap();
            assert_eq!(&reply[reply.len() - 4..], &OPEN[1..5]);
            assert_eq!(
                f.request(0, b"L").unwrap(),
                [&[0, 1][..], &OPEN[1..]].concat()
            );
            assert_eq!(f.request(1, b"L").unwrap(), [0, 0]);
            let mut wrong = OPEN.to_vec();
            wrong[6] += 1;
            for (i, request) in [(1, OPEN), (0, &wrong[..])] {
                assert_eq!(
                    f.request(i, request).unwrap_err().kind(),
                    ErrorKind::PermissionDenied
                );
            }
            if split {
                let (far, _near) = pair();
                assert_eq!(
                    f.destination(far, PORT + 1, None).unwrap_err().kind(),
                    ErrorKind::PermissionDenied
                );
            }
            f.exercise(None);
            f.exercise(None);
        }
    }
}

#[test]
fn changing_either_local_attachment_ends_streams_and_denies_reuse() {
    for split in [false, true] {
        for kinds in PAIRS {
            for idx in [0, 1] {
                for change in [
                    Change::Generation,
                    Change::Allocation,
                    Change::Isolation,
                    Change::Version,
                    Change::Image,
                    Change::Withdraw,
                ] {
                    let f = Fixture::new(kinds, split, now());
                    f.exercise(Some((idx, change)));
                    f.deny_cached_address(idx);
                }
            }
        }
    }
}

#[test]
fn interrupted_split_stream_releases_both_slots_and_can_reconnect() {
    for kinds in PAIRS {
        let f = Fixture::new(kinds, true, now());
        f.exercise(Some((0, Change::Disconnect)));
        f.exercise(None);
    }
}

#[test]
fn expiring_mixed_grant_closes_open_guests_and_blocks_cached_addresses() {
    for split in [false, true] {
        // Use a genuine two-second remaining grant with unexpired endpoints.
        let f = Fixture::new([Container, Microvm], split, now() - 118);
        let mut invalid = f.policy.clone();
        invalid.endpoints[1].expires_at = invalid.expires_at - 1;
        assert!(!invalid.valid());
        f.exercise(Some((0, Change::Expire)));
        f.deny_cached_address(0);
        if split {
            f.deny_cached_address(1);
        }
    }
}
