//! Windows registry read helpers for Harrison Mixbus.

pub const APP_KEY: &str = "Software\\Harrison\\Harrison Mixbus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Harrison Mixbus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Harrison Mixbus") },
        RegValue { name: "Version",     value: String::from("v4.0.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Harrison Mixbus") },
        RegValue { name: "Publisher",       value: String::from("Harrison") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Harrison Mixbus\\uninstall.exe\"") },
    ]
}
