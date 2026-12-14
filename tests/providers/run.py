"""Optional local-only Ubuntu container exercise. Never pulls an image or enrolls a worker."""

from functools import partial
import hashlib
import os
from pathlib import Path
import re
import secrets
import signal
import subprocess as sp
import sys
import tempfile

HERE = Path(__file__).resolve().parent
# Same Ubuntu Base 24.04.5 archives as cells-runtime/managed/prepare*.sh.
PINS = {
    "amd64": "e77b6f10c2590cef872b33ee9f635a0e3fd1f57fb074c0e52b5c7f56147a0c86",
    "arm64": "a91d5a93010193712d346d761372b7c9db6dfcf093893161c64ca107f05914f2",
}
DOCKERFILE = """FROM scratch
ADD ubuntu.tar.gz /
RUN mkdir /work && chown 65534:65534 /work && chmod 700 /work
USER 65534:65534
WORKDIR /work
ENTRYPOINT ["/usr/bin/sleep"]
"""


def stop(_signum, _frame):
    raise KeyboardInterrupt


def run(*args, **kw):
    timeout = kw.pop("timeout", 30)
    proc = sp.Popen(args, start_new_session=True, stdout=sp.PIPE, **kw)
    try:
        out, _ = proc.communicate(timeout=timeout)
    except BaseException:
        # Cargo and its test must both be gone before cleaning up the allocation.
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
        raise
    finally:
        proc.stdout.close()
    if proc.returncode:
        raise sp.CalledProcessError(proc.returncode, args, output=out)
    return out.decode().strip()


def main(archive):
    if not __debug__:
        raise SystemExit("Run without Python optimization to keep assertions enabled")
    os.umask(0o077)
    signal.signal(signal.SIGTERM, stop)
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("CELLS_", "DOCKER_", "BUILDX_", "BUILDKIT_"))}
    env["CARGO_NET_OFFLINE"] = "true"
    env["CARGO_TARGET_DIR"] = str(HERE.parents[1] / "target/providers")
    invoke = partial(run, env=env)
    host = invoke("docker", "context", "inspect", "--format", "{{.Endpoints.docker.Host}}")
    if not host.startswith("unix:///") or not Path(host[7:]).is_socket():
        raise SystemExit("The provider exercise requires a local Unix Docker socket")
    docker = ["docker", "--host", host]
    platform = invoke(*docker, "version", "--format", "{{.Server.Os}}/{{.Server.Arch}}")
    pin = PINS.get(platform.removeprefix("linux/"))
    if not platform.startswith("linux/") or not pin:
        raise SystemExit("Use a local amd64 or arm64 Linux engine")
    token = secrets.token_hex(12)
    name = "cells-provider-test-" + token
    tag = "cells-ubuntu-test:" + token
    with tempfile.TemporaryDirectory(prefix="cells-provider-") as tmp:
        folder = Path(tmp)
        local = folder / "ubuntu.tar.gz"
        sha = hashlib.sha256()
        with archive.open("rb") as source, local.open("xb") as out:
            while block := source.read(1024 * 1024):
                if out.tell() + len(block) > 64 << 20:
                    raise SystemExit("Oversized Ubuntu archive")
                sha.update(block)
                out.write(block)
        if sha.hexdigest() != pin:
            raise SystemExit("Wrong Ubuntu Base digest for the local engine")
        (folder / "Dockerfile").write_text(DOCKERFILE)
        # BuildKit runs only the pinned Ubuntu mkdir/chown/chmod above.
        # The build context consists of two files and contains no host paths.
        try:
            invoke(*docker, "build", "--network=none", "--pull=false", "--load",
                   "--provenance=false", "--sbom=false", "--tag", tag, tmp,
                   timeout=120)
            image = invoke(*docker, "image", "inspect", "--format", "{{.Id}}", tag)
            assert re.fullmatch(r"sha256:[a-f0-9]{64}", image)
            test_env = dict(env, CELLS_PROVIDER_LOCAL=host, CELLS_PROVIDER_IMAGE=image,
                            CELLS_PROVIDER_NAME=name)
            print(run("cargo", "test", "--offline", "--locked", "--test", "oci",
                      "--", "--ignored", "--nocapture", cwd=HERE, env=test_env, timeout=180))
        finally:
            # Finish both bounded cleanup attempts even on repeated interrupts.
            failed = sys.exc_info()[0] is not None
            for sig in (signal.SIGINT, signal.SIGTERM):
                signal.signal(sig, signal.SIG_IGN)
            errors = []
            try:
                owned = invoke(*docker, "ps", "-aq", "--no-trunc", "--filter",
                               "name=^/" + name + "$", "--filter", "label=cells.test=" + token)
                if owned:
                    assert re.fullmatch("[a-f0-9]{64}", owned)
                    invoke(*docker, "rm", "-fv", owned)
            except (AssertionError, OSError, sp.SubprocessError) as exc:
                errors.append(exc)
            try:
                if invoke(*docker, "image", "ls", "-q", tag):
                    invoke(*docker, "image", "rm", tag)
            except (OSError, sp.SubprocessError) as exc:
                errors.append(exc)
            if errors:
                print(f"Cleanup incomplete for {name} and {tag}: {errors}", file=sys.stderr)
                if not failed:
                    raise errors[0]


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Pass the matching pinned ubuntu-base-24.04.5-base-<arch>.tar.gz")
    main(Path(sys.argv[1]))
