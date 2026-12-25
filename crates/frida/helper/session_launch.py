"""Launch an isolated macOS Frida Gadget session with bounded run-directory pruning."""
import json
import os
import plistlib
import secrets
import shutil
import signal
import socket
import subprocess
import sys
import time
import xml.parsers.expat
from pathlib import Path

import frida

from deadline import deadline
from errors import BridgeError
from session_register import register_session

MAX_RETAINED_RUNS = 16
BOOTSTRAP = Path(__file__).with_name("bootstrap_macos.js").read_text(encoding="utf-8")


def _loads_plist(raw: bytes, label: str = "Info.plist") -> dict:
    try:
        try:
            parsed = plistlib.loads(raw)
        except plistlib.InvalidFileException:
            # Some valid XML plists (e.g. Wails templates) omit the optional <?xml ...?> prolog.
            parsed = plistlib.loads(raw, fmt=plistlib.FMT_XML)
    except (plistlib.InvalidFileException, xml.parsers.expat.ExpatError, ValueError) as exc:
        raise BridgeError("invalid_input", f"Invalid {label}: {exc}") from exc
    if not isinstance(parsed, dict):
        raise BridgeError("invalid_input", f"Invalid {label}: expected dictionary root")
    return parsed


def _write_private_new(path: Path, text: str) -> None:
    fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    with os.fdopen(fd, "w", encoding="utf-8") as stream:
        stream.write(text)


def _write_private_existing(path: Path, text: str) -> None:
    path.write_text(text, encoding="utf-8")
    os.chmod(path, 0o600)


def _cache_dir() -> Path:
    return Path(
        os.environ.get(
            "INJECTRA_CACHE_DIR",
            Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "injectra",
        )
    )


def _pid_alive(pid) -> bool:
    if type(pid) is not int or pid <= 0:
        return False
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True


def _prune_old_runs(runs_dir: Path, keep: int = MAX_RETAINED_RUNS) -> None:
    if not runs_dir.is_dir():
        return
    entries = sorted(
        (p for p in runs_dir.iterdir() if p.is_dir() and p.name.startswith("launch-")),
        key=lambda p: p.name,
        reverse=True,
    )
    for stale in entries[keep:]:
        try:
            state_path = stale / "state.json"
            if state_path.is_file():
                data = json.loads(state_path.read_text(encoding="utf-8"))
                if _pid_alive(data.get("pid")) or _pid_alive(data.get("launcher_pid")):
                    continue
            shutil.rmtree(stale, ignore_errors=True)
        except Exception:
            continue


def _terminate_launched(child, launcher: str, spawned_pid) -> None:
    if launcher == "direct" and child.poll() is None:
        child.terminate()
        try:
            child.wait(timeout=2)
        except subprocess.TimeoutExpired:
            pass
    elif launcher == "launchservices" and type(spawned_pid) is int and spawned_pid > 0:
        try:
            os.kill(spawned_pid, signal.SIGTERM)
        except OSError:
            pass


def launch_session(
    app,
    gadget,
    arguments,
    route="electron-gadget",
    launcher="direct",
    output=None,
    *,
    emit_progress=False,
    terminate_on_failure=True,
):
    if sys.platform != "darwin":
        raise BridgeError("unsupported", "This launcher only supports macOS-local .app targets")
    if route not in ("electron-gadget", "webkit"):
        raise BridgeError("unsupported", "Unsupported session route")
    if launcher not in ("direct", "launchservices"):
        raise BridgeError("invalid_input", "Unsupported launcher mode")
    app = Path(app).resolve()
    gadget = Path(gadget).resolve()
    if not app.is_dir() or not (app / "Contents/Info.plist").is_file():
        raise BridgeError("invalid_input", "Expected a valid macOS .app bundle")
    if not gadget.is_file():
        raise BridgeError("invalid_input", "Gadget library not found")
    out_session = Path(output).resolve() if output is not None else None
    if out_session is not None and out_session.exists():
        raise BridgeError("invalid_input", "Session output file already exists")

    info = _loads_plist((app / "Contents/Info.plist").read_bytes())
    exe_name = info.get("CFBundleExecutable")
    if not isinstance(exe_name, str) or not exe_name or "/" in exe_name or exe_name in (".", ".."):
        raise BridgeError("invalid_input", "Invalid CFBundleExecutable in Info.plist")
    executable = (app / "Contents/MacOS" / exe_name).resolve()
    if not executable.is_file() or not executable.is_relative_to(app):
        raise BridgeError("invalid_input", "Bundle executable escapes bundle or is missing")

    processes = subprocess.check_output(["/bin/ps", "-axo", "comm="], text=True).splitlines()
    if str(executable) in [p.strip() for p in processes]:
        raise BridgeError(
            "connection",
            "Application already running; no instance was stopped or restarted",
        )

    runs_dir = _cache_dir() / "frida/runs"
    runs_dir.mkdir(parents=True, exist_ok=True, mode=0o700)
    _prune_old_runs(runs_dir)
    run = runs_dir / ("launch-" + str(time.time_ns()))
    run.mkdir(parents=True, mode=0o700)
    os.chmod(run, 0o700)
    home = run / "home"
    (home / "Library/Application Support").mkdir(parents=True)
    library = run / "FridaGadget.dylib"
    shutil.copy2(gadget, library)

    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    token = secrets.token_hex(24)
    config = {
        "interaction": {
            "type": "listen",
            "address": "127.0.0.1",
            "port": port,
            "token": token,
            "on_load": "wait",
            "on_port_conflict": "fail",
        },
        "runtime": "qjs",
        "code_signing": "required",
    }
    _write_private_new(run / "FridaGadget.config", json.dumps(config))

    log = run / "startup.log"
    env = {
        **os.environ,
        "HOME": str(home),
        "CFFIXED_USER_HOME": str(home),
        "DYLD_INSERT_LIBRARIES": str(library),
    }
    env.pop("ELECTRON_RUN_AS_NODE", None)
    for key, relative in (
        ("XDG_CONFIG_HOME", ".config"),
        ("XDG_CACHE_HOME", ".cache"),
        ("XDG_DATA_HOME", ".local/share"),
    ):
        env[key] = str(home / relative)

    args = list(arguments)
    if route == "electron-gadget":
        args = ["--user-data-dir=" + str(home / "profile"), "--no-first-run", *args]
    if launcher == "direct":
        command = [str(executable), *args]
    else:
        command = [
            "/usr/bin/open",
            "-n",
            "-a",
            str(app),
            "--env",
            "HOME=" + str(home),
            "--env",
            "CFFIXED_USER_HOME=" + str(home),
            "--env",
            "DYLD_INSERT_LIBRARIES=" + str(library),
            "--stdout",
            str(log),
            "--stderr",
            str(log),
            "--args",
            *args,
        ]

    with log.open("w") as output_stream:
        child = subprocess.Popen(
            command,
            env=env,
            stdout=output_stream,
            stderr=output_stream,
            start_new_session=True,
        )

    state = {
        "pid": None,
        "port": port,
        "token": token,
        "executable": str(executable),
        "launcher_pid": child.pid,
        "phase": "launching",
    }
    statefile = run / "state.json"
    _write_private_new(statefile, json.dumps(state))
    if emit_progress:
        print(
            json.dumps({"run": str(run), "launcher_pid": child.pid, "phase": "launching"}),
            flush=True,
        )

    session = None
    script = None
    spawned_pid = None
    try:
        for _ in range(150):
            if child.poll() is not None and (launcher == "direct" or child.returncode != 0):
                raise BridgeError("connection", "Owned launcher exited; inspect " + str(log))
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=0.1):
                    break
            except OSError:
                time.sleep(0.1)
        else:
            raise BridgeError("timeout", "Gadget listener unavailable; inspect " + str(log))

        with deadline(10):
            device = frida.get_device_manager().add_remote_device(
                "127.0.0.1:" + str(port), token=state["token"]
            )
            pid = device.spawn(["re.frida.Gadget"])
            spawned_pid = pid
            state.update(pid=pid, phase="verifying")
            _write_private_existing(statefile, json.dumps(state))
            session = device.attach(pid)
            script = session.create_script(BOOTSTRAP)
            script.load()
            receipt = script.exports_sync.bootstrap()
            if receipt != {
                "pid": pid,
                "executable": str(executable),
                "home": str(home),
                "foundationHome": str(home),
                "dyld": None,
            }:
                raise BridgeError("connection", "Bootstrap identity or inheritance check failed")
            if launcher == "direct" and pid != child.pid:
                raise BridgeError("connection", "Unexpected process identity")
            device.resume(pid)
            state.update(phase="running")
            _write_private_existing(statefile, json.dumps(state))
    except Exception:
        state["phase"] = "failed"
        _write_private_existing(statefile, json.dumps(state))
        if terminate_on_failure:
            _terminate_launched(child, launcher, spawned_pid)
        raise
    finally:
        with deadline(3):
            if script is not None:
                script.unload()
            if session is not None:
                session.detach()

    descriptor_path = out_session if out_session is not None else (run / "session.json")
    try:
        registered = register_session(statefile, descriptor_path, route)
    except Exception:
        if terminate_on_failure:
            _terminate_launched(child, launcher, spawned_pid)
        raise
    registered["state"] = str(statefile)
    registered["run"] = str(run)
    registered["launcher_pid"] = child.pid
    return registered
