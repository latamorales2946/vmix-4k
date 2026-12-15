//! Windows registry read helpers for Vmix 4K.

pub const APP_KEY: &str = "Software\\Vmix\\Vmix 4K";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmix 4K";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmix 4K") },
        RegValue { name: "Version",     value: String::from("v2.4.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmix 4K") },
        RegValue { name: "Publisher",       value: String::from("Vmix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmix 4K\\uninstall.exe\"") },
    ]
}
