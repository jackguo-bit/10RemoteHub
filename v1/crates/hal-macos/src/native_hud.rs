//! Safe Rust wrapper around the macOS AppKit `NSPanel` native HUD (`native/NativeHud.m`).

#[cfg(target_os = "macos")]
mod imp {
    use remotehub_runtime::NativeHudModel;
    use std::ffi::c_void;

    type GridClickFn = Box<dyn Fn(usize) + Send + Sync>;

    struct CallbackBox {
        on_grid_click: GridClickFn,
    }

    unsafe extern "C" fn grid_click_trampoline(ctx: *mut c_void, index: usize) {
        if ctx.is_null() {
            return;
        }
        let holder = unsafe { &*(ctx as *const CallbackBox) };
        (holder.on_grid_click)(index);
    }

    unsafe extern "C" fn grid_click_drop(ctx: *mut c_void) {
        if !ctx.is_null() {
            unsafe {
                drop(Box::from_raw(ctx as *mut CallbackBox));
            }
        }
    }

    unsafe extern "C" {
        fn rh_native_hud_create(
            cb: unsafe extern "C" fn(*mut c_void, usize),
            drop_cb: unsafe extern "C" fn(*mut c_void),
            ctx: *mut c_void,
        ) -> *mut c_void;
        fn rh_native_hud_show(
            handle: *mut c_void,
            json_utf8: *const u8,
            json_len: usize,
            x: f64,
            y: f64,
        );
        fn rh_native_hud_hide(handle: *mut c_void);
        fn rh_native_hud_is_visible(handle: *mut c_void) -> bool;
        fn rh_macos_is_dark_mode() -> bool;
        fn rh_native_hud_destroy(handle: *mut c_void);
    }

    /// Reusable non-activating macOS `NSPanel` HUD controller.
    ///
    /// Thread-safe: `show`, `hide`, and `is_visible` can be called from any thread.
    pub struct MacNativeHud {
        handle: *mut c_void,
    }

    unsafe impl Send for MacNativeHud {}
    unsafe impl Sync for MacNativeHud {}

    impl MacNativeHud {
        pub fn new<F>(on_grid_click: F) -> Self
        where
            F: Fn(usize) + Send + Sync + 'static,
        {
            let ctx = Box::into_raw(Box::new(CallbackBox {
                on_grid_click: Box::new(on_grid_click),
            })) as *mut c_void;
            let handle = unsafe { rh_native_hud_create(grid_click_trampoline, grid_click_drop, ctx) };
            Self { handle }
        }

        pub fn show(&self, model: &NativeHudModel, x: f64, y: f64) {
            if self.handle.is_null() {
                return;
            }
            if let Ok(json) = serde_json::to_vec(model) {
                unsafe {
                    rh_native_hud_show(self.handle, json.as_ptr(), json.len(), x, y);
                }
            }
        }

        pub fn hide(&self) {
            if !self.handle.is_null() {
                unsafe {
                    rh_native_hud_hide(self.handle);
                }
            }
        }

        pub fn is_visible(&self) -> bool {
            !self.handle.is_null() && unsafe { rh_native_hud_is_visible(self.handle) }
        }
    }

    impl Drop for MacNativeHud {
        fn drop(&mut self) {
            if !self.handle.is_null() {
                unsafe {
                    rh_native_hud_destroy(self.handle);
                }
                self.handle = std::ptr::null_mut();
            }
        }
    }

    pub fn macos_is_dark_mode() -> bool {
        unsafe { rh_macos_is_dark_mode() }
    }
}

#[cfg(target_os = "macos")]
pub use imp::{MacNativeHud, macos_is_dark_mode};

#[cfg(not(target_os = "macos"))]
pub fn macos_is_dark_mode() -> bool {
    false
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn mac_native_hud_lifecycle_and_dark_mode_probe_are_safe() {
        let _ = macos_is_dark_mode();
        let hud = MacNativeHud::new(|_| {});
        assert!(!hud.is_visible());
        hud.hide();
        assert!(!hud.is_visible());
        drop(hud);
    }
}
