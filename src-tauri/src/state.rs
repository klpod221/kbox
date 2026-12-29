// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;

use kbox_core::storage::MailStore;

pub struct AppState {
    pub store: Mutex<MailStore>,
}

impl AppState {
    pub fn new(store: MailStore) -> Self {
        Self {
            store: Mutex::new(store),
        }
    }
}
