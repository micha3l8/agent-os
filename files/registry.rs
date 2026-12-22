//! Windows registry read helpers for Agent Os.

pub const APP_KEY: &str = "Software\\Agent\\Agent Os";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Agent Os";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Agent Os") },
        RegValue { name: "Version",     value: String::from("v1.4.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Agent Os") },
        RegValue { name: "Publisher",       value: String::from("Agent") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Agent Os\\uninstall.exe\"") },
    ]
}
