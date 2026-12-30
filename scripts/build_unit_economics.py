#!/usr/bin/env python3
"""OFFLINE tooling (not shipped). Builds:
  reports/unit_economics.xlsx  (live formulas: Inputs -> CostPerMinute -> Plans -> StorageScenarios -> BreakEven)
  reports/unit_economics.csv   (the same model evaluated in Python; one row per plan x channel)
  reports/data/unit_economics_cost_per_min.csv
  deploy/plan_limits.json      (machine-readable plan limits for web/engine/apps)

Model (user requirements R1/R2 2026-12-23 03:49, R12 23:19, R14 23:28):
  * plain plans, ONE minute pool shared by captions + Auto Trim + cloud export (no credits);
  * per-plan cloud storage quota + retention; multi-GB uploads go straight to R2 (presigned multipart);
  * cloud export (server render) capped per plan at 1080p30; 4K/60 renders on the user's device;
  * BYOK / local models (R14): jobs on the user's own key or local model do NOT use pool minutes;
    we still pay alignment fallback + platform + storage + render, so BYOK has a fair-use cap;
  * every paid plan profitable at WORST-CASE usage on every channel (web Razorpay, Play 15%,
    Apple 15% / 30%), including a lapsed subscriber's storage grace period.
Every input has a source URL, is MEASURED here, or is marked ESTIMATE/POLICY.

Usage: build_unit_economics.py [cpu_turbo_rtf] [cpu_small_rtf] [cpu_base_rtf]   (long-form RTF, x realtime)"""
import csv, json, math, pathlib, sys
from openpyxl import Workbook
from openpyxl.styles import Font, PatternFill
from openpyxl.utils import get_column_letter

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "reports"
A = [float(x) for x in sys.argv[1:]]
RTF_TURBO, RTF_SMALL, RTF_BASE = (A + [0.42, 2.54, 10.54][len(A):])[:3]

R2 = "https://developers.cloudflare.com/r2/pricing/ (updated 15 Dec 2026)"
INPUTS = [
 ("usd_inr", 92.79, "INR per USD", "market close 22 Dec 2026, The Hindu: https://www.thehindu.com/business/Industry/rupee-logs-fifth-straight-session-of-loss-slips-39-paise-to-9279-as-brent-spikes-firm-dollar-weighs/article71844646.ece"),
 ("eur_usd", round(99.2 / 92.79, 4), "USD per EUR", "derived from EUR/INR 99.20 & USD/INR (exchangerates.org.uk 23 Dec 2026)"),
 ("gst", 0.18, "fraction", "SaaS SAC 998319 = 18%: https://www.gstcouncil.gov.in/sites/default/files/2024-02/sectoral-faq-it-ite.pdf"),
 ("rzp_fee", 0.02, "fraction of gross", "Razorpay standard 2% (+18% GST on the fee): https://razorpay.com/pricing/"),
 ("rzp_recurring_extra", 0.009, "fraction of gross", "Razorpay Subscriptions recurring card 0.9%: https://razorpay.com/pricing/ (ESTIMATE that it stacks on 2%)"),
 ("apple_sbp", 0.15, "fraction of net-of-tax price", "Apple Small Business Program 15%: https://developer.apple.com/app-store/small-business-program/"),
 ("apple_std", 0.30, "fraction of net-of-tax price", "Apple standard 30% (15% on subscription renewals after year 1): https://developer.apple.com/app-store/subscriptions/"),
 ("play_std", 0.15, "fraction of net-of-tax price", "Google Play: 15% first $1M (enrolled) and 15% on auto-renewing subscriptions: https://support.google.com/googleplay/android-developer/answer/112622"),
 ("gpu_a5000_hr", 0.27, "USD/hr", "RunPod RTX A5000 pod (page updated 15 Dec 2026): https://www.runpod.io/pricing"),
 ("gpu_turbo_rtf", 50, "x realtime", "ESTIMATE (not measured, no GPU here): faster-whisper batched ~49x on RTX 3070 Ti (https://github.com/SYSTRAN/faster-whisper#benchmark)"),
 ("gpu_util_avg", 0.30, "fraction", "ESTIMATE: average GPU busy share"),
 ("gpu_util_worst", 0.10, "fraction", "ESTIMATE worst case: GPU mostly idle (cost per minute x3)"),
 ("cpu_2vcpu_month_eur", 36.99, "EUR/month", "Hetzner dedicated-vCPU cloud 'from' price: https://www.hetzner.com/cloud/"),
 ("cpu_turbo_rtf_2vcpu", RTF_TURBO, "x realtime", "MEASURED here: whisper.cpp large-v3-turbo q5_0, 2 vCPU aarch64, 74.8 s LibriVox clip (reports/ASR_QUALITY.md)"),
 ("cpu_small_rtf_2vcpu", RTF_SMALL, "x realtime", "MEASURED here: small q5_1, same clip"),
 ("cpu_base_rtf_2vcpu", RTF_BASE, "x realtime", "MEASURED here: base, same clip"),
 ("cpu_indic_ctc_rtf_2vcpu", 20.25, "x realtime", "MEASURED here: IndicConformer-600M int8 CTC (ONNX, Rust), FLEURS 349 s, 2 vCPU shared (reports/data/asr_indic_indic-ctc.json)"),
 ("cpu_indic_rnnt_rtf_2vcpu", 10.50, "x realtime", "MEASURED here: IndicConformer RNNT, same set (reports/data/asr_indic_indic-rnnt.json)"),
 ("cpu_util", 0.5, "fraction", "ESTIMATE"),
 ("groq_turbo_hr", 0.04, "USD/audio hr", "Groq whisper-large-v3-turbo $0.04/h: https://console.groq.com/docs/speech-to-text"),
 ("sarvam_stt_min_inr", 0.49, "INR/min", "Sarvam STT batch PAYG (excl. GST): https://www.sarvam.ai/api-pricing"),
 ("scribe_hr", 0.20, "USD/audio hr", "ElevenLabs Scribe v2/v3 batch: https://elevenlabs.io/pricing/api"),
 ("dg_nova3_multi_min", 0.0058, "USD/min", "Deepgram Nova-3 Multilingual PAYG (promo): https://deepgram.com/pricing"),
 ("chirp3_min", 0.016, "USD/min", "Google STT V2 standard (Chirp 3): https://cloud.google.com/speech-to-text/pricing"),
 ("aai_u2_hr", 0.15, "USD/audio hr", "AssemblyAI Universal-2: https://www.assemblyai.com/pricing"),
 ("api_fallback_cap", 0.10, "fraction of minutes", "POLICY: router caps paid-API fallback at 10% of a plan's pool minutes; worst case assumes the cap is hit with Sarvam"),
 ("llm_in_1m", 0.10, "USD/1M tok", "OpenAI gpt-6-luna input: https://platform.openai.com/docs/pricing"),
 ("llm_out_1m", 0.50, "USD/1M tok", "OpenAI gpt-6-luna output: https://platform.openai.com/docs/pricing"),
 ("llm_tok_in_per_min", 600, "tokens/audio min", "ESTIMATE"),
 ("llm_tok_out_per_min", 400, "tokens/audio min", "ESTIMATE"),
 ("render_rtf_1080_mt_2vcpu", 0.268, "x realtime", "MEASURED here 2026-12-23 23:2x: multi-track 1080p30 composite (2 video lanes + PiP + colour + caption box/text + music ducking/mix) -> x264 veryfast CRF21 + AAC, 2 vCPU aarch64 UNDER CONTENTION (load avg 9.95): pessimistic (research/render_bench/results.jsonl)"),
 ("render_util", 0.5, "fraction", "ESTIMATE render-box busy share"),
 ("render_4k_factor", 4.0, "x", "ESTIMATE pixel-count scaling (4K bench OOM-killed on shared box; NOT measured)"),
 ("nvenc_ampere_p5_1080_fps", 266, "fps per NVENC", "NVIDIA NVENC App Note 13.1, Ampere P5 VBR HQ 1080p H.264 (reference only; GPU render not used in the base case): https://docs.nvidia.com/video-technologies/video-codec-sdk/13.1/nvenc-application-note/index.html"),
 ("r2_gb_month", 0.0185, "USD/GB-month", "R2 Standard for subscriptions from 1 Jan 2027 (older PAYG subs keep $0.015 until 15 Mar 2027); egress free: " + R2),
 ("r2_ia_gb_month", 0.01, "USD/GB-month", "R2 Infrequent Access (30-day minimum, $0.01/GB retrieval) - NOT used for user media (retrieval makes downloads cost money): " + R2),
 ("r2_classA_1m", 4.50, "USD/million", "R2 Class A (PutObject, UploadPart, CreateMultipartUpload, CompleteMultipartUpload): " + R2),
 ("r2_classB_1m", 0.36, "USD/million", "R2 Class B (GetObject, HeadObject): " + R2),
 ("r2_classA_per_gb", 18, "ops per GB uploaded", "64 MiB multipart parts = 16 UploadPart + Create + Complete (R2 max 10,000 parts, 5 GiB/part: https://developers.cloudflare.com/r2/platform/limits/)"),
 ("r2_classB_per_gb_month", 5000, "ops per GB-month", "ESTIMATE: editor range reads / thumbnails / exports re-reading media"),
 ("audio_gb_per_min", 0.00192, "GB/min", "16 kHz 16-bit mono PCM = 1.92 MB/min (only audio is uploaded for ASR)"),
 ("transient_days", 1, "days", "POLICY: ASR audio + intermediates deleted after the job (24 h backstop)"),
 ("egress_usd_gb", 0.0, "USD/GB", "R2 + Workers: no egress/bandwidth charges: https://developers.cloudflare.com/workers/platform/pricing/"),
 ("platform_usd_paid_month", 0.05, "USD/paying user/month", "ESTIMATE worst: 100k Worker requests ($0.30/M) + 1M CPU-ms ($0.02/M) + D1 within included 25B reads/50M writes: https://developers.cloudflare.com/workers/platform/pricing/"),
 ("platform_usd_free_month", 0.01, "USD/free user/month", "ESTIMATE (rate-limited free tier)"),
 ("byok_align_rtf", 20.25, "x realtime", "ESTIMATE: server forced-alignment fallback costs ~ one IndicConformer CTC pass (measured 20.25x on 2 vCPU)"),
 ("byok_align_util_worst", 0.10, "fraction", "ESTIMATE worst"),
 ("byok_platform_usd_per_min", 0.00002, "USD/BYOK audio min", "ESTIMATE: Worker requests + transient audio object (2 Class A) per minute"),
 ("share_llm_polish_avg", 0.3, "fraction of minutes", "ESTIMATE (optional Roman polish, off by default)"),
 ("support_inr_sub", 10, "INR/paying sub/month", "ESTIMATE ~1 ticket per 20 subs/month at ~INR 200"),
 ("support_inr_pass", 3, "INR/pass, top-up or add-on sale", "ESTIMATE"),
 ("support_inr_free", 0.5, "INR/free user/month", "ESTIMATE"),
]
V = {k: v for k, v, _, _ in INPUTS}
wb = Workbook(); inp = wb.active; inp.title = "Inputs"
bold = Font(bold=True); est = PatternFill("solid", fgColor="FFF2CC")
inp.append(["key", "value", "unit", "source / note"]); [setattr(c, "font", bold) for c in inp[1]]
row = {}
for i, (k, v, u, s) in enumerate(INPUTS, start=2):
    inp.append([k, v, u, s]); row[k] = f"Inputs!$B${i}"
    if "ESTIMATE" in s or "POLICY" in s or "CONTENTION" in s: inp.cell(i, 2).fill = est
for c, w in zip("ABCD", (30, 12, 28, 140)): inp.column_dimensions[c].width = w
R = lambda k: row[k]
X = V["usd_inr"]

cpu_hr = V["cpu_2vcpu_month_eur"] * V["eur_usd"] / 730          # USD per 2-vCPU box hour
CPUHR = f"({R('cpu_2vcpu_month_eur')}*{R('eur_usd')}/730)"
storage_gb_month = V["r2_gb_month"] + V["r2_classA_per_gb"] * V["r2_classA_1m"] / 1e6 + V["r2_classB_per_gb_month"] * V["r2_classB_1m"] / 1e6
transient = V["audio_gb_per_min"] * V["r2_gb_month"] * V["transient_days"] / 30 + 2 * V["r2_classA_1m"] / 1e6
CPM = [  # name, formula (USD/min), python USD/min, note
 ("ASR GPU self-host (A5000, avg util)", f"={R('gpu_a5000_hr')}/(60*{R('gpu_turbo_rtf')}*{R('gpu_util_avg')})", V["gpu_a5000_hr"] / (60 * V["gpu_turbo_rtf"] * V["gpu_util_avg"]), "estimate"),
 ("ASR GPU self-host (A5000, worst util)", f"={R('gpu_a5000_hr')}/(60*{R('gpu_turbo_rtf')}*{R('gpu_util_worst')})", V["gpu_a5000_hr"] / (60 * V["gpu_turbo_rtf"] * V["gpu_util_worst"]), "estimate"),
 ("ASR CPU IndicConformer RNNT (2 vCPU, 10% util)", f"={CPUHR}/(60*{R('cpu_indic_rnnt_rtf_2vcpu')}*{R('gpu_util_worst')})", cpu_hr / (60 * V["cpu_indic_rnnt_rtf_2vcpu"] * V["gpu_util_worst"]), "RTF measured"),
 ("ASR CPU whisper turbo q5_0 (2 vCPU)", f"={CPUHR}/(60*{R('cpu_turbo_rtf_2vcpu')}*{R('cpu_util')})", cpu_hr / (60 * V["cpu_turbo_rtf_2vcpu"] * V["cpu_util"]), "RTF measured"),
 ("ASR CPU small q5_1 (2 vCPU)", f"={CPUHR}/(60*{R('cpu_small_rtf_2vcpu')}*{R('cpu_util')})", cpu_hr / (60 * V["cpu_small_rtf_2vcpu"] * V["cpu_util"]), "RTF measured; Indic quality too low"),
 ("ASR API Groq whisper turbo", f"={R('groq_turbo_hr')}/60", V["groq_turbo_hr"] / 60, "list"),
 ("ASR API Sarvam STT", f"={R('sarvam_stt_min_inr')}/{R('usd_inr')}", V["sarvam_stt_min_inr"] / X, "list"),
 ("ASR API ElevenLabs Scribe", f"={R('scribe_hr')}/60", V["scribe_hr"] / 60, "list"),
 ("ASR API AssemblyAI Universal-2", f"={R('aai_u2_hr')}/60", V["aai_u2_hr"] / 60, "list"),
 ("ASR API Deepgram Nova-3 multi", f"={R('dg_nova3_multi_min')}", V["dg_nova3_multi_min"], "list"),
 ("ASR API Google Chirp 3", f"={R('chirp3_min')}", V["chirp3_min"], "list"),
 ("Translit Rust rules (ours)", "=0", 0.0, "CPU microseconds"),
 ("LLM polish (gpt-6-luna)", f"={R('llm_tok_in_per_min')}*{R('llm_in_1m')}/1e6+{R('llm_tok_out_per_min')}*{R('llm_out_1m')}/1e6", V["llm_tok_in_per_min"] * V["llm_in_1m"] / 1e6 + V["llm_tok_out_per_min"] * V["llm_out_1m"] / 1e6, "token estimate"),
 ("Transient ASR audio in R2 (1 day + 2 Class A)", f"={R('audio_gb_per_min')}*{R('r2_gb_month')}*{R('transient_days')}/30+2*{R('r2_classA_1m')}/1e6", transient, "egress $0"),
 ("Cloud export 1080p30 multi-track (CPU)", f"={CPUHR}/(60*{R('render_rtf_1080_mt_2vcpu')}*{R('render_util')})", cpu_hr / (60 * V["render_rtf_1080_mt_2vcpu"] * V["render_util"]), "MEASURED (contended) / util"),
 ("Cloud export 4K30 multi-track (CPU) - not offered", "=__4K__", 0.0, "estimate; 4K renders on device"),
 ("BYOK server alignment fallback (CPU, worst util)", f"={CPUHR}/(60*{R('byok_align_rtf')}*{R('byok_align_util_worst')})", cpu_hr / (60 * V["byok_align_rtf"] * V["byok_align_util_worst"]), "estimate"),
 ("BYOK platform per minute", f"={R('byok_platform_usd_per_min')}", V["byok_platform_usd_per_min"], "estimate"),
]
idx = {n: i + 2 for i, (n, *_) in enumerate(CPM)}
k1080 = "Cloud export 1080p30 multi-track (CPU)"; k4k = "Cloud export 4K30 multi-track (CPU) - not offered"
CPM[idx[k4k] - 2] = (k4k, f"={R('render_4k_factor')}*B{idx[k1080]}", V["render_4k_factor"] * CPM[idx[k1080] - 2][2], "estimate; 4K renders on device")
val = {n: v for n, _, v, _ in CPM}
b = lambda n: f"B{idx[n]}"
cm = wb.create_sheet("CostPerMinute")
cm.append(["component", "USD per minute (formula)", "INR per minute", "note"]); [setattr(c, "font", bold) for c in cm[1]]
for i, (n, f, _, note) in enumerate(CPM, start=2):
    cm.append([n, f, f"=B{i}*{R('usd_inr')}", note])
cap = R('api_fallback_cap')
gpuw, gpua = "ASR GPU self-host (A5000, worst util)", "ASR GPU self-host (A5000, avg util)"
SC = {
 "pool_avg": ("POOL minute AVERAGE (GPU avg util + 30% LLM polish + transient audio)",
     f"={b(gpua)}+{R('share_llm_polish_avg')}*{b('LLM polish (gpt-6-luna)')}+{b('Transient ASR audio in R2 (1 day + 2 Class A)')}",
     val[gpua] + V["share_llm_polish_avg"] * val["LLM polish (gpt-6-luna)"] + transient),
 "pool_worst": ("POOL minute WORST (GPU 10% util; 10% Sarvam fallback cap; 100% LLM polish; transient audio)",
     f"=(1-{cap})*{b(gpuw)}+{cap}*{b('ASR API Sarvam STT')}+{b('LLM polish (gpt-6-luna)')}+{b('Transient ASR audio in R2 (1 day + 2 Class A)')}",
     (1 - V["api_fallback_cap"]) * val[gpuw] + V["api_fallback_cap"] * val["ASR API Sarvam STT"] + val["LLM polish (gpt-6-luna)"] + transient),
 "pool_cpu": ("POOL minute CPU-only launch (whisper turbo CPU measured + 30% polish + transient)",
     f"={b('ASR CPU whisper turbo q5_0 (2 vCPU)')}+{R('share_llm_polish_avg')}*{b('LLM polish (gpt-6-luna)')}+{b('Transient ASR audio in R2 (1 day + 2 Class A)')}",
     val["ASR CPU whisper turbo q5_0 (2 vCPU)"] + V["share_llm_polish_avg"] * val["LLM polish (gpt-6-luna)"] + transient),
 "pool_stress": ("POOL minute STRESS (not a policy case): 100% Deepgram + 100% polish",
     f"={b('ASR API Deepgram Nova-3 multi')}+{b('LLM polish (gpt-6-luna)')}+{b('Transient ASR audio in R2 (1 day + 2 Class A)')}",
     val["ASR API Deepgram Nova-3 multi"] + val["LLM polish (gpt-6-luna)"] + transient),
 "render": ("CLOUD EXPORT minute (1080p30 multi-track, CPU, measured contended)", f"={b(k1080)}", val[k1080]),
 "render4k": ("CLOUD EXPORT minute at 4K (stress only; 4K is device-only by policy)", f"={b(k4k)}", val[k4k]),
 "storage": ("STORAGE per GB-month worst (R2 Standard + 18 Class A/GB + 5,000 Class B/GB-month)",
     f"={R('r2_gb_month')}+{R('r2_classA_per_gb')}*{R('r2_classA_1m')}/1e6+{R('r2_classB_per_gb_month')}*{R('r2_classB_1m')}/1e6", storage_gb_month),
 "byok_align": ("BYOK minute needing server alignment (worst)", f"={b('BYOK server alignment fallback (CPU, worst util)')}", val["BYOK server alignment fallback (CPU, worst util)"]),
 "byok_plat": ("BYOK minute platform only (provider returned word times / on-device model)", f"={b('BYOK platform per minute')}", val["BYOK platform per minute"]),
}
SCROW = {}; r0 = len(CPM) + 3
for j, (k, (label, f, _)) in enumerate(SC.items()):
    r = r0 + j; SCROW[k] = f"CostPerMinute!$C${r}"
    cm.cell(r, 1, label).font = bold; cm.cell(r, 2, f); cm.cell(r, 3, f"=B{r}*{R('usd_inr')}")
cm.column_dimensions["A"].width = 100; cm.column_dimensions["B"].width = 18; cm.column_dimensions["C"].width = 14; cm.column_dimensions["D"].width = 34
COST = {k: v[2] * X for k, v in SC.items()}   # INR

# ---------------------------------------------------------------------------------------------------
# Plans. storage_months = months a full quota can be held at our cost (active + retention/grace).
# byok_cap = fair-use BYOK minutes/period (not pool); byok_align_cap = of which server alignment fallback.
FC = {"free": ("Free: 2 caption min lifetime, 720p watermark, 1 device", None),
      "starter": ("Feel It ₹15 / 3 min, 3 exports", 5.0), "week": ("Week Pass ₹69 / 15 min", 4.6),
      "creator": ("Editor ₹299 / 90 + 30 trim, 2 devices", 3.32), "pro": ("Editor Pro ₹469 / 240 + 90 trim, 3 devices", 1.95),
      "studio": ("Editor Max ₹969 / 600 + 220 trim, 5 devices", 1.62), "topup": ("Auto Trim top-up ₹49 / 120 trim-only", 0.41),
      "storage100": ("none (FluxoCut has no cloud storage)", None)}
GRACE_SUB, GRACE_ADDON, PASS_DAYS, PASS_RET = 7, 7, 7, 7
PLANS = [
 # id, name, kind, minutes, web, app, storage_gb, storage_months, cloud_export_min, byok_cap, byok_align_cap, platform_months
 ("free", "Free", "free", 10, 0, 0, 1, 1.0, 0, 600, 20, 1.0),
 ("starter", "Starter (7 days, once)", "pass", 20, 15, 29, 2, (PASS_DAYS + PASS_RET) / 30, 0, 300, 10, PASS_DAYS / 30),
 ("week", "Week Pass", "pass", 45, 59, 79, 10, (PASS_DAYS + PASS_RET) / 30, 20, 1200, 60, PASS_DAYS / 30),
 ("creator", "Creator /mo", "sub", 150, 249, 299, 25, 1 + GRACE_SUB / 30, 60, 3000, 120, 1.0),
 ("pro", "Pro /mo", "sub", 420, 449, 599, 50, 1 + GRACE_SUB / 30, 90, 6000, 240, 1.0),
 ("studio", "Studio /mo", "sub", 1200, 899, 1199, 100, 1 + GRACE_SUB / 30, 120, 10000, 480, 1.0),
 ("creator_y", "Creator /yr (per month)", "sub_year", 150, round(2490 / 12, 2), round(2990 / 12, 2), 25, 1 + GRACE_SUB / 30 / 12, 60, 3000, 120, 1.0),
 ("pro_y", "Pro /yr (per month)", "sub_year", 420, round(4490 / 12, 2), round(5990 / 12, 2), 50, 1 + GRACE_SUB / 30 / 12, 90, 6000, 240, 1.0),
 ("studio_y", "Studio /yr (per month)", "sub_year", 1200, round(8990 / 12, 2), round(11990 / 12, 2), 100, 1 + GRACE_SUB / 30 / 12, 120, 10000, 480, 1.0),
 ("topup", "Top-up +120 min", "topup", 120, 49, 69, 0, 0, 0, 0, 0, 0),
 ("storage100", "Storage add-on +100 GB /mo", "addon", 0, 349, 449, 100, 1 + GRACE_ADDON / 30, 0, 0, 0, 0),
]
CHANNELS = [("web (Razorpay)", "web"), ("Google Play 15%", "play_std"), ("Apple SBP 15%", "apple_sbp"), ("Apple standard 30%", "apple_std")]
AVG_USE = 0.4
hdr = ["plan", "channel", "price INR (GST incl; yearly shown per month)", "pool minutes", "storage GB", "storage months held (incl. retention/grace)",
       "cloud export min (1080p30)", "BYOK fair-use min", "BYOK server-align cap min", "platform months",
       "net of GST", "channel fee", "support", "net revenue",
       "COGS pool worst", "COGS cloud export worst", "COGS storage worst", "COGS BYOK worst", "COGS platform", "COGS TOTAL WORST", "MARGIN WORST",
       "COGS avg", "margin avg", "COGS CPU-only ASR (worst otherwise)", "margin CPU-only", "COGS stress (Deepgram pool + 4K cloud export)", "margin stress",
       "INR per pool minute", "FluxoCut comparable", "FluxoCut INR/min"]
pl = wb.create_sheet("Plans"); pl.append(hdr); [setattr(c, "font", bold) for c in pl[1]]
rows = []; i = 1
for (pid, n, kind, mins, pw, pa, sg, sm, ce, byok, byal, pm) in PLANS:
    fc, fcm = FC[pid.replace("_y", "")]
    for chl, ch in CHANNELS:
        if kind == "free" and ch != "web": continue
        i += 1
        price = pw if ch == "web" else pa
        rec = 1 if kind == "sub" else 0
        sup_key = {"free": "support_inr_free", "sub": "support_inr_sub", "sub_year": "support_inr_sub"}.get(kind, "support_inr_pass")
        plat_key = "platform_usd_free_month" if kind == "free" else "platform_usd_paid_month"
        if ch == "web":
            fee_f = f"=C{i}*({R('rzp_fee')}+{rec}*{R('rzp_recurring_extra')})*(1+{R('gst')})"
            fee = price * (V["rzp_fee"] + rec * V["rzp_recurring_extra"]) * (1 + V["gst"])
        else:
            fee_f = f"=K{i}*{R(ch)}"; fee = price / (1 + V["gst"]) * V[ch]
        mg = lambda c: f"=IF(N{i}>0,(N{i}-{c}{i})/N{i},\"n/a\")"
        byok_f = f"=I{i}*{SCROW['byok_align']}+H{i}*{SCROW['byok_plat']}"
        plat_f = f"=J{i}*{R(plat_key)}*{R('usd_inr')}"
        pl.append([n, ch if False else chl, price, mins, sg, round(sm, 4), ce, byok, byal, round(pm, 4),
                   f"=C{i}/(1+{R('gst')})", fee_f, f"={R(sup_key)}", f"=K{i}-L{i}-M{i}",
                   f"=D{i}*{SCROW['pool_worst']}", f"=G{i}*{SCROW['render']}", f"=E{i}*F{i}*{SCROW['storage']}", byok_f, plat_f,
                   f"=SUM(O{i}:S{i})", mg("T"),
                   f"={AVG_USE}*D{i}*{SCROW['pool_avg']}+0.3*G{i}*{SCROW['render']}+0.3*E{i}*F{i}*{SCROW['storage']}+0.1*R{i}+0.3*S{i}", mg("V"),
                   f"=T{i}-O{i}+D{i}*{SCROW['pool_cpu']}", mg("X"),
                   f"=T{i}-O{i}-P{i}+D{i}*{SCROW['pool_stress']}+G{i}*{SCROW['render4k']}", mg("Z"),
                   f"=IF(D{i}>0,C{i}/D{i},0)", fc, fcm])
        net = price / (1 + V["gst"]); sup = V[sup_key]; nr = net - fee - sup
        c_pool = mins * COST["pool_worst"]; c_ren = ce * COST["render"]; c_sto = sg * sm * COST["storage"]
        c_byok = byal * COST["byok_align"] + byok * COST["byok_plat"]; c_plat = pm * V[plat_key] * X
        cw = c_pool + c_ren + c_sto + c_byok + c_plat
        ca = AVG_USE * mins * COST["pool_avg"] + 0.3 * c_ren + 0.3 * c_sto + 0.1 * c_byok + 0.3 * c_plat
        cc = cw - c_pool + mins * COST["pool_cpu"]
        cs = cw - c_pool - c_ren + mins * COST["pool_stress"] + ce * COST["render4k"]
        m = lambda c: round((nr - c) / nr, 3) if nr > 0 else "n/a"
        rows.append({"plan_id": pid, "plan": n, "channel": chl, "price_inr": price, "pool_minutes": mins, "storage_gb": sg,
                     "storage_months_held": round(sm, 3), "cloud_export_min": ce, "byok_fair_use_min": byok, "byok_server_align_cap_min": byal,
                     "net_of_gst": round(net, 2), "channel_fee": round(fee, 2), "support": sup, "net_revenue": round(nr, 2),
                     "cogs_pool_worst": round(c_pool, 2), "cogs_cloud_export_worst": round(c_ren, 2), "cogs_storage_worst": round(c_sto, 2),
                     "cogs_byok_worst": round(c_byok, 2), "cogs_platform": round(c_plat, 2), "cogs_total_worst": round(cw, 2), "margin_worst": m(cw),
                     "cogs_avg": round(ca, 2), "margin_avg": m(ca), "cogs_cpu_only": round(cc, 2), "margin_cpu_only": m(cc),
                     "cogs_stress": round(cs, 2), "margin_stress": m(cs), "inr_per_pool_min": round(price / mins, 3) if mins else "",
                     "fluxocut_comparable": fc, "fluxocut_inr_per_min": fcm or ""})
for col in range(1, len(hdr) + 1): pl.column_dimensions[get_column_letter(col)].width = 14
pl.column_dimensions["A"].width = 26; pl.column_dimensions["B"].width = 20; pl.column_dimensions["AC"].width = 40

# Storage scenarios: a user who keeps X GB in the cloud, cheapest plan + add-ons, worst case on each channel
ss = wb.create_sheet("StorageScenarios")
ss.append(["stored GB", "plan + add-ons", "channel", "price INR/month", "net revenue", "COGS total worst", "margin worst"]); [setattr(c, "font", bold) for c in ss[1]]
SCEN = []
byid = {(r["plan_id"], r["channel"]): r for r in rows}
for gb, base in [(50, "pro"), (100, "studio"), (125, "creator"), (200, "studio"), (225, "creator")]:
    base_gb = next(p[6] for p in PLANS if p[0] == base)
    addons = max(0, math.ceil((gb - base_gb) / 100))
    for chl, _ in CHANNELS:
        b0, a0 = byid[(base, chl)], byid[("storage100", chl)]
        price = b0["price_inr"] + addons * a0["price_inr"]; nr = b0["net_revenue"] + addons * a0["net_revenue"]
        cw = b0["cogs_total_worst"] + addons * a0["cogs_total_worst"]
        rec = {"stored_gb": gb, "bundle": f"{b0['plan']} + {addons}x Storage +100 GB", "channel": chl, "price_inr": price,
               "net_revenue": round(nr, 2), "cogs_total_worst": round(cw, 2), "margin_worst": round((nr - cw) / nr, 3)}
        SCEN.append(rec); ss.append(list(rec.values()))
ss.column_dimensions["B"].width = 44; ss.column_dimensions["C"].width = 20

# break-even (web prices, average use)
MIX = {"Creator /mo": 0.6, "Pro /mo": 0.25, "Studio /mo": 0.05, "Week Pass": 0.10}
FREE_PER_PAID = 10
web = {r["plan"]: r for r in rows if r["channel"].startswith("web")}
contrib = sum(s * (web[n]["net_revenue"] - web[n]["cogs_avg"]) for n, s in MIX.items())
free_cost = web["Free"]["cogs_avg"] + web["Free"]["support"]
contrib -= FREE_PER_PAID * free_cost
be = wb.create_sheet("BreakEven")
be.append(["assumption", "value", "note"]); [setattr(c, "font", bold) for c in be[1]]
for n, s in MIX.items(): be.append([f"mix {n}", s, "ESTIMATE share of paying users/month"])
be.append(["free users per paying user", FREE_PER_PAID, "ESTIMATE"])
be.append(["contribution per paying user/month (INR, web, avg use, incl. free subsidy)", round(contrib, 2), "computed in Python from Plans (same formulas)"])
BE = []
for fixed, label in [(25000, "lean: part-time GPU pod + render box + Workers Paid + Neon + email (ESTIMATE)"), (100000, "small team tooling + infra (ESTIMATE)"), (500000, "with 3-4 salaries (ESTIMATE)")]:
    p = math.ceil(fixed / contrib); BE.append((label, fixed, p, p * (1 + FREE_PER_PAID)))
    be.append([label, fixed, p, p * (1 + FREE_PER_PAID)])
be.column_dimensions["A"].width = 80
wb.save(OUT / "unit_economics.xlsx")
with open(OUT / "unit_economics.csv", "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=list(rows[0])); w.writeheader(); w.writerows(rows)
with open(OUT / "data" / "unit_economics_cost_per_min.csv", "w", newline="") as f:
    w = csv.writer(f); w.writerow(["component", "usd_per_min", "inr_per_min", "note"])
    for n, _, v, note in CPM: w.writerow([n, f"{v:.6f}", f"{v * X:.4f}", note])
    for k, (label, _, v) in SC.items(): w.writerow([label, f"{v:.6f}", f"{v * X:.4f}", "scenario (storage row is per GB-month)"])
    w.writerow(["contribution per paying user/month INR", "", f"{contrib:.2f}", "BreakEven"])
    for label, fixed, p, t in BE: w.writerow([f"break-even: {label}", "", f"fixed {fixed} -> {p} paying / {t} total", "BreakEven"])

# ---------------------------------------------------------------------------------------------------
# deploy/plan_limits.json - single source for web (Payload seed), engine quota checks and apps.
def margins(pid):
    return {r["channel"]: r["margin_worst"] for r in rows if r["plan_id"] == pid}
FMT_BASE = {"video": ["mp4_h264"], "captions": ["srt", "vtt", "txt"], "audio": []}
FMT_MID = {"video": ["mp4_h264", "mov_h264", "webm_vp9"], "captions": ["srt", "vtt", "ass", "txt", "json_words"], "audio": ["m4a_aac", "wav"]}
FMT_TOP = {"video": ["mp4_h264", "mp4_hevc", "mov_h264", "webm_vp9"], "captions": ["srt", "vtt", "ass", "txt", "json_words"],
           "audio": ["m4a_aac", "wav", "mp3"], "alpha": ["mov_prores4444_captions_only", "webm_vp9_alpha_captions_only"]}
LIM = {
 "free":    dict(retention_days=3,  retention_rule="media auto-deleted 3 days after upload; project data (captions/edits) kept 180 days after last open", max_upload_gb=2,  max_resolution="1080p", fps=30, watermark=False, export_formats=FMT_BASE, bitrate_presets=["standard"], mcp_access="read", devices=2, custom_fonts=1),
 "starter": dict(retention_days=7,  retention_rule="media kept for the 7-day pass + 7 days, then deleted", max_upload_gb=4,  max_resolution="1080p", fps=30, watermark=False, export_formats=FMT_MID, bitrate_presets=["standard", "high"], mcp_access="full", devices=2, custom_fonts=2),
 "week":    dict(retention_days=7,  retention_rule="media kept for the 7-day pass + 7 days, then deleted", max_upload_gb=4,  max_resolution="1080p", fps=60, watermark=False, export_formats=FMT_MID, bitrate_presets=["standard", "high"], mcp_access="full", devices=3, custom_fonts=5),
 "creator": dict(retention_days=7, retention_rule="media kept while subscribed; 7-day read/download-only grace after lapse, then deleted", max_upload_gb=10, max_resolution="1080p", fps=60, watermark=False, export_formats=FMT_MID, bitrate_presets=["standard", "high", "max"], mcp_access="full", devices=3, custom_fonts=25),
 "pro":     dict(retention_days=7, retention_rule="media kept while subscribed; 7-day read/download-only grace after lapse, then deleted", max_upload_gb=25, max_resolution="2160p", fps=60, watermark=False, export_formats=FMT_TOP, bitrate_presets=["standard", "high", "max", "custom"], mcp_access="full", devices=5, custom_fonts=60),
 "studio":  dict(retention_days=7, retention_rule="media kept while subscribed; 7-day read/download-only grace after lapse, then deleted", max_upload_gb=50, max_resolution="2160p", fps=60, watermark=False, export_formats=FMT_TOP, bitrate_presets=["standard", "high", "max", "custom"], mcp_access="full", devices=8, custom_fonts=200),
}
plans_json = []
for (pid, n, kind, mins, pw, pa, sg, sm, ce, byok, byal, pm) in PLANS:
    if pid.endswith("_y"): continue
    entry = {"id": pid, "name": n.split(" /")[0].split(" (")[0], "kind": kind,
             "price_inr": {"web": pw, "app": pa}, "minutes": mins,
             "minutes_note": "one pool for captions + Auto Trim + cloud export; never called credits",
             "storage_gb": sg, "cloud_export_min_1080p30": ce,
             "device_export": "unlimited (rendered on the user's device/browser, up to max_resolution/fps)" if kind not in ("topup", "addon") else None,
             "byok_enabled": kind not in ("topup", "addon"), "byok_consumes_pool_minutes": False,
             "byok_fair_use_min": byok, "byok_server_align_cap_min": byal,
             "byok_providers": ["groq", "openai", "gemini", "deepgram", "elevenlabs", "assemblyai", "sarvam", "ollama_local", "whisper_cpp_local"] if kind not in ("topup", "addon") else [],
             "byok_key_storage": "device keychain by default; optional server vault (AES-GCM, per-user key) for cloud jobs",
             "worst_case_margin": margins(pid)}
    if pid in LIM: entry.update(LIM[pid])
    if kind == "sub":
        y = next(p for p in PLANS if p[0] == pid + "_y")
        entry["price_inr_yearly"] = {"web": round(y[4] * 12), "app": round(y[5] * 12)}
        entry["worst_case_margin_yearly"] = margins(pid + "_y")
    if kind == "pass": entry["period_days"] = PASS_DAYS; entry["once_per_account"] = pid == "starter"
    if kind == "sub": entry["period_days"] = 30
    if kind == "topup": entry.update(never_expires=True, adds="pool minutes only (not storage, not cloud-export cap)")
    if kind == "addon": entry.update(stackable_max=4, retention_rule="on add-on lapse, media above the base quota is read/download-only for 7 days, then oldest-first deleted after 3 warnings", requires="any paid subscription")
    plans_json.append(entry)
doc = {"version": "2026-12-23", "currency": "INR", "prices_include_gst": True,
       "source": "scripts/build_unit_economics.py -> reports/COST_AND_PRICING.md",
       "global_rules": {
         "uploads": "browser/app uploads go directly to R2 with presigned S3 multipart (64 MiB parts, resumable, ListParts to resume); Workers never proxy media (zone request body limit 100 MB on Free/Pro)",
         "asr_upload": "only 16 kHz mono audio is uploaded for captioning (~1.9 MB/min); video stays on device unless the user enables cloud sync/cloud export",
         "multipart_abort_days": 1, "r2_default_multipart_expiry_days": 7,
         "quota_exceeded": "new uploads blocked with a clear message; editing/export of existing projects keeps working; device-local mode always available",
         "cloud_export_max": "1080p30; 4K and 60 fps exports render on device",
         "byok": "jobs on a user key or local model do not use pool minutes; we still meter storage, cloud export and a fair-use BYOK cap; server alignment is used only when the provider returns no word times",
         "api_fallback_cap": V["api_fallback_cap"]},
       "plans": plans_json}
(ROOT / "deploy").mkdir(exist_ok=True)
(ROOT / "deploy" / "plan_limits.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n")

print({k: round(v, 4) for k, v in COST.items()}, "contrib", round(contrib, 2), BE)
neg = [(r["plan"], r["channel"], r["margin_worst"]) for r in rows if r["margin_worst"] != "n/a" and r["margin_worst"] <= 0]
low = [(r["plan"], r["channel"], r["margin_worst"]) for r in rows if r["margin_worst"] != "n/a" and 0 < r["margin_worst"] < 0.10]
print("NON-PROFITABLE at worst:", neg or "none"); print("below 10% at worst:", low or "none")
print("min worst margin:", min((r["margin_worst"], r["plan"], r["channel"]) for r in rows if r["margin_worst"] != "n/a"))
for s in SCEN: print(s)
