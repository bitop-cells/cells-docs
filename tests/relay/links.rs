//! Loopback-only acceptance of real `cells-link` worker processes paired with
//! `cells_controller::relay::{Control, Grant, Registry}` over `link::gateway_*`.
//! Run via `python3 -B links.py` for disposable identities and network sandbox.
#[allow(dead_code)]
#[path = "../../../cells-controller/tests/relay/support.rs"]
mod support;

use cells_controller::relay::{Control, Grant, Registry, Ticket};
use cells_core::{
    link::{self, Server},
    project::network::{Endpoint, Policy},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    net::{SocketAddr, TcpListener},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const KEY: &str = "0123456789abcdef0123456789abcdef";
const TIMEOUT: Duration = Duration::from_secs(5);
const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);

fn is_hex32(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn mkdir_private(path: &Path) {
    let mut cur = PathBuf::new();
    for comp in path.components() {
        cur.push(comp);
        if !cur.exists() {
            fs::create_dir(&cur).unwrap();
            fs::set_permissions(&cur, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn write_private(path: &Path, bytes: &[u8]) {
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)
        .unwrap();
    file.write_all(bytes).unwrap();
    file.flush().unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
}

struct ChildGuard {
    name: String,
    child: Child,
    log: PathBuf,
}

impl ChildGuard {
    fn spawn(bin: &Path, alias: &str, home: &Path, log: PathBuf) -> Self {
        let stderr = File::create(&log).unwrap();
        let stdout = stderr.try_clone().unwrap();
        let child = Command::new(bin)
            .env_clear()
            .env("HOME", home)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr))
            .spawn()
            .unwrap_or_else(|e| panic!("failed to spawn cells-link for {alias}: {e}"));
        Self {
            name: alias.to_owned(),
            child,
            log,
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if thread::panicking()
            && let Ok(text) = fs::read_to_string(&self.log)
            && !text.trim().is_empty()
        {
            eprintln!("--- {} cells-link log ---\n{}", self.name, text.trim());
        }
    }
}

struct StopThreads {
    stop: Arc<AtomicBool>,
    handles: Vec<JoinHandle<()>>,
}

impl Drop for StopThreads {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

type SocketMap = Arc<Mutex<HashMap<String, Arc<UnixListener>>>>;

struct WorkerEnv {
    home: PathBuf,
    sockets: SocketMap,
}

impl WorkerEnv {
    fn setup(
        root: &Path,
        short: &str,
        alias: &str,
        endpoint: SocketAddr,
        stop: Arc<AtomicBool>,
        threads: &mut Vec<JoinHandle<()>>,
    ) -> Self {
        let home = root.join(short);
        let link_dir = home.join(".config/bitop-cells/link");
        let store = home.join(".local/share/bitop-cells/managed-v1");
        mkdir_private(&link_dir);
        mkdir_private(&store);
        assert!(
            store.join(format!("r-{KEY}")).as_os_str().len() < 104,
            "temporary socket path too long for Unix domain sockets: {}",
            store.display()
        );
        for name in ["ca.der", "cert.der", "key.der", "server.der"] {
            let bytes = fs::read(root.join(alias).join(name)).unwrap();
            write_private(&link_dir.join(name), &bytes);
        }
        write_private(&link_dir.join("endpoint"), format!("{endpoint}\n").as_bytes());
        write_private(&store.join("project.enabled"), format!("{alias}\n").as_bytes());

        let agent_sock = cells_agent::agent_socket(&store);
        let listener = UnixListener::bind(&agent_sock).unwrap();
        listener.set_nonblocking(true).unwrap();

        let sockets: SocketMap = Arc::new(Mutex::new(HashMap::new()));
        let map = Arc::clone(&sockets);
        let store_copy = store.clone();
        threads.push(thread::spawn(move || {
            serve_supervisor(listener, store_copy, map, stop);
        }));

        Self { home, sockets }
    }

    fn relay_listener(&self, key: &str) -> Arc<UnixListener> {
        let map = self.sockets.lock().unwrap();
        Arc::clone(
            map.get(key)
                .unwrap_or_else(|| panic!("missing simulated r-{key} listener")),
        )
    }
}

fn serve_supervisor(
    listener: UnixListener,
    store: PathBuf,
    sockets: SocketMap,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut peer, _)) => {
                let _ = peer.set_read_timeout(Some(TIMEOUT));
                let _ = peer.set_write_timeout(Some(TIMEOUT));
                let reply = handle_supervisor_request(&mut peer, &store, &sockets);
                let _ = peer.write_all(reply.to_string().as_bytes());
                let _ = peer.flush();
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(_) => break,
        }
    }
}

fn handle_supervisor_request(peer: &mut UnixStream, store: &Path, sockets: &SocketMap) -> Value {
    let Ok(value) = cells_agent::read_reply(peer) else {
        return json!({"error": "bad request"});
    };
    let Some(items) = value.as_array() else {
        return json!({"error": "expected array"});
    };
    let Some(args) = items
        .iter()
        .map(|v| v.as_str())
        .collect::<Option<Vec<_>>>()
    else {
        return json!({"error": "expected strings"});
    };
    match args.as_slice() {
        ["project-split", key, raw_policy]
            if is_hex32(key) && serde_json::from_str::<Policy>(raw_policy).is_ok() =>
        {
            let path = store.join(format!("r-{key}"));
            if path.exists() {
                let _ = fs::remove_file(&path);
            }
            match UnixListener::bind(&path) {
                Ok(listener) => {
                    if listener.set_nonblocking(true).is_err() {
                        return json!({"error": "listener config failed"});
                    }
                    sockets
                        .lock()
                        .unwrap()
                        .insert((*key).to_owned(), Arc::new(listener));
                    json!({"ok": {"key": key, "active": true}})
                }
                Err(e) => json!({"error": format!("bind failed: {e}")}),
            }
        }
        ["project-close", key] if is_hex32(key) => {
            sockets.lock().unwrap().remove(*key);
            let path = store.join(format!("r-{key}"));
            let _ = fs::remove_file(&path);
            json!({"ok": {"key": key, "active": false}})
        }
        _ => json!({"error": "unexpected command"}),
    }
}

struct Gateway {
    addr: SocketAddr,
    registry: Arc<Registry>,
    control_rx: Receiver<(Server, Vec<u8>)>,
    source_data_rx: Receiver<(Server, Vec<u8>, [u8; 32])>,
    dest_data_rx: Receiver<(Vec<u8>, Ticket, io::Result<()>)>,
}

impl Gateway {
    fn start(
        ctrl_dir: &Path,
        stop: Arc<AtomicBool>,
        threads: &mut Vec<JoinHandle<()>>,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        assert!(addr.ip().is_loopback());
        listener.set_nonblocking(true).unwrap();

        let config = link::gateway_server(ctrl_dir).unwrap();
        let registry = Arc::new(Registry::default());
        let (control_tx, control_rx) = mpsc::channel();
        let (source_data_tx, source_data_rx) = mpsc::channel();
        let (dest_data_tx, dest_data_rx) = mpsc::channel();
        let reg = Arc::clone(&registry);

        threads.push(thread::spawn(move || {
            while !stop.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((sock, peer)) => {
                        assert!(peer.ip().is_loopback());
                        if sock.set_nonblocking(false).is_err() {
                            continue;
                        }
                        let cfg = Arc::clone(&config);
                        let reg = Arc::clone(&reg);
                        let ctx = control_tx.clone();
                        let stx = source_data_tx.clone();
                        let dtx = dest_data_tx.clone();
                        let _ = thread::spawn(move || {
                            let Ok((mut server, cert)) = link::gateway_accept(cfg, sock) else {
                                return;
                            };
                            match server.conn.alpn_protocol() {
                                Some(link::PROTOCOL) => {
                                    let _ = server.sock.set_read_timeout(Some(STARTUP_TIMEOUT));
                                    let _ = server.sock.set_write_timeout(Some(TIMEOUT));
                                    let _ = ctx.send((server, cert));
                                }
                                Some(link::DATA_PROTOCOL) => {
                                    let _ = server.sock.set_read_timeout(Some(TIMEOUT));
                                    let _ = server.sock.set_write_timeout(Some(TIMEOUT));
                                    let mut role = [0u8; 1];
                                    if server.read_exact(&mut role).is_err() {
                                        return;
                                    }
                                    match role[0] {
                                        b'S' => {
                                            let mut key = [0u8; 32];
                                            if server.read_exact(&mut key).is_ok() {
                                                let _ = stx.send((server, cert, key));
                                            }
                                        }
                                        b'D' => {
                                            let mut ticket = [0u8; 32];
                                            if server.read_exact(&mut ticket).is_ok() {
                                                let routed = reg.route(ticket, server);
                                                let _ = dtx.send((cert, ticket, routed));
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                                _ => {}
                            }
                        });
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        }));

        Self {
            addr,
            registry,
            control_rx,
            source_data_rx,
            dest_data_rx,
        }
    }
}

struct ControlPeer {
    control: Control,
    stream: Server,
    seq: u64,
    cert: Vec<u8>,
}

impl ControlPeer {
    fn call(&mut self, args: &[&str]) -> Value {
        self.seq += 1;
        link::send(&mut self.stream, &(self.seq, args)).unwrap();
        let (reply_seq, reply): (u64, Value) = link::read(&mut self.stream, 65_536).unwrap();
        assert_eq!(reply_seq, self.seq, "mismatched control reply sequence");
        reply
    }

    fn hello(&mut self) {
        let reply = self.call(&[]);
        assert_eq!(reply, json!({"ok": "pong"}));
    }

    fn split(&mut self, key: &str, raw_policy: &str) {
        let reply = self.call(&["project-split", key, raw_policy]);
        assert_eq!(reply, json!({"ok": {"key": key, "active": true}}));
    }

    fn accept(&mut self, key: &str, dest_ticket: &Ticket) {
        let hex_ticket = hex_encode(dest_ticket);
        let reply = self.call(&["project-accept", key, &hex_ticket]);
        assert_eq!(reply, json!({"ok": {"key": key, "accepted": true}}));
    }

    fn close(&mut self, key: &str) {
        let reply = self.call(&["project-close", key]);
        assert_eq!(reply, json!({"ok": {"key": key, "active": false}}));
    }
}

fn accept_unix(listener: &UnixListener, wait: Duration) -> UnixStream {
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(TIMEOUT)).unwrap();
                stream.set_write_timeout(Some(TIMEOUT)).unwrap();
                return stream;
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock && start.elapsed() < wait => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(e) => panic!("timed out waiting for Unix connection: {e}"),
        }
    }
}

fn assert_closed(stream: &mut UnixStream, label: &str) {
    // accept_unix set a bounded timeout already. On macOS, setsockopt can
    // return EINVAL after a peer has disconnected. Check EOF by reading.
    let mut byte = [0u8; 1];
    match stream.read(&mut byte) {
        Ok(0) => {}
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::ConnectionReset
                    | ErrorKind::UnexpectedEof
                    | ErrorKind::ConnectionAborted
                    | ErrorKind::BrokenPipe
            ) => {}
        other => panic!("{label} stayed open or received unexpected data: {other:?}"),
    }
}

fn open_relayed_stream(
    grant: &Grant,
    gateway: &Gateway,
    alpha: &ControlPeer,
    beta: &mut ControlPeer,
    src_ep: &Endpoint,
    dst_ep: &Endpoint,
    alpha_r: &UnixListener,
    beta_r: &UnixListener,
    key: &str,
) -> (UnixStream, UnixStream, JoinHandle<io::Result<()>>) {
    let mut alpha_local = accept_unix(alpha_r, TIMEOUT);
    let mut role = [0u8; 1];
    alpha_local.read_exact(&mut role).unwrap();
    assert_eq!(role, [b'S'], "source link must announce 'S' on r-{{key}}");
    alpha_local.write_all(&[1u8]).unwrap();

    let (mut src_data, peer_cert, got_key) = gateway
        .source_data_rx
        .recv_timeout(TIMEOUT)
        .expect("timed out waiting for alpha data connection");
    assert_eq!(peer_cert, alpha.cert, "unexpected source data certificate");
    assert_eq!(
        &got_key,
        key.as_bytes(),
        "unexpected project key on alpha data stream"
    );

    let pending = grant
        .reserve((&alpha.control, src_ep), (&beta.control, dst_ep), 5432)
        .unwrap();
    let registry = Arc::clone(&gateway.registry);
    let (offer, invitations) = mpsc::channel();
    let relay_job = thread::spawn(move || {
        registry.serve(pending, |tickets| {
            offer.send(tickets).unwrap();
            Ok(())
        })
    });
    let [src_ticket, dst_ticket] = invitations.recv_timeout(Duration::from_secs(2)).unwrap();

    src_data.write_all(&src_ticket).unwrap();
    src_data.flush().unwrap();
    let mut echoed = [0u8; 32];
    src_data.read_exact(&mut echoed).unwrap();
    assert_eq!(echoed, src_ticket, "alpha data stream did not echo ticket");
    gateway.registry.route(echoed, src_data).unwrap();

    beta.accept(key, &dst_ticket);

    let (dest_cert, got_ticket, routed) = gateway
        .dest_data_rx
        .recv_timeout(TIMEOUT)
        .expect("timed out waiting for beta data connection");
    assert_eq!(dest_cert, beta.cert, "unexpected destination data certificate");
    assert_eq!(
        got_ticket, dst_ticket,
        "unexpected destination ticket on beta data stream"
    );
    routed.expect("routing beta data stream into registry failed");

    let mut beta_local = accept_unix(beta_r, TIMEOUT);
    let mut dst_role = [0u8; 1];
    beta_local.read_exact(&mut dst_role).unwrap();
    assert_eq!(
        dst_role,
        [b'D'],
        "destination link must announce 'D' on r-{{key}}"
    );
    beta_local.write_all(&[1u8]).unwrap();

    let mut ack = [0u8; 1];
    alpha_local.read_exact(&mut ack).unwrap();
    assert_eq!(ack, [1u8], "source did not receive destination guest-ACK");

    (alpha_local, beta_local, relay_job)
}

fn exchange_payloads(
    alpha_local: &mut UnixStream,
    beta_local: &mut UnixStream,
    request: &[u8],
    response: &[u8],
) {
    let req = request.to_vec();
    let mut a_tx = alpha_local.try_clone().unwrap();
    let send_req = thread::spawn(move || a_tx.write_all(&req).unwrap());
    let mut got_req = vec![0u8; request.len()];
    beta_local.read_exact(&mut got_req).unwrap();
    send_req.join().unwrap();
    assert_eq!(got_req, request);

    let resp = response.to_vec();
    let mut b_tx = beta_local.try_clone().unwrap();
    let send_resp = thread::spawn(move || b_tx.write_all(&resp).unwrap());
    let mut got_resp = vec![0u8; response.len()];
    alpha_local.read_exact(&mut got_resp).unwrap();
    send_resp.join().unwrap();
    assert_eq!(got_resp, response);
}

fn wait_controls(
    gateway: &Gateway,
    ctrl_dir: &Path,
    alpha_cert: &[u8],
    beta_cert: &[u8],
) -> (ControlPeer, ControlPeer) {
    let deadline = Instant::now() + STARTUP_TIMEOUT;
    let mut alpha = None;
    let mut beta = None;
    while alpha.is_none() || beta.is_none() {
        let left = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .expect("timed out waiting for alpha and beta cells-link control sessions");
        let (stream, cert) = gateway
            .control_rx
            .recv_timeout(left)
            .expect("timed out waiting for cells-link control session");
        assert_eq!(stream.conn.alpn_protocol(), Some(link::PROTOCOL));
        if cert == alpha_cert && alpha.is_none() {
            let control = Control::bind(ctrl_dir, "alpha", alpha_cert, &stream).unwrap();
            alpha = Some(ControlPeer {
                control,
                stream,
                seq: 0,
                cert,
            });
        } else if cert == beta_cert && beta.is_none() {
            let control = Control::bind(ctrl_dir, "beta", beta_cert, &stream).unwrap();
            beta = Some(ControlPeer {
                control,
                stream,
                seq: 0,
                cert,
            });
        }
    }
    (alpha.unwrap(), beta.unwrap())
}

#[test]
#[ignore = "use links.py for disposable identities and loopback sandbox"]
fn real_cells_link_relay_acceptance() {
    let root = fs::canonicalize(
        env::var_os("CELLS_RELAY_TEST_ROOT").expect("CELLS_RELAY_TEST_ROOT must be set by links.py"),
    )
    .unwrap();
    let link_bin = env::var_os("CELLS_LINK_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../cells-agent/target/debug/cells-link")
        });
    assert!(
        link_bin.is_file(),
        "cells-link binary missing at {}",
        link_bin.display()
    );

    let ctrl_dir = root.join("controller");
    let alpha_cert = fs::read(root.join("alpha/cert.der")).unwrap();
    let beta_cert = fs::read(root.join("beta/cert.der")).unwrap();

    let mut threads = StopThreads {
        stop: Arc::new(AtomicBool::new(false)),
        handles: Vec::new(),
    };
    let gateway = Gateway::start(&ctrl_dir, Arc::clone(&threads.stop), &mut threads.handles);
    let alpha_env = WorkerEnv::setup(
        &root,
        "a",
        "alpha",
        gateway.addr,
        Arc::clone(&threads.stop),
        &mut threads.handles,
    );
    let beta_env = WorkerEnv::setup(
        &root,
        "b",
        "beta",
        gateway.addr,
        Arc::clone(&threads.stop),
        &mut threads.handles,
    );

    let _alpha_proc = ChildGuard::spawn(&link_bin, "alpha", &alpha_env.home, root.join("alpha.log"));
    let _beta_proc = ChildGuard::spawn(&link_bin, "beta", &beta_env.home, root.join("beta.log"));

    let (mut alpha, mut beta) = wait_controls(&gateway, &ctrl_dir, &alpha_cert, &beta_cert);
    alpha.hello();
    beta.hello();

    let policy = support::policy();
    let raw_policy = serde_json::to_string(&policy).unwrap();
    let src_ep = policy.endpoints[0].clone();
    let dst_ep = policy.endpoints[1].clone();

    alpha.split(KEY, &raw_policy);
    beta.split(KEY, &raw_policy);

    let alpha_r = alpha_env.relay_listener(KEY);
    let beta_r = beta_env.relay_listener(KEY);

    let grant = Grant::install(policy.clone(), |candidate| candidate == &policy).unwrap();

    // 1) Repeat requests (3 sequential full-duplex streams on the same split).
    for round in 1u8..=3 {
        let (mut alpha_local, mut beta_local, relay_job) = open_relayed_stream(
            &grant,
            &gateway,
            &alpha,
            &mut beta,
            &src_ep,
            &dst_ep,
            &alpha_r,
            &beta_r,
            KEY,
        );
        let req = if round == 2 {
            (0..24_576).map(|i| ((i * 31 + 7) % 251) as u8).collect()
        } else {
            format!("\0\x0creq-round-{round:02}\0\0").into_bytes()
        };
        let resp = if round == 2 {
            (0..40_960).map(|i| ((i * 17 + 13) % 241) as u8).collect()
        } else {
            format!("\0\x0dresp-round-{round:02}\0\0").into_bytes()
        };
        exchange_payloads(&mut alpha_local, &mut beta_local, &req, &resp);
        alpha.hello();
        drop(alpha_local);
        assert_closed(&mut beta_local, "beta_local after source close");
        drop(beta_local);
        let _ = relay_job.join().unwrap();
        println!("PASS repeat relayed stream {round}/3 through real cells-link processes");
    }

    // 2) Grant withdrawal closes an active idle stream promptly.
    {
        let (mut alpha_local, mut beta_local, relay_job) = open_relayed_stream(
            &grant,
            &gateway,
            &alpha,
            &mut beta,
            &src_ep,
            &dst_ep,
            &alpha_r,
            &beta_r,
            KEY,
        );
        exchange_payloads(
            &mut alpha_local,
            &mut beta_local,
            b"\0\x08withdraw",
            b"\0\x05alive",
        );
        let start = Instant::now();
        grant.revoke();
        assert_closed(&mut alpha_local, "alpha_local after grant withdrawal");
        assert_closed(&mut beta_local, "beta_local after grant withdrawal");
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "withdrawal close took {:?}",
            start.elapsed()
        );
        assert_eq!(
            relay_job.join().unwrap().unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        assert!(
            grant
                .reserve((&alpha.control, &src_ep), (&beta.control, &dst_ep), 5432)
                .is_err()
        );
        println!("PASS withdrawal closed active cells-link relay stream promptly");
    }

    // 3) Control session loss closes an active idle stream promptly.
    {
        let grant2 = Grant::install(policy.clone(), |candidate| candidate == &policy).unwrap();
        let (mut alpha_local, mut beta_local, relay_job) = open_relayed_stream(
            &grant2,
            &gateway,
            &alpha,
            &mut beta,
            &src_ep,
            &dst_ep,
            &alpha_r,
            &beta_r,
            KEY,
        );
        exchange_payloads(
            &mut alpha_local,
            &mut beta_local,
            b"\0\x0bcontrolloss",
            b"\0\x05ready",
        );
        let start = Instant::now();
        drop(beta);
        assert_closed(&mut alpha_local, "alpha_local after control loss");
        assert_closed(&mut beta_local, "beta_local after control loss");
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "control-loss close took {:?}",
            start.elapsed()
        );
        assert_eq!(
            relay_job.join().unwrap().unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        println!("PASS control loss closed active cells-link relay stream promptly");
    }

    alpha.close(KEY);
}
