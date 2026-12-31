# Vaakya editor plugins

Bring Vaakya captions into the editor you already use.

| App | What it does | Status |
|---|---|---|
| **Adobe Premiere Pro** (UXP panel, [`premiere/`](premiere/)) | Sign in with an API key, pick a Vaakya project, choose Native or Roman script, and the SRT lands in the project bin. One drag puts it on the sequence as a caption track. Can also send the active sequence's audio to Vaakya as a new project. | **NOT TESTED in Premiere Pro** |
| **Adobe After Effects** (ScriptUI panel, [`aftereffects/`](aftereffects/)) | Fetches a project's SRT (or loads a local .srt) and creates one text layer per caption with its in/out points, in the font, size and colour you choose. | **NOT TESTED in After Effects** |
| **DaVinci Resolve** (Workspace > Scripts, [`resolve/`](resolve/)) | Fetches a project's SRT and imports it into a "Vaakya captions" bin in the Media Pool. Appending it to the timeline is optional and off by default. | **NOT TESTED in Resolve** |

None of these has been run inside its host app. This sandbox has no Adobe apps and no Resolve. What has been tested is listed under [What is tested](#what-is-tested).

## Before you start: an API key

All three plugins sign in with a **personal API key**, the same key the Vaakya MCP server uses:

1. In Vaakya, open **Settings > API keys** and create a key, for example "Premiere". It looks like `vk_<12 hex>_<secret>` and is shown only once. Vaakya keeps only a SHA-256 hash of the secret (`web/src/collections/ApiKeys.ts`, `web/src/lib/auth/apikey.ts`).
2. Paste it into the plugin together with your Vaakya address, for example `https://vaakya.app`. Plain `http://` works only for `localhost` / `127.0.0.1`.
3. To revoke a key, delete it in Settings. The plugin then gets "The API key was refused".

**Free plan:** Free-plan keys are read-only (`deploy/plan_limits.json` `mcp_access: read`). Caption export is a `POST` (`/api/engine/projects/:id/export-captions`), so on Free a plugin can list projects but its export is refused with *"This API key is read-only on the Free plan."* This matches what the Settings page already says about Free keys. It is a pricing decision, and the plugins don't change it.

Endpoints used. They are the same ones the MCP server calls (`engine/crates/vaakya-mcp/src/tools.rs`):

| Call | Used by |
|---|---|
| `GET /api/me/summary` (check key, read plan) | Premiere |
| `GET /api/projects?depth=0&limit=50&sort=-updatedAt` | all |
| `POST /api/engine/projects/:id/export-captions` `{format:"srt", script:"native"\|"roman"}` | all |
| `POST /api/media-uploads` → `PUT …/parts/:n` or presigned `…/part-urls` → `POST …/complete`, then `POST /api/projects {title, upload}`, `POST /api/engine/projects/:id/transcribe` | Premiere "Send audio" |

## Premiere Pro (UXP)

Requires **Premiere Pro 25.6 or newer**, the first version with the UXP Premiere DOM the panel uses (`manifest.json` `host.minVersion`).

Install (developer mode, until it's packaged as a `.ccx`):
1. Install the **UXP Developer Tool** (Creative Cloud > All apps) and start Premiere Pro.
2. In UXP Developer Tool, choose **Add Plugin**, pick `apps/plugins/premiere/manifest.json`, then **Load**.
3. In Premiere: **Window > UXP Plugins > Vaakya Captions** (the menu name can differ between versions).

Use:
1. Enter your address and API key, then **Connect**. The key is stored with UXP `secureStorage` (encrypted with the OS user's credentials), never in the project.
2. Pick a project, then **Native** or **Roman** script. Only **SRT** is offered.
3. **Import captions** writes `<title> (<script>).srt` to the plugin's temp folder and calls `project.importFiles([...], true, insertionBin, false)`.
4. **One manual step:** drag the imported .srt from the bin onto the active sequence. Premiere then creates the caption track.
   *Why it's manual:* the Premiere UXP API exposes `Sequence.getCaptionTrack()` / `getCaptionTrackCount()` and `CaptionTrack` (read, rename, mute). It has no call that creates a caption track or places caption items. `SequenceEditor.createInsertProjectItemAction` / `createOverwriteItemAction` take video/audio track indexes only. I did not guess at undocumented behaviour.

**Send active sequence audio to Vaakya.** This is included because the UXP API can export a sequence: `EncoderManager.exportSequence(sequence, Constants.ExportType.IMMEDIATELY, outputFile, presetFile, exportFull)`. How it works:
- You pick an **audio-only export preset (.epr)** once, for example a Waveform Audio / WAV preset saved from Premiere's Export window. The API needs a preset file and ships no named audio preset. The choice is remembered with a persistent file token.
- The panel exports the active sequence to the plugin temp folder and waits until the file stops growing. The export promise may resolve before the file is written, which is not documented either way. It then uploads with Vaakya's resumable upload flow, creates a project named after the sequence and, if ticked, starts captions (this uses minutes). The temp audio file is then deleted.
- Unknowns: whether `IMMEDIATELY` needs Adobe Media Encoder on every system (forum reports differ), and how long a long sequence takes. Both are NOT TESTED.

Permissions (`manifest.json`): `network.domains: "all"`, because your Vaakya address is configurable. `localFileSystem: "request"`, for the preset picker. The plugin writes only to its own temp folder.

## After Effects (ExtendScript / ScriptUI)

Install:
1. Copy `apps/plugins/aftereffects/Vaakya Captions.jsx` into the **ScriptUI Panels** folder:
   - macOS: `/Applications/Adobe After Effects <version>/Scripts/ScriptUI Panels/`
   - Windows: `C:\Program Files\Adobe\Adobe After Effects <version>\Support Files\Scripts\ScriptUI Panels\`
2. Turn on **Settings/Preferences > Scripting & Expressions > Allow Scripts to Write Files and Access Network** (in older versions it's under *General*).
3. Restart After Effects, then open **Window > Vaakya Captions.jsx**. You can also run it once with **File > Scripts > Run Script File…**, which opens it as a floating window.

Use: Connect with your address and key, pick a project and a script, set the font (PostScript name, for example `ArialMT` or `NotoSansTelugu-Bold`), size, colour (`#RRGGBB`) and height, then **Create text layers**. Each cue becomes a point-text layer, centred, with `inPoint`/`outPoint` set to the cue times. You can offset everything to the current time indicator. Cues past the comp's end are skipped and counted, and everything is one undo step. **Load .srt file…** does the same from a local file, without the network.

Network: ExtendScript has no `fetch`, so the script calls **`curl`** with `system.callSystem()`. curl ships with macOS and with Windows 10 1803 and later. The key goes into a temporary curl config file, which is deleted after each call, so it never appears on the command line or in the process list. "Remember key" is **off by default**. When on, the key is stored in After Effects' preferences (`app.settings`), which are not encrypted.

## DaVinci Resolve (Python)

**Free vs Studio:**
- **Resolve 21.1 and later:** "Advanced scripting now requires DaVinci Resolve Studio" and Python moved to Studio (Blackmagic's 21.1 release notes). Free 21.1 doesn't list `.py` scripts under Workspace > Scripts, so **you need Studio**.
- **Before 21.1:** Free could run Python scripts. The 21.1 notes say Python scripting was *moved* to Studio. I haven't checked a specific older Free build.
- **External scripting** (running from a terminal) is Studio only, with *Preferences > System > General > External scripting using* set to Local.

Install: copy `apps/plugins/resolve/vaakya_captions.py` into the Resolve **Scripts** folder (`Utility` makes it available on every page), then restart Resolve:
- macOS: `~/Library/Application Support/Blackmagic Design/DaVinci Resolve/Fusion/Scripts/Utility/`
- Windows: `%APPDATA%\Blackmagic Design\DaVinci Resolve\Support\Fusion\Scripts\Utility\`
- Linux: `~/.local/share/DaVinciResolve/Fusion/Scripts/Utility/`

Python 3.6+ (64-bit) must be installed, per the Resolve README.

Use: **Workspace > Scripts > vaakya_captions** opens a small dialog (Fusion `UIManager`): address, key, "Remember" (saves to `~/.vaakya/resolve.json` with mode 600), project, script, and **Import captions**.
- The SRT is saved to `~/Vaakya Captions/<title> (<script>).srt`, a stable path, since the Media Pool references the file.
- It is imported into a **"Vaakya captions"** bin with `MediaPool.ImportMedia([path])`, falling back to `MediaStorage.AddItemListToMediaPool([path])` (both are in the README).
- **"Also append to the current timeline (experimental)"** is off by default. It calls `MediaPool.AppendToTimeline([item])`. Resolve has no documented subtitle-import call: `Timeline.ImportIntoTimeline` is documented for AAF files only. Community reports say appending an imported .srt fills a subtitle track on some builds, places nothing or ignores the record frame on others, and that the clipInfo form has aborted Resolve 21.1.x. The safe default is to drag the .srt from the bin onto the timeline, or right-click > *Insert Selected Subtitles to Timeline Using Timecode*.
- Without the UIManager (headless/terminal), the script reads `VAAKYA_SERVER` and `VAAKYA_API_KEY` (or `~/.vaakya/resolve.json`). It lists projects until `VAAKYA_PROJECT_ID` is set, and also reads `VAAKYA_SCRIPT=roman` and `VAAKYA_APPEND=1`.

## What is tested

All tests run here and in GitHub CI (`.github/workflows/ci.yml`, job `plugins`). None of them uses a real Adobe app, Resolve, or a real Vaakya server.

```
node --test 'apps/plugins/shared/test/*.test.js' 'apps/plugins/aftereffects/test/*.test.js' 'apps/plugins/premiere/test/*.test.js'
python3 -m unittest discover -s apps/plugins/resolve -p 'test_*.py'
```

| Test | What it covers |
|---|---|
| `shared/test/shared.test.js` | SRT parser on the engine's own SRT layout (`engine/crates/vaakya-core/src/export.rs`, Telugu/Hindi text) and on messy files (BOM, CRLF, `.` millis, cue settings, missing index, junk, end ≤ start); timestamps; colour; address/key checks; the ES3 JSON fallback; that the shared file stays ES3-safe for ExtendScript |
| `shared/test/api.test.js` | API client with a mock `fetch`: Bearer header, project list mapping, export body, Free-plan 403 with `upgrade`, network errors, multipart upload (server parts and presigned R2 parts, where the key is not sent to storage), transcription refusal |
| `shared/test/copies.test.js` | The copies in `premiere/lib/` and the block inlined in the `.jsx` are identical to `shared/` (`scripts/sync-shared.sh` regenerates them) |
| `aftereffects/test/ae-host-mock.test.js` | Runs the real `.jsx` in Node on a **mock** AE/ScriptUI host, with **real curl** against a mock Vaakya server: connect, key never on the command line, temp files removed, one layer per cue with in/out points/font/size/colour/position, comp-end clamp, playhead offset, errors, the no-`JSON` (ES3) path |
| `premiere/test/premiere-host-mock.test.js` | Runs the real `index.js` on a **mock** `premierepro`/`uxp` host: secure key storage, reconnect, SRT written and `importFiles` arguments, error display, preset → `exportSequence` → upload → project → transcribe |
| `resolve/test_vaakya_captions.py` | Python SRT parser (same fixtures as the JS one), client against a local mock HTTP server, config file mode 600, Resolve glue on **mock** Resolve objects (bin reuse, ImportMedia → MediaStorage fallback, optional append), headless run end to end |

**NOT TESTED:** any plugin inside Premiere Pro, After Effects or DaVinci Resolve; whether a dragged .srt becomes a caption track as expected in your Premiere version; `exportSequence` with an audio preset; AE text-layer look with Indic fonts; Resolve `ImportMedia` / `AppendToTimeline` with a `.srt`; Windows paths and curl on Windows; a real Vaakya server (the mock mirrors the routes in `web/src/lib/app/*.ts`).

## Sources (API names checked against these, 31 Dec 2026)

- Premiere UXP: [Project](https://developer.adobe.com/premiere-pro/uxp/ppro-reference/classes/project) (`getActiveProject`, `importFiles`, `getInsertionBin`, `getActiveSequence`), [Sequence](https://developer.adobe.com/premiere-pro/uxp/ppro-reference/classes/sequence) (`getCaptionTrack`, `getCaptionTrackCount`), [CaptionTrack](https://developer.adobe.com/premiere-pro/uxp/ppro-reference/classes/captiontrack), [SequenceEditor](https://developer.adobe.com/premiere-pro/uxp/ppro-reference/classes/sequenceeditor), [EncoderManager](https://developer.adobe.com/premiere-pro/uxp/ppro-reference/classes/encodermanager) (`exportSequence`, `getExportFileExtension`), [Constants](https://developer.adobe.com/premiere-pro/uxp/ppro-reference/constants/) (`ExportType.IMMEDIATELY`), [Manifest v5](https://developer.adobe.com/premiere-pro/uxp/plugins/concepts/manifest), [Filesystem recipe](https://developer.adobe.com/premiere-pro/uxp/resources/recipes/filesystem-operations), [secureStorage](https://developer.adobe.com/premiere-pro/uxp/uxp-api/reference-js/modules/uxp/key-value-storage/secure-storage), [FileSystemProvider](https://developer.adobe.com/premiere-pro/uxp/uxp-api/reference-js/modules/uxp/persistent-file-storage/file-system-provider).
- After Effects (the community-maintained Adobe scripting guide, [docsforadobe](https://ae-scripting.docsforadobe.dev/)): [LayerCollection.addText](https://ae-scripting.docsforadobe.dev/layer/layercollection/), [TextDocument](https://ae-scripting.docsforadobe.dev/text/textdocument/), [Layer inPoint/outPoint/startTime](https://ae-scripting.docsforadobe.dev/layer/layer/), [System.callSystem](https://ae-scripting.docsforadobe.dev/general/system/), [Overview: ScriptUI Panels folder, "Allow Scripts to Write Files and Access Network"](https://ae-scripting.docsforadobe.dev/introduction/overview/), [app.beginUndoGroup](https://ae-scripting.docsforadobe.dev/general/application/).
- DaVinci Resolve: the scripting README that ships with Resolve (`Developer/Scripting/README.txt`; I read a copy marked "Last Updated: 24 Jul 2026", mirrored at [jsdelivr](https://cdn.jsdelivr.net/npm/davinci-resolve-mcp@4.19.0/docs/reference/resolve_scripting_api.txt) because Blackmagic doesn't host it online). Blackmagic's [Resolve Studio 21.1 release notes](https://forum.blackmagicdesign.com/viewtopic.php?f=21&t=239823) for the Studio-only scripting change. Community reports on `.srt` + `AppendToTimeline` behaviour, not official: [davinci-resolve-mcp api-limitations](https://github.com/samuelgursky/davinci-resolve-mcp/blob/main/docs/reference/api-limitations.md), [davinciresolveclub.com Free vs Studio table](https://davinciresolveclub.com/davinci-resolve-scripting-api).

## Layout

```
apps/plugins/
  shared/vaakya-shared.js   SRT parser + helpers (ES3; canonical copy)
  shared/vaakya-api.js      API client (Premiere; Node tests)
  shared/test/              node tests, fixtures, mock Vaakya server
  scripts/sync-shared.sh    copies shared/ into premiere/lib and the .jsx
  premiere/                 manifest.json, index.html, index.js, lib/ (copies), test/
  aftereffects/             Vaakya Captions.jsx (shared helpers inlined), test/
  resolve/                  vaakya_captions.py, test_vaakya_captions.py
```
