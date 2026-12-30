# Native apps (Tauri 2): desktop, iOS, Android

`apps/tauri/` is one Tauri 2 app that ships to macOS, Windows, Linux, iOS and Android. It loads the
web app (default `https://vaakya.pages.dev`, configurable) and adds **on-device** commands that call
the engine crates in-process: `vaakya-core`, `vaakya-asr`, `vaakya-render`.

**Verification status (2026-12-27):** see §9. Linux `cargo check` result is recorded there.
**iOS, Android, macOS and Windows builds: NOT TESTED** (no Xcode / Android SDK / Windows host here).
No installer, store upload or IAP purchase has been run.

---

## 1. Layout

```
apps/tauri/
  package.json                    Tauri CLI scripts (npm i once; `npx tauri …`)
  shell/                          bundled offline page (frontendDist): index.html, shell.js, shell.css, icon.png
  bridge/vaakya-native.ts         copy into web/src/lib/ — typed calls to the native commands from the web app
  scripts/sync-product-name.sh    copies PRODUCT_NAME into tauri.conf.json
  src-tauri/
    Cargo.toml                    own workspace root (empty [workspace]); NOT an engine workspace member
    Cargo.lock                    seeded from engine/Cargo.lock (same versions of shared crates)
    build.rs                      per-command permissions + product-name check
    tauri.conf.json               shared config (CSP, capabilities, bundle, per-OS sections)
    tauri.ios.conf.json           merged automatically for iOS (drops the 100 MB font resource)
    tauri.android.conf.json       merged automatically for Android (same)
    tauri.ffmpeg-sidecar.conf.json  opt-in: bundle ffmpeg/ffprobe as sidecars (desktop)
    capabilities/local-shell.json  permissions for the bundled shell page
    capabilities/remote-web.json   permissions for https://vaakya.pages.dev only
    macos/Entitlements.plist
    binaries/                     put ffmpeg/ffprobe sidecars here (not committed)
    icons/                        placeholder monogram icons (regenerate: `npm run icons`)
    src/{main,lib,commands,config,entitlements,models}.rs
```

Why separate from `engine/`: the engine workspace (`engine/Cargo.toml`) lists its members explicitly
and `apps/` is outside `engine/`, and `src-tauri/Cargo.toml` declares its own `[workspace]`. So
`cargo build/test/clippy --workspace` in `engine/` never compiles WebKit/Tauri. The app uses the
engine crates as path dependencies.

## 2. Product name: one constant

The source of truth is `engine/crates/vaakya-core/src/config.rs::PRODUCT_NAME` (the web half has
`web/src/lib/product.ts`). In the app:
- window title, shell page title/heading and `app_info.product_name` read the constant at run time;
- `tauri.conf.json` `productName` (used by bundlers for `.app`/`.exe`/`.apk` names) must equal it:
  `build.rs` **fails the build** when they differ. After renaming run
  `apps/tauri/scripts/sync-product-name.sh`.
- `identifier` (`com.vaakya.app`) is a **placeholder**: change it to a reverse-DNS name you own before
  the first store upload. It can't be changed after release.

## 3. How the window works

1. The `main` window opens the bundled shell (`tauri://localhost`, or `http://tauri.localhost` on
   Windows/Android).
2. The shell calls `check_online` (a 4 s HEAD request made by Rust), then `open_web_app`, which navigates
   the window to the web URL. Offline, or if the user taps **Work offline**, the shell shows its local tools:
   download a model, open media, probe, make captions on the device, save SRT, export 1080p30.
3. The web app can call `open_offline_shell` to go back.
4. Navigation is allow-listed (`on_navigation`): the shell, the web app's exact origin, and
   `accounts.google.com` / `appleid.apple.com` for sign-in. Every other URL is refused in this window.

**Web URL override** (first match wins): env `VAAKYA_WEB_URL` at run time (desktop) →
`<app config dir>/settings.json` `{"web_url": "…"}` → env `VAAKYA_WEB_URL` at build time → default.
Only `https://…` or `http://localhost|127.0.0.1` is accepted; anything else is ignored with a log line.
A non-default origin gets the same narrow remote capability, added at run time (`dynamic-acl`).

## 4. Commands (IPC)

| command | what it does | engine call |
|---|---|---|
| `app_info` | name, version, OS/arch, web URL, compiled features | `vaakya_core::config::PRODUCT_NAME` |
| `device_caps` | ffmpeg/ffprobe present, fonts, CPU count, what's possible, Free export limits, downloaded models | — |
| `check_online` / `open_web_app` / `open_offline_shell` | connectivity + navigation (shell only / web only) | — |
| `pick_media` | native open dialog; the chosen file joins the session allow-list | — |
| `pick_export_path` | native save dialog; the chosen path joins the write allow-list | — |
| `save_text` | write SRT/VTT/etc. to a picked save path (≤ 50 MB) | — |
| `probe_media` | codecs, display size after rotation, VFR, HDR, bit depth, decode test | `vaakya_render::media::inspect` |
| `list_models` / `download_model` / `cancel_download` / `delete_model` | whisper ggml models in `<app data>/models`; download streamed by Rust, **size + SHA-256 checked**, progress event `model-progress` | — |
| `transcribe_local` | picked file → 16 kHz PCM (ffmpeg, or plain 16 kHz WAV without ffmpeg) → whisper.cpp → words, cues, SRT, VTT; optional Roman script | `audio::decode_to_pcm`, `WhisperAsr`, `segment`, `translit::romanize`, `export::to_srt/to_vtt` |
| `transcribe_pcm` | **binary IPC**: raw f32 LE 16 kHz mono in the body, options in header `x-vaakya-opts`. The page decodes audio itself (WebAudio, see `decodeTo16kMono` in the bridge), so **no ffmpeg needed: this is the iOS/Android path** | `WhisperAsr` |
| `export_local` | burn-in / captions-only render on the device | `vaakya_render::render` |

Models (Hugging Face `ggerganov/whisper.cpp`, LFS SHA-256 read from the HF API on 2026-12-27; the local
`models/ggml-tiny.bin` hashed to the same value): `tiny` 77,691,713 B, `base` 147,951,465 B,
`small-q5_1` 190,085,487 B, `large-v3-turbo-q5_0` 574,041,195 B. On-device whisper is meant for
English, offline drafts and privacy mode. Indic stays on server ASR (ARCHITECTURE §3, ASR_QUALITY).

### Entitlements: 4K / 60 fps only on the device, only for plans that include it
`deploy/plan_limits.json` → `global_rules.cloud_export_max = "1080p30; 4K and 60 fps exports render on device"`.
Pro and Studio have `max_resolution 2160p, fps 60`. The page in the window is remote content, so
`export_local` ignores any `entitlements` field it sends. Instead:
- The server issues a short-lived token `v1.<b64url payload>.<b64url Ed25519 sig over "v1."+payload>`,
  payload `{"plan":"pro","sub":"<user id>","exp":<unix s>}`.
- The app checks it with the public key baked in at build time (`VAAKYA_ENTITLEMENT_PUBKEY`, 64 hex
  characters). It then reads that plan's `max_resolution`/`fps`/`watermark` from the **embedded**
  `plan_limits.json` (`include_str!`), so there is one source of limits.
- No token, a bad or expired token, or a build without a key all fall back to **Free (1080p30)**. The
  reason comes back in `token_note`. The renderer clamps and reports it (`report.clamped`).
- **Not implemented yet:** issuing tokens server-side. Payload needs an endpoint that signs the token
  with the private key (kept in a Workers secret) for the signed-in user's active plan, plus key rotation
  (ship two public keys). Until then every app build exports at Free limits.

### File access (least privilege)
The webview gets **no** fs, shell, http, dialog, opener, window or webview plugin permissions. Commands
that take a path only accept paths the user picked in a native dialog **this session**
(canonicalised; read and write lists are kept separate). A compromised page can't name arbitrary
files. On Android/iOS a picker can return a `content://`-style URI that isn't a file path. Those are
refused with a clear message for now. Use `transcribe_pcm` with the page's own `<input type=file>`.

## 5. Security config

- **Capabilities.** `local-shell` and `remote-web` grant only `core:event:allow-listen/unlisten` plus the
  app's own per-command permissions (`allow-<command>`, generated by `build.rs`). There is no `core:default`.
  `remote-web` is `https://vaakya.pages.dev/*` only. Preview subdomains get nothing. Unit test
  `remote_permissions_match_capability_file` keeps the run-time capability in step with the file.
- **CSP** (local shell; Tauri adds hashes and nonces for its own scripts):
  `default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self';
  connect-src ipc: http://ipc.localhost; media-src 'none'; object-src 'none'; frame-src 'none';
  base-uri 'none'; form-action 'none'`. The shell has no inline script or style. The remote web app
  is covered by its own CSP from Cloudflare/Next. Add `ipc: http://ipc.localhost` to its `connect-src`
  so IPC works when the app runs in the shell.
- `freezePrototype: true`, asset protocol disabled, `withGlobalTauri: false` (the bridge uses the
  injected `__TAURI_INTERNALS__`).

## 6. Build steps

Common to all platforms:
```sh
# Rust stable ≥ 1.88 (the engine uses slice::as_chunks); Node ≥ 18
cd apps/tauri
npm install                     # installs @tauri-apps/cli v2
./scripts/sync-product-name.sh  # only after a rename
```
Optional env at build time: `VAAKYA_WEB_URL=https://…`, `VAAKYA_ENTITLEMENT_PUBKEY=<64 hex>`.
Cargo features: `local-asr` (whisper.cpp) is passed by the desktop scripts (`npm run build`); it is not a default so Android builds without the C++ toolchain. Add `--features indic-onnx` on desktop for
IndicConformer (needs `ORT_DYLIB_PATH` at run time). Engine needs at build time: `cmake`, a C/C++
toolchain and `libclang` (whisper-rs-sys bindgen; set `LIBCLANG_PATH` if it isn't found).

### 6.1 Linux (x86_64 / aarch64)
```sh
sudo apt-get install -y libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
  libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev \
  build-essential pkg-config cmake clang libclang-dev ffmpeg
cd apps/tauri
npx tauri dev                   # run against the bundled shell + web URL
npx tauri build                 # .deb, .rpm, .AppImage in src-tauri/target/release/bundle/
```
The `.deb`/`.rpm` depend on the distro `ffmpeg`. For AppImage, bundle the sidecar (§6.5).

### 6.2 macOS (Apple silicon / Intel)
```sh
xcode-select --install; brew install cmake ffmpeg
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cd apps/tauri
npx tauri build --target universal-apple-darwin      # .app + .dmg
```
whisper.cpp is built with **Metal** on Apple targets (Cargo.toml target dependency).
Signing and notarisation (Developer ID, outside the store): set `APPLE_CERTIFICATE` (base64 .p12),
`APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY="Developer ID Application: … (TEAMID)"`, and
either `APPLE_API_ISSUER` + `APPLE_API_KEY` + `APPLE_API_KEY_PATH` or `APPLE_ID` + `APPLE_PASSWORD`
(app-specific) + `APPLE_TEAM_ID`. `tauri build` then signs and notarises. Hardened runtime is on.
Mac App Store: add `com.apple.security.app-sandbox`, keep `network.client` and
`files.user-selected.read-write`, sign with "Apple Distribution", and bundle ffmpeg inside the app
(sandboxed apps can't use `/opt/homebrew`). The MAS build is NOT TESTED.

### 6.3 Windows (x64 / arm64)
Install the MSVC Build Tools ("Desktop development with C++"), CMake, LLVM (for libclang), and WebView2
(the installer bootstraps it: `webviewInstallMode: downloadBootstrapper`).
```powershell
rustup target add x86_64-pc-windows-msvc
cd apps\tauri; npm install
npx tauri build --config src-tauri/tauri.ffmpeg-sidecar.conf.json   # .msi (WiX) + -setup.exe (NSIS)
```
Signing: add `bundle.windows.certificateThumbprint` + `digestAlgorithm: "sha256"` + `timestampUrl`
(an OV/EV cert in the store), or `bundle.windows.signCommand` for Azure Trusted Signing / a cloud HSM.

### 6.4 Android (Play AAB + direct APK) — NOT TESTED
Install Android Studio with SDK Platform 34+, Platform-Tools, Build-Tools, Command-line Tools and
**NDK (Side by side)**. Set `JAVA_HOME` (Android Studio's JBR), `ANDROID_HOME`, `NDK_HOME=$ANDROID_HOME/ndk/<ver>`.
```sh
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cd apps/tauri
npx tauri android init          # generates src-tauri/gen/android (commit it)
npx tauri android dev           # device/emulator
npx tauri android build --aab   # Play: …/app/build/outputs/bundle/universalRelease/app-universal-release.aab
npx tauri android build --apk   # direct download APK
```
Signing: create an upload key (`keytool -genkey -v -keystore upload.jks -keyalg RSA -keysize 2048
-validity 10000 -alias upload`). Write `src-tauri/gen/android/keystore.properties` (`password`,
`keyAlias`, `storeFile`). Add a `signingConfigs.release` block to `gen/android/app/build.gradle.kts`
that reads it. Use Play App Signing. Keep the keystore out of git.
Known gaps:
- whisper-rs-sys cross-compiles whisper.cpp with CMake through the NDK toolchain that the Tauri CLI exports. Not tried.
- **No ffmpeg on Android:** `probe_media`, `export_local` and `transcribe_local` on non-WAV files fail with a
  clear error. Only `transcribe_pcm` (WebAudio decode in the page) works. Fixing this needs ffmpeg linked
  as a library in the engine (LGPL build), or a packaged `libffmpeg.so` plus an engine setting for the binary path.

### 6.5 iOS (App Store) — NOT TESTED
macOS with Xcode 15+, `brew install cocoapods cmake`.
```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
cd apps/tauri
export APPLE_DEVELOPMENT_TEAM=XXXXXXXXXX     # or bundle.iOS.developmentTeam
npx tauri ios init                          # generates src-tauri/gen/apple (commit it)
npx tauri ios dev                           # simulator / device
npx tauri ios build --export-method app-store-connect   # .ipa → upload with Transporter / altool
```
Signing: automatic signing in Xcode with the team. For CI, `IOS_CERTIFICATE` (base64 .p12),
`IOS_CERTIFICATE_PASSWORD` and `IOS_MOBILE_PROVISION` (base64), per the Tauri iOS signing guide.
Known gaps: iOS doesn't allow spawning processes, so everything that goes through the ffmpeg CLI
(probe, file decode, export) returns a clear error on iOS. `transcribe_pcm` and 16 kHz WAV files work.
whisper.cpp Metal on iOS: not tried. Large-v3-turbo has crashed on older iPhone GPUs (ARCHITECTURE §3).
Gate it by device.

### 6.6 ffmpeg sidecar (desktop)
The engine runs `ffmpeg`/`ffprobe` by name. At startup the app puts `VAAKYA_FFMPEG_DIR` and then the
executable's own folder ahead of `PATH`, so bundled sidecars are found first. Put
`ffmpeg-<target-triple>[.exe]` and `ffprobe-<target-triple>[.exe]` in `src-tauri/binaries/` and build
with `--config src-tauri/tauri.ffmpeg-sidecar.conf.json`. Use an **LGPL** ffmpeg build (risk #6 in
STAGE_A_SUMMARY). Fonts (`fonts/`, about 100 MB) are bundled as resources on desktop, and
`VAAKYA_FONTS_DIR` points at them.

## 7. Store and billing notes

App prices come from `deploy/plan_limits.json` (`price_inr.app`, GST included). They're higher than web
prices to cover store fees (COST_AND_PRICING §5):

| plan | app ₹/month | app ₹/year | web ₹/month |
|---|---|---|---|
| Starter (7-day pass, once per account) | 29 | — | 15 |
| Week Pass | 79 | — | 59 |
| Creator | 299 | 2,990 | 249 |
| **Pro** | **599** | **5,990** | 449 |
| **Studio** | **1,199** | **11,990** | 899 |
| Top-up +120 min (never expires) | 69 | — | 49 |
| Storage +100 GB | 449 | — | 349 |

**iOS (App Store Review Guidelines 3.1.1 / 3.1.3(b)).** Plans and minutes are digital goods used in the
app, so inside the iOS app they **must be sold with In-App Purchase**. Pro and Studio are auto-renewable
subscriptions in one subscription group (Pro ₹599, Studio ₹1,199; yearly ₹5,990 / ₹11,990). Top-up is a
consumable (₹69). Starter and Week are non-renewing subscriptions. A plan bought on the web may be
honoured in the app (3.1.3(b), multiplatform) **only if it is also offered as IAP**. The iOS app must not
link to or mention web checkout prices. ARCHITECTURE §3 notes that Apple has no alternative billing in
India. Fees: 15% with the Small Business Program or for a subscription after its first year, 30%
otherwise. Margins at worst case are still positive (Pro 24%, Studio 24% at 30%). Check in App Store
Connect that ₹599 / ₹1,199 / ₹5,990 / ₹11,990 / ₹69 are available India price points, then set them
as the India base prices. Not checked here.
Implementation (not in this commit): a Swift StoreKit 2 Tauri plugin (purchase, restore, current
entitlements). Payload verifies through the App Store Server API and receives App Store Server
Notifications V2, then writes to the same `subscriptions` + minutes ledger as Razorpay. The app gets
its export token (§4) from Payload, never from StoreKit directly.

**Android (Google Play Payments policy).** Through Play, digital subscriptions use **Play Billing**
(Billing Library 7+). India allows **user choice billing**, an alternative biller shown next to Play
Billing with the service fee 4 points lower. Subscriptions are 15%. Products: `pro_monthly` ₹599,
`studio_monthly` ₹1,199, yearly ₹5,990 / ₹11,990, Top-up consumable ₹69. Server: Play Developer API
`purchases.subscriptionsv2` + Real-time Developer Notifications (Pub/Sub) into Payload. A **direct APK**
outside Play can use Razorpay web checkout at web prices. The APK should be a separate build flavour so
the Play build never shows Razorpay.
Implementation (not in this commit): a Kotlin Play Billing Tauri plugin.

**Desktop.** Web checkout (Razorpay/Stripe) at web prices. The Mac App Store, if used, follows the iOS rules.

**Store listing must-haves:** privacy policy URL and data-safety / privacy nutrition labels (DPDP + GDPR;
media stays on the device unless the user turns on cloud sync. Captioning uploads 16 kHz audio). In-app
account deletion is required by both stores (Apple 5.1.1(v)). Sign in with Apple is required on iOS if
Google sign-in is offered (4.8).

## 8. Web app integration

Copy `apps/tauri/bridge/vaakya-native.ts` to `web/src/lib/`. Use `native.available()` to show on-device
options: "Export 4K on this device", "Captions offline", "Download speech model". Send the server-signed
plan token with `native.exportVideo(request, token)`. Use `native.transcribePcm(await decodeTo16kMono(file))`
on phones.

## 9. Verification log (Linux aarch64 sandbox)

See the section appended below by the build run. Exact commands and outputs are in `logs/tauri_check*.log`.
