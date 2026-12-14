// Disposable single-exchange adapter. The project tests already supply this impl.
#[cfg(not(test))]
conn!(std::os::unix::net::UnixStream);

const APP_REQUEST: &[u8] =
    b"GET /binary HTTP/1.1\r\nHost: 127.64.0.2:8000\r\nConnection: close\r\n\r\n";

fn app_response() -> Vec<u8> {
    const BODY: usize = 40_001;
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\n\
         Content-Length: {BODY}\r\nConnection: close\r\n\r\n"
    )
    .into_bytes();
    response.extend((0..BODY).map(|i| (i ^ (i >> 8)) as u8));
    response
}

fn app_expect(src: &mut impl Read, expected: &[u8]) -> Result<Vec<u8>> {
    let mut bytes = vec![0; expected.len()];
    src.read_exact(&mut bytes)?;
    if bytes != expected {
        return Err(io::Error::other("unexpected guest exchange bytes"));
    }
    Ok(bytes)
}

fn app_eof(src: &mut impl Read) -> Result<()> {
    match src.read(&mut [0])? {
        0 => Ok(()),
        _ => Err(io::Error::other("expected EOF, received data")),
    }
}

fn app_send(dst: &mut impl Write, bytes: &[u8]) -> Result<()> {
    dst.write_all(bytes)?;
    dst.flush()
}

// Preserve production frame boundaries. Require FIN at the exact byte count,
// even if a relay error would also have closed the application's TCP socket.
fn app_frames(src: &mut impl Read, dst: &mut impl Write, mut left: usize) -> Result<()> {
    let mut buf = [0; MAX_FRAME + 2];
    loop {
        src.read_exact(&mut buf[..2])?;
        let n = usize::from(u16::from_be_bytes([buf[0], buf[1]]));
        if n > MAX_FRAME || n > left || (n == 0 && left != 0) {
            return Err(invalid());
        }
        src.read_exact(&mut buf[2..2 + n])?;
        app_send(dst, &buf[..2 + n])?;
        if n == 0 {
            return Ok(());
        }
        left -= n;
    }
}

fn app_join(handle: thread::JoinHandle<Result<()>>) -> Result<()> {
    handle
        .join()
        .map_err(|_| io::Error::other("guest thread panicked"))?
}

pub fn app_guest(role: &str) -> std::io::Result<()> {
    use std::sync::mpsc;

    let destination = match role {
        "destination" => true,
        "source" | "denied" => false,
        _ => return Err(ErrorKind::InvalidInput.into()),
    };
    let (_guard, watchdog) = mpsc::channel::<()>();
    let _watchdog = thread::Builder::new().spawn(move || {
        if let Err(mpsc::RecvTimeoutError::Timeout) = watchdog.recv_timeout(Duration::from_secs(12))
        {
            std::process::exit(124);
        }
    })?;

    let (guest, mut wire) = std::os::unix::net::UnixStream::pair()?;
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let (relay, mut tcp) = if destination {
        let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 8000))?;
        app_expect(&mut input, b"CONNECT 8002\n")?;
        app_send(&mut output, b"OK 72\n")?;
        let relay = thread::Builder::new().spawn(move || serve_inbound(guest, LIMITS))?;
        app_send(&mut wire, &app_expect(&mut input, &8000u16.to_be_bytes())?)?;
        app_send(&mut output, &app_expect(&mut wire, &[ACK])?)?;
        (relay, server.accept()?.0)
    } else {
        let denied = role == "denied";
        let target = if denied {
            [127, 64, 0, 2, 31, 65]
        } else {
            [127, 64, 0, 2, 31, 64]
        };
        let listener = TcpListener::bind(target_addr(&target))?;
        let mut app = TcpStream::connect(target_addr(&target))?;
        let (client, _) = listener.accept()?;
        let relay = thread::Builder::new().spawn(move || {
            let stop = Arc::new(AtomicBool::new(false));
            serve_outbound(client, target, || Ok(guest), &stop, LIMITS)
        })?;
        let mut header = [0; 7];
        header[0] = b'F';
        header[1..].copy_from_slice(&target);
        app_send(&mut output, &app_expect(&mut wire, &header)?)?;
        if denied {
            app_eof(&mut input)?;
            wire.shutdown(Shutdown::Write)?;
            app_eof(&mut wire)?;
            app_eof(&mut app)?;
            return match app_join(relay) {
                Err(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(()),
                Err(e) => Err(e),
                Ok(()) => Err(io::Error::other("unexpected outbound success")),
            };
        }
        app_send(&mut wire, &app_expect(&mut input, &[ACK])?)?;
        (relay, app)
    };

    let response = app_response();
    let len = response.len();
    let application = thread::Builder::new().spawn(move || {
        if destination {
            app_expect(&mut tcp, APP_REQUEST)?;
            app_eof(&mut tcp)?;
            tcp.write_all(&response)?;
            tcp.shutdown(Shutdown::Write)
        } else {
            tcp.write_all(APP_REQUEST)?;
            tcp.shutdown(Shutdown::Write)?;
            app_expect(&mut tcp, &response)?;
            app_eof(&mut tcp)
        }
    })?;
    if destination {
        app_frames(&mut input, &mut wire, APP_REQUEST.len())?;
        app_frames(&mut wire, &mut output, len)?;
    } else {
        app_frames(&mut wire, &mut output, APP_REQUEST.len())?;
        app_frames(&mut input, &mut wire, len)?;
    }
    app_join(application)?;
    app_join(relay)?;
    app_eof(&mut wire)
}
