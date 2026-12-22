//! Windows registry read helpers for Pythagora.

pub const APP_KEY: &str = "Software\\Pythagora\\Pythagora";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pythagora";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pythagora") },
        RegValue { name: "Version",     value: String::from("v2.1.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pythagora") },
        RegValue { name: "Publisher",       value: String::from("Pythagora") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pythagora\\uninstall.exe\"") },
    ]
}
