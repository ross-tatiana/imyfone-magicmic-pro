//! Windows registry read helpers for Imyfone Magicmic Pro.

pub const APP_KEY: &str = "Software\\Imyfone\\Imyfone Magicmic Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Imyfone Magicmic Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Imyfone Magicmic Pro") },
        RegValue { name: "Version",     value: String::from("v3.2.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Imyfone Magicmic Pro") },
        RegValue { name: "Publisher",       value: String::from("Imyfone") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Imyfone Magicmic Pro\\uninstall.exe\"") },
    ]
}
