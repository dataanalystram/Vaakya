#!/usr/bin/env python3
"""
Vaakya Captions for DaVinci Resolve (Workspace > Scripts > Vaakya Captions).

NOT TESTED inside DaVinci Resolve (no Resolve in the build sandbox). The SRT parser and the Vaakya
API client below are unit-tested with `python -m unittest` against a mock server; the Resolve calls
are only checked against a mock Resolve object.

What it does
  1. Asks for your Vaakya address + API key (Settings > API keys), saved to ~/.vaakya/resolve.json
     (file mode 600) only if you tick "Remember".
  2. Lists your Vaakya projects; you pick one and Native or Roman script.
  3. Downloads the captions as SRT into ~/Vaakya Captions/ and imports the .srt into a
     "Vaakya captions" bin of the current Media Pool (MediaPool.ImportMedia; falls back to
     MediaStorage.AddItemListToMediaPool).
  4. Optional, off by default: MediaPool.AppendToTimeline([item]) on the current timeline. There is
     no documented subtitle-import call (Timeline.ImportIntoTimeline is AAF only), and community
     reports say appending an .srt works on some builds but places nothing or aborts Resolve on
     others (21.1.x). Default path: drag the .srt from the bin onto the timeline yourself.

Resolve Free vs Studio: from Resolve 21.1, Python scripting (including Workspace > Scripts .py
files) needs DaVinci Resolve Studio; Free 21.1 does not list .py scripts (Blackmagic says Python
scripting was moved to Studio, so earlier Free builds had it; not checked here). External scripting (from a terminal) is Studio-only with Preferences > System >
General > External scripting using = Local.

API names: Resolve scripting README (Developer/Scripting/README.txt shipped with Resolve, "Last
Updated: 24 Jul 2026" copy): Resolve.GetProjectManager, ProjectManager.GetCurrentProject,
Project.GetMediaPool, Project.GetCurrentTimeline, Resolve.GetMediaStorage, MediaPool.GetRootFolder,
MediaPool.AddSubFolder, MediaPool.SetCurrentFolder, Folder.GetSubFolderList, Folder.GetName,
MediaPool.ImportMedia, MediaStorage.AddItemListToMediaPool, MediaPool.AppendToTimeline.
The dialog uses Fusion's UIManager (fusion.UIManager + bmd.UIDispatcher), which Resolve exposes to
scripts; without it the script runs from ~/.vaakya/resolve.json + VAAKYA_PROJECT_ID.
"""
import json
import os
import re
import stat
import sys
import urllib.error
import urllib.parse
import urllib.request

KEY_RE = re.compile(r"^vk_[a-f0-9]{12}_[A-Za-z0-9_-]{20,64}$")
TS_RE = re.compile(r"^(\d+):([0-5]?\d):([0-5]?\d)(?:[,.](\d{1,3}))?$")
ARROW_RE = re.compile(r"^\s*(\S+)\s+-->\s+(\S+)")
CONFIG = os.path.join(os.path.expanduser("~"), ".vaakya", "resolve.json")
OUT_DIR = os.path.join(os.path.expanduser("~"), "Vaakya Captions")
BIN_NAME = "Vaakya captions"


# ---------------------------------------------------------------- pure helpers (unit-tested)

def parse_timestamp(s):
    """'01:02:03,456' / '1:2:3.4' -> seconds (float), or None."""
    m = TS_RE.match(s.strip())
    if not m:
        return None
    ms = int((m.group(4) + "00")[:3]) if m.group(4) else 0
    return ((int(m.group(1)) * 3600 + int(m.group(2)) * 60 + int(m.group(3))) * 1000 + ms) / 1000.0


def format_timestamp(t):
    ms = int(round(max(0.0, t) * 1000))
    return "%02d:%02d:%02d,%03d" % (ms // 3600000, (ms // 60000) % 60, (ms // 1000) % 60, ms % 1000)


def parse_srt(text):
    """SRT text -> [{'index', 'start', 'end', 'text'}]; same rules as apps/plugins/shared/vaakya-shared.js."""
    lines = (text or "").lstrip("\ufeff").replace("\r\n", "\n").replace("\r", "\n").split("\n")
    cues, i, n = [], 0, len(lines)
    while i < n:
        while i < n and lines[i].strip() == "":
            i += 1
        if i >= n:
            break
        idx = None
        if not ARROW_RE.match(lines[i]) and lines[i].strip().isdigit() and i + 1 < n and ARROW_RE.match(lines[i + 1]):
            idx = int(lines[i].strip())
            i += 1
        m = ARROW_RE.match(lines[i])
        if not m:
            while i < n and lines[i].strip() != "":
                i += 1
            continue
        start, end = parse_timestamp(m.group(1)), parse_timestamp(m.group(2))
        i += 1
        body = []
        while i < n and lines[i].strip() != "":
            body.append(lines[i].rstrip())
            i += 1
        if start is None or end is None or not end > start:
            continue
        cues.append({"index": len(cues) + 1 if idx is None else idx, "start": start, "end": end, "text": "\n".join(body)})
    return cues


def api_root(server):
    """'vaakya.app' -> 'https://vaakya.app/api'; plain http only for localhost/127.0.0.1; else None."""
    s = (server or "").strip().rstrip("/")
    if not s:
        return None
    if re.match(r"^[a-z][a-z0-9+.-]*://", s, re.I) and not re.match(r"^https?://", s, re.I):
        return None
    if not re.match(r"^https?://", s, re.I):
        s = "https://" + s
    m = re.match(r"^(https?)://([^/?#]+)(/[^?#]*)?$", s, re.I)
    if not m:
        return None
    scheme, host, path = m.group(1).lower(), m.group(2).lower(), (m.group(3) or "").rstrip("/")
    if scheme == "http" and not re.match(r"^(localhost|127\.0\.0\.1)(:\d+)?$", host):
        return None
    if not path.endswith("/api"):
        path += "/api"
    return "%s://%s%s" % (scheme, host, path)


def key_looks_valid(key):
    return bool(KEY_RE.match((key or "").strip()))


def safe_name(title):
    s = re.sub(r'[\\/:*?"<>|\x00-\x1f]+', "-", (title or "").strip())
    s = re.sub(r"\s+", " ", s)
    return s[:80] if s else "captions"


def error_text(status, body):
    msg = ""
    try:
        o = json.loads(body) if isinstance(body, (str, bytes)) else body
    except ValueError:
        o = None
    if isinstance(o, dict):
        if isinstance(o.get("error"), str):
            msg = o["error"]
        elif o.get("errors") and isinstance(o["errors"][0], dict) and isinstance(o["errors"][0].get("message"), str):
            msg = o["errors"][0]["message"]
        elif isinstance(o.get("message"), str):
            msg = o["message"]
    if not msg:
        if status == 401:
            msg = "The API key was refused. Create a new one in Vaakya > Settings > API keys."
        elif status == 403:
            msg = "This key is not allowed to do that."
        else:
            msg = "Vaakya answered HTTP %d." % status
    return msg


class VaakyaError(Exception):
    def __init__(self, status, message, upgrade=False):
        Exception.__init__(self, message)
        self.status = status
        self.upgrade = upgrade


class Client(object):
    """Same endpoints as the MCP server and the Adobe plugins (see apps/plugins/README.md)."""

    def __init__(self, server, key, timeout=60):
        self.root = api_root(server)
        if not self.root:
            raise VaakyaError(0, "Enter your Vaakya address, e.g. https://vaakya.app (http only for localhost).")
        self.key = (key or "").strip()
        if not key_looks_valid(self.key):
            raise VaakyaError(0, "That does not look like a Vaakya API key (vk_...). Create one in Vaakya > Settings > API keys.")
        self.timeout = timeout
        # Local dev servers skip any system proxy; everything else follows the user's proxy settings.
        local = re.match(r"^https?://(localhost|127\.0\.0\.1)(:\d+)?/", self.root + "/")
        self._open = urllib.request.build_opener(urllib.request.ProxyHandler({})).open if local else urllib.request.urlopen

    def _call(self, method, path, body=None):
        data = None
        headers = {"Authorization": "Bearer " + self.key, "Accept": "application/json, text/plain"}
        if body is not None:
            data = json.dumps(body).encode("utf-8")
            headers["Content-Type"] = "application/json"
        req = urllib.request.Request(self.root + "/" + path, data=data, headers=headers, method=method)
        try:
            with self._open(req, timeout=self.timeout) as r:
                return r.read().decode("utf-8")
        except urllib.error.HTTPError as e:
            raw = e.read().decode("utf-8", "replace")
            upgrade = False
            try:
                upgrade = bool(json.loads(raw).get("upgrade"))
            except (ValueError, AttributeError):
                pass
            raise VaakyaError(e.code, error_text(e.code, raw), upgrade)
        except (urllib.error.URLError, OSError) as e:
            raise VaakyaError(0, "Could not reach %s: %s" % (self.root, getattr(e, "reason", e)))

    def list_projects(self, limit=50):
        r = json.loads(self._call("GET", "projects?depth=0&limit=%d&sort=-updatedAt" % max(1, min(100, int(limit)))))
        return [{"id": p.get("id"), "title": p.get("title") or "Project %s" % p.get("id"), "status": p.get("status") or "draft"} for p in r.get("docs", [])]

    def export_captions(self, project_id, script="native"):
        script = "roman" if script == "roman" else "native"
        return self._call("POST", "engine/projects/%s/export-captions" % urllib.parse.quote(str(project_id)), {"format": "srt", "script": script})


def load_config(path=CONFIG):
    try:
        with open(path, "r", encoding="utf-8") as f:
            c = json.load(f)
        return c if isinstance(c, dict) else {}
    except (OSError, ValueError):
        return {}


def save_config(cfg, path=CONFIG):
    d = os.path.dirname(path)
    if not os.path.isdir(d):
        os.makedirs(d)
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, stat.S_IRUSR | stat.S_IWUSR)
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        json.dump(cfg, f)
    try:
        os.chmod(path, stat.S_IRUSR | stat.S_IWUSR)
    except OSError:
        pass


def write_srt(srt, title, script, out_dir=OUT_DIR):
    if not os.path.isdir(out_dir):
        os.makedirs(out_dir)
    p = os.path.join(out_dir, "%s (%s).srt" % (safe_name(title), script))
    with open(p, "w", encoding="utf-8", newline="\n") as f:
        f.write(srt)
    return p


# ---------------------------------------------------------------- Resolve glue

def get_resolve():
    g = globals()
    if g.get("resolve"):
        return g["resolve"]
    if g.get("app") is not None and hasattr(g["app"], "GetResolve"):
        return g["app"].GetResolve()
    try:
        import DaVinciResolveScript as dvr  # noqa: N813 (Resolve's module name)
        return dvr.scriptapp("Resolve")
    except ImportError:
        return None


def bin_folder(media_pool, name=BIN_NAME):
    root = media_pool.GetRootFolder()
    for f in root.GetSubFolderList() or []:
        if f.GetName() == name:
            return f
    return media_pool.AddSubFolder(root, name) or root


def import_srt(resolve, srt_path, append=False):
    """Import the .srt into the Vaakya bin; optionally append to the current timeline. Returns a message."""
    pm = resolve.GetProjectManager()
    project = pm.GetCurrentProject() if pm else None
    if not project:
        raise VaakyaError(0, "Open a Resolve project first.")
    mp = project.GetMediaPool()
    mp.SetCurrentFolder(bin_folder(mp))
    items = mp.ImportMedia([srt_path]) or []
    if not items:
        ms = resolve.GetMediaStorage()
        items = (ms.AddItemListToMediaPool([srt_path]) if ms else None) or []
    if not items:
        raise VaakyaError(0, "Resolve did not import %s. Use File > Import > Subtitle instead." % srt_path)
    msg = 'Imported "%s" into the "%s" bin.' % (os.path.basename(srt_path), BIN_NAME)
    if append:
        tl = project.GetCurrentTimeline()
        if not tl:
            return msg + " No timeline is open, so nothing was appended."
        placed = mp.AppendToTimeline(items) or []
        if placed:
            return msg + " Appended to timeline \"%s\" (check the subtitle track lines up)." % tl.GetName()
        return msg + " Resolve did not append it; drag it from the bin onto the timeline."
    return msg + " Drag it from the bin onto your timeline (or right-click > Insert Selected Subtitles to Timeline)."


def run_headless(resolve, env=None, cfg_path=CONFIG):
    """No UI: server/key from VAAKYA_SERVER/VAAKYA_API_KEY or ~/.vaakya/resolve.json; project from VAAKYA_PROJECT_ID."""
    env = os.environ if env is None else env
    cfg = load_config(cfg_path)
    client = Client(env.get("VAAKYA_SERVER") or cfg.get("server") or "https://vaakya.app", env.get("VAAKYA_API_KEY") or cfg.get("key"))
    projects = client.list_projects()
    pid = env.get("VAAKYA_PROJECT_ID")
    if not pid:
        lines = ["Set VAAKYA_PROJECT_ID to one of:"] + ["  %s  %s (%s)" % (p["id"], p["title"], p["status"]) for p in projects]
        return "\n".join(lines)
    p = next((x for x in projects if str(x["id"]) == str(pid)), {"id": pid, "title": "Project %s" % pid})
    script = "roman" if env.get("VAAKYA_SCRIPT", "native").lower() == "roman" else "native"
    srt = client.export_captions(p["id"], script)
    n = len(parse_srt(srt))
    if not n:
        raise VaakyaError(0, "Vaakya returned no caption cues for this project.")
    path = write_srt(srt, p["title"], script, env.get("VAAKYA_OUT_DIR") or OUT_DIR)
    return "%d captions. %s" % (n, import_srt(resolve, path, append=env.get("VAAKYA_APPEND") == "1"))


def run_dialog(resolve, fusion, bmd):
    ui = fusion.UIManager
    disp = bmd.UIDispatcher(ui)
    cfg = load_config()
    win = disp.AddWindow(
        {"ID": "VaakyaWin", "WindowTitle": "Vaakya Captions", "Geometry": [200, 200, 420, 330]},
        ui.VGroup([
            ui.Label({"Text": "Vaakya address"}),
            ui.LineEdit({"ID": "Server", "Text": cfg.get("server", "https://vaakya.app")}),
            ui.Label({"Text": "API key (Vaakya > Settings > API keys)"}),
            ui.LineEdit({"ID": "Key", "Text": cfg.get("key", ""), "EchoMode": "Password"}),
            ui.CheckBox({"ID": "Remember", "Text": "Remember on this computer (~/.vaakya/resolve.json)", "Checked": bool(cfg.get("key"))}),
            ui.Button({"ID": "Connect", "Text": "Connect / refresh"}),
            ui.ComboBox({"ID": "Project"}),
            ui.ComboBox({"ID": "Script"}),
            ui.CheckBox({"ID": "Append", "Text": "Also append to the current timeline (experimental)", "Checked": False}),
            ui.Button({"ID": "Import", "Text": "Import captions"}),
            ui.Label({"ID": "Status", "Text": "", "WordWrap": True}),
        ]),
    )
    items = win.GetItems()
    items["Script"].AddItems(["Native script", "Roman (Telugish/Hinglish)"])
    state = {"client": None, "projects": []}

    def say(t):
        items["Status"].Text = t

    def client():
        c = Client(items["Server"].Text, items["Key"].Text)
        save_config({"server": items["Server"].Text, "key": c.key if items["Remember"].Checked else ""})
        return c

    def on_connect(ev):
        try:
            state["client"] = client()
            state["projects"] = state["client"].list_projects()
            items["Project"].Clear()
            items["Project"].AddItems(["%s%s" % (p["title"], "" if p["status"] == "done" else " (%s)" % p["status"]) for p in state["projects"]])
            say("Pick a project, then Import captions." if state["projects"] else "No projects in this Vaakya account yet.")
        except VaakyaError as e:
            say(str(e))

    def on_import(ev):
        try:
            if not state["projects"]:
                raise VaakyaError(0, "Connect and pick a project first.")
            p = state["projects"][items["Project"].CurrentIndex]
            script = "roman" if items["Script"].CurrentIndex == 1 else "native"
            srt = (state["client"] or client()).export_captions(p["id"], script)
            n = len(parse_srt(srt))
            if not n:
                raise VaakyaError(0, "Vaakya returned no caption cues for this project.")
            say("%d captions. %s" % (n, import_srt(resolve, write_srt(srt, p["title"], script), append=items["Append"].Checked)))
        except VaakyaError as e:
            say(str(e))

    win.On.Connect.Clicked = on_connect
    win.On.Import.Clicked = on_import
    win.On.VaakyaWin.Close = lambda ev: disp.ExitLoop()
    if cfg.get("key"):
        on_connect(None)
    win.Show()
    disp.RunLoop()
    win.Hide()


def main():
    resolve = get_resolve()
    if resolve is None:
        print("Vaakya Captions: run this from DaVinci Resolve (Workspace > Scripts). Python scripting needs Resolve Studio from 21.1.")
        return 1
    g = globals()
    fusion = g.get("fusion") or (resolve.Fusion() if hasattr(resolve, "Fusion") else None)
    bmd = g.get("bmd")
    try:
        if fusion is not None and bmd is not None and getattr(fusion, "UIManager", None) is not None:
            run_dialog(resolve, fusion, bmd)
        else:
            print(run_headless(resolve))
    except VaakyaError as e:
        print("Vaakya Captions: %s" % e)
        return 1
    return 0


if __name__ == "__main__":
    _rc = main()
    if globals().get("resolve") is None and globals().get("fusion") is None:
        sys.exit(_rc)  # terminal run; inside Resolve just return
elif globals().get("resolve") is not None:
    main()  # some Resolve builds run menu scripts under another __name__
