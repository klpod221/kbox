// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

/// Configures OS launch-at-startup without external plugins.
pub fn set_autostart(enabled: bool, start_minimized: bool) -> Result<(), String> {
    let flag = if start_minimized { " --minimized" } else { "" };

    #[cfg(target_os = "linux")]
    {
        let home = std::env::var_os("HOME").ok_or_else(|| "HOME is not set".to_string())?;
        let dir = std::path::PathBuf::from(home).join(".config/autostart");
        let path = dir.join("kbox.desktop");
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let desktop = format!(
                "[Desktop Entry]\nType=Application\nName=KBox\nExec=\"{}\"{flag}\nX-GNOME-Autostart-enabled=true\n",
                exe.display()
            );
            std::fs::write(&path, desktop).map_err(|e| e.to_string())?;
        } else if path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or_else(|| "HOME is not set".to_string())?;
        let dir = std::path::PathBuf::from(home).join("Library/LaunchAgents");
        let path = dir.join("com.klpod221.kbox.plist");
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let extra = if start_minimized {
                "<string>--minimized</string>"
            } else {
                ""
            };
            let plist = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>com.klpod221.kbox</string><key>ProgramArguments</key><array><string>{}</string>{extra}</array><key>RunAtLoad</key><true/></dict></plist>\n",
                exe.display()
            );
            std::fs::write(&path, plist).map_err(|e| e.to_string())?;
        } else if path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let status = Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "KBox",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &format!("\"{}\"{flag}", exe.display()),
                    "/f",
                ])
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("Failed to register startup entry".to_string());
            }
        } else {
            let _ = Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "KBox",
                    "/f",
                ])
                .status();
        }
        Ok(())
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = (enabled, flag);
        Ok(())
    }
}
