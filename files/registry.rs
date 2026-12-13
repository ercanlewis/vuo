//! Windows registry read helpers for Vuo.

pub const APP_KEY: &str = "Software\\Vuo\\Vuo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vuo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vuo") },
        RegValue { name: "Version",     value: String::from("v3.5.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vuo") },
        RegValue { name: "Publisher",       value: String::from("Vuo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vuo\\uninstall.exe\"") },
    ]
}
