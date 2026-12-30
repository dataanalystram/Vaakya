//! App configuration. The product name is NOT defined here: it is re-exported from the engine's
//! single constant (`vaakya_core::config::PRODUCT_NAME`); build.rs checks tauri.conf.json matches it.

use std::path::Path;
use url::Url;

pub use vaakya_core::config::PRODUCT_NAME;

/// Web app the shell loads when online. Override order (first wins):
/// 1. env `VAAKYA_WEB_URL` at run time (desktop),
/// 2. `settings.json` `{"web_url": "..."}` in the app config dir,
/// 3. env `VAAKYA_WEB_URL` at build time,
/// 4. this default.
pub const DEFAULT_WEB_URL: &str = "https://vaakya.pages.dev";

/// Hosts the main window may navigate to besides the shell and the web app's own origin
/// (sign-in providers). Everything else is refused (no open redirects inside the privileged window).
pub const EXTRA_NAV_HOSTS: &[&str] = &["accounts.google.com", "appleid.apple.com"];

/// Ed25519 public key (64 hex chars) that verifies plan tokens for on-device export limits.
/// Injected at build time; when absent every token is rejected and Free limits apply.
pub const ENTITLEMENT_PUBKEY_HEX: Option<&str> = option_env!("VAAKYA_ENTITLEMENT_PUBKEY");

/// Plan table — the single pricing/limits source, embedded at compile time.
pub const PLAN_LIMITS_JSON: &str = include_str!("../../../../deploy/plan_limits.json");

/// Only https origins, or plain http on loopback for development, may be loaded with IPC access.
pub fn validate_web_url(raw: &str) -> Result<Url, String> {
    let u = Url::parse(raw.trim()).map_err(|e| format!("invalid web URL {raw:?}: {e}"))?;
    let host = u.host_str().unwrap_or_default().to_string();
    let loopback = matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]");
    match u.scheme() {
        "https" => Ok(u),
        "http" if loopback => Ok(u),
        s => Err(format!(
            "web URL must be https (or http on localhost); got scheme {s:?}"
        )),
    }
}

/// Resolve the web URL following the documented override order.
pub fn resolve_web_url(config_dir: Option<&Path>) -> Url {
    let candidates = [
        std::env::var("VAAKYA_WEB_URL").ok(),
        config_dir.and_then(|d| {
            let text = std::fs::read_to_string(d.join("settings.json")).ok()?;
            let v: serde_json::Value = serde_json::from_str(&text).ok()?;
            v.get("web_url")?.as_str().map(str::to_string)
        }),
        option_env!("VAAKYA_WEB_URL").map(str::to_string),
    ];
    for c in candidates.into_iter().flatten() {
        match validate_web_url(&c) {
            Ok(u) => return u,
            Err(e) => eprintln!("{PRODUCT_NAME}: ignoring web URL override: {e}"),
        }
    }
    Url::parse(DEFAULT_WEB_URL).expect("default URL parses")
}

/// `https://host[:port]` — used to build the run-time remote capability pattern.
pub fn origin_pattern(u: &Url) -> String {
    format!("{}/*", u.origin().ascii_serialization())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_url_rules() {
        assert!(validate_web_url("https://vaakya.pages.dev").is_ok());
        assert!(validate_web_url("http://localhost:3000").is_ok());
        assert!(validate_web_url("http://127.0.0.1:3000/app").is_ok());
        assert!(validate_web_url("http://example.com").is_err());
        assert!(validate_web_url("file:///etc/passwd").is_err());
        assert!(validate_web_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn default_and_pattern() {
        let u = Url::parse(DEFAULT_WEB_URL).unwrap();
        assert_eq!(origin_pattern(&u), "https://vaakya.pages.dev/*");
        let l = Url::parse("http://localhost:3000/x").unwrap();
        assert_eq!(origin_pattern(&l), "http://localhost:3000/*");
    }

    #[test]
    fn product_name_is_engine_constant() {
        assert_eq!(PRODUCT_NAME, vaakya_core::config::PRODUCT_NAME);
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["productName"], PRODUCT_NAME);
    }
}
