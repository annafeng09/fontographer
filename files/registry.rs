//! Windows registry read helpers for Fontographer.

pub const APP_KEY: &str = "Software\\Fontographer\\Fontographer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontographer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontographer") },
        RegValue { name: "Version",     value: String::from("v3.6.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontographer") },
        RegValue { name: "Publisher",       value: String::from("Fontographer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontographer\\uninstall.exe\"") },
    ]
}
