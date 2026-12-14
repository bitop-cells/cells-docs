//! Opt-in host side of the two-container lab. The caller owns both containers.
//! The helpers run the HTTP client and server and check the payload and TCP FINs.
#![cfg(unix)]

use cells_core::project::{
    Member, Project,
    network::{Endpoint, Policy, Rule},
};
use cells_runtime::project::{Window, framing::MAX_FRAME};
use std::{
    cell::Cell,
    env,
    io::{self, ErrorKind, Read, Write},
    net::Shutdown,
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Child, Command, Stdio},
    thread::{self, Scope, ScopedJoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const TIMEOUT: Duration = Duration::from_secs(15);
const POLL: Duration = Duration::from_millis(5);
const HOST: &str = "local";
const HELPER: &str = "/usr/local/bin/cells-provider-lab";

// Guard inspect as well as exec, including assertion failures and partial setup.
struct Process(Child);

impl Process {
    fn finish(&mut self, role: &str, deadline: Instant) -> io::Result<()> {
        loop {
            if let Some(status) = self.0.try_wait()? {
                return if status.success() {
                    Ok(())
                } else {
                    Err(io::Error::other(format!(
                        "docker {role} exited with {status}"
                    )))
                };
            }
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    ErrorKind::TimedOut,
                    format!("docker {role}"),
                ));
            }
            thread::sleep(POLL);
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.finish("cleanup", Instant::now() + Duration::from_secs(2));
        }
    }
}

struct Lab {
    socket: String,
    ids: [String; 2],
    image: String,
    name: String,
}

fn hex_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Lab {
    fn from_env() -> Self {
        let socket = env::var("CELLS_PROVIDER_LOCAL").unwrap();
        assert!(socket.starts_with("unix:///") && socket.len() > "unix:///".len());
        let ids = ["CELLS_PROVIDER_SOURCE", "CELLS_PROVIDER_DEST"].map(|k| env::var(k).unwrap());
        assert!(ids.iter().all(|id| hex_id(id)));
        assert_ne!(ids[0], ids[1]);
        let image = env::var("CELLS_PROVIDER_IMAGE").unwrap();
        assert!(image.strip_prefix("sha256:").is_some_and(hex_id));
        let name = env::var("CELLS_PROVIDER_NAME").unwrap();
        let token = name.strip_prefix("cells-provider-test-").unwrap();
        assert!(
            token.len() == 24
                && token
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        );
        Self {
            socket,
            ids,
            image,
            name,
        }
    }

    fn docker(&self) -> Command {
        let mut cmd = Command::new("docker");
        cmd.env_remove("DOCKER_CONTEXT")
            .env_remove("DOCKER_HOST")
            .env_remove("DOCKER_TLS")
            .env_remove("DOCKER_TLS_VERIFY")
            .args(["--host", &self.socket])
            .stdin(Stdio::null());
        cmd
    }

    fn verify(&self) -> io::Result<()> {
        // Request only the attachment fields, never the container environment.
        let (reader, writer) = UnixStream::pair()?;
        reader.set_read_timeout(Some(Duration::from_secs(2)))?;
        let mut process = Process(
            self.docker()
                .args([
                    "container",
                    "inspect",
                    "--format",
                    concat!("{{.Id}} {{.Image}} {{.State.Running}} {{.HostConfig.NetworkMode}} ",
                         "{{.Name}} {{index .Config.Labels \"cells.test\"}} {{.Config.User}} ",
                         "{{.HostConfig.ReadonlyRootfs}} {{.HostConfig.Privileged}} ",
                         "{{len .Mounts}} {{(index .Mounts 0).Type}} {{(index .Mounts 0).Destination}}"),
                ])
                .args(&self.ids)
                .stdout(Stdio::from(OwnedFd::from(writer)))
                .spawn()?,
        );
        process.finish("inspect", Instant::now() + Duration::from_secs(3))?;
        let mut actual = String::new();
        reader.take(1024).read_to_string(&mut actual)?;
        let tag = self.name.strip_prefix("cells-provider-test-").unwrap();
        let expected = ["web", "api"]
            .into_iter()
            .enumerate()
            .map(|(i, role)| {
                format!(
                    "{} {} true none /{}-{role} {tag} 65534:65534 true false 1 volume /work\n",
                    self.ids[i], self.image, self.name
                )
            })
            .collect::<String>();
        if actual != expected {
            return Err(io::Error::other(
                "unexpected container ID, image, state or network",
            ));
        }
        Ok(())
    }

    fn policy(&self) -> Policy {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        // The last six hex digits select the guest alias (api = 127.64.0.2).
        // Only the full, inspected IDs below are ever used as exec targets.
        let members: Vec<_> = ["web", "api"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| Member {
                name: name.into(),
                cell_id: format!("c-{}{:06x}", &self.ids[i][..26], i + 1),
            })
            .collect();
        let endpoints = members
            .iter()
            .map(|member| Endpoint {
                cell_id: member.cell_id.clone(),
                host: HOST.into(),
                generation: 1,
                expires_at: now + 180,
            })
            .collect();
        Policy {
            owner: "alice".into(),
            runner: "runner".into(),
            project: Project {
                name: "store".into(),
                revision: 1,
                members,
            },
            issued_at: now,
            expires_at: now + 120,
            endpoints,
            rules: vec![Rule {
                from: "web".into(),
                to: "api".into(),
                port: 8000,
            }],
        }
    }

    fn attach<'s>(
        &self,
        scope: &'s Scope<'s, '_>,
        role: &'static str,
    ) -> io::Result<(UnixStream, Client<'s>)> {
        let id = match role {
            "source" | "denied" => &self.ids[0],
            "destination" => &self.ids[1],
            _ => unreachable!(),
        };
        let (worker, guest) = UnixStream::pair()?;
        let (mut output, writer) = UnixStream::pair()?;
        output.set_read_timeout(Some(TIMEOUT))?;
        guest.set_write_timeout(Some(TIMEOUT))?;
        let process = Process(
            self.docker()
                .args(["exec", "-i", id, HELPER, role])
                .stdin(Stdio::from(OwnedFd::from(guest.try_clone()?)))
                .stdout(Stdio::from(OwnedFd::from(writer)))
                .spawn()?,
        );
        // stdout needs its own EOF even while Docker still has stdin open.
        // Keep a read handle alive through Window's shutdown on macOS.
        let mut sink = guest.try_clone()?;
        let pump = scope.spawn(move || {
            let result = forward(&mut output, &mut sink, role);
            // Wake Window even on unexpected stdout EOF. For a refusal the
            // worker may already have closed its end after reading the request.
            let shutdown = sink.shutdown(Shutdown::Write);
            result?;
            if role != "denied" {
                shutdown?;
            }
            assert_eq!(output.read(&mut [0])?, 0, "trailing {role} output");
            Ok(())
        });
        Ok((
            worker,
            Client {
                role,
                process,
                pump,
                _guest: guest,
            },
        ))
    }
}

struct Client<'s> {
    role: &'static str,
    process: Process,
    pump: ScopedJoinHandle<'s, io::Result<()>>,
    _guest: UnixStream,
}

impl Client<'_> {
    fn finish(mut self, deadline: Instant) -> io::Result<()> {
        self.process.finish(self.role, deadline)?;
        self.pump.join().unwrap()
    }
}

// Forward the original wire bytes. Observe frame boundaries so a legacy CLI
// waiting for stdin EOF cannot keep the relay open after a genuine framed FIN.
fn forward(output: &mut UnixStream, sink: &mut UnixStream, role: &str) -> io::Result<()> {
    let expected: &[u8] = match role {
        "source" => &[b'F', 127, 64, 0, 2, 31, 64],
        "denied" => &[b'F', 127, 64, 0, 2, 31, 65],
        "destination" => b"OK 72\n",
        _ => unreachable!(),
    };
    let mut buf = [0; MAX_FRAME];
    let prefix = &mut buf[..expected.len()];
    output.read_exact(prefix)?;
    if &*prefix != expected {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("unexpected {role} handshake"),
        ));
    }
    sink.write_all(prefix)?;
    if role == "denied" {
        return Ok(());
    }
    if role == "destination" {
        output.read_exact(&mut buf[..1])?;
        if buf[0] != 1 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "missing destination ACK",
            ));
        }
        sink.write_all(&buf[..1])?;
    }
    loop {
        let mut header = [0; 2];
        output.read_exact(&mut header)?;
        let len = usize::from(u16::from_be_bytes(header));
        if len > MAX_FRAME {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "oversized guest frame",
            ));
        }
        output.read_exact(&mut buf[..len])?;
        sink.write_all(&header)?;
        sink.write_all(&buf[..len])?;
        if len == 0 {
            return Ok(());
        }
    }
}

#[test]
#[ignore = "requires two isolated, running cells-provider-lab containers on a local Docker socket"]
fn container_project_http() -> io::Result<()> {
    let lab = Lab::from_env();
    lab.verify()?;
    let policy = lab.policy();
    let window = Window::new(policy.clone(), HOST)?;
    let [web, api] = &policy.endpoints[..] else {
        unreachable!()
    };

    for role in ["source", "denied", "source"] {
        let deadline = Instant::now() + TIMEOUT;
        let checked = Cell::new(Instant::now());
        let current = |p: &Policy| {
            if p != &policy || Instant::now() >= deadline {
                return false;
            }
            // Window polls every few milliseconds. Bound inspection traffic.
            if checked.get().elapsed() >= Duration::from_millis(500) {
                if lab.verify().is_err() {
                    return false;
                }
                checked.set(Instant::now());
            }
            true
        };
        assert_eq!(window.stream_counts(current)?, [0]);
        thread::scope(|scope| -> io::Result<()> {
            let (peer, source) = lab.attach(scope, role)?;
            let mut destination = None;
            // Sample inside the relay's authorization check, even for a
            // response too fast to observe reliably from a polling thread.
            // None would mean the handshake failed before policy evaluation.
            let observed = Cell::new(None);
            let observe = |p: &Policy| {
                if !current(p) {
                    return false;
                }
                if observed.get() != Some(1) {
                    observed.set(Some(window.stream_counts(current).unwrap()[0]));
                }
                true
            };
            let result = window.handle(peer, web, observe, |target| {
                assert_eq!(role, "source", "refused port reached dial");
                assert_eq!(target, api);
                lab.verify()?;
                checked.set(Instant::now());
                let (remote, client) = lab.attach(scope, "destination")?;
                destination = Some(client);
                Ok(remote)
            });
            if role == "denied" {
                assert_eq!(result.unwrap_err().kind(), ErrorKind::PermissionDenied);
                assert!(destination.is_none());
                assert_eq!(observed.get(), Some(0));
            } else {
                result?;
                assert_eq!(observed.get(), Some(1));
                destination
                    .expect("allowed stream never dialed api")
                    .finish(deadline)?;
            }
            source.finish(deadline)
        })?;
        assert_eq!(window.stream_counts(current)?, [0]);
        lab.verify()?;
    }
    Ok(())
}
