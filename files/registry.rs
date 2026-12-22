//! Windows registry read helpers for Opencode Ai.

pub const APP_KEY: &str = "Software\\Opencode\\Opencode Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Opencode Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Opencode Ai") },
        RegValue { name: "Version",     value: String::from("v4.8.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Opencode Ai") },
        RegValue { name: "Publisher",       value: String::from("Opencode") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Opencode Ai\\uninstall.exe\"") },
    ]
}
