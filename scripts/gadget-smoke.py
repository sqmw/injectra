"""Owned Electron Gadget smoke; never attaches to or exits a user's app."""
import json
import signal
import sys
import os
import subprocess
import tempfile
import threading
import time
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
cache=Path(os.environ.get("INJECTRA_CACHE_DIR",Path(os.environ.get("XDG_CACHE_HOME",Path.home()/".cache"))/"injectra"))
python=Path(os.environ.get("INJECTRA_FRIDA_PYTHON",sys.executable))
gadget=Path(os.environ.get("INJECTRA_TEST_GADGET") or (cache/"frida/gadget/FridaGadget.dylib")).resolve()
electron=cache/"gadget-test-tools/node_modules/electron/dist/Electron.app/Contents/MacOS/Electron"
app=electron.parents[2]
env=os.environ.copy()
env["INJECTRA_FRIDA_PYTHON"]=str(python)
run=Path(tempfile.mkdtemp(prefix="gadget-electron-",dir=cache/"runs"))
env["INJECTRA_FIXTURE_PROFILE"]=str(run/"profile")
env.pop("INJECTRA_FIXTURE_PORT",None)
pid=None
try:
    binary=Path(env.get("CARGO_TARGET_DIR",cache/"cargo-target"))/"debug/injectra"
    def cli_json(*args,expect_rc=0):
        p=subprocess.run([str(binary),*args],env=env,capture_output=True,text=True,timeout=30)
        if p.returncode!=expect_rc:
            raise RuntimeError(f"CLI {args} exited {p.returncode} (expected {expect_rc}): stdout={p.stdout} stderr={p.stderr}")
        return json.loads(p.stdout.strip())
    inspected=subprocess.run([str(binary),"--machine","inspect-app","--app",str(app)],env=env,capture_output=True,text=True,timeout=15)
    if inspected.returncode:raise RuntimeError("inspect-app failed: "+inspected.stdout+inspected.stderr)
    inspected_data=json.loads(inspected.stdout)["data"]
    assert inspected_data["host_family"]=="electron"
    assert next(r for r in inspected_data["routes"] if r["route"]=="electron-gadget")["supported"] is True
    command=[str(binary),"--machine","session","launch","--app",str(app),
        "--gadget",str(gadget),"--route","electron-gadget","--arg",str(ROOT/"tests/electron/main.cjs")]
    launch=subprocess.run(command,env=env,capture_output=True,text=True,timeout=45)
    (run/"launch.log").write_text(launch.stdout+launch.stderr)
    if launch.returncode:raise RuntimeError("Owned launch failed; see "+str(run))
    launched=json.loads(launch.stdout)["data"]
    session=launched["session"];pid=launched["pid"]
    descriptor=json.loads(Path(session).read_text())
    assert descriptor["schema"]==2 and descriptor["process"]["pid"]==pid
    assert descriptor["device"]["provider"]=="macos-local"
    verified=subprocess.run([str(binary),"--machine","session","verify","--session",session,"--route","electron-gadget"],env=env,capture_output=True,text=True,timeout=25)
    if verified.returncode:raise RuntimeError("Session verify failed: "+verified.stdout+verified.stderr)
    verified_data=json.loads(verified.stdout)["data"]
    assert verified_data["valid"] is True and verified_data["process"]["pid"]==pid
    assert "token" not in verified.stdout
    pages=[]
    target=None
    for _ in range(40):
        pages=cli_json("targets","--backend","electron-gadget","--session",session)
        target=next((p for p in pages if p["title"]=="Injectra · Electron fixture"),None)
        wv_host_default=next((p for p in pages if p["title"]=="Injectra · WebView host fixture"),None)
        if target and wv_host_default:break
        time.sleep(.15)
    else:raise RuntimeError("Fixture pages unavailable: "+json.dumps(pages))
    assert not any("/webview-guest" in p["url"] for p in pages),f"default targets leaked <webview>: {pages}"
    assert not any("subframe.html" in p["url"] for p in pages),f"default targets leaked sub-frame: {pages}"

    # Verify --include-frames & --context guest-view discovery + isolated apply/list/eval/remove:
    wv_guest=None;wv_host=None;with_frames=[]
    for _ in range(50):
        with_frames=cli_json("targets","--backend","electron-gadget","--session",session,"--include-frames")
        wv_host=next((p for p in with_frames if p["title"]=="Injectra · WebView host fixture"),None)
        wv_guest=next((p for p in with_frames if p.get("context",{}).get("kind")=="guest-view" and "/webview-guest" in p["url"]),None)
        if wv_host and wv_guest:break
        time.sleep(.15)
    assert wv_host and wv_guest,f"expected electron-gadget webview host & guest-view: {with_frames}"
    assert wv_guest["context"]["guest_type"]=="webview",wv_guest
    assert wv_guest["context"].get("parent_id")==wv_host["id"],(wv_guest,wv_host)
    guest_only=cli_json("targets","--backend","electron-gadget","--session",session,"--context","guest-view")
    assert len(guest_only)==1 and guest_only[0]["id"]==wv_guest["id"],guest_only

    wv_dir=run/"wv-bundle";wv_dir.mkdir()
    (wv_dir/"wv.css").write_text('[data-injectra="injectra.test.gadget.wv"] { color: rgb(3, 4, 5); }')
    (wv_dir/"wv.html").write_text('<span id="gadget-wv-badge">gadget-wv</span>')
    (wv_dir/"wv.js").write_text('document.documentElement.dataset.gadgetWv="1"; context.onCleanup(()=>{delete document.documentElement.dataset.gadgetWv;});')
    wv_manifest=wv_dir/"manifest.json"
    wv_manifest.write_text(json.dumps({"version":1,"id":"injectra.test.gadget.wv","css":"wv.css","html":"wv.html","js":"wv.js"}))
    wv_flags=["--backend","electron-gadget","--session",session,"--target",wv_guest["id"]]
    assert cli_json("apply",*wv_flags,"--bundle",str(wv_manifest))["status"]=="applied"
    wv_list=cli_json("list",*wv_flags)
    assert any(b["id"]=="injectra.test.gadget.wv" for b in wv_list["bundles"]),wv_list
    assert cli_json("eval",*wv_flags,"--expression",'document.querySelector("#wv-guest-marker")?.textContent')=="webview-guest-ready"
    assert cli_json("eval","--backend","electron-gadget","--session",session,"--target",wv_host["id"],"--expression",'document.querySelectorAll("[data-injectra]").length')==0
    assert cli_json("remove",*wv_flags,"--id","injectra.test.gadget.wv")["status"]=="removed"
    assert cli_json("list",*wv_flags)=={"bundles":[]}

    # Verify zero-mutation runtime `dev --backend electron-gadget` v1 -> v2 -> SIGINT exit 0:
    dev_dir=run/"gadget-dev-bundle";dev_dir.mkdir()
    dev_manifest=dev_dir/"manifest.json"
    (dev_dir/"dev.css").write_text('[data-gdev] { color: rgb(7, 8, 9); }')
    (dev_dir/"dev.html").write_text('<span data-gdev>gdev-v1</span>')
    (dev_dir/"dev.js").write_text('window.__gdev=(window.__gdev||0)+1;')
    dev_manifest.write_text(json.dumps({"version":1,"id":"injectra.test.gadget.dev","css":"dev.css","html":"dev.html","js":"dev.js"}))
    dev_events=[];dev_raw=[];dev_err=[]
    dev_proc=subprocess.Popen([str(binary),"dev","--backend","electron-gadget","--session",session,"--target",target["id"],"--bundle",str(dev_manifest)],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    def _read_stdout():
        for line in dev_proc.stdout:
            dev_raw.append(line)
            line=line.strip()
            if not line:continue
            try:dev_events.append(json.loads(line))
            except ValueError:pass
    def _read_stderr():
        dev_err.append(dev_proc.stderr.read())
    t_out=threading.Thread(target=_read_stdout,daemon=True);t_err=threading.Thread(target=_read_stderr,daemon=True)
    t_out.start();t_err.start()
    def wait_dev(pred,label):
        deadline=time.monotonic()+25
        while time.monotonic()<deadline:
            for ev in list(dev_events):
                if pred(ev):return ev
            if dev_proc.poll() is not None:
                t_err.join(timeout=2)
                raise RuntimeError(f"gadget dev exited early ({label}, rc={dev_proc.returncode}): {''.join(dev_err)}")
            time.sleep(.1)
        raise RuntimeError(f"gadget dev timeout ({label}): events={dev_events} err={''.join(dev_err)}")
    try:
        ready_ev=wait_dev(lambda e:e.get("event")=="dev-ready","ready")
        assert ready_ev.get("mode")=="runtime" and ready_ev.get("backend")=="electron-gadget",ready_ev
        ex1=wait_dev(lambda e:e.get("event")=="execution","v1")
        assert ex1.get("certainty")=="Executed" and ex1.get("error") is None,ex1
        assert cli_json("eval","--backend","electron-gadget","--session",session,"--target",target["id"],"--expression",'document.querySelector("[data-gdev]")?.textContent')=="gdev-v1"
        (dev_dir/"dev.html").write_text('<span data-gdev>gdev-v2</span>')
        ex2=wait_dev(lambda e:e.get("event")=="execution" and e.get("version")!=ex1.get("version"),"v2")
        assert ex2.get("certainty")=="Executed" and ex2.get("error") is None,ex2
        assert cli_json("eval","--backend","electron-gadget","--session",session,"--target",target["id"],"--expression",'document.querySelector("[data-gdev]")?.textContent')=="gdev-v2"
    finally:
        if dev_proc.poll() is None:
            dev_proc.send_signal(signal.SIGINT)
            try:dev_proc.wait(timeout=8)
            except subprocess.TimeoutExpired:dev_proc.kill();dev_proc.wait(timeout=3)
        t_out.join(timeout=2);t_err.join(timeout=2)
    assert dev_proc.returncode==0,f"gadget dev SIGINT exit {dev_proc.returncode}: {''.join(dev_err)}"
    assert "dev-stopped" in "".join(dev_raw),"".join(dev_raw)
    assert cli_json("remove","--backend","electron-gadget","--session",session,"--target",target["id"],"--id","injectra.test.gadget.dev")["status"]=="removed"

    env["INJECTRA_TEST_SESSION"]=session;env["INJECTRA_TEST_TARGET"]=target["id"]
    with (run/"test.log").open("w") as log:
        p=subprocess.run(["sh","scripts/cargo.sh","test","--locked","-p","injectra-electron-gadget","--test","live","--","--ignored","--nocapture"],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    if p.returncode==0:
        subprocess.run([str(python),"-B",str(ROOT/"tests/support/cli_backend_smoke.py"),"--binary",str(binary),"--session",session,"--target",target["id"],"--crash"],env=env,check=True)
    result={"passed":p.returncode==0,"route":"electron-gadget","run":str(run),"session":session,"target":target["id"],"webview_guest":wv_guest["id"],"runtime_dev":True}
    (run/"result.json").write_text(json.dumps(result,indent=2))
    print(json.dumps(result))
    if p.returncode:raise RuntimeError((run/"test.log").read_text()[-3000:])
finally:
    if pid:
        # Only the exact process created by this fixture runner.
        try:os.kill(pid,signal.SIGTERM)
        except ProcessLookupError:pass
        else:
            deadline=time.monotonic()+3.0
            while time.monotonic()<deadline:
                try:os.kill(pid,0)
                except ProcessLookupError:break
                time.sleep(.1)
            else:
                try:os.kill(pid,signal.SIGKILL)
                except ProcessLookupError:pass
