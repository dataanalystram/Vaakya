//! Build script:
//! 1. Generates one permission per app command (`allow-<command>`) so capabilities can grant them
//!    individually (least privilege) — see `capabilities/*.json`.
//! 2. Enforces the single product-name constant: `vaakya-core/src/config.rs::PRODUCT_NAME` is the
//!    source of truth; `tauri.conf.json` `productName` (used by bundlers for the .app/.exe/.apk name)
//!    must equal it. Run `apps/tauri/scripts/sync-product-name.sh` after renaming.

/// Every command the app exposes. Keep in sync with `generate_handler!` in src/lib.rs.
const COMMANDS: &[&str] = &[
    "app_info",
    "device_caps",
    "check_online",
    "open_web_app",
    "open_offline_shell",
    "pick_media",
    "pick_export_path",
    "save_text",
    "probe_media",
    "list_models",
    "download_model",
    "cancel_download",
    "delete_model",
    "transcribe_local",
    "transcribe_pcm",
    "export_local",
];

fn product_name_from_core() -> String {
    let path = "../../../engine/crates/vaakya-core/src/config.rs";
    println!("cargo:rerun-if-changed={path}");
    let src = std::fs::read_to_string(path).expect("read vaakya-core config.rs");
    let line = src
        .lines()
        .find(|l| l.contains("pub const PRODUCT_NAME"))
        .expect("PRODUCT_NAME constant in vaakya-core config.rs");
    let start = line.find('"').expect("quoted PRODUCT_NAME") + 1;
    let end = line[start..].find('"').expect("closing quote") + start;
    line[start..end].to_string()
}

fn main() {
    println!("cargo:rerun-if-changed=tauri.conf.json");
    let core_name = product_name_from_core();
    let conf: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("tauri.conf.json").expect("tauri.conf.json"))
            .expect("tauri.conf.json is JSON");
    let conf_name = conf["productName"].as_str().unwrap_or_default();
    if conf_name != core_name {
        panic!(
            "tauri.conf.json productName = {conf_name:?} but vaakya-core PRODUCT_NAME = {core_name:?}. \
             Run apps/tauri/scripts/sync-product-name.sh"
        );
    }
    println!("cargo:rerun-if-env-changed=VAAKYA_ENTITLEMENT_PUBKEY");
    println!("cargo:rerun-if-env-changed=VAAKYA_WEB_URL");
    println!("cargo:rerun-if-changed=../../../deploy/plan_limits.json");

    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri-build");
}
