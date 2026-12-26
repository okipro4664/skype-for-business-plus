//! Windows registry read helpers for Skype For Business Plus.

pub const APP_KEY: &str = "Software\\Skype\\Skype For Business Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Skype For Business Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Skype For Business Plus") },
        RegValue { name: "Version",     value: String::from("v4.5.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Skype For Business Plus") },
        RegValue { name: "Publisher",       value: String::from("Skype") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Skype For Business Plus\\uninstall.exe\"") },
    ]
}
