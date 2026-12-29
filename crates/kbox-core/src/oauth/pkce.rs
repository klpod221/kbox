// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::error::{KBoxError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkcePair {
    pub verifier: String,
    pub challenge: String,
    pub state: String,
}

pub fn generate_pkce_pair() -> PkcePair {
    let mut verifier_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut verifier_bytes);
    let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);

    let mut state_bytes = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut state_bytes);
    let state = URL_SAFE_NO_PAD.encode(state_bytes);

    let challenge = compute_s256_challenge(&verifier);

    PkcePair {
        verifier,
        challenge,
        state,
    }
}

pub fn compute_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

pub fn verify_state(expected: &str, actual: &str) -> Result<()> {
    if expected.is_empty() || expected != actual {
        return Err(KBoxError::OAuth(
            "OAuth state mismatch (possible CSRF)".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oauth::providers::{OAuthProvider, build_authorize_url};

    #[test]
    fn s256_challenge_matches_rfc7636_vector() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let expected = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert_eq!(compute_s256_challenge(verifier), expected);
    }

    #[test]
    fn verify_state_accepts_match_and_rejects_mismatch() {
        assert!(verify_state("abc123", "abc123").is_ok());
        assert!(verify_state("abc123", "xyz789").is_err());
        assert!(verify_state("", "").is_err());
    }

    #[test]
    fn authorize_url_contains_pkce_and_state() {
        let pkce = PkcePair {
            verifier: "v".repeat(43),
            challenge: compute_s256_challenge(&"v".repeat(43)),
            state: "state-xyz".to_string(),
        };
        let url = build_authorize_url(
            OAuthProvider::Gmail,
            "client-id-123",
            "http://127.0.0.1:41234/callback",
            &pkce,
            Some("user@gmail.com"),
        )
        .unwrap();
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("state=state-xyz"));
        assert!(url.contains("client_id=client-id-123"));
        assert!(url.contains("access_type=offline"));
    }
}
