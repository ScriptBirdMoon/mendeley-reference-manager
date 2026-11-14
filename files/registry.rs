//! Windows registry read helpers for Mendeley Reference Manager.

pub const APP_KEY: &str = "Software\\Mendeley\\Mendeley Reference Manager";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mendeley Reference Manager";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mendeley Reference Manager") },
        RegValue { name: "Version",     value: String::from("v4.4.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mendeley Reference Manager") },
        RegValue { name: "Publisher",       value: String::from("Mendeley") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mendeley Reference Manager\\uninstall.exe\"") },
    ]
}
