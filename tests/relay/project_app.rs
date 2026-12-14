//! Exercise the worker and controller libraries together. Unix pairs stand
//! in for Firecracker. No real accounts, agents, listeners or VMs are needed.
#[path = "../../../cells-controller/tests/relay/support.rs"]
mod support;
use cells_controller::relay::{Grant, Registry, Ticket};
use cells_core::project::network::Policy;
use cells_runtime::project::{framing::Framed, remote::RemoteWindow};
use postgres::{Client, Config, NoTls};
use std::{
    env,
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    sync::Arc,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use support::*;

type Job = JoinHandle<()>;
fn pipe() -> (UnixStream, UnixStream) {
    let (a, b) = UnixStream::pair().unwrap();
    for s in [&a, &b] {
        s.set_read_timeout(Some(Duration::from_secs(6))).unwrap();
        s.set_write_timeout(Some(Duration::from_secs(6))).unwrap();
    }
    (a, b)
}

fn attach(host: &str, ticket: Ticket, registry: &Registry, jobs: &mut Vec<Job>) -> UnixStream {
    let (local, worker) = pipe();
    let (client, server) = pair(host, true, true);
    let mut server = server.unwrap();
    jobs.push(thread::spawn(move || {
        let _ = cells_agent::relay::bridge(worker, client.unwrap(), ticket, || true);
    }));
    let mut key = [0; 32];
    server.read_exact(&mut key).unwrap();
    registry.route(key, server).unwrap();
    local
}

fn guest(stream: UnixStream, app: UnixStream) {
    let mut tx = Framed::new(stream.try_clone().unwrap());
    let mut from = app.try_clone().unwrap();
    let send = thread::spawn(move || {
        if io::copy(&mut from, &mut tx).is_ok() {
            let _ = tx.finish();
        }
    });
    let mut rx = Framed::new(stream);
    let mut app = app;
    let _ = io::copy(&mut rx, &mut app);
    let _ = app.shutdown(Shutdown::Both);
    send.join().unwrap();
}

fn sql(dir: &Path, admin: bool) -> Client {
    let mut c = Config::new();
    c.host_path(dir)
        .port(5432)
        .connect_timeout(Duration::from_secs(3));
    if admin {
        c.user("cells_admin").dbname("postgres");
    } else {
        c.user("app").dbname("app").application_name("relay-client");
    }
    c.connect(NoTls).unwrap()
}

fn db_sessions(admin: &mut Client) -> i64 {
    admin
        .query_one(
            "SELECT count(*) FROM pg_stat_activity WHERE application_name = 'relay-client'",
            &[],
        )
        .unwrap()
        .get(0)
}

fn exercise(policy: &Policy, db: &Path, admin: &mut Client, failure: &str) {
    let (a, mut ac, mut a_server) = control("alpha");
    let (b, mut bc, mut b_server) = control("beta");
    let grant = Grant::install(policy.clone(), |candidate| candidate == policy).unwrap();
    let src = policy.endpoints[0].clone();
    let dst = policy.endpoints[1].clone();
    let pending = grant.reserve((&a, &src), (&b, &dst), 5432).unwrap();
    let mut jobs = vec![];
    let registry = Arc::new(Registry::default());
    let inbox = Arc::clone(&registry);
    let (offer, invitations) = std::sync::mpsc::channel();
    jobs.push(thread::spawn(move || {
        let _ = inbox.serve(pending, |keys| {
            offer.send(keys).unwrap();
            Ok(())
        });
    }));
    let [ka, kb] = invitations.recv_timeout(Duration::from_secs(1)).unwrap();
    let left = attach(
        "alpha",
        deliver(&mut a_server, &mut ac, ka),
        &registry,
        &mut jobs,
    );
    let right = attach(
        "beta",
        deliver(&mut b_server, &mut bc, kb),
        &registry,
        &mut jobs,
    );
    let alpha = Arc::new(RemoteWindow::new(policy.clone(), "alpha").unwrap());
    let beta = Arc::new(RemoteWindow::new(policy.clone(), "beta").unwrap());
    let (request, mut client) = pipe();
    let (destination, mut helper) = pipe();
    let src_copy = src.clone();
    let dst_copy = dst.clone();
    let host = Arc::clone(&beta);
    jobs.push(thread::spawn(move || {
        let _ = host.destination(
            right,
            &src_copy,
            &dst_copy,
            5432,
            |_| true,
            |target| {
                assert_eq!(target, &dst_copy);
                Ok(destination)
            },
        );
    }));
    let ip = policy
        .resolve(now(), &src, "db.shop.cells.internal")
        .unwrap();
    let host = Arc::clone(&alpha);
    jobs.push(thread::spawn(move || {
        let _ = host.source(
            request,
            &src,
            |_| true,
            |source, dest, port| {
                assert_eq!((source, dest, port), (&src, &dst, 5432));
                Ok(left)
            },
        );
    }));
    let refuse = failure == "refused";
    let socket = db.join(".s.PGSQL.5432");
    jobs.push(thread::spawn(move || {
        let mut command = [0; 13];
        helper.read_exact(&mut command).unwrap();
        assert_eq!(&command, b"CONNECT 8002\n");
        helper.write_all(b"OK 1234\n").unwrap();
        let mut port = [0; 2];
        helper.read_exact(&mut port).unwrap();
        assert_eq!(u16::from_be_bytes(port), 5432);
        if refuse {
            helper.write_all(&[0]).unwrap();
            return;
        }
        let app = UnixStream::connect(socket).unwrap();
        helper.write_all(&[1]).unwrap();
        guest(helper, app);
    }));
    client.write_all(b"F").unwrap();
    client.write_all(&ip.octets()).unwrap();
    client.write_all(&5432u16.to_be_bytes()).unwrap();
    let mut ack = [0];
    if refuse {
        assert_eq!(client.read(&mut ack).unwrap(), 0);
        assert_eq!(db_sessions(admin), 0);
        for job in jobs {
            job.join().unwrap();
        }
        println!("PASS destination refusal reached the source without an ACK");
        return;
    }
    client.read_exact(&mut ack).unwrap();
    assert_eq!(ack, [1]);
    let local = db.parent().unwrap().join(failure);
    std::fs::create_dir(&local).unwrap();
    let listener = UnixListener::bind(local.join(".s.PGSQL.5432")).unwrap();
    jobs.push(thread::spawn(move || {
        guest(client, listener.accept().unwrap().0)
    }));
    let mut user = sql(&local, false);
    let rows = user
        .query("SELECT name FROM items ORDER BY id", &[])
        .unwrap();
    assert_eq!(
        rows.iter()
            .map(|row| row.get::<_, String>(0))
            .collect::<Vec<_>>(),
        ["disposable-alpha", "disposable-beta", "disposable-gamma"]
    );
    assert!(
        user.execute("DELETE FROM items", &[]).unwrap_err().code()
            == Some(&postgres::error::SqlState::INSUFFICIENT_PRIVILEGE)
    );
    assert_eq!(db_sessions(admin), 1);
    let start = Instant::now();
    match failure {
        "source" => alpha.revoke(),
        "destination" => beta.revoke(),
        "controller" => grant.revoke(),
        "session" => drop((b, bc, b_server)),
        _ => unreachable!(),
    }
    // The client sends nothing after revocation. Observe backend removal
    // through the private admin socket before touching the client again.
    while db_sessions(admin) != 0 {
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "idle PostgreSQL survived {failure}"
        );
        thread::sleep(Duration::from_millis(20));
    }
    assert!(user.simple_query("select 1").is_err());
    drop(user);
    for job in jobs {
        job.join().unwrap();
    }
    println!("PASS SELECT over separate TLS workers and idle close on {failure}");
}

#[test]
#[ignore = "use run.py with a disposable PostgreSQL cluster and hybrid identities"]
fn isolated_application_acceptance() {
    let socket = PathBuf::from(env::var_os("CELLS_PG_SOCKET").unwrap());
    let mut admin = sql(&socket, true);
    let p = policy();
    assert!(
        p.resolve(now(), &p.endpoints[1], "api.shop.cells.internal")
            .is_none()
    );
    for failure in ["refused", "source", "destination", "controller", "session"] {
        exercise(&p, &socket, &mut admin, failure);
    }
}
