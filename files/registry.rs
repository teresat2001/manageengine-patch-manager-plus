//! Windows registry read helpers for Manageengine Patch Manager Plus.

pub const APP_KEY: &str = "Software\\Manageengine\\Manageengine Patch Manager Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Manageengine Patch Manager Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Manageengine Patch Manager Plus") },
        RegValue { name: "Version",     value: String::from("v3.9.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Manageengine Patch Manager Plus") },
        RegValue { name: "Publisher",       value: String::from("Manageengine") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Manageengine Patch Manager Plus\\uninstall.exe\"") },
    ]
}
