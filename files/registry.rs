//! Windows registry read helpers for Simpleocr Pro.

pub const APP_KEY: &str = "Software\\Simpleocr\\Simpleocr Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Simpleocr Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Simpleocr Pro") },
        RegValue { name: "Version",     value: String::from("v4.0.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Simpleocr Pro") },
        RegValue { name: "Publisher",       value: String::from("Simpleocr") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Simpleocr Pro\\uninstall.exe\"") },
    ]
}
