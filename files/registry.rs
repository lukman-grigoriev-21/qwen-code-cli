//! Windows registry read helpers for Qwen Code Cli.

pub const APP_KEY: &str = "Software\\Qwen\\Qwen Code Cli";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Qwen Code Cli";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Qwen Code Cli") },
        RegValue { name: "Version",     value: String::from("v3.8.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Qwen Code Cli") },
        RegValue { name: "Publisher",       value: String::from("Qwen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Qwen Code Cli\\uninstall.exe\"") },
    ]
}
