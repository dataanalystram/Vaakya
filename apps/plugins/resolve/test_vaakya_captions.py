"""python -m unittest discover -s apps/plugins/resolve -p 'test_*.py'

Unit tests for vaakya_captions.py: SRT parsing (same fixtures as the JS parser), API client against a
local mock HTTP server, and the Resolve glue against MOCK Resolve objects. Nothing here runs Resolve:
the script is NOT TESTED inside DaVinci Resolve.
"""
import http.server
import json
import os
import shutil
import stat
import sys
import tempfile
import threading
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import vaakya_captions as vc  # noqa: E402

FIX = os.path.join(HERE, "..", "shared", "test", "fixtures")
KEY = "_".join(["vk", "0123456789ab", "k" * 32])  # fake test key (gitleaks:allow)


def fixture(name):
    with open(os.path.join(FIX, name), "r", encoding="utf-8", newline="") as f:
        return f.read()


class Handler(http.server.BaseHTTPRequestHandler):
    log = []

    def log_message(self, *a):
        pass

    def _send(self, status, body, ctype="application/json"):
        data = body.encode("utf-8") if isinstance(body, str) else json.dumps(body).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def _handle(self):
        n = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(n).decode("utf-8") if n else ""
        Handler.log.append({"method": self.command, "path": self.path, "auth": self.headers.get("Authorization"), "body": body, "type": self.headers.get("Content-Type")})
        if self.headers.get("Authorization") != "Bearer " + KEY:
            return self._send(401, {"error": "Please sign in."})
        if self.command == "GET" and self.path == "/api/projects?depth=0&limit=50&sort=-updatedAt":
            return self._send(200, {"docs": [{"id": 7, "title": "తెలుగు reel", "status": "done"}, {"id": 8, "status": "processing"}]})
        if self.command == "POST" and self.path == "/api/engine/projects/7/export-captions":
            return self._send(200, fixture("engine.srt"), "text/plain; charset=utf-8")
        if self.command == "POST" and self.path == "/api/engine/projects/8/export-captions":
            return self._send(403, {"error": "This API key is read-only on the Free plan.", "upgrade": True})
        return self._send(404, {"error": "not found"})

    do_GET = _handle
    do_POST = _handle


class SrtTests(unittest.TestCase):
    def test_engine_output(self):
        cues = vc.parse_srt(fixture("engine.srt"))
        self.assertEqual(len(cues), 3)
        self.assertEqual(cues[0], {"index": 1, "start": 0.0, "end": 1.84, "text": "నమస్కారం అందరికీ"})
        self.assertEqual(cues[1]["text"], "ఈ video లో\nమనం office గురించి")
        self.assertEqual(cues[2]["text"], "नमस्ते दोस्तों")

    def test_messy_matches_js_parser(self):
        cues = vc.parse_srt(fixture("messy.srt"))
        self.assertEqual([(c["index"], c["start"], c["end"], c["text"]) for c in cues], [(1, 1.5, 2.25, "Line one"), (2, 3.0, 4.0, "no index line"), (8, 360000.0, 360001.0, "long hours")])

    def test_empty(self):
        self.assertEqual(vc.parse_srt(""), [])
        self.assertEqual(vc.parse_srt(None), [])

    def test_timestamps(self):
        self.assertEqual(vc.parse_timestamp("00:01:02,345"), 62.345)
        self.assertEqual(vc.parse_timestamp("1:2:3.4"), 3723.4)
        self.assertIsNone(vc.parse_timestamp("00:61:00,000"))
        for t in (0, 0.001, 1.84, 59.999, 3600, 7322.5):
            self.assertEqual(vc.parse_timestamp(vc.format_timestamp(t)), t)


class HelperTests(unittest.TestCase):
    def test_api_root(self):
        self.assertEqual(vc.api_root("vaakya.app"), "https://vaakya.app/api")
        self.assertEqual(vc.api_root("https://Vaakya.app/api/"), "https://vaakya.app/api")
        self.assertEqual(vc.api_root("http://localhost:3000"), "http://localhost:3000/api")
        self.assertIsNone(vc.api_root("http://vaakya.app"))
        self.assertIsNone(vc.api_root("ftp://x"))
        self.assertIsNone(vc.api_root(""))

    def test_key_and_names(self):
        self.assertTrue(vc.key_looks_valid(" " + KEY + " "))
        self.assertFalse(vc.key_looks_valid("vk_short"))
        self.assertEqual(vc.safe_name("My/Reel: take 2?"), "My-Reel- take 2-")
        self.assertEqual(vc.safe_name(""), "captions")

    def test_error_text(self):
        self.assertEqual(vc.error_text(402, '{"error":"SRT export isn\'t in your plan."}'), "SRT export isn't in your plan.")
        self.assertIn("API key was refused", vc.error_text(401, ""))
        self.assertEqual(vc.error_text(500, "<html>"), "Vaakya answered HTTP 500.")

    def test_config_file_is_private(self):
        d = tempfile.mkdtemp()
        try:
            p = os.path.join(d, "sub", "resolve.json")
            vc.save_config({"server": "x", "key": KEY}, p)
            self.assertEqual(vc.load_config(p), {"server": "x", "key": KEY})
            if os.name == "posix":
                self.assertEqual(stat.S_IMODE(os.stat(p).st_mode), 0o600)
            self.assertEqual(vc.load_config(os.path.join(d, "missing.json")), {})
        finally:
            shutil.rmtree(d)


class ClientTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.httpd = http.server.HTTPServer(("127.0.0.1", 0), Handler)
        cls.base = "http://127.0.0.1:%d" % cls.httpd.server_address[1]
        threading.Thread(target=cls.httpd.serve_forever, daemon=True).start()

    @classmethod
    def tearDownClass(cls):
        cls.httpd.shutdown()
        cls.httpd.server_close()

    def test_list_and_export(self):
        c = vc.Client(self.base, KEY)
        self.assertEqual(c.list_projects(), [{"id": 7, "title": "తెలుగు reel", "status": "done"}, {"id": 8, "title": "Project 8", "status": "processing"}])
        srt = c.export_captions(7, "roman")
        self.assertEqual(len(vc.parse_srt(srt)), 3)
        last = Handler.log[-1]
        self.assertEqual(json.loads(last["body"]), {"format": "srt", "script": "roman"})
        self.assertEqual(last["type"], "application/json")
        self.assertEqual(last["auth"], "Bearer " + KEY)

    def test_errors(self):
        c = vc.Client(self.base, KEY)
        with self.assertRaises(vc.VaakyaError) as e:
            c.export_captions(8)
        self.assertEqual((e.exception.status, e.exception.upgrade), (403, True))
        self.assertIn("read-only", str(e.exception))
        bad = vc.Client(self.base, "_".join(["vk", "ffffffffffff", "z" * 32]))
        with self.assertRaises(vc.VaakyaError) as e2:
            bad.list_projects()
        self.assertEqual(str(e2.exception), "Please sign in.")
        with self.assertRaises(vc.VaakyaError):
            vc.Client("http://evil.example", KEY)
        with self.assertRaises(vc.VaakyaError) as e3:
            vc.Client("http://127.0.0.1:1", KEY).list_projects()
        self.assertIn("Could not reach", str(e3.exception))


class MockFolder(object):
    def __init__(self, name, subs=None):
        self.name, self.subs = name, subs or []

    def GetName(self):
        return self.name

    def GetSubFolderList(self):
        return self.subs


class MockMediaPool(object):
    def __init__(self, import_works=True, append_works=True):
        self.root = MockFolder("Master")
        self.current = self.root
        self.imported, self.appended = [], []
        self.import_works, self.append_works = import_works, append_works

    def GetRootFolder(self):
        return self.root

    def AddSubFolder(self, parent, name):
        f = MockFolder(name)
        parent.subs.append(f)
        return f

    def SetCurrentFolder(self, f):
        self.current = f
        return True

    def ImportMedia(self, paths):
        self.imported.append((self.current.GetName(), list(paths)))
        return ["item:" + p for p in paths] if self.import_works else None

    def AppendToTimeline(self, items):
        self.appended.append(items)
        return ["tlitem"] if self.append_works else []


class MockTimeline(object):
    def GetName(self):
        return "Edit 1"


class MockProject(object):
    def __init__(self, mp, timeline=True):
        self.mp, self.tl = mp, MockTimeline() if timeline else None

    def GetMediaPool(self):
        return self.mp

    def GetCurrentTimeline(self):
        return self.tl


class MockStorage(object):
    def __init__(self):
        self.added = []

    def AddItemListToMediaPool(self, paths):
        self.added.append(paths)
        return ["storage-item"]


class MockResolve(object):
    def __init__(self, project):
        self.project, self.storage = project, MockStorage()

    def GetProjectManager(self):
        res = self

        class PM(object):
            def GetCurrentProject(self):
                return res.project

        return PM()

    def GetMediaStorage(self):
        return self.storage


class ResolveGlueTests(unittest.TestCase):
    def setUp(self):
        self.out = tempfile.mkdtemp()

    def tearDown(self):
        shutil.rmtree(self.out)

    def test_import_into_bin_without_append_by_default(self):
        mp = MockMediaPool()
        r = MockResolve(MockProject(mp))
        msg = vc.import_srt(r, "/x/a.srt")
        self.assertEqual(mp.imported, [("Vaakya captions", ["/x/a.srt"])])
        self.assertEqual(mp.appended, [])
        self.assertIn("Drag it from the bin", msg)
        vc.import_srt(r, "/x/b.srt")
        self.assertEqual(len(mp.root.subs), 1, "bin reused, not duplicated")

    def test_fallback_to_media_storage_and_append(self):
        mp = MockMediaPool(import_works=False)
        r = MockResolve(MockProject(mp))
        msg = vc.import_srt(r, "/x/a.srt", append=True)
        self.assertEqual(r.storage.added, [["/x/a.srt"]])
        self.assertEqual(mp.appended, [["storage-item"]])
        self.assertIn('Appended to timeline "Edit 1"', msg)

    def test_append_refused_or_no_timeline(self):
        mp = MockMediaPool(append_works=False)
        self.assertIn("did not append", vc.import_srt(MockResolve(MockProject(mp)), "/x/a.srt", append=True))
        self.assertIn("No timeline is open", vc.import_srt(MockResolve(MockProject(MockMediaPool(), timeline=False)), "/x/a.srt", append=True))

    def test_no_project(self):
        with self.assertRaises(vc.VaakyaError):
            vc.import_srt(MockResolve(None), "/x/a.srt")

    def test_headless_run_end_to_end_on_mocks(self):
        httpd = http.server.HTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=httpd.serve_forever, daemon=True).start()
        try:
            base = "http://127.0.0.1:%d" % httpd.server_address[1]
            env = {"VAAKYA_SERVER": base, "VAAKYA_API_KEY": KEY, "VAAKYA_OUT_DIR": self.out}
            mp = MockMediaPool()
            r = MockResolve(MockProject(mp))
            listing = vc.run_headless(r, env, cfg_path=os.path.join(self.out, "none.json"))
            self.assertIn("7  తెలుగు reel (done)", listing)
            env.update({"VAAKYA_PROJECT_ID": "7", "VAAKYA_SCRIPT": "roman"})
            msg = vc.run_headless(r, env, cfg_path=os.path.join(self.out, "none.json"))
            self.assertTrue(msg.startswith("3 captions. Imported"), msg)
            path = os.path.join(self.out, "తెలుగు reel (roman).srt")
            self.assertEqual(mp.imported[-1], ("Vaakya captions", [path]))
            with open(path, encoding="utf-8") as f:
                self.assertEqual(f.read(), fixture("engine.srt"))
        finally:
            httpd.shutdown()
            httpd.server_close()


if __name__ == "__main__":
    unittest.main()
