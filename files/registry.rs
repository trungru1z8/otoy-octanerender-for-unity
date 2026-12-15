//! Windows registry read helpers for Otoy Octanerender For Unity.

pub const APP_KEY: &str = "Software\\Otoy\\Otoy Octanerender For Unity";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Otoy Octanerender For Unity";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Otoy Octanerender For Unity") },
        RegValue { name: "Version",     value: String::from("v2.3.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Otoy Octanerender For Unity") },
        RegValue { name: "Publisher",       value: String::from("Otoy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Otoy Octanerender For Unity\\uninstall.exe\"") },
    ]
}
