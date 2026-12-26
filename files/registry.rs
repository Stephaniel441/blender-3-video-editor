//! Windows registry read helpers for Blender 3 Video Editor.

pub const APP_KEY: &str = "Software\\Blender\\Blender 3 Video Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Blender 3 Video Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Blender 3 Video Editor") },
        RegValue { name: "Version",     value: String::from("v1.9.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Blender 3 Video Editor") },
        RegValue { name: "Publisher",       value: String::from("Blender") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Blender 3 Video Editor\\uninstall.exe\"") },
    ]
}
