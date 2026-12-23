//! Native macOS `NSSavePanel` / `NSOpenPanel` dialogs for backup export & import.
//!
//! Runs directly via AppKit (`native/FileDialog.m`) on the main queue without AppleScript or
//! external dependencies, preserving the caller's exact remembered directory and `.json` filter.

use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
mod native {
    use std::ffi::{CStr, CString, c_char};
    use std::path::{Path, PathBuf};

    unsafe extern "C" {
        fn rh_file_dialog_save_json(
            title: *const c_char,
            default_dir: *const c_char,
            default_name: *const c_char,
        ) -> *mut c_char;
        fn rh_file_dialog_open_json(
            title: *const c_char,
            default_dir: *const c_char,
        ) -> *mut c_char;
        fn rh_file_dialog_free_string(ptr: *mut c_char);
    }

    fn optional_cstr(value: Option<&str>) -> Option<CString> {
        let s = value?.trim();
        if s.is_empty() {
            return None;
        }
        CString::new(s).ok()
    }

    fn take_owned_path(ptr: *mut c_char) -> Option<PathBuf> {
        if ptr.is_null() {
            return None;
        }
        let path = unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .trim()
            .to_string();
        unsafe { rh_file_dialog_free_string(ptr) };
        (!path.is_empty()).then(|| PathBuf::from(path))
    }

    pub fn save_json_file_dialog(
        title: &str,
        default_dir: Option<&Path>,
        default_name: &str,
    ) -> Result<Option<PathBuf>, String> {
        let c_title = optional_cstr(Some(title));
        let dir_str = default_dir.and_then(|p| p.to_str());
        let c_dir = optional_cstr(dir_str);
        let c_name = optional_cstr(Some(default_name));
        let raw = unsafe {
            rh_file_dialog_save_json(
                c_title.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                c_dir.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                c_name.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            )
        };
        Ok(take_owned_path(raw))
    }

    pub fn open_json_file_dialog(
        title: &str,
        default_dir: Option<&Path>,
    ) -> Result<Option<PathBuf>, String> {
        let c_title = optional_cstr(Some(title));
        let dir_str = default_dir.and_then(|p| p.to_str());
        let c_dir = optional_cstr(dir_str);
        let raw = unsafe {
            rh_file_dialog_open_json(
                c_title.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                c_dir.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            )
        };
        Ok(take_owned_path(raw))
    }
}

pub fn mac_save_json_file_dialog(
    title: &str,
    default_dir: Option<&Path>,
    default_name: &str,
) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    {
        native::save_json_file_dialog(title, default_dir, default_name)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, default_dir, default_name);
        Err("当前系统不支持 macOS 原生文件保存对话框。".to_string())
    }
}

pub fn mac_open_json_file_dialog(
    title: &str,
    default_dir: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    {
        native::open_json_file_dialog(title, default_dir)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, default_dir);
        Err("当前系统不支持 macOS 原生文件选择对话框。".to_string())
    }
}
