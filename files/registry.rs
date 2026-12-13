//! Windows registry read helpers for Epanet.

pub const APP_KEY: &str = "Software\\Epanet\\Epanet";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Epanet";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Epanet") },
        RegValue { name: "Version",     value: String::from("v3.2.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Epanet") },
        RegValue { name: "Publisher",       value: String::from("Epanet") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Epanet\\uninstall.exe\"") },
    ]
}
