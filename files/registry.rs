//! Windows registry read helpers for Goodhertz Tupe.

pub const APP_KEY: &str = "Software\\Goodhertz\\Goodhertz Tupe";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodhertz Tupe";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodhertz Tupe") },
        RegValue { name: "Version",     value: String::from("v4.4.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodhertz Tupe") },
        RegValue { name: "Publisher",       value: String::from("Goodhertz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodhertz Tupe\\uninstall.exe\"") },
    ]
}
