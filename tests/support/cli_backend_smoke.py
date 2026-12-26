"""CLI wire contract and controller-exit check; use only an owned fixture for --crash."""
import argparse,json,os,subprocess,tempfile,time
from pathlib import Path

def verify(binary,session,target,crash=False,backend="electron-gadget"):
    flags=["--backend",backend,"--session",str(session),"--target",target]
    def cli(op,*args):
        p=subprocess.run([str(binary),op,*flags,*args],capture_output=True,text=True,timeout=30)
        if p.returncode:raise RuntimeError(p.stderr)
        return json.loads(p.stdout)
    def cli_machine(op,*args,use_target=True):
        base=["--backend",backend,"--session",str(session)]
        if use_target:base.extend(["--target",target])
        p=subprocess.run([str(binary),"--machine",op,*base,*args],capture_output=True,text=True,timeout=30)
        return p.returncode,json.loads(p.stdout.strip())
    with tempfile.TemporaryDirectory(prefix="injectra-cli-contract-") as name:
        root=Path(name);ident="injectra.test.cli"+str(time.time_ns())
        manifest=root/"manifest.json"
        manifest.write_text(json.dumps({"version":1,"id":ident,"js":"run.js"}))
        script=root/"run.js"
        script.write_text("await Promise.resolve();")
        try:
            assert cli("apply","--bundle",str(manifest))["status"]=="applied"
            rc,listed=cli_machine("list")
            assert rc==0 and listed["ok"] is True,listed
            assert any(b["id"]==ident for b in listed["data"]["bundles"]),listed
            assert cli("apply","--bundle",str(manifest))["status"]=="updated"
            rc,ev_title=cli_machine("eval","--expression","typeof document.title")
            assert rc==0 and ev_title["ok"] is True and ev_title["data"]=="string",ev_title
            rc,ev_prom=cli_machine("eval","--expression","Promise.resolve(42)")
            assert rc==0 and ev_prom["ok"] is True and ev_prom["data"]==42,ev_prom
            rc,ev_void=cli_machine("eval","--expression","void 0")
            assert rc==0 and ev_void["ok"] is True and ev_void["data"] is None,ev_void
            rc,missing=cli_machine("apply","--target","missing-target","--bundle",str(manifest),use_target=False)
            assert rc==3 and missing["ok"] is False and missing["error"]["kind"]=="TargetNotFound" and missing["error"]["certainty"]=="NotExecuted",(rc,missing)
            rc,boom=cli_machine("eval","--expression","(() => { throw new Error('cli-smoke-boom'); })()")
            assert rc==4 and boom["ok"] is False and boom["error"]["kind"]=="Execution" and boom["error"]["certainty"]=="Executed",(rc,boom)
            rc,preload_err=cli_machine("preload","--bundle",str(manifest))
            assert rc==3 and preload_err["ok"] is False and preload_err["error"]["kind"]=="Unsupported" and preload_err["error"]["certainty"]=="NotExecuted",(rc,preload_err)
            assert cli("remove","--id",ident)["status"]=="removed"
            rc,listed_empty=cli_machine("list")
            assert rc==0 and listed_empty["ok"] is True and not any(b["id"]==ident for b in listed_empty["data"]["bundles"]),listed_empty
            assert cli("remove","--id",ident)["status"]=="absent"
            if crash:
                cache=Path(os.environ.get("INJECTRA_CACHE_DIR",Path(os.environ.get("XDG_CACHE_HOME",Path.home()/".cache"))/"injectra"))
                requests=cache/"frida/requests"
                before=set(requests.iterdir())
                script.write_text("await new Promise(resolve=>setTimeout(resolve,2000));")
                child=subprocess.Popen([str(binary),"apply",*flags,"--bundle",str(manifest)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
                selected=None
                for _ in range(120):
                    for run in set(requests.iterdir())-before:
                        try:data=json.loads((run/"request.json").read_text())
                        except (OSError,ValueError):continue
                        if data.get("operation")=="evaluate" and ident in data.get("payload",{}).get("source",""):
                            selected=run;break
                    if selected:break
                    if child.poll() is not None:raise RuntimeError("CLI exited before test interruption")
                    time.sleep(.05)
                if selected is None:raise RuntimeError("No execution request found")
                time.sleep(.25)
                child.kill();child.wait(timeout=3) # This runner owns this CLI process only.
                for _ in range(160):
                    try:reply=json.loads((selected/"response.json").read_text())
                    except (OSError,ValueError):time.sleep(.05);continue
                    break
                else:raise RuntimeError("Orphaned helper did not complete cleanup")
                assert reply["ok"] and reply["value"]["status"]=="applied",reply
                assert cli("remove","--id",ident)["status"]=="removed"
        finally:
            cli("remove","--id",ident)
    return {"cli_apply_update_remove":True,"cli_list_eval_errors_preload":True,"controller_exit_cleanup":bool(crash)}

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--binary",type=Path,required=True);p.add_argument("--session",type=Path,required=True)
    p.add_argument("--backend",choices=["electron-gadget","webkit"],default="electron-gadget");p.add_argument("--target",required=True);p.add_argument("--crash",action="store_true")
    a=p.parse_args()
    print(json.dumps(verify(a.binary,a.session,a.target,a.crash,a.backend)))
