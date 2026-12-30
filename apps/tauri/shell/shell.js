// Bundled offline shell. No framework, no network: talks only to the Rust side over Tauri IPC.
// Flow: app_info → check_online → open_web_app (navigates this window to the web app), or the
// offline tools (model download, open media, probe, on-device captions, SRT / 1080p30 export).
"use strict";

const T = window.__TAURI_INTERNALS__;
const $ = (id) => document.getElementById(id);
const invoke = (cmd, args) => T.invoke(cmd, args || {});

function listen(event, handler) {
  const id = T.transformCallback((e) => handler(e.payload));
  return invoke("plugin:event|listen", { event, target: { kind: "Any" }, handler: id });
}

const state = { media: null, model: null, result: null, info: null };

function showError(el, err) {
  el.textContent = String(err);
  el.classList.add("error");
  el.hidden = false;
}

async function boot() {
  const info = await invoke("app_info");
  state.info = info;
  document.title = info.product_name;
  document.querySelectorAll("[data-product-name]").forEach((n) => (n.textContent = info.product_name));
  await connect();
}

async function connect() {
  $("status").textContent = "Connecting…";
  $("retry").hidden = true;
  let online = false;
  try { online = await invoke("check_online"); } catch (_) { online = false; }
  if (online) {
    $("status").textContent = "Opening " + state.info.product_name + "…";
    try { await invoke("open_web_app"); return; } catch (e) { $("status").textContent = String(e); }
  } else {
    $("status").textContent = "You're offline. On-device tools still work.";
  }
  $("retry").hidden = false;
}

async function showOffline() {
  $("connecting").hidden = true;
  $("offline").hidden = false;
  await renderModels();
}

async function renderModels() {
  const list = await invoke("list_models");
  const ul = $("models");
  ul.replaceChildren();
  if (!state.model) {
    const first = list.find((m) => m.downloaded);
    state.model = first ? first.id : null;
  }
  for (const m of list) {
    const li = document.createElement("li");
    const left = document.createElement("label");
    const radio = document.createElement("input");
    radio.type = "radio"; radio.name = "model"; radio.value = m.id;
    radio.disabled = !m.downloaded; radio.checked = state.model === m.id;
    radio.addEventListener("change", () => { state.model = m.id; updateButtons(); });
    left.append(radio, document.createTextNode(m.label));
    const meta = document.createElement("span");
    meta.className = "meta"; meta.textContent = m.note;
    const right = document.createElement("span");
    right.className = "row";
    if (m.downloaded) {
      const del = document.createElement("button");
      del.className = "ghost"; del.type = "button"; del.textContent = "Remove";
      del.addEventListener("click", async () => {
        await invoke("delete_model", { id: m.id });
        if (state.model === m.id) state.model = null;
        renderModels();
      });
      right.append(del);
    } else {
      const bar = document.createElement("progress");
      bar.max = m.bytes; bar.value = 0; bar.hidden = true; bar.id = "p-" + m.id;
      const get = document.createElement("button");
      get.type = "button"; get.textContent = "Download";
      get.addEventListener("click", async () => {
        get.disabled = true; bar.hidden = false;
        try { await invoke("download_model", { id: m.id }); state.model = m.id; }
        catch (e) { meta.textContent = String(e); meta.classList.add("error"); }
        renderModels();
      });
      right.append(bar, get);
    }
    li.append(left, meta, right);
    ul.append(li);
  }
  updateButtons();
}

function updateButtons() {
  $("transcribe").disabled = !(state.media && state.model);
  $("save-srt").disabled = !state.result;
  $("export-video").disabled = !(state.media && state.result);
}

async function pick() {
  const path = await invoke("pick_media");
  if (!path) return;
  state.media = path; state.result = null;
  $("picked").textContent = path.split(/[\\/]/).pop();
  const out = $("probe");
  out.classList.remove("error");
  try {
    const info = await invoke("probe_media", { path });
    out.textContent = `${info.duration.toFixed(1)} s · ${info.width}×${info.height} · ${info.fps.toFixed(2)} fps · ` +
      `${info.video_codec || "no video"} / ${info.audio_codec || "no audio"}` +
      (info.warnings.length ? "\n" + info.warnings.join("\n") : "");
    out.hidden = false;
  } catch (e) { showError(out, e); }
  updateButtons();
}

async function transcribe() {
  const out = $("captions");
  out.classList.remove("error");
  out.hidden = false; out.textContent = "Listening… (runs on this device)";
  $("transcribe").disabled = true;
  try {
    const opts = { model: state.model, language: $("lang").value || null, roman: $("roman").checked };
    state.result = await invoke("transcribe_local", { path: state.media, opts });
    out.textContent = state.result.srt || "(no speech found)";
  } catch (e) { showError(out, e); }
  updateButtons();
}

async function saveSrt() {
  const path = await invoke("pick_export_path", { suggestedName: "captions.srt", extension: "srt" });
  if (!path) return;
  try { await invoke("save_text", { path, contents: state.result.srt }); $("export-status").textContent = "Saved " + path; }
  catch (e) { showError($("export-status"), e); }
}

async function exportVideo() {
  const path = await invoke("pick_export_path", { suggestedName: "captioned.mp4", extension: "mp4" });
  if (!path) return;
  const st = $("export-status");
  st.classList.remove("error");
  st.textContent = "Rendering on this device…";
  try {
    const request = {
      input: state.media, output_path: path, words: state.result.transcript.words,
      aspect: "original", resolution: 1080, fps: 30, output: { kind: "mp4" },
    };
    const r = await invoke("export_local", { request, entitlementToken: null });
    st.textContent = `Done: ${r.report.width}×${r.report.height} @ ${r.report.fps} fps, ` +
      `${r.report.duration.toFixed(1)} s in ${r.report.render_secs.toFixed(1)} s` +
      (r.report.clamped.length ? " · " + r.report.clamped.join("; ") : "");
  } catch (e) { showError(st, e); }
}

listen("model-progress", (p) => {
  const bar = document.getElementById("p-" + p.id);
  if (bar) bar.value = p.received;
});

$("retry").addEventListener("click", connect);
$("stay-offline").addEventListener("click", showOffline);
$("go-online").addEventListener("click", () => { $("offline").hidden = true; $("connecting").hidden = false; connect(); });
$("pick").addEventListener("click", pick);
$("transcribe").addEventListener("click", transcribe);
$("save-srt").addEventListener("click", saveSrt);
$("export-video").addEventListener("click", exportVideo);

boot().catch((e) => { $("status").textContent = String(e); $("retry").hidden = false; });
