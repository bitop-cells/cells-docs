/// Disposable in-container fixture exercising production guest request handling.
/// Append at the end of a disposable copy of `cells-runtime/src/guest.rs`.
pub fn app_terminal() -> std::io::Result<()> {
    app_terminal_fixture::run()
}

mod app_terminal_fixture {
    use super::*;
    use rustix::termios::tcgetwinsize;
    use std::os::unix::net::UnixStream;

    const HARD_BUDGET: Duration = Duration::from_secs(12);
    const STEP_CAP: Duration = Duration::from_secs(2);
    const MAX_OUT: usize = 64 * 1024;
    const KEY: &str = "0123456789abcdef0123456789abcdef";
    const ONCE_FILE: &str = "rc36_once.txt";
    const BLOB_FILE: &str = "rc36_blob.bin";
    const CMD_PROBE: &[u8] =
        b"printf 'U=%s T=%s S=%s\\n' \"$(id -u)\" \"$(tty)\" \"$(stty size)\"\n";
    const CMD_ONCE: &[u8] =
        b"printf 'X' >> rc36_once.txt && printf 'ONCE=%s\\n' \"$(cat rc36_once.txt)\"\n";
    const CMD_DUP: &[u8] = b"printf 'X' >> rc36_once.txt\n";
    const BLOB: &[u8] = &[
        0x00, 0x01, 0x02, 0x7f, 0x80, 0xfe, 0xff, b'\r', b'\n', b'R', b'C', b'3', b'6', 0x00, 0xa5,
        0x5a, 0xde, 0xad, 0xbe, 0xef, 0x10, 0x20, 0x30, 0x40, 0x55, 0xaa, 0xc3, 0x3c, 0x09, 0x1b,
        0xf0, 0x0f, 0x99, 0x66, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0x00, 0xff,
    ];

    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_file(Path::new("/work").join(ONCE_FILE));
            let _ = fs::remove_file(Path::new("/work").join(BLOB_FILE));
            let _ = fs::remove_file(&self.0);
        }
    }

    fn err(msg: &'static str) -> io::Error {
        io::Error::other(msg)
    }
    fn refused(msg: &'static str) -> io::Error {
        io::Error::new(ErrorKind::PermissionDenied, msg)
    }
    fn check(cond: bool, msg: &'static str) -> Result<()> {
        if cond { Ok(()) } else { Err(err(msg)) }
    }
    fn step_budget(deadline: Instant) -> Result<Duration> {
        deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .map(|d| d.min(STEP_CAP))
            .ok_or_else(|| io::Error::new(ErrorKind::TimedOut, "app_terminal deadline exceeded"))
    }
    pub(super) fn verify_disposable_env() -> Result<()> {
        if Path::new("/dev/vdb").exists()
            || !Path::new("/bin/setsid").exists()
            || !Path::new("/bin/sh").exists()
            || !fs::symlink_metadata("/work").is_ok_and(|m| m.is_dir())
        {
            return Err(refused("refusing execution: unexpected host or vm layout"));
        }
        let mut mask = 0u8;
        for line in fs::read_to_string("/proc/self/status")?.lines() {
            let Some((k, rest)) = line.split_once(':') else {
                continue;
            };
            let v: Vec<&str> = rest.split_ascii_whitespace().collect();
            let zero = v.len() == 1 && u64::from_str_radix(v[0], 16) == Ok(0);
            match k {
                "Pid" if v.len() == 1 && v[0].parse::<u32>().is_ok_and(|p| p > 1) => mask |= 1,
                "Uid" if v.len() == 4 && v.iter().all(|x| *x == "65534") => mask |= 2,
                "Gid" if v.len() == 4 && v.iter().all(|x| *x == "65534") => mask |= 4,
                "CapEff" if zero => mask |= 8,
                "CapPrm" if zero => mask |= 16,
                "CapBnd" if zero => mask |= 32,
                _ => {}
            }
        }
        if mask != 63 {
            return Err(refused("refusing execution: uid/gid/caps/init mismatch"));
        }
        let (mut root_ro, mut work_rw) = (false, false);
        for line in fs::read_to_string("/proc/self/mountinfo")?.lines() {
            let mut f = line.split_ascii_whitespace();
            let (Some(mp), Some(opts)) = (f.nth(4), f.next()) else {
                continue;
            };
            if mp == "/" {
                root_ro = opts.split(',').any(|o| o == "ro");
            } else if mp == "/work" {
                work_rw = opts.split(',').any(|o| o == "rw");
            }
        }
        if !(root_ro && work_rw) {
            return Err(refused("refusing execution: expected ro / and rw /work"));
        }
        let route = fs::read_to_string("/proc/net/route")?;
        if route.lines().next().is_none() || route.lines().nth(1).is_some() {
            return Err(refused("refusing execution: active IPv4 routes detected"));
        }
        match fs::read_to_string("/proc/net/if_inet6") {
            Ok(v6)
                if !v6
                    .lines()
                    .all(|l| l.split_ascii_whitespace().last() == Some("lo")) =>
            {
                Err(refused("refusing execution: non-loopback IPv6 interface"))
            }
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }

    fn exchange_pair(
        session: &mut Option<Session>,
        args: &[&str],
        deadline: Instant,
        drop_reply: bool,
    ) -> Result<Option<Value>> {
        let budget = step_budget(deadline)?;
        let (server, mut client) = UnixStream::pair()?;
        client.set_write_timeout(Some(budget))?;
        write_frame(&mut client, &json!(args))?;
        let res = exchange_with(
            server,
            session,
            budget,
            if drop_reply { Duration::ZERO } else { budget },
        );
        set_nonblocking(&client)?;
        if drop_reply {
            check(
                matches!(res, Err(e) if e.kind() == ErrorKind::TimedOut),
                "expected timed-out reply",
            )?;
            check(
                matches!(client.read(&mut [0u8; 1]), Ok(0)),
                "missing reply delivered bytes",
            )?;
            return Ok(None);
        }
        res?;
        let body = read_frame(&mut client, Instant::now() + budget)?;
        check(
            matches!(client.read(&mut [0u8; 1]), Ok(0)),
            "trailing reply bytes",
        )?;
        serde_json::from_slice(&body)
            .map(Some)
            .map_err(|_| err("invalid guest reply json"))
    }

    fn call(session: &mut Option<Session>, args: &[&str], deadline: Instant) -> Result<Value> {
        exchange_pair(session, args, deadline, false)?.ok_or_else(|| err("missing reply"))
    }
    fn expect_rejected(
        session: &mut Option<Session>,
        args: &[&str],
        deadline: Instant,
    ) -> Result<()> {
        check(
            call(session, args, deadline)? == json!({"error": "guest rejected request"}),
            "expected rejection",
        )
    }
    fn parse_read(reply: &Value, seq: u64, cursor: u64, done: bool) -> Result<(u64, Vec<u8>)> {
        check(
            reply.get("sequence").and_then(Value::as_u64) == Some(seq),
            "sequence mismatch",
        )?;
        check(
            reply.get("cursor").and_then(Value::as_u64) == Some(cursor),
            "cursor mismatch",
        )?;
        check(
            reply.get("done").and_then(Value::as_bool) == Some(done),
            "done flag mismatch",
        )?;
        let data = reply
            .get("data")
            .and_then(Value::as_str)
            .and_then(|s| B64.decode(s).ok())
            .ok_or_else(|| err("invalid read data"))?;
        let next = cursor
            .checked_add(data.len() as u64)
            .ok_or_else(|| err("cursor overflow"))?;
        check(
            reply.get("next_cursor").and_then(Value::as_u64) == Some(next),
            "next_cursor mismatch",
        )?;
        Ok((next, data))
    }
    fn read_until(
        session: &mut Option<Session>,
        cursor: &mut u64,
        out: &mut Vec<u8>,
        seq: u64,
        deadline: Instant,
        pred: impl Fn(&[u8]) -> bool,
    ) -> Result<()> {
        while !pred(out) {
            let cur = *cursor;
            let (next, data) = parse_read(
                &call(
                    session,
                    &["tty", "agent-read", KEY, &cur.to_string()],
                    deadline,
                )?,
                seq,
                cur,
                false,
            )?;
            if !data.is_empty() {
                check(
                    out.len().saturating_add(data.len()) <= MAX_OUT,
                    "terminal output bound exceeded",
                )?;
                out.extend_from_slice(&data);
                *cursor = next;
            }
        }
        Ok(())
    }

    fn probe_matched(out: &[u8]) -> bool {
        const PREFIX: &[u8] = b"U=65534 T=/dev/pts/";
        out.windows(PREFIX.len()).enumerate().any(|(i, w)| {
            if w != PREFIX {
                return false;
            }
            let rest = &out[i + PREFIX.len()..];
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            digits > 0 && rest[digits..].starts_with(b" S=33 117")
        })
    }

    fn pty_size(session: &Option<Session>) -> Result<(u16, u16)> {
        let pty = session
            .as_ref()
            .and_then(|s| s.pty.as_ref())
            .ok_or_else(|| err("missing pty"))?;
        let ws = tcgetwinsize(&pty.master)?;
        Ok((ws.ws_row, ws.ws_col))
    }

    fn verify_put_get(session: &mut Option<Session>, hash: &str, deadline: Instant) -> Result<()> {
        let (mid, total) = (BLOB.len() / 2, BLOB.len().to_string());
        let (mid_s, c0, c1) = (
            mid.to_string(),
            B64.encode(&BLOB[..mid]),
            B64.encode(&BLOB[mid..]),
        );
        check(
            call(
                session,
                &["put", BLOB_FILE, "0", &total, hash, &c0],
                deadline,
            )? == json!({"offset": mid as u64, "complete": false}),
            "put chunk 0 failed",
        )?;
        check(
            call(
                session,
                &["put", BLOB_FILE, &mid_s, &total, hash, &c1],
                deadline,
            )? == json!({"offset": BLOB.len() as u64, "complete": true}),
            "put chunk 1 failed",
        )?;
        check(
            !Path::new("/work")
                .join(format!(".cells-upload-{hash}"))
                .exists(),
            "upload temp leaked",
        )?;
        expect_rejected(
            session,
            &["put", BLOB_FILE, "0", &total, hash, &c0],
            deadline,
        )?;
        check(
            call(session, &["get", BLOB_FILE, "0"], deadline)?
                == json!({"size": BLOB.len() as u64, "data": B64.encode(BLOB), "sha256": hash}),
            "get offset 0 mismatch",
        )?;
        check(
            call(session, &["get", BLOB_FILE, &mid_s], deadline)?
                == json!({"size": BLOB.len() as u64, "data": c1, "sha256": Value::Null}),
            "get offset mid mismatch",
        )
    }

    pub(super) fn run() -> Result<()> {
        let deadline = Instant::now() + HARD_BUDGET;
        verify_disposable_env()?;
        let mut sha = Sha256::new();
        sha.update(BLOB);
        let blob_hash = format!("{:x}", sha.finalize());
        let upload_tmp = Path::new("/work").join(format!(".cells-upload-{blob_hash}"));
        for p in [
            Path::new("/work").join(ONCE_FILE),
            Path::new("/work").join(BLOB_FILE),
            upload_tmp.clone(),
        ] {
            if p.symlink_metadata().is_ok() {
                return Err(refused("refusing execution: fixture path already exists"));
            }
        }
        let _cleanup = Cleanup(upload_tmp);
        let mut session = None;
        verify_put_get(&mut session, &blob_hash, deadline)?;

        check(
            call(
                &mut session,
                &["tty", "agent-open", KEY, "24", "80"],
                deadline,
            )? == json!({"sequence": 0}),
            "agent-open failed",
        )?;
        let shell_pid = session
            .as_ref()
            .and_then(|s| s.pty.as_ref())
            .and_then(|p| p.child.as_ref())
            .map(Child::id)
            .ok_or_else(|| err("missing shell child"))?;
        check(pty_size(&session)? == (24, 80), "initial winsize mismatch")?;
        expect_rejected(
            &mut session,
            &["tty", "agent-open", KEY, "24", "80"],
            deadline,
        )?;

        check(
            call(
                &mut session,
                &["tty", "agent-resize", KEY, "1", "33", "117"],
                deadline,
            )? == json!({"sequence": 1}),
            "agent-resize failed",
        )?;
        check(pty_size(&session)? == (33, 117), "resized winsize mismatch")?;
        let probe_b64 = B64.encode(CMD_PROBE);
        check(
            call(
                &mut session,
                &["tty", "agent-input", KEY, "2", &probe_b64],
                deadline,
            )? == json!({"sequence": 2}),
            "probe input failed",
        )?;
        let (mut cursor, mut out) = (0u64, Vec::new());
        read_until(
            &mut session,
            &mut cursor,
            &mut out,
            2,
            deadline,
            probe_matched,
        )?;

        let (once_b64, dup_b64) = (B64.encode(CMD_ONCE), B64.encode(CMD_DUP));
        exchange_pair(
            &mut session,
            &["tty", "agent-input", KEY, "3", &once_b64],
            deadline,
            true,
        )?;
        for dup in [
            ["tty", "agent-input", KEY, "3", &once_b64],
            ["tty", "agent-input", KEY, "3", &dup_b64],
            ["tty", "agent-input", KEY, "2", &once_b64],
            ["tty", "agent-input", KEY, "5", &once_b64],
        ] {
            expect_rejected(&mut session, &dup, deadline)?;
        }

        let cur_s = cursor.to_string();
        loop {
            exchange_pair(
                &mut session,
                &["tty", "agent-read", KEY, &cur_s],
                deadline,
                true,
            )?;
            if session.as_ref().is_some_and(|s| !s.pending.is_empty()) {
                break;
            }
        }
        let pending_len = session.as_ref().map_or(0, |s| s.pending.len() as u64);
        let (next, bytes1) = parse_read(
            &call(&mut session, &["tty", "agent-read", KEY, &cur_s], deadline)?,
            3,
            cursor,
            false,
        )?;
        let (next2, bytes2) = parse_read(
            &call(&mut session, &["tty", "agent-read", KEY, &cur_s], deadline)?,
            3,
            cursor,
            false,
        )?;
        check(
            pending_len > 0
                && bytes1.len() as u64 == pending_len
                && next2 == next
                && bytes2 == bytes1,
            "cursor replay mismatch",
        )?;
        expect_rejected(
            &mut session,
            &["tty", "agent-read", KEY, &(next + 1).to_string()],
            deadline,
        )?;

        check(
            out.len().saturating_add(bytes1.len()) <= MAX_OUT,
            "terminal output bound exceeded",
        )?;
        out.extend_from_slice(&bytes1);
        cursor = next;
        read_until(&mut session, &mut cursor, &mut out, 3, deadline, |b| {
            b.windows(7).any(|w| w == b"ONCE=X\r" || w == b"ONCE=X\n")
        })?;
        // Wait for another complete command before checking the side effect.
        // Echoing the literal command cannot produce this formatted marker.
        let fence = B64.encode(b"printf 'DRAINED=%s\\n' ok\n");
        check(
            call(
                &mut session,
                &["tty", "agent-input", KEY, "4", &fence],
                deadline,
            )? == json!({"sequence": 4}),
            "terminal barrier rejected",
        )?;
        read_until(&mut session, &mut cursor, &mut out, 4, deadline, |b| {
            b.windows(10).any(|w| w == b"DRAINED=ok")
        })?;
        check(
            fs::read(Path::new("/work").join(ONCE_FILE))? == b"X",
            "side effect did not run once",
        )?;

        check(
            call(&mut session, &["tty", "agent-close", KEY, "5"], deadline)?
                == json!({"sequence": 5}),
            "agent-close failed",
        )?;
        check(
            session.as_ref().is_some_and(|s| s.pty.is_none()),
            "pty still open after close",
        )?;
        check(
            !Path::new(&format!("/proc/{shell_pid}")).exists(),
            "shell process not reaped",
        )?;
        for bad in [
            &["tty", "agent-close", KEY, "5"][..],
            &["tty", "agent-close", KEY, "6"],
            &["tty", "agent-input", KEY, "6", &once_b64],
            &["tty", "agent-resize", KEY, "6", "24", "80"],
        ] {
            expect_rejected(&mut session, bad, deadline)?;
        }
        let final_cur = cursor.to_string();
        for _ in 0..2 {
            let (done_next, done_bytes) = parse_read(
                &call(
                    &mut session,
                    &["tty", "agent-read", KEY, &final_cur],
                    deadline,
                )?,
                5,
                cursor,
                true,
            )?;
            check(
                done_next == cursor && done_bytes.is_empty(),
                "final done state mismatch",
            )?;
        }
        drop(session);
        Ok(())
    }
}
