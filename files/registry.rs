//! Windows registry read helpers for Mathworks Simulink 2024B.

pub const APP_KEY: &str = "Software\\Mathworks\\Mathworks Simulink 2024B";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mathworks Simulink 2024B";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mathworks Simulink 2024B") },
        RegValue { name: "Version",     value: String::from("v1.3.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mathworks Simulink 2024B") },
        RegValue { name: "Publisher",       value: String::from("Mathworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mathworks Simulink 2024B\\uninstall.exe\"") },
    ]
}
