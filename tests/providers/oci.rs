//! Opt-in Linux container smoke driven by run.py. The image, cgroup limits,
//! anonymous volume and processes are real. The worker inventory and ledger
//! are in memory. The volume has no scratch quota, so this is never an offer
//! to an enrolled runner.
use cells_core::{Cell, CellSpec, Isolation::Container, Resources, State, compute::Launch};
use cells_provider_acceptance::{
    admission::{Provider, Quote, Worker, preview},
    lifecycle::{Action, Lifecycle, Proof},
};
use serde_json::{Value, json};
use std::{
    env,
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn docker(args: &[&str]) -> String {
    let host = env::var("CELLS_PROVIDER_LOCAL").unwrap();
    assert!(host.starts_with("unix:///"));
    let out = Command::new("docker")
        .args(["--host", &host])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "docker {} failed: {}",
        args[0],
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn quote() -> Quote {
    let digest = env::var("CELLS_PROVIDER_IMAGE").unwrap();
    let launch = Launch::parse(
        "example",
        &[
            "--image", "ubuntu", "--ttl", "15", "--cpu", "1", "--memory", "512Mi", "--disk", "1Gi",
        ],
    )
    .unwrap();
    let allowed = [Container];
    let mut workers = [Worker {
        id: "local".into(),
        accepting: true,
        available: Resources {
            vcpu: 1,
            memory_mib: 768,
            scratch_gib: 1,
        },
        providers: vec![Provider {
            id: "docker".into(),
            version: docker(&["version", "--format", "{{.Server.Version}}"]),
            isolation: Container,
            image: launch.image.clone(),
            digest,
            network_none: true,
            max: launch.resources,
            overhead_mib: 256,
        }],
    }];
    let request = json!({"launch":launch,"isolation":"container"}).to_string();
    assert!(preview(&request, &[], &workers).is_err());
    assert!(
        preview(
            &json!({"launch":launch}).to_string(),
            &[cells_core::Isolation::Microvm, Container],
            &workers
        )
        .is_err()
    );
    let pending = preview(&request, &allowed, &workers).unwrap();
    let expected = pending.quote().charge;
    let verified = pending.admit(&allowed, &mut workers).unwrap();
    assert_eq!(expected, verified.charge);
    assert_eq!(workers[0].available, Resources::default());
    assert!(preview(&request, &allowed, &workers).is_err());
    verified
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn identity(id: &str) {
    assert!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()));
}

fn inspect(id: &str) -> Value {
    let data = docker(&["container", "inspect", id]);
    let result: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(result[0]["Id"], id);
    result[0].clone()
}

fn running(id: &str, volume: &str, image: &str) {
    let record = inspect(id);
    assert_eq!(record["State"]["Running"], true);
    assert_eq!(record["Image"], image);
    assert_eq!(record["Config"]["User"], "65534:65534");
    assert_eq!(record["HostConfig"]["NetworkMode"], "none");
    assert_eq!(record["HostConfig"]["ReadonlyRootfs"], true);
    assert_eq!(record["HostConfig"]["Privileged"], false);
    let ports = &record["HostConfig"]["PortBindings"];
    assert!(ports.is_null() || ports.as_object().unwrap().is_empty());
    assert_eq!(record["Mounts"][0]["Type"], "volume");
    assert_eq!(record["Mounts"].as_array().unwrap().len(), 1);
    assert_eq!(record["Mounts"][0]["Name"], volume);
    assert_eq!(record["Mounts"][0]["Destination"], "/work");
    let report = docker(&[
        "exec",
        id,
        "/bin/sh",
        "-ec",
        r#"
        test "$(id -u)" = 65534
        test "$(id -g)" = 65534
        # Linux may create dormant tunnel devices even with --network=none.
        test -d /sys/class/net/lo
        for path in /sys/class/net/*; do
            test -d "$path" || continue
            test "$path" != /sys/class/net/lo || continue
            read flags < "$path/flags"
            test "$((flags & 1))" = 0
        done
        test "$(wc -l < /proc/net/route)" = 1
        if test -r /proc/net/if_inet6; then
            while read address index prefix scope flags dev; do
                test "$dev" = lo
            done < /proc/net/if_inet6
        fi
        test ! -e /var/run/docker.sock
        test ! -w /etc
        for cap in Inh Prm Eff Bnd Amb; do
            grep -Eq "^Cap${cap}:[[:space:]]+0+$" /proc/self/status
        done
        grep -Eq '^NoNewPrivs:[[:space:]]+1$' /proc/self/status
        grep -Eq '^Seccomp:[[:space:]]+2$' /proc/self/status
        cd /sys/fs/cgroup
        test "$(cat memory.max)" = 536870912
        test "$(cat memory.swap.max)" = 0
        test "$(cat pids.max)" = 64
        read quota period <cpu.max
        test "$quota" -gt 0
        test "$quota" = "$period"
        echo offline
    "#,
    ]);
    assert_eq!(report, "offline");
}

#[test]
#[ignore = "use run.py with a pinned local Ubuntu archive"]
fn real_container_lifecycle() {
    let name = env::var("CELLS_PROVIDER_NAME").unwrap();
    let token = name.strip_prefix("cells-provider-test-").unwrap();
    assert!(token.len() == 24 && token.bytes().all(|c| c.is_ascii_hexdigit()));
    let quote = quote();
    let image = &quote.provider.digest;
    assert_eq!(
        docker(&[
            "image",
            "inspect",
            "--format",
            "{{.Id}}",
            &format!("cells-ubuntu-test:{token}")
        ]),
        *image
    );
    let limits = quote.launch.resources;
    let memory = format!("{}m", limits.memory_mib);
    let expiry = now() + i64::from(quote.launch.lease_seconds);
    let deadline = Instant::now() + Duration::from_secs(u64::from(quote.launch.lease_seconds) + 2);
    let id = docker(&[
        "create",
        "--pull=never",
        "--name",
        &name,
        "--label",
        &format!("cells.test={token}"),
        "--network=none",
        "--read-only",
        "--cap-drop=ALL",
        "--user=65534:65534",
        "--security-opt=no-new-privileges",
        "--pids-limit=64",
        "--memory",
        &memory,
        "--memory-swap",
        &memory,
        "--cpus",
        &limits.vcpu.to_string(),
        "--volume",
        "/work",
        "--init",
        image,
        // Longer than the lease to prove the controller fixture removes a live process.
        "90",
    ]);
    identity(&id);
    let created = inspect(&id);
    assert_eq!(created["Mounts"][0]["Type"], "volume");
    let volume = created["Mounts"][0]["Name"].as_str().unwrap();
    identity(volume);
    docker(&["start", &id]);
    running(&id, volume, image);
    let cell = Cell {
        id: format!("c-{}", &id[..32]),
        generation: 1,
        host: quote.worker,
        expires_at: expiry,
        spec: CellSpec {
            name: quote.launch.name,
            isolation: quote.provider.isolation,
            resources: limits,
            lease_seconds: quote.launch.lease_seconds,
        },
        state: State::Running,
        reserved: quote.charge,
    };
    let mut model = Lifecycle::charged(cell, "runner-one", &id, &quote.provider).unwrap();
    let original = model.binding();
    assert!(model.can_execute(&original, now()));
    let mut stranger = original.clone();
    stranger.owner = "runner-two".into();
    assert!(!model.can_execute(&stranger, now()));
    docker(&[
        "exec",
        &id,
        "/bin/bash",
        "-ec",
        "printf 'one\\0two' > /work/binary && test \"$(wc -c </work/binary)\" = 7",
    ]);
    let before = docker(&["exec", &id, "sha256sum", "/work/binary"]);
    docker(&["stop", "--time", "2", &id]);
    let stopped = inspect(&id);
    assert_eq!(stopped["State"]["Status"], "exited");
    assert_eq!(stopped["State"]["Pid"], 0);
    assert_eq!(stopped["Mounts"][0]["Name"], volume);
    assert_eq!(
        docker(&["volume", "inspect", "--format", "{{.Name}}", volume]),
        volume
    );
    // The fixture translates engine inventory to these observations. This
    // does not attest physical host mount state or storage erasure.
    let retained = Proof {
        binding: original.clone(),
        storage: true,
        mounts: false,
        processes: false,
        attachments: false,
    };
    model
        .apply(&original, now(), Action::Stop(Some(&retained)))
        .unwrap();
    assert_eq!(
        model.cell().reserved,
        Resources {
            scratch_gib: 1,
            ..Resources::default()
        }
    );
    assert!(!model.can_execute(&original, now()));

    model = serde_json::from_slice(&serde_json::to_vec(&model).unwrap()).unwrap();
    // Check capacity and fencing first. Publish the transition only after the
    // engine reports the original allocation running under the original pin.
    let mut candidate = model.clone();
    candidate
        .apply(
            &original,
            now(),
            Action::Start {
                stopped: Some(&retained),
                available: Resources {
                    scratch_gib: 0,
                    ..quote.charge
                },
            },
        )
        .unwrap();
    docker(&["start", &id]);
    running(&id, volume, image);
    assert_eq!(
        docker(&["version", "--format", "{{.Server.Version}}"]),
        quote.provider.version
    );
    assert!(now() < expiry);
    model = candidate;
    let fresh = model.binding();
    assert_eq!(fresh.generation, 2);
    assert_eq!(model.cell().expires_at, expiry);
    assert!(!model.can_execute(&original, now()));
    assert!(model.can_execute(&fresh, now()));
    assert_eq!(docker(&["exec", &id, "sha256sum", "/work/binary"]), before);

    // Restart cannot reset the pre-create cutoff. This is the fixture's clock,
    // independent of the container's command or the state on its volume.
    while now() < expiry && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    let observed = now();
    assert!(observed >= expiry, "wall clock moved backwards");
    assert_eq!(inspect(&id)["State"]["Running"], true);
    model.expire(observed);
    assert!(!model.can_execute(&fresh, observed));
    assert!(
        model
            .apply(&fresh, observed, Action::VerifyAbsent(None))
            .is_err()
    );
    assert_eq!(model.cell().reserved, quote.charge);
    docker(&["rm", "-fv", &id]);
    assert!(docker(&["ps", "--no-trunc", "-aq", "--filter", &format!("id={id}")]).is_empty());
    assert!(docker(&["volume", "ls", "-q", "--filter", &format!("name={volume}")]).is_empty());
    let absent = Proof {
        binding: fresh.clone(),
        storage: false,
        ..retained
    };
    model
        .apply(&fresh, observed, Action::VerifyAbsent(Some(&absent)))
        .unwrap();
    assert_eq!(model.cell().state, State::Deleted);
    assert_eq!(model.cell().reserved, Resources::default());
}
