//! On-device export limits.
//!
//! Plan rule (deploy/plan_limits.json `global_rules.cloud_export_max`): cloud export stops at 1080p30;
//! 4K and 60 fps render **on the device only**, and only for plans whose `max_resolution`/`fps` allow
//! it (Pro, Studio: 2160p60). The web page in the window is remote content, so the app does not take
//! its word for the plan: the server issues a short-lived Ed25519-signed token naming the plan, the
//! app verifies it with the public key baked in at build time, and reads the limits for that plan
//! from the embedded plan table. No/invalid/expired token → Free limits.
//!
//! Token: `v1.<base64url(payload JSON)>.<base64url(64-byte signature over "v1." + payload part)>`
//! payload: `{"plan":"pro","sub":"<user id>","exp":<unix seconds>}`.
//! Server-side issuance is NOT implemented yet (see docs/APPS.md §Entitlements).

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use vaakya_render::Entitlements;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenClaims {
    pub plan: String,
    #[serde(default)]
    pub sub: String,
    pub exp: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Granted {
    pub plan: String,
    pub entitlements: Entitlements,
    /// Why the token was not honoured, when it was not.
    pub note: Option<String>,
}

fn parse_resolution(s: &str) -> u32 {
    s.trim_end_matches('p').parse().unwrap_or(1080)
}

/// Device-export limits for a plan id, from the embedded plan table.
pub fn limits_for(plan_id: &str, table_json: &str) -> Option<Entitlements> {
    let v: serde_json::Value = serde_json::from_str(table_json).ok()?;
    let plan = v["plans"]
        .as_array()?
        .iter()
        .find(|p| p["id"].as_str() == Some(plan_id))?;
    let res = plan["max_resolution"].as_str()?;
    Some(Entitlements {
        max_height: parse_resolution(res),
        max_fps: plan["fps"].as_u64()? as u32,
        watermark: plan["watermark"].as_bool().unwrap_or(false),
    })
}

pub fn free(table_json: &str, note: Option<String>) -> Granted {
    Granted {
        plan: "free".into(),
        entitlements: limits_for("free", table_json).unwrap_or_default(),
        note,
    }
}

pub fn verify_token(
    token: &str,
    pubkey_hex: Option<&str>,
    now_unix: u64,
) -> Result<TokenClaims, String> {
    let key_hex = pubkey_hex.ok_or("no entitlement public key in this build")?;
    let key_bytes: [u8; 32] = hex32(key_hex).ok_or("bad entitlement public key")?;
    let key = VerifyingKey::from_bytes(&key_bytes).map_err(|e| e.to_string())?;
    let mut parts = token.split('.');
    let (ver, payload_b64, sig_b64) = match (parts.next(), parts.next(), parts.next(), parts.next())
    {
        (Some(v), Some(p), Some(s), None) => (v, p, s),
        _ => return Err("malformed token".into()),
    };
    if ver != "v1" {
        return Err("unsupported token version".into());
    }
    let sig_bytes = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| "bad signature encoding")?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|_| "bad signature length")?;
    let signed = format!("v1.{payload_b64}");
    key.verify(signed.as_bytes(), &sig)
        .map_err(|_| "signature does not verify")?;
    let payload = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| "bad payload encoding")?;
    let claims: TokenClaims = serde_json::from_slice(&payload).map_err(|e| e.to_string())?;
    if claims.exp <= now_unix {
        return Err("token expired".into());
    }
    Ok(claims)
}

/// Token → limits; never errors (falls back to Free with a note).
pub fn grant(token: Option<&str>, pubkey_hex: Option<&str>, table_json: &str) -> Granted {
    let Some(token) = token.filter(|t| !t.is_empty()) else {
        return free(table_json, None);
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match verify_token(token, pubkey_hex, now) {
        Ok(c) => match limits_for(&c.plan, table_json) {
            Some(e) => Granted {
                plan: c.plan,
                entitlements: e,
                note: None,
            },
            None => free(
                table_json,
                Some(format!("plan {:?} has no device-export limits", c.plan)),
            ),
        },
        Err(e) => free(table_json, Some(e)),
    }
}

fn hex32(s: &str) -> Option<[u8; 32]> {
    let s = s.trim();
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PLAN_LIMITS_JSON;
    use ed25519_dalek::{Signer, SigningKey};

    fn key() -> (SigningKey, String) {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk: String = sk
            .verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        (sk, pk)
    }

    fn token(sk: &SigningKey, plan: &str, exp: u64) -> String {
        let p = URL_SAFE_NO_PAD.encode(format!(r#"{{"plan":"{plan}","sub":"u1","exp":{exp}}}"#));
        let sig = sk.sign(format!("v1.{p}").as_bytes());
        format!("v1.{p}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
    }

    #[test]
    fn plan_table_limits() {
        let pro = limits_for("pro", PLAN_LIMITS_JSON).unwrap();
        assert_eq!((pro.max_height, pro.max_fps, pro.watermark), (2160, 60, false));
        let studio = limits_for("studio", PLAN_LIMITS_JSON).unwrap();
        assert_eq!((studio.max_height, studio.max_fps), (2160, 60));
        let free = limits_for("free", PLAN_LIMITS_JSON).unwrap();
        assert_eq!((free.max_height, free.max_fps), (1080, 30));
        assert!(limits_for("topup", PLAN_LIMITS_JSON).is_none());
    }

    #[test]
    fn valid_token_grants_4k60() {
        let (sk, pk) = key();
        let t = token(&sk, "studio", u64::MAX / 2);
        let g = grant(Some(&t), Some(&pk), PLAN_LIMITS_JSON);
        assert_eq!(g.plan, "studio");
        assert_eq!(g.entitlements.max_height, 2160);
        assert_eq!(g.entitlements.max_fps, 60);
        assert!(g.note.is_none());
    }

    #[test]
    fn bad_tokens_fall_back_to_free() {
        let (sk, pk) = key();
        // expired
        let g = grant(Some(&token(&sk, "pro", 1)), Some(&pk), PLAN_LIMITS_JSON);
        assert_eq!((g.plan.as_str(), g.entitlements.max_height), ("free", 1080));
        assert_eq!(g.note.as_deref(), Some("token expired"));
        // tampered payload
        let t = token(&sk, "creator", u64::MAX / 2);
        let forged_payload = URL_SAFE_NO_PAD.encode(r#"{"plan":"studio","sub":"u1","exp":9999999999}"#);
        let parts: Vec<&str> = t.split('.').collect();
        let forged = format!("v1.{forged_payload}.{}", parts[2]);
        let g = grant(Some(&forged), Some(&pk), PLAN_LIMITS_JSON);
        assert_eq!(g.plan, "free");
        // other key
        let other = SigningKey::from_bytes(&[9u8; 32]);
        let g = grant(Some(&token(&other, "pro", u64::MAX / 2)), Some(&pk), PLAN_LIMITS_JSON);
        assert_eq!(g.plan, "free");
        // no key in build
        let g = grant(Some(&token(&sk, "pro", u64::MAX / 2)), None, PLAN_LIMITS_JSON);
        assert_eq!(g.plan, "free");
        // no token
        assert_eq!(grant(None, Some(&pk), PLAN_LIMITS_JSON).note, None);
    }
}
