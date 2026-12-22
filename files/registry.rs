//! Windows registry read helpers for Soundtoys Echoboy Jr.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys Echoboy Jr";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys Echoboy Jr";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys Echoboy Jr") },
        RegValue { name: "Version",     value: String::from("v4.6.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys Echoboy Jr") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys Echoboy Jr\\uninstall.exe\"") },
    ]
}
