"""WKWebView adapter: enumerate native views, execute only in the page content world."""
import hashlib
import json
import os
import time
from pathlib import Path

import frida

from contracts import close_pinned_agent, select_exact_target
from errors import BridgeError


class Route:
    name = "webkit"

    @staticmethod
    def validate_binding(state):
        if state.route("webkit").profile != "macos-appkit" or state.device.platform != "macos":
            raise BridgeError("unsupported", "WKWebView host profile is not implemented for this target")

    def __init__(self, connection, state, root):
        self.connection, self.state, self.root = connection, state, root
        self.script = None
        self.submitted = False

    def _expected_objc_bridge_version(self):
        manifest = self.root / "package.json"
        if manifest.is_file():
            deps = json.loads(manifest.read_text(encoding="utf-8")).get("dependencies", {})
            version = deps.get("frida-objc-bridge")
            if isinstance(version, str) and version:
                return version
        return None

    def open(self):
        cache = Path(
            os.environ.get(
                "INJECTRA_CACHE_DIR",
                Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "injectra",
            )
        )
        modules = cache / "frida/npm/node_modules"
        package = modules / "frida-objc-bridge/package.json"
        expected = self._expected_objc_bridge_version()
        installed = json.loads(package.read_text(encoding="utf-8")).get("version") if package.exists() else None
        if not installed or (expected is not None and installed != expected):
            raise BridgeError("unsupported", "Optional Objective-C bridge missing; run make setup-frida")
        link = self.root / "node_modules"
        try:
            link.symlink_to(modules, target_is_directory=True)
        except FileExistsError:
            if not link.is_symlink() or link.resolve() != modules.resolve():
                raise BridgeError("invalid_input", "Unexpected helper node_modules location")
        bundle = self.root / "webkit-agent.bundle.js"
        if not bundle.exists():
            self.connection.report_stage("controller-agent-compile")
            code = frida.Compiler().build("agent.js", project_root=str(self.root))
            temporary = self.root / f"bundle-{os.getpid()}-{time.time_ns()}.tmp"
            temporary.write_text(code, encoding="utf-8")
            temporary.replace(bundle)
        self.script = self.connection.load(bundle.read_text(encoding="utf-8"))
        if not self.script.exports_sync.probe()["available"]:
            raise BridgeError("unsupported", "Target has no supported WKWebView/Objective-C runtime")

    def unwrap(self, result):
        if not result.get("ok"):
            raise BridgeError(
                result.get("kind", "connection"),
                result.get("message", "WKWebView operation failed"),
                result.get("certainty", "Unknown"),
            )
        return result.get("value")

    def pages(self):
        pages = self.unwrap(self.script.exports_sync.targets())
        for page in pages:
            page["id"] = self.state.page_id(
                self.name,
                page["native_id"] + ":" + hashlib.sha256(page["url"].encode()).hexdigest()[:20],
            )
        return pages

    def request(self, request):
        pages = self.pages()
        if request["operation"] == "targets":
            return [{k: p[k] for k in ("id", "title", "url")} for p in pages]
        payload = request["payload"]
        page = select_exact_target(pages, payload.get("target"), "WKWebView target changed; run targets again")
        self.submitted = True
        return self.unwrap(self.script.exports_sync.evaluate(page["native_id"], page["url"], payload["source"]))

    def close(self):
        close_pinned_agent(
            self.script,
            is_closed=lambda state: bool(state["closed"]),
            timeout_message="Native WebKit callback still outstanding; unload refused",
        )
