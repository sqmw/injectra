import pathlib
import sys
import types
import unittest
from unittest import mock

FRIDA_HELPER_DIR = pathlib.Path(__file__).resolve().parents[2] / "crates" / "frida" / "helper"
WEBVIEW2_HELPER_DIR = pathlib.Path(__file__).resolve().parents[2] / "crates" / "webview2" / "helper"
sys.path.insert(0, str(FRIDA_HELPER_DIR))
sys.path.insert(0, str(WEBVIEW2_HELPER_DIR))

import webview2_route  # noqa: E402


class FakeExports:
    def __init__(self, views, eval_fn=None):
        self._views = views
        self._eval_fn = eval_fn
        self.shutdown_called = False

    def targets(self):
        return {"ok": True, "value": self._views}

    def evaluate(self, core_ptr, url, source, timeout_ms):
        return self._eval_fn(core_ptr, url, source, timeout_ms)

    def shutdown(self):
        self.shutdown_called = True
        return {"closed": True, "pending": 0}

    def status(self):
        return {"closed": True, "pending": 0}


class FakeScript:
    def __init__(self, exports):
        self.exports_sync = exports
        self.loaded = False
        self.unloaded = False

    def load(self):
        self.loaded = True

    def unload(self):
        self.unloaded = True


class FakeSession:
    def __init__(self, script):
        self._script = script
        self.detached = False
        self.runtime = None

    def create_script(self, _source, runtime=None):
        self.runtime = runtime
        return self._script

    def detach(self):
        self.detached = True


class FakeFrida:
    def __init__(self, session):
        self.session = session
        self.attached_pid = None

    def attach(self, pid):
        self.attached_pid = pid
        return self.session


class Webview2RouteContractTests(unittest.TestCase):
    def test_build_target_id_is_deterministic_and_url_bound(self):
        id1 = webview2_route.build_target_id(42, "0xABC", "https://example.test/a")
        id2 = webview2_route.build_target_id(42, "0xabc", "https://example.test/a")
        id3 = webview2_route.build_target_id(42, "0xabc", "https://example.test/b")
        self.assertEqual(id1, id2)
        self.assertNotEqual(id1, id3)
        self.assertTrue(id1.startswith("webview2:42:0xabc:"))

    def test_rejects_non_win32_host_cleanly(self):
        with mock.patch.object(sys, "platform", "darwin"):
            ok, _val, err = webview2_route.run_request(
                {"schema": 1, "operation": "targets", "payload": {"pid": 42}},
            )
        self.assertFalse(ok)
        self.assertEqual(err[0], "unsupported")
        self.assertEqual(err[1], "NotExecuted")

    def test_rejects_invalid_pid_and_missing_eval_fields_on_win32(self):
        with mock.patch.object(sys, "platform", "win32"):
            ok, _val, err = webview2_route.run_request(
                {"schema": 1, "operation": "targets", "payload": {"pid": 0}},
            )
            self.assertFalse(ok)
            self.assertEqual(err[:2], ("invalid_input", "NotExecuted"))

            ok2, _val2, err2 = webview2_route.run_request(
                {"schema": 1, "operation": "evaluate", "payload": {"pid": 42, "target": "", "source": "1"}},
            )
            self.assertFalse(ok2)
            self.assertEqual(err2[:2], ("invalid_input", "NotExecuted"))

    def test_targets_and_evaluate_enforce_identity_and_certainty_contracts(self):
        views = [
            {"core_ptr": "0x1000", "url": "http://app.hoppscotch/", "title": "http://app.hoppscotch/"},
        ]
        tid = webview2_route.build_target_id(42, "0x1000", "http://app.hoppscotch/")

        def eval_ok(core_ptr, url, source, timeout_ms):
            self.assertEqual(core_ptr, "0x1000")
            self.assertEqual(url, "http://app.hoppscotch/")
            self.assertEqual(source, "1 + 1")
            self.assertGreater(timeout_ms, 0)
            return {"ok": True, "value": 2}

        with mock.patch.object(sys, "platform", "win32"):
            # Enumerate targets
            sess1 = FakeSession(FakeScript(FakeExports(views)))
            ok, res, err = webview2_route.run_request(
                {"schema": 1, "operation": "targets", "payload": {"pid": 42}},
                frida_mod=FakeFrida(sess1),
                identity_fn=lambda _pid: {"exe": "c:\\pot.exe", "started": 100},
                agent_source="//stub",
            )
            self.assertTrue(ok)
            self.assertIsNone(err)
            self.assertTrue(sess1.detached)
            self.assertEqual(sess1.runtime, "qjs")
            self.assertTrue(sess1._script.exports_sync.shutdown_called)
            self.assertTrue(sess1._script.unloaded)
            self.assertEqual(res[0]["id"], tid)

            # Evaluate matched target
            sess2 = FakeSession(FakeScript(FakeExports(views, eval_ok)))
            ok, val, err = webview2_route.run_request(
                {"schema": 1, "operation": "evaluate", "payload": {"pid": 42, "target": tid, "source": "1 + 1"}},
                frida_mod=FakeFrida(sess2),
                identity_fn=lambda _pid: {"exe": "c:\\pot.exe", "started": 100},
                agent_source="//stub",
            )
            self.assertTrue(ok)
            self.assertEqual(val, 2)
            self.assertTrue(sess2.detached)

            # Stale target rejected before execute -> NotExecuted
            sess3 = FakeSession(FakeScript(FakeExports(views, eval_ok)))
            ok, _val, err = webview2_route.run_request(
                {"schema": 1, "operation": "evaluate", "payload": {"pid": 42, "target": tid + "stale", "source": "1"}},
                frida_mod=FakeFrida(sess3),
                identity_fn=lambda _pid: {"exe": "c:\\pot.exe", "started": 100},
                agent_source="//stub",
            )
            self.assertFalse(ok)
            self.assertEqual(err[:2], ("target_not_found", "NotExecuted"))

            # PID generation mismatch after attach -> NotExecuted
            gen = iter([{"exe": "c:\\pot.exe", "started": 100}, {"exe": "c:\\pot.exe", "started": 200}])
            sess4 = FakeSession(FakeScript(FakeExports(views, eval_ok)))
            ok, _val, err = webview2_route.run_request(
                {"schema": 1, "operation": "targets", "payload": {"pid": 42}},
                frida_mod=FakeFrida(sess4),
                identity_fn=lambda _pid: next(gen),
                agent_source="//stub",
            )
            self.assertFalse(ok)
            self.assertEqual(err[:2], ("target_not_found", "NotExecuted"))
            self.assertTrue(sess4.detached)

            # JS execution failure -> Executed; transport failure mid-evaluate -> Unknown
            sess5 = FakeSession(
                FakeScript(FakeExports(views, lambda *_: {"ok": False, "kind": "execution", "certainty": "Executed", "message": "boom"}))
            )
            ok, _val, err = webview2_route.run_request(
                {"schema": 1, "operation": "evaluate", "payload": {"pid": 42, "target": tid, "source": "throw 1"}},
                frida_mod=FakeFrida(sess5),
                identity_fn=lambda _pid: {"exe": "c:\\pot.exe", "started": 100},
                agent_source="//stub",
            )
            self.assertFalse(ok)
            self.assertEqual(err[:2], ("execution", "Executed"))

            def raise_transport(*_):
                raise RuntimeError("detached")

            sess6 = FakeSession(FakeScript(FakeExports(views, raise_transport)))
            ok, _val, err = webview2_route.run_request(
                {"schema": 1, "operation": "evaluate", "payload": {"pid": 42, "target": tid, "source": "1"}},
                frida_mod=FakeFrida(sess6),
                identity_fn=lambda _pid: {"exe": "c:\\pot.exe", "started": 100},
                agent_source="//stub",
            )
            self.assertFalse(ok)
            self.assertEqual(err[:2], ("connection", "Unknown"))

    def test_propagates_real_document_title_and_falls_back_to_url_when_empty(self):
        views = [
            {"core_ptr": "0x2000", "url": "https://app.local/main", "title": "Main Workspace"},
            {"core_ptr": "0x3000", "url": "https://app.local/blank", "title": ""},
        ]
        with mock.patch.object(sys, "platform", "win32"):
            sess = FakeSession(FakeScript(FakeExports(views)))
            ok, res, err = webview2_route.run_request(
                {"schema": 1, "operation": "targets", "payload": {"pid": 99}},
                frida_mod=FakeFrida(sess),
                identity_fn=lambda _pid: {"exe": "c:\\host.exe", "started": 500},
                agent_source="//stub",
            )
        self.assertTrue(ok)
        self.assertIsNone(err)
        self.assertEqual(len(res), 2)
        self.assertEqual(res[0]["title"], "Main Workspace")
        self.assertEqual(res[0]["id"], webview2_route.build_target_id(99, "0x2000", "https://app.local/main"))
        self.assertEqual(res[1]["title"], "https://app.local/blank")

    def test_agent_bundle_contains_m009_generalization_primitives(self):
        src = webview2_route.load_agent_source()
        self.assertIn("findHostUiWindowsByThread", src)
        self.assertIn("DesktopWindowContentBridge", src)
        self.assertIn("pendingUiCallbacks", src)
        self.assertIn("SLOT_GET_DOCUMENT_TITLE = 48", src)
        self.assertIn("readCoreWebView2Title", src)
        self.assertIn("IID_EXEC_HANDLER_BYTES", src)
        self.assertIn("releaseCreatorRef", src)
        self.assertIn("buildVtableScanPatterns", src)
        self.assertIn("overlapsModule", src)
        self.assertIn("isAuxiliaryWindowClass", src)
        self.assertIn("claimedCandidates", src)
        self.assertIn("SetWindowsHookExW", src)
        self.assertIn("WH_CALLWNDPROC", src)
        self.assertIn("WM_NULL", src)
        self.assertIn("clusterHeapCandidates", src)

    def test_wait_frida_agent_unloaded_polls_until_module_absent(self):
        import target_windows  # noqa: E402

        states = iter([True, None, False])
        sleeps = []
        with (
            mock.patch.object(sys, "platform", "win32"),
            mock.patch.object(target_windows, "_has_frida_agent_module", side_effect=lambda _pid: next(states)),
            mock.patch.object(target_windows.time, "sleep", side_effect=lambda d: sleeps.append(d)),
        ):
            target_windows.wait_frida_agent_unloaded(42, timeout=1.0, settle_after_detach=True)
        self.assertEqual(sleeps, [0.02, 0.02, 0.06])


if __name__ == "__main__":
    unittest.main()
