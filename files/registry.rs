//! Windows registry read helpers for Gforce M Tron Pro.

pub const APP_KEY: &str = "Software\\Gforce\\Gforce M Tron Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gforce M Tron Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gforce M Tron Pro") },
        RegValue { name: "Version",     value: String::from("v3.9.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gforce M Tron Pro") },
        RegValue { name: "Publisher",       value: String::from("Gforce") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gforce M Tron Pro\\uninstall.exe\"") },
    ]
}
