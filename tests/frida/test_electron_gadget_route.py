"""Unit tests for electron-gadget route target context filtering (main-frame vs sub-frame/guest-view)."""
import copy
import pathlib
import sys
import unittest

HELPER_DIR = pathlib.Path(__file__).resolve().parents[2] / "crates" / "electron-gadget" / "helper"
FRIDA_HELPER_DIR = pathlib.Path(__file__).resolve().parents[2] / "crates" / "frida" / "helper"
for p in (str(HELPER_DIR), str(FRIDA_HELPER_DIR)):
    if p not in sys.path:
        sys.path.insert(0, p)

import route as gadget_route  # noqa: E402


class FakeState:
    def page_id(self, name, key):
        return f"{name}:{key}"


class ElectronGadgetRouteTest(unittest.TestCase):
    def _make_route(self):
        raw_pages = [
            {
                "native_id": 1,
                "wc_type": "window",
                "host_id": None,
                "title": "Host Window",
                "url": "http://127.0.0.1:9000/host",
                "routing": 10,
                "process": 100,
                "subframes": [
                    {
                        "frame_key": "frame-1",
                        "url": "http://127.0.0.1:9000/subframe",
                        "name": "child-frame",
                        "routing": 11,
                        "process": 100,
                        "depth": 1,
                    },
                    {
                        "frame_key": "frame-blank",
                        "url": "about:blank",
                        "name": "",
                        "routing": 12,
                        "process": 100,
                        "depth": 1,
                    },
                ],
            },
            {
                "native_id": 2,
                "wc_type": "webview",
                "host_id": 1,
                "title": "Guest WebView",
                "url": "http://127.0.0.1:9000/webview-guest",
                "routing": 20,
                "process": 200,
                "subframes": [],
            },
        ]
        r = gadget_route.Route.__new__(gadget_route.Route)
        r.name = "electron-gadget"
        r.state = FakeState()
        r._pages_js = "stub"
        r.node = lambda _expr: copy.deepcopy(raw_pages)
        return r

    def test_default_targets_excludes_subframes_and_guest_views(self):
        r = self._make_route()
        for payload in ({}, {"include_frames": False}):
            res = r.request({"operation": "targets", "payload": payload})
            self.assertEqual(len(res), 1)
            self.assertEqual(set(res[0].keys()), {"id", "title", "url"})
            self.assertEqual(res[0]["title"], "Host Window")
            self.assertEqual(res[0]["url"], "http://127.0.0.1:9000/host")

    def test_include_frames_returns_main_subframe_and_guest_view_with_parent_ids(self):
        r = self._make_route()
        res = r.request({"operation": "targets", "payload": {"include_frames": True}})
        self.assertEqual(len(res), 3)
        by_kind = {item["context"]["kind"]: item for item in res}
        self.assertEqual(set(by_kind.keys()), {"main-frame", "sub-frame", "guest-view"})
        main_id = by_kind["main-frame"]["id"]
        self.assertEqual(by_kind["sub-frame"]["context"]["parent_id"], main_id)
        self.assertEqual(by_kind["sub-frame"]["context"]["depth"], 1)
        self.assertEqual(by_kind["guest-view"]["context"]["guest_type"], "webview")
        self.assertEqual(by_kind["guest-view"]["context"]["parent_id"], main_id)


if __name__ == "__main__":
    unittest.main()
