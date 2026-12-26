"""Electron-specific Node acknowledgements and guarded main-page execution."""
import hashlib
import json
import secrets
import time
from pathlib import Path

from contracts import close_pinned_agent, select_exact_target
from errors import BridgeError


class Route:
    name = "electron-gadget"

    @staticmethod
    def validate_binding(state):
        binding = state.route("electron-gadget")
        if (
            binding.profile != "macos-electron-v8"
            or state.device.platform != "macos"
            or state.device.provider != "macos-local"
        ):
            raise BridgeError("unsupported", "Electron host profile is not implemented for this target")
        ack = binding.options.get("acknowledgements", {})
        if (
            not isinstance(ack, dict)
            or ack.get("kind") != "controller-file"
            or not isinstance(ack.get("path"), str)
            or not Path(ack["path"]).is_absolute()
        ):
            raise BridgeError(
                "invalid_input",
                "This host profile requires an explicit controller-file acknowledgement source",
            )

    def __init__(self, connection, state, root):
        self.connection, self.state, self.root = connection, state, root
        self.script = None
        self.submitted = False
        self.messages = []
        self._pages_js = (self.root / "electron_pages.js").read_text(encoding="utf-8").strip()

    def open(self):
        self.script = self.connection.load((self.root / "agent.js").read_text(encoding="utf-8"))
        self.script.on("message", lambda message, data: self.messages.append(message))
        setup = self.script.exports_sync.setup()
        if setup.get("error"):
            raise BridgeError("unsupported", setup["error"])
        deadline = time.monotonic() + 4
        while time.monotonic() < deadline:
            state = self.script.exports_sync.status()
            if state["setupError"]:
                raise BridgeError("unsupported", state["setupError"])
            if state["initialized"]:
                return
            time.sleep(0.02)
        raise BridgeError("timeout", "Main-loop initialization did not complete")

    def node(self, expression, timeout=5):
        request = secrets.token_hex(16)
        log = self.state.route(self.name).options["acknowledgements"]["path"]
        with open(log, "rb") as stream:
            stream.seek(0, 2)
            offset = stream.tell()
        source = (
            "void(async()=>{try{const value=await ("
            + expression
            + ');process.stdout.write("INJECTRA_REPLY:"+JSON.stringify({request:'
            + json.dumps(request)
            + ',pid:process.pid,ok:true,value:value===undefined?null:value})+"\\n");}'
            + 'catch(error){process.stdout.write("INJECTRA_REPLY:"+JSON.stringify({request:'
            + json.dumps(request)
            + ',pid:process.pid,ok:false,message:String(error),stack:String(error?.stack??"")})+"\\n");}})()'
        )
        if not self.script.exports_sync.execute(request, source)["accepted"]:
            raise BridgeError("connection", "Bridge is not accepting requests")
        self.submitted = True
        deadline = time.monotonic() + timeout
        pending = b""
        with open(log, "rb") as stream:
            stream.seek(offset)
            while time.monotonic() < deadline:
                pending += stream.read(256 * 1024)
                while b"\n" in pending:
                    line, pending = pending.split(b"\n", 1)
                    if b"INJECTRA_REPLY:" not in line:
                        continue
                    try:
                        reply = json.loads(line.split(b"INJECTRA_REPLY:", 1)[1])
                    except (ValueError, UnicodeDecodeError):
                        continue
                    if reply.get("request") != request or reply.get("pid") != self.state.process.pid:
                        continue
                    if not reply.get("ok"):
                        raise BridgeError("execution", reply.get("message", "Node exception"), "Executed")
                    return reply.get("value")
                if len(pending) > 4 * 1024 * 1024:
                    raise BridgeError("result_encoding", "Acknowledgement exceeds limit", "Unknown")
                for message in self.messages:
                    if message.get("type") == "error":
                        detail = message.get("description") or message.get("stack") or "Frida agent error"
                        raise BridgeError("execution", detail, "Unknown")
                    payload = message.get("payload")
                    if isinstance(payload, dict) and payload.get("id") == request and payload.get("event") == "v8-error":
                        raise BridgeError("execution", "V8 dispatch failed", "Unknown")
                time.sleep(0.02)
        raise BridgeError("timeout", "Node/page result timeout; no replay", "Unknown")

    def pages(self):
        raw = self.node(f"({self._pages_js}).listPages()")
        out = []
        id_by_native = {}
        for page in raw:
            fingerprint = json.dumps([page["url"], page["routing"], page["process"]])
            pid = self.state.page_id(
                self.name,
                str(page["native_id"]) + ":" + hashlib.sha256(fingerprint.encode()).hexdigest()[:20],
            )
            id_by_native[page["native_id"]] = pid
            page["id"] = pid
            page["is_subframe"] = False
            page["frame_key"] = None
            page["context"] = (
                {"kind": "guest-view", "guest_type": "webview"}
                if page.get("wc_type") == "webview"
                else {"kind": "main-frame"}
            )
            out.append(page)
        for page in raw:
            if page.get("wc_type") == "webview" and page.get("host_id") in id_by_native:
                page["context"]["parent_id"] = id_by_native[page["host_id"]]
            sub_id_by_key = {"main": page["id"]}
            for sub in page.get("subframes", []):
                if not sub.get("url") or sub["url"] == "about:blank":
                    continue
                fp = json.dumps([sub["url"], sub["routing"], sub["process"]])
                sid = self.state.page_id(
                    self.name,
                    f"{page['native_id']}:frame:{sub['process']}:{sub['routing']}:"
                    + hashlib.sha256(fp.encode()).hexdigest()[:20],
                )
                sub_id_by_key[sub["frame_key"]] = sid
                ctx = {
                    "kind": "sub-frame",
                    "parent_id": sub_id_by_key.get(sub.get("parent_key"), page["id"]),
                    "frame_id": sub["frame_key"],
                    "depth": sub.get("depth", 1),
                }
                if sub.get("name"):
                    ctx["name"] = sub["name"]
                out.append(
                    {
                        "id": sid,
                        "is_subframe": True,
                        "native_id": page["native_id"],
                        "frame_key": sub["frame_key"],
                        "routing": sub["routing"],
                        "process": sub["process"],
                        "url": sub["url"],
                        "title": sub["name"] or sub["url"],
                        "context": ctx,
                    }
                )
        return out

    def request(self, request):
        payload = request.get("payload") or {}
        pages = self.pages()
        if request["operation"] == "targets":
            if bool(payload.get("include_frames")):
                return [{k: p[k] for k in ("id", "title", "url", "context")} for p in pages]
            visible = [p for p in pages if p.get("context", {}).get("kind") == "main-frame"]
            return [{k: p[k] for k in ("id", "title", "url")} for p in visible]
        page = select_exact_target(pages, payload.get("target"), "Page identity changed; run targets again")
        source = payload["source"]
        wrapped = (
            "(async()=>{try{const value=await ("
            + source
            + ');try{return JSON.stringify({ok:true,value:value===undefined?null:value});}'
            + 'catch(e){return JSON.stringify({ok:false,kind:"result_encoding",message:String(e),certainty:"Executed"});}}'
            + 'catch(e){return JSON.stringify({ok:false,kind:"execution",message:String(e),stack:String(e?.stack??""),certainty:"Executed"});}})()'
        )
        guard = json.dumps(
            {
                "native_id": page["native_id"],
                "frame_key": page["frame_key"],
                "url": page["url"],
                "routing": page["routing"],
                "process": page["process"],
            }
        )
        expression = f"({self._pages_js}).evalInPage({guard}, {json.dumps(wrapped)})"
        result = self.node(expression)
        if not result.get("ok"):
            raise BridgeError(
                result.get("kind", "execution"),
                result.get("message", "Page failed"),
                result.get("certainty", "Unknown"),
            )
        return result.get("value")

    def close(self):
        close_pinned_agent(
            self.script,
            is_closed=lambda state: state["closed"] or (not state["initialized"] and state["setupError"]),
            timeout_message="Native callback closure unconfirmed; agent remains pinned",
        )
