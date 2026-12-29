// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { createApp } from "vue";
import { createPinia } from "pinia";
import "./styles/theme.css";
import App from "./App.vue";

const app = createApp(App);
app.use(createPinia());
app.mount("#app");
