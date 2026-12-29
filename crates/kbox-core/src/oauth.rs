// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod avatar;
pub mod loopback;
pub mod pkce;
pub mod providers;

pub use avatar::fetch_account_avatar;
pub use loopback::LoopbackServer;
pub use pkce::{PkcePair, compute_s256_challenge, generate_pkce_pair, verify_state};
pub use providers::{
    OAuthProvider, OAuthProviderEndpoints, TokenResponse, build_authorize_url, endpoints_for,
    exchange_code, refresh_access_token, refresh_access_token_with_scope,
};
