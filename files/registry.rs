//! Windows registry read helpers for Ptc Creo Elements Direct 21.

pub const APP_KEY: &str = "Software\\Ptc\\Ptc Creo Elements Direct 21";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ptc Creo Elements Direct 21";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ptc Creo Elements Direct 21") },
        RegValue { name: "Version",     value: String::from("v4.1.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ptc Creo Elements Direct 21") },
        RegValue { name: "Publisher",       value: String::from("Ptc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ptc Creo Elements Direct 21\\uninstall.exe\"") },
    ]
}
