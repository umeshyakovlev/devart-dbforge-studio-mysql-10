//! Windows registry read helpers for Devart Dbforge Studio Mysql 10.

pub const APP_KEY: &str = "Software\\Devart\\Devart Dbforge Studio Mysql 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Devart Dbforge Studio Mysql 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Devart Dbforge Studio Mysql 10") },
        RegValue { name: "Version",     value: String::from("v2.0.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Devart Dbforge Studio Mysql 10") },
        RegValue { name: "Publisher",       value: String::from("Devart") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Devart Dbforge Studio Mysql 10\\uninstall.exe\"") },
    ]
}
