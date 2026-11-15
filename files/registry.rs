//! Windows registry read helpers for Ideogram 3 Pro.

pub const APP_KEY: &str = "Software\\Ideogram\\Ideogram 3 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ideogram 3 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ideogram 3 Pro") },
        RegValue { name: "Version",     value: String::from("v1.2.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ideogram 3 Pro") },
        RegValue { name: "Publisher",       value: String::from("Ideogram") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ideogram 3 Pro\\uninstall.exe\"") },
    ]
}
