//! Native Windows Common Item Dialogs (`IFileSaveDialog` / `IFileOpenDialog`) for backup export
//! and import. Runs on a dedicated STA thread so COM initialization never conflicts with Tokio's
//! thread pool, and uses `SetFolder` to open directly in our remembered backup directory.

use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
mod native {
    use std::path::{Path, PathBuf};
    use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST,
        FileOpenDialog, FileSaveDialog, IFileDialog, IFileOpenDialog, IFileSaveDialog, IShellItem,
        SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, PCWSTR};

    struct ComStaGuard(bool);

    impl Drop for ComStaGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    fn init_com_sta() -> Result<ComStaGuard, String> {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        if hr.is_ok() {
            Ok(ComStaGuard(true))
        } else {
            Err(format!("初始化系统文件对话框失败（0x{:08X}）", hr.0 as u32))
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct CoTaskMemGuard(*mut std::ffi::c_void);

    impl Drop for CoTaskMemGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CoTaskMemFree(Some(self.0 as *const std::ffi::c_void)) };
            }
        }
    }

    fn foreground_owner_hwnd() -> Option<HWND> {
        let raw = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
        if raw.is_null() {
            return None;
        }
        // Only parent the modal dialog to a foreground window that belongs to our own process;
        // never lock another application's window if the user switched focus right after clicking.
        let mut fg_pid: u32 = 0;
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(raw, &mut fg_pid);
        }
        if fg_pid == std::process::id() {
            Some(HWND(raw))
        } else {
            None
        }
    }

    fn set_initial_folder(dialog: &IFileDialog, default_dir: Option<&Path>) {
        let Some(dir) = default_dir.filter(|p| p.is_dir()) else {
            return;
        };
        let Some(dir_str) = dir.to_str() else {
            return;
        };
        let wide = to_wide(dir_str);
        if let Ok(item) =
            unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide.as_ptr()), None) }
        {
            let _ = unsafe { dialog.SetFolder(&item) };
        }
    }

    fn read_result_path(dialog: &IFileDialog) -> Result<PathBuf, String> {
        let item = unsafe { dialog.GetResult() }
            .map_err(|e| format!("读取所选文件路径失败：{e}"))?;
        let pwstr = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }
            .map_err(|e| format!("解析文件路径失败：{e}"))?;
        let _mem = CoTaskMemGuard(pwstr.0 as *mut std::ffi::c_void);
        let path_str = unsafe { pwstr.to_string() }
            .map_err(|e| format!("文件路径编码无效：{e}"))?;
        Ok(PathBuf::from(path_str))
    }

    fn is_cancelled(err: &windows::core::Error) -> bool {
        err.code() == HRESULT::from_win32(ERROR_CANCELLED.0)
    }

    pub fn save_json_file_dialog(
        title: String,
        default_dir: Option<PathBuf>,
        default_name: String,
    ) -> Result<Option<PathBuf>, String> {
        let handle = std::thread::Builder::new()
            .name("remotehub-save-dialog".to_string())
            .spawn(move || -> Result<Option<PathBuf>, String> {
                let _com = init_com_sta()?;
                let dialog: IFileSaveDialog =
                    unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER) }
                        .map_err(|e| format!("创建保存文件对话框失败：{e}"))?;
                let base: IFileDialog = dialog.clone().into();

                let opts = unsafe { base.GetOptions() }
                    .map_err(|e| format!("读取文件对话框选项失败：{e}"))?;
                unsafe {
                    base.SetOptions(
                        opts | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_OVERWRITEPROMPT,
                    )
                }
                .map_err(|e| format!("设置保存对话框选项失败：{e}"))?;

                let title_w = to_wide(if title.trim().is_empty() {
                    "保存配置备份"
                } else {
                    title.trim()
                });
                let _ = unsafe { base.SetTitle(PCWSTR(title_w.as_ptr())) };

                let filter_name = to_wide("JSON 备份文件 (*.json)");
                let filter_spec = to_wide("*.json");
                let specs = [COMDLG_FILTERSPEC {
                    pszName: PCWSTR(filter_name.as_ptr()),
                    pszSpec: PCWSTR(filter_spec.as_ptr()),
                }];
                let _ = unsafe { base.SetFileTypes(&specs) };
                let _ = unsafe { base.SetFileTypeIndex(1) };

                let def_ext = to_wide("json");
                let _ = unsafe { base.SetDefaultExtension(PCWSTR(def_ext.as_ptr())) };

                if !default_name.trim().is_empty() {
                    let def_name = to_wide(default_name.trim());
                    let _ = unsafe { base.SetFileName(PCWSTR(def_name.as_ptr())) };
                }

                set_initial_folder(&base, default_dir.as_deref());

                match unsafe { base.Show(foreground_owner_hwnd()) } {
                    Ok(()) => read_result_path(&base).map(Some),
                    Err(e) if is_cancelled(&e) => Ok(None),
                    Err(e) => Err(format!("打开保存文件对话框失败：{e}")),
                }
            })
            .map_err(|e| format!("启动文件保存对话线程失败：{e}"))?;
        handle
            .join()
            .map_err(|_| "文件保存对话框线程异常中断".to_string())?
    }

    pub fn open_json_file_dialog(
        title: String,
        default_dir: Option<PathBuf>,
    ) -> Result<Option<PathBuf>, String> {
        let handle = std::thread::Builder::new()
            .name("remotehub-open-dialog".to_string())
            .spawn(move || -> Result<Option<PathBuf>, String> {
                let _com = init_com_sta()?;
                let dialog: IFileOpenDialog =
                    unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }
                        .map_err(|e| format!("创建打开文件对话框失败：{e}"))?;
                let base: IFileDialog = dialog.clone().into();

                let opts = unsafe { base.GetOptions() }
                    .map_err(|e| format!("读取文件对话框选项失败：{e}"))?;
                unsafe {
                    base.SetOptions(
                        opts | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_FILEMUSTEXIST,
                    )
                }
                .map_err(|e| format!("设置打开对话框选项失败：{e}"))?;

                let title_w = to_wide(if title.trim().is_empty() {
                    "选择配置备份文件"
                } else {
                    title.trim()
                });
                let _ = unsafe { base.SetTitle(PCWSTR(title_w.as_ptr())) };

                let filter_name = to_wide("JSON 备份文件 (*.json)");
                let filter_spec = to_wide("*.json");
                let specs = [COMDLG_FILTERSPEC {
                    pszName: PCWSTR(filter_name.as_ptr()),
                    pszSpec: PCWSTR(filter_spec.as_ptr()),
                }];
                let _ = unsafe { base.SetFileTypes(&specs) };
                let _ = unsafe { base.SetFileTypeIndex(1) };

                set_initial_folder(&base, default_dir.as_deref());

                match unsafe { base.Show(foreground_owner_hwnd()) } {
                    Ok(()) => read_result_path(&base).map(Some),
                    Err(e) if is_cancelled(&e) => Ok(None),
                    Err(e) => Err(format!("打开文件选择对话框失败：{e}")),
                }
            })
            .map_err(|e| format!("启动文件选择对话线程失败：{e}"))?;
        handle
            .join()
            .map_err(|_| "文件选择对话框线程异常中断".to_string())?
    }
}

pub fn win_save_json_file_dialog(
    title: &str,
    default_dir: Option<&Path>,
    default_name: &str,
) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "windows")]
    {
        native::save_json_file_dialog(
            title.to_string(),
            default_dir.map(Path::to_path_buf),
            default_name.to_string(),
        )
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, default_dir, default_name);
        Err("当前系统不支持 Windows 原生文件保存对话框。".to_string())
    }
}

pub fn win_open_json_file_dialog(
    title: &str,
    default_dir: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "windows")]
    {
        native::open_json_file_dialog(title.to_string(), default_dir.map(Path::to_path_buf))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, default_dir);
        Err("当前系统不支持 Windows 原生文件选择对话框。".to_string())
    }
}
