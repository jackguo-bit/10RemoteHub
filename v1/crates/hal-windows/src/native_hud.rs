//! Native Win32 layered floating HUD window (`WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOPMOST`)
//! rendered via system `gdiplus.dll` (`PixelFormat32bppPARGB` + `UpdateLayeredWindow`).
//!
//! Renders the 6 high-frequency desktop overlays (VoiceStatus, Toast, MouseMove, NineKey,
//! Grid, AppSwitcher) with ~1–2 MB resident RAM, <10 ms display, zero WebView2 dependency,
//! and zero dynamic MSVC runtime imports.

#[cfg(target_os = "windows")]
mod imp {
    use remotehub_runtime::{
        NINE_KEY_HIGHLIGHT_MS, NativeGridCell, NativeHudContent, NativeHudModel, NativeHudPalette,
        NativeNineKeyCandidate, NativeNineKeyKey,
    };
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread::{self, JoinHandle};
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, SelectObject,
    };
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
        GWL_EXSTYLE, GetMessageW, GetWindowLongPtrW, HTCLIENT, HTTRANSPARENT, HWND_TOPMOST,
        IDC_ARROW, IDC_HAND, IsWindowVisible, KillTimer, LoadCursorW, MA_NOACTIVATE, MSG,
        PostMessageW, PostQuitMessage, PostThreadMessageW, RegisterClassExW, SW_HIDE,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetCursor, SetTimer,
        SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, ULW_ALPHA,
        UpdateLayeredWindow, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE,
        WM_NCHITTEST, WM_QUIT, WM_SETCURSOR, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    };

    const WM_MOUSELEAVE: u32 = 0x02A3;
    const WM_APP_SYNC: u32 = WM_APP + 1;
    const WM_APP_QUIT: u32 = WM_APP + 2;
    const TIMER_NINE_KEY_HIGHLIGHT: usize = 1;

    // GDI+ flat C API bindings (system `gdiplus.dll`, zero MSVC runtime dependency).
    const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
    const SMOOTHING_MODE_ANTI_ALIAS: i32 = 4;
    const TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT: i32 = 3;
    const UNIT_PIXEL: i32 = 2;
    const FONT_STYLE_REGULAR: i32 = 0;
    const FONT_STYLE_BOLD: i32 = 1;
    const STRING_ALIGN_NEAR: i32 = 0;
    const STRING_ALIGN_CENTER: i32 = 1;
    const STRING_TRIMMING_ELLIPSIS_CHAR: i32 = 3;
    const STRING_FORMAT_FLAGS_NO_WRAP: i32 = 0x0000_1000;
    const LINEAR_GRADIENT_HORIZONTAL: i32 = 0;
    const MATRIX_ORDER_PREPEND: i32 = 0;
    const COMBINE_MODE_EXCLUDE: i32 = 4;

    #[repr(C)]
    struct GdiplusStartupInput {
        gdiplus_version: u32,
        debug_event_callback: *const c_void,
        suppress_background_thread: i32,
        suppress_external_codecs: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct GpRectF {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    }

    #[link(name = "gdiplus")]
    unsafe extern "system" {
        fn GdiplusStartup(
            token: *mut usize,
            input: *const GdiplusStartupInput,
            output: *mut c_void,
        ) -> i32;
        fn GdiplusShutdown(token: usize);
        fn GdipCreateBitmapFromScan0(
            width: i32,
            height: i32,
            stride: i32,
            format: i32,
            scan0: *mut u8,
            bitmap: *mut *mut c_void,
        ) -> i32;
        fn GdipDisposeImage(image: *mut c_void) -> i32;
        fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
        fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
        fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
        fn GdipSetTextRenderingHint(graphics: *mut c_void, mode: i32) -> i32;
        fn GdipScaleWorldTransform(
            graphics: *mut c_void,
            sx: f32,
            sy: f32,
            order: i32,
        ) -> i32;
        fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
        fn GdipCreateLineBrushFromRect(
            rect: *const GpRectF,
            color1: u32,
            color2: u32,
            mode: i32,
            wrap_mode: i32,
            brush: *mut *mut c_void,
        ) -> i32;
        fn GdipDeleteBrush(brush: *mut c_void) -> i32;
        fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
        fn GdipDeletePen(pen: *mut c_void) -> i32;
        fn GdipCreatePath(fill_mode: i32, path: *mut *mut c_void) -> i32;
        fn GdipDeletePath(path: *mut c_void) -> i32;
        fn GdipAddPathArc(
            path: *mut c_void,
            x: f32,
            y: f32,
            width: f32,
            height: f32,
            start_angle: f32,
            sweep_angle: f32,
        ) -> i32;
        fn GdipClosePathFigure(path: *mut c_void) -> i32;
        fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
        fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
        fn GdipFillEllipse(
            graphics: *mut c_void,
            brush: *mut c_void,
            x: f32,
            y: f32,
            width: f32,
            height: f32,
        ) -> i32;
        fn GdipSetClipPath(graphics: *mut c_void, path: *mut c_void, combine_mode: i32) -> i32;
        fn GdipResetClip(graphics: *mut c_void) -> i32;
        fn GdipCreateFontFamilyFromName(
            name: *const u16,
            font_collection: *mut c_void,
            font_family: *mut *mut c_void,
        ) -> i32;
        fn GdipDeleteFontFamily(font_family: *mut c_void) -> i32;
        fn GdipCreateFont(
            font_family: *mut c_void,
            em_size: f32,
            style: i32,
            unit: i32,
            font: *mut *mut c_void,
        ) -> i32;
        fn GdipDeleteFont(font: *mut c_void) -> i32;
        fn GdipCreateStringFormat(
            format_attributes: i32,
            language: u16,
            format: *mut *mut c_void,
        ) -> i32;
        fn GdipDeleteStringFormat(format: *mut c_void) -> i32;
        fn GdipSetStringFormatAlign(format: *mut c_void, align: i32) -> i32;
        fn GdipSetStringFormatLineAlign(format: *mut c_void, align: i32) -> i32;
        fn GdipSetStringFormatTrimming(format: *mut c_void, trimming: i32) -> i32;
        fn GdipSetStringFormatFlags(format: *mut c_void, flags: i32) -> i32;
        fn GdipDrawString(
            graphics: *mut c_void,
            string: *const u16,
            length: i32,
            font: *mut c_void,
            layout_rect: *const GpRectF,
            string_format: *mut c_void,
            brush: *mut c_void,
        ) -> i32;
        fn GdipMeasureString(
            graphics: *mut c_void,
            string: *const u16,
            length: i32,
            font: *mut c_void,
            layout_rect: *const GpRectF,
            string_format: *mut c_void,
            bounding_box: *mut GpRectF,
            codepoints_fitted: *mut i32,
            lines_filled: *mut i32,
        ) -> i32;
    }

    fn utf16_z(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn argb(rgba: [u8; 4]) -> u32 {
        ((rgba[3] as u32) << 24)
            | ((rgba[0] as u32) << 16)
            | ((rgba[1] as u32) << 8)
            | (rgba[2] as u32)
    }

    fn argb_with_alpha(rgba: [u8; 4], alpha: u8) -> u32 {
        argb([rgba[0], rgba[1], rgba[2], alpha])
    }

    struct DesiredHud {
        visible: bool,
        model: Option<NativeHudModel>,
        x: f64,
        y: f64,
        scale: f64,
        /// Monotonic bump on every `show()` so NineKey highlight pulses re-arm cleanly.
        revision: u64,
    }

    struct SharedState {
        desired: Mutex<DesiredHud>,
        visible_flag: AtomicBool,
        on_grid_click: Arc<dyn Fn(usize) + Send + Sync>,
    }

    struct WindowContext {
        shared: Arc<SharedState>,
        font_family: *mut c_void,
        current_model: Option<NativeHudModel>,
        current_x: f64,
        current_y: f64,
        current_scale: f64,
        last_revision: u64,
        lit_digit: Option<String>,
        hover_cell: Option<usize>,
        tracking_mouse: bool,
    }

    /// Reusable Win32 non-activating layered HUD controller running on its own lightweight GUI thread.
    pub struct WinNativeHud {
        shared: Arc<SharedState>,
        hwnd: isize,
        thread_id: u32,
        thread: Option<JoinHandle<()>>,
    }

    impl WinNativeHud {
        pub fn new<F>(on_grid_click: F) -> Self
        where
            F: Fn(usize) + Send + Sync + 'static,
        {
            let shared = Arc::new(SharedState {
                desired: Mutex::new(DesiredHud {
                    visible: false,
                    model: None,
                    x: 0.0,
                    y: 0.0,
                    scale: 1.0,
                    revision: 0,
                }),
                visible_flag: AtomicBool::new(false),
                on_grid_click: Arc::new(on_grid_click),
            });
            let (tx, rx) = mpsc::channel::<(isize, u32)>();
            let shared_bg = Arc::clone(&shared);
            let handle = thread::Builder::new()
                .name("remotehub-win-native-hud".to_string())
                .spawn(move || run_hud_thread(shared_bg, tx))
                .ok();
            let (hwnd, thread_id) = rx.recv().unwrap_or((0, 0));
            Self {
                shared,
                hwnd,
                thread_id,
                thread: handle,
            }
        }

        pub fn show(&self, model: &NativeHudModel, x: f64, y: f64, scale: f64) {
            if self.hwnd == 0 {
                return;
            }
            let safe_scale = if scale.is_finite() && scale > 0.25 {
                scale
            } else {
                1.0
            };
            if let Ok(mut d) = self.shared.desired.lock() {
                d.visible = true;
                d.model = Some(model.clone());
                d.x = x;
                d.y = y;
                d.scale = safe_scale;
                d.revision = d.revision.wrapping_add(1);
            }
            self.shared.visible_flag.store(true, Ordering::SeqCst);
            unsafe {
                let _ = PostMessageW(self.hwnd as HWND, WM_APP_SYNC, 0, 0);
            }
        }

        pub fn hide(&self) {
            if self.hwnd == 0 {
                return;
            }
            if let Ok(mut d) = self.shared.desired.lock() {
                d.visible = false;
                d.revision = d.revision.wrapping_add(1);
            }
            self.shared.visible_flag.store(false, Ordering::SeqCst);
            unsafe {
                let _ = PostMessageW(self.hwnd as HWND, WM_APP_SYNC, 0, 0);
            }
        }

        pub fn is_visible(&self) -> bool {
            self.shared.visible_flag.load(Ordering::SeqCst)
        }
    }

    impl Drop for WinNativeHud {
        fn drop(&mut self) {
            self.shared.visible_flag.store(false, Ordering::SeqCst);
            let mut posted = false;
            if self.hwnd != 0 {
                posted = unsafe { PostMessageW(self.hwnd as HWND, WM_APP_QUIT, 0, 0) != 0 };
                self.hwnd = 0;
            }
            // If the window was externally closed/destroyed before Drop, wake the message loop
            // directly via thread ID so `join()` can never hang.
            if !posted && self.thread_id != 0 {
                unsafe {
                    let _ = PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
                }
            }
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }

    fn create_ui_font_family() -> *mut c_void {
        for name in ["Microsoft YaHei UI", "Segoe UI", "Arial"] {
            let wide = utf16_z(name);
            let mut fam: *mut c_void = ptr::null_mut();
            let st = unsafe { GdipCreateFontFamilyFromName(wide.as_ptr(), ptr::null_mut(), &mut fam) };
            if st == 0 && !fam.is_null() {
                return fam;
            }
        }
        ptr::null_mut()
    }

    fn run_hud_thread(shared: Arc<SharedState>, ready_tx: mpsc::Sender<(isize, u32)>) {
        let thread_id = unsafe { GetCurrentThreadId() };
        let mut gdip_token: usize = 0;
        let startup = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: ptr::null(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        let gdip_ok = unsafe { GdiplusStartup(&mut gdip_token, &startup, ptr::null_mut()) } == 0;
        if !gdip_ok {
            let _ = ready_tx.send((0, 0));
            return;
        }

        let class_name = utf16_z("10RemoteHubNativeHudWindow");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(hud_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: ptr::null_mut(),
            hIcon: ptr::null_mut(),
            hCursor: unsafe { LoadCursorW(ptr::null_mut(), IDC_ARROW) },
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: ptr::null_mut(),
        };
        unsafe {
            RegisterClassExW(&wc);
        }

        let ex_style = WS_EX_LAYERED
            | WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | WS_EX_TRANSPARENT;
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                class_name.as_ptr(),
                ptr::null(),
                WS_POPUP,
                0,
                0,
                100,
                40,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            )
        };
        if hwnd.is_null() {
            unsafe { GdiplusShutdown(gdip_token) };
            let _ = ready_tx.send((0, 0));
            return;
        }

        let ctx = Box::new(RefCell::new(WindowContext {
            shared,
            font_family: create_ui_font_family(),
            current_model: None,
            current_x: 0.0,
            current_y: 0.0,
            current_scale: 1.0,
            last_revision: 0,
            lit_digit: None,
            hover_cell: None,
            tracking_mouse: false,
        }));
        let ctx_ptr = Box::into_raw(ctx);
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);
        }

        let _ = ready_tx.send((hwnd as isize, thread_id));

        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let ctx = Box::from_raw(ctx_ptr).into_inner();
            if !ctx.font_family.is_null() {
                GdipDeleteFontFamily(ctx.font_family);
            }
            drop(ctx);
            GdiplusShutdown(gdip_token);
        }
    }

    struct RenderSnapshot {
        font_family: *mut c_void,
        model: NativeHudModel,
        x: f64,
        y: f64,
        scale: f64,
        lit_digit: Option<String>,
        hover_cell: Option<usize>,
    }

    fn snapshot_for_redraw(cell: &RefCell<WindowContext>) -> Option<RenderSnapshot> {
        let ctx = cell.borrow();
        let model = ctx.current_model.clone()?;
        Some(RenderSnapshot {
            font_family: ctx.font_family,
            model,
            x: ctx.current_x,
            y: ctx.current_y,
            scale: ctx.current_scale,
            lit_digit: ctx.lit_digit.clone(),
            hover_cell: ctx.hover_cell,
        })
    }

    unsafe extern "system" fn hud_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const RefCell<WindowContext>;
        if ptr.is_null() {
            return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
        }
        let ctx_cell = unsafe { &*ptr };

        match msg {
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,

            WM_NCHITTEST => {
                let clickable = ctx_cell
                    .borrow()
                    .current_model
                    .as_ref()
                    .is_some_and(|m| m.clickable);
                if clickable {
                    HTCLIENT as LRESULT
                } else {
                    HTTRANSPARENT as LRESULT
                }
            }

            WM_SETCURSOR => {
                let cursor_id = if ctx_cell.borrow().hover_cell.is_some() {
                    IDC_HAND
                } else {
                    IDC_ARROW
                };
                unsafe {
                    SetCursor(LoadCursorW(ptr::null_mut(), cursor_id));
                }
                1
            }

            WM_MOUSEMOVE => {
                let (need_track, redraw_snap) = {
                    let mut guard = ctx_cell.borrow_mut();
                    let ctx = &mut *guard;
                    let Some(model) = ctx.current_model.as_ref().filter(|m| m.clickable) else {
                        return 0;
                    };
                    let (lx, ly) = lparam_to_logical(lparam, ctx.current_scale);
                    let hit = model.grid_cell_at(lx, ly);
                    let need_track = if !ctx.tracking_mouse {
                        ctx.tracking_mouse = true;
                        true
                    } else {
                        false
                    };
                    let changed = hit != ctx.hover_cell;
                    if changed {
                        ctx.hover_cell = hit;
                    }
                    let snap = changed.then(|| RenderSnapshot {
                        font_family: ctx.font_family,
                        model: ctx.current_model.clone().unwrap(),
                        x: ctx.current_x,
                        y: ctx.current_y,
                        scale: ctx.current_scale,
                        lit_digit: ctx.lit_digit.clone(),
                        hover_cell: ctx.hover_cell,
                    });
                    (need_track, snap)
                };
                if need_track {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    unsafe {
                        let _ = TrackMouseEvent(&mut tme);
                    }
                }
                if let Some(snap) = redraw_snap {
                    redraw_layered(hwnd, &snap, false);
                }
                0
            }

            WM_MOUSELEAVE => {
                let redraw_snap = {
                    let mut ctx = ctx_cell.borrow_mut();
                    ctx.tracking_mouse = false;
                    if ctx.hover_cell.take().is_some() {
                        ctx.current_model.as_ref().map(|m| RenderSnapshot {
                            font_family: ctx.font_family,
                            model: m.clone(),
                            x: ctx.current_x,
                            y: ctx.current_y,
                            scale: ctx.current_scale,
                            lit_digit: ctx.lit_digit.clone(),
                            hover_cell: None,
                        })
                    } else {
                        None
                    }
                };
                if let Some(snap) = redraw_snap {
                    redraw_layered(hwnd, &snap, false);
                }
                0
            }

            WM_LBUTTONUP => {
                let click_cb = {
                    let ctx = ctx_cell.borrow();
                    ctx.current_model
                        .as_ref()
                        .filter(|m| m.clickable)
                        .and_then(|model| {
                            let (lx, ly) = lparam_to_logical(lparam, ctx.current_scale);
                            model
                                .grid_cell_at(lx, ly)
                                .map(|idx| (idx, Arc::clone(&ctx.shared.on_grid_click)))
                        })
                };
                if let Some((idx, cb)) = click_cb {
                    let _ = thread::Builder::new()
                        .name("remotehub-hud-grid-click".to_string())
                        .spawn(move || cb(idx));
                }
                0
            }

            WM_TIMER => {
                if wparam == TIMER_NINE_KEY_HIGHLIGHT {
                    unsafe {
                        let _ = KillTimer(hwnd, TIMER_NINE_KEY_HIGHLIGHT);
                    }
                    let changed = ctx_cell.borrow_mut().lit_digit.take().is_some();
                    if changed {
                        if let Some(snap) = snapshot_for_redraw(ctx_cell) {
                            redraw_layered(hwnd, &snap, false);
                        }
                    }
                }
                0
            }

            WM_APP_SYNC => {
                apply_desired_state(hwnd, ctx_cell);
                0
            }

            WM_APP_QUIT => {
                unsafe {
                    let _ = KillTimer(hwnd, TIMER_NINE_KEY_HIGHLIGHT);
                    let _ = DestroyWindow(hwnd);
                }
                0
            }

            WM_DESTROY => {
                // Ensure both `WM_APP_QUIT` and any external `WM_CLOSE` terminate the GUI thread's
                // message loop cleanly so `Drop::join()` never blocks forever.
                unsafe {
                    let _ = KillTimer(hwnd, TIMER_NINE_KEY_HIGHLIGHT);
                    PostQuitMessage(0);
                }
                0
            }

            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    fn lparam_to_logical(lparam: LPARAM, scale: f64) -> (f64, f64) {
        let x = (lparam & 0xFFFF) as i16 as f64;
        let y = ((lparam >> 16) & 0xFFFF) as i16 as f64;
        let sf = if scale > 0.25 { scale } else { 1.0 };
        (x / sf, y / sf)
    }

    fn apply_desired_state(hwnd: HWND, ctx_cell: &RefCell<WindowContext>) {
        let (visible, model, x, y, scale, rev) = {
            let ctx = ctx_cell.borrow();
            let Ok(d) = ctx.shared.desired.lock() else {
                return;
            };
            (d.visible, d.model.clone(), d.x, d.y, d.scale, d.revision)
        };

        if !visible {
            {
                let mut ctx = ctx_cell.borrow_mut();
                ctx.last_revision = rev;
                ctx.lit_digit = None;
                ctx.hover_cell = None;
                ctx.tracking_mouse = false;
            }
            unsafe {
                let _ = KillTimer(hwnd, TIMER_NINE_KEY_HIGHLIGHT);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            return;
        }

        let Some(model) = model else {
            return;
        };

        let clickable = model.clickable;
        let (kind_changed, start_timer, kill_timer, snap) = {
            let mut ctx = ctx_cell.borrow_mut();
            let kind_changed = ctx
                .current_model
                .as_ref()
                .map(|m| std::mem::discriminant(&m.content) != std::mem::discriminant(&model.content))
                .unwrap_or(true);
            if kind_changed {
                ctx.hover_cell = None;
                ctx.tracking_mouse = false;
            }

            let mut start_timer = false;
            let mut kill_timer = false;
            match &model.content {
                NativeHudContent::NineKey { highlight, .. } => {
                    if rev != ctx.last_revision && !highlight.is_empty() {
                        ctx.lit_digit = Some(highlight.clone());
                        start_timer = true;
                    } else if kind_changed {
                        ctx.lit_digit = None;
                    }
                }
                _ => {
                    ctx.lit_digit = None;
                    kill_timer = true;
                }
            }

            ctx.current_model = Some(model.clone());
            ctx.current_x = x;
            ctx.current_y = y;
            ctx.current_scale = scale;
            ctx.last_revision = rev;

            let snap = RenderSnapshot {
                font_family: ctx.font_family,
                model,
                x,
                y,
                scale,
                lit_digit: ctx.lit_digit.clone(),
                hover_cell: ctx.hover_cell,
            };
            (kind_changed, start_timer, kill_timer, snap)
        };

        // All borrows on `ctx_cell` are dropped BEFORE invoking Win32 APIs that synchronously
        // re-enter `hud_wnd_proc` (`SetWindowLongPtrW`, `UpdateLayeredWindow`, `SetWindowPos`).
        let ex_base = (WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize;
        let desired_ex = if clickable {
            ex_base
        } else {
            ex_base | (WS_EX_TRANSPARENT as isize)
        };
        let cur_ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
        if cur_ex != desired_ex {
            unsafe {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired_ex);
            }
        }

        if start_timer {
            unsafe {
                let _ = SetTimer(
                    hwnd,
                    TIMER_NINE_KEY_HIGHLIGHT,
                    NINE_KEY_HIGHLIGHT_MS as u32,
                    None,
                );
            }
        } else if kill_timer {
            unsafe {
                let _ = KillTimer(hwnd, TIMER_NINE_KEY_HIGHLIGHT);
            }
        }

        let was_visible = unsafe { IsWindowVisible(hwnd) != 0 };
        redraw_layered(hwnd, &snap, !was_visible || kind_changed);
    }

    fn redraw_layered(hwnd: HWND, snap: &RenderSnapshot, ensure_shown_topmost: bool) {
        let model = &snap.model;
        let sf = if snap.scale > 0.25 { snap.scale } else { 1.0 };
        let px = (snap.x * sf).round() as i32;
        let py = (snap.y * sf).round() as i32;
        let pw = (model.width * sf).ceil().max(1.0) as i32;
        let ph = (model.height * sf).ceil().max(1.0) as i32;

        unsafe {
            let mem_dc = CreateCompatibleDC(ptr::null_mut());
            if mem_dc.is_null() {
                return;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: pw,
                    biHeight: -ph, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed()],
            };
            let mut bits: *mut c_void = ptr::null_mut();
            let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if hbmp.is_null() || bits.is_null() {
                DeleteDC(mem_dc);
                return;
            }
            // Start fully transparent.
            ptr::write_bytes(bits as *mut u8, 0, (pw as usize) * (ph as usize) * 4);

            let mut gp_bmp: *mut c_void = ptr::null_mut();
            if GdipCreateBitmapFromScan0(
                pw,
                ph,
                pw * 4,
                PIXEL_FORMAT_32BPP_PARGB,
                bits as *mut u8,
                &mut gp_bmp,
            ) == 0
                && !gp_bmp.is_null()
            {
                let mut g: *mut c_void = ptr::null_mut();
                if GdipGetImageGraphicsContext(gp_bmp, &mut g) == 0 && !g.is_null() {
                    GdipSetSmoothingMode(g, SMOOTHING_MODE_ANTI_ALIAS);
                    GdipSetTextRenderingHint(g, TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT);
                    GdipScaleWorldTransform(g, sf as f32, sf as f32, MATRIX_ORDER_PREPEND);
                    paint_model(
                        g,
                        snap.font_family,
                        model,
                        snap.lit_digit.as_deref(),
                        snap.hover_cell,
                    );
                    GdipDeleteGraphics(g);
                }
                GdipDisposeImage(gp_bmp);
            }

            let old_bmp = SelectObject(mem_dc, hbmp as _);
            let pt_dst = POINT { x: px, y: py };
            let sz = SIZE { cx: pw, cy: ph };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                hwnd,
                ptr::null_mut(),
                &pt_dst,
                &sz,
                mem_dc,
                &pt_src,
                0 as COLORREF,
                &blend,
                ULW_ALPHA,
            );
            SelectObject(mem_dc, old_bmp);
            DeleteObject(hbmp as _);
            DeleteDC(mem_dc);

            if ensure_shown_topmost {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }

    // -----------------------------------------------------------------------
    // GDI+ vector & typography helpers
    // -----------------------------------------------------------------------

    unsafe fn make_rounded_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
        let mut path: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreatePath(0, &mut path) } != 0 || path.is_null() {
            return ptr::null_mut();
        }
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.5);
        let d = rad * 2.0;
        unsafe {
            GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
            GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(path);
        }
        path
    }

    unsafe fn fill_rounded_rect(g: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
        let path = unsafe { make_rounded_path(x, y, w, h, r) };
        if path.is_null() {
            return;
        }
        let mut brush: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreateSolidFill(color, &mut brush) } == 0 && !brush.is_null() {
            unsafe {
                GdipFillPath(g, brush, path);
                GdipDeleteBrush(brush);
            }
        }
        unsafe { GdipDeletePath(path) };
    }

    unsafe fn stroke_rounded_rect(
        g: *mut c_void,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        line_w: f32,
        color: u32,
    ) {
        let half = line_w * 0.5;
        let path = unsafe {
            make_rounded_path(
                x + half,
                y + half,
                (w - line_w).max(1.0),
                (h - line_w).max(1.0),
                (r - half).max(0.5),
            )
        };
        if path.is_null() {
            return;
        }
        let mut pen: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreatePen1(color, line_w, UNIT_PIXEL, &mut pen) } == 0 && !pen.is_null() {
            unsafe {
                GdipDrawPath(g, pen, path);
                GdipDeletePen(pen);
            }
        }
        unsafe { GdipDeletePath(path) };
    }

    unsafe fn fill_circle(g: *mut c_void, cx: f32, cy: f32, radius: f32, color: u32) {
        let mut brush: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreateSolidFill(color, &mut brush) } == 0 && !brush.is_null() {
            unsafe {
                GdipFillEllipse(g, brush, cx - radius, cy - radius, radius * 2.0, radius * 2.0);
                GdipDeleteBrush(brush);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_text(
        g: *mut c_void,
        font_family: *mut c_void,
        text: &str,
        rect: GpRectF,
        size_px: f32,
        bold: bool,
        color: u32,
        h_align: i32,
        v_align: i32,
        wrap: bool,
    ) {
        if text.is_empty() || font_family.is_null() || rect.width <= 1.0 || rect.height <= 1.0 {
            return;
        }
        let mut font: *mut c_void = ptr::null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if unsafe { GdipCreateFont(font_family, size_px, style, UNIT_PIXEL, &mut font) } != 0
            || font.is_null()
        {
            return;
        }
        let mut fmt: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreateStringFormat(0, 0, &mut fmt) } != 0 || fmt.is_null() {
            unsafe { GdipDeleteFont(font) };
            return;
        }
        unsafe {
            GdipSetStringFormatAlign(fmt, h_align);
            GdipSetStringFormatLineAlign(fmt, v_align);
            GdipSetStringFormatTrimming(fmt, STRING_TRIMMING_ELLIPSIS_CHAR);
            if !wrap {
                GdipSetStringFormatFlags(fmt, STRING_FORMAT_FLAGS_NO_WRAP);
            }
        }
        let mut brush: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreateSolidFill(color, &mut brush) } == 0 && !brush.is_null() {
            let wide: Vec<u16> = text.encode_utf16().collect();
            unsafe {
                GdipDrawString(
                    g,
                    wide.as_ptr(),
                    wide.len() as i32,
                    font,
                    &rect,
                    fmt,
                    brush,
                );
                GdipDeleteBrush(brush);
            }
        }
        unsafe {
            GdipDeleteStringFormat(fmt);
            GdipDeleteFont(font);
        }
    }

    unsafe fn measure_single_line_width(
        g: *mut c_void,
        font_family: *mut c_void,
        text: &str,
        size_px: f32,
        bold: bool,
    ) -> f32 {
        if text.is_empty() || font_family.is_null() {
            return 0.0;
        }
        let mut font: *mut c_void = ptr::null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if unsafe { GdipCreateFont(font_family, size_px, style, UNIT_PIXEL, &mut font) } != 0
            || font.is_null()
        {
            return 0.0;
        }
        let mut fmt: *mut c_void = ptr::null_mut();
        if unsafe { GdipCreateStringFormat(0, 0, &mut fmt) } != 0 || fmt.is_null() {
            unsafe { GdipDeleteFont(font) };
            return 0.0;
        }
        unsafe { GdipSetStringFormatFlags(fmt, STRING_FORMAT_FLAGS_NO_WRAP) };
        let wide: Vec<u16> = text.encode_utf16().collect();
        let layout = GpRectF {
            x: 0.0,
            y: 0.0,
            width: 2000.0,
            height: 100.0,
        };
        let mut bounds = GpRectF {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        let mut fitted = 0i32;
        let mut lines = 0i32;
        unsafe {
            GdipMeasureString(
                g,
                wide.as_ptr(),
                wide.len() as i32,
                font,
                &layout,
                fmt,
                &mut bounds,
                &mut fitted,
                &mut lines,
            );
            GdipDeleteStringFormat(fmt);
            GdipDeleteFont(font);
        }
        bounds.width
    }

    unsafe fn paint_card_chrome(
        g: *mut c_void,
        card: GpRectF,
        radius: f32,
        palette: &NativeHudPalette,
        override_border: Option<[u8; 4]>,
    ) {
        // Multi-ring soft drop shadow strictly outside the card interior so translucent cards stay pure.
        let card_path = unsafe { make_rounded_path(card.x, card.y, card.width, card.height, radius) };
        if !card_path.is_null() {
            unsafe { GdipSetClipPath(g, card_path, COMBINE_MODE_EXCLUDE) };
        }
        let base_alpha = palette.shadow[3] as f32;
        for (spread, y_off, factor) in [
            (7.0f32, 4.0f32, 0.14f32),
            (5.0, 3.0, 0.22),
            (3.0, 2.0, 0.32),
            (1.0, 1.0, 0.42),
        ] {
            let a = (base_alpha * factor).round().clamp(0.0, 255.0) as u8;
            unsafe {
                fill_rounded_rect(
                    g,
                    card.x - spread,
                    card.y - spread + y_off,
                    card.width + spread * 2.0,
                    card.height + spread * 2.0,
                    radius + spread * 0.6,
                    argb_with_alpha(palette.shadow, a),
                );
            }
        }
        if !card_path.is_null() {
            unsafe {
                GdipResetClip(g);
                GdipDeletePath(card_path);
            }
        }
        unsafe {
            fill_rounded_rect(g, card.x, card.y, card.width, card.height, radius, argb(palette.card_bg));
            stroke_rounded_rect(
                g,
                card.x,
                card.y,
                card.width,
                card.height,
                radius,
                1.0,
                argb(override_border.unwrap_or(palette.card_border)),
            );
        }
    }

    unsafe fn paint_model(
        g: *mut c_void,
        font_family: *mut c_void,
        model: &NativeHudModel,
        lit_digit: Option<&str>,
        hover_cell: Option<usize>,
    ) {
        let m = model.margin as f32;
        let card = GpRectF {
            x: m,
            y: m,
            width: (model.width as f32) - m * 2.0,
            height: (model.height as f32) - m * 2.0,
        };
        let radius = model.corner_radius as f32;
        let p = &model.palette;

        let override_border = match &model.content {
            NativeHudContent::Toast { is_error: true, .. } => Some(p.bad_border),
            NativeHudContent::MouseMove { dragging: true, .. } => Some(p.warn_border),
            _ => None,
        };
        unsafe { paint_card_chrome(g, card, radius, p, override_border) };

        match &model.content {
            NativeHudContent::VoiceStatus {
                label,
                remote_mic,
                show_meter,
                level,
            } => unsafe {
                paint_voice_status(g, font_family, card, p, label, *remote_mic, *show_meter, *level);
            },
            NativeHudContent::Toast { message, is_error } => unsafe {
                paint_toast(g, font_family, card, p, message, *is_error);
            },
            NativeHudContent::AppSwitcher { text } => unsafe {
                paint_app_switcher(g, font_family, card, p, text);
            },
            NativeHudContent::MouseMove {
                title,
                status,
                hint,
                exit_text,
                up,
                down,
                left,
                right,
                dragging,
            } => unsafe {
                paint_mouse_move(
                    g, font_family, card, p, title, status, hint, exit_text, *up, *down, *left,
                    *right, *dragging,
                );
            },
            NativeHudContent::NineKey {
                title,
                mode_label,
                preview,
                placeholder,
                candidates,
                hint,
                compact,
                keypad,
                ..
            } => unsafe {
                paint_nine_key(
                    g,
                    font_family,
                    card,
                    p,
                    title,
                    mode_label,
                    preview,
                    *placeholder,
                    candidates,
                    hint,
                    *compact,
                    keypad,
                    lit_digit,
                );
            },
            NativeHudContent::Grid { title, cells } => unsafe {
                paint_grid(g, font_family, card, p, title, cells, hover_cell);
            },
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_voice_status(
        g: *mut c_void,
        font_family: *mut c_void,
        card: GpRectF,
        p: &NativeHudPalette,
        label: &str,
        remote_mic: bool,
        show_meter: bool,
        level: u8,
    ) {
        let pad_x = 16.0f32;
        let row_y = if show_meter {
            card.y + 12.0
        } else {
            card.y + (card.height - 20.0) * 0.5
        };
        let dot_rgb = if remote_mic { p.bad } else { p.accent };
        let cx = card.x + pad_x + 9.0;
        let cy = row_y + 10.0;
        unsafe {
            fill_circle(g, cx, cy, 9.0, argb_with_alpha(dot_rgb, 56));
            fill_circle(g, cx, cy, 5.0, argb(dot_rgb));
        }

        let text_x = card.x + pad_x + 28.0;
        let text_w = (card.x + card.width) - pad_x - text_x;
        unsafe {
            draw_text(
                g,
                font_family,
                label,
                GpRectF {
                    x: text_x,
                    y: row_y,
                    width: text_w,
                    height: 20.0,
                },
                13.5,
                true,
                argb(p.ink),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }

        if show_meter {
            let meter_y = row_y + 28.0;
            let meter_w = card.width - pad_x * 2.0;
            let meter_h = 5.5f32;
            unsafe {
                fill_rounded_rect(
                    g,
                    card.x + pad_x,
                    meter_y,
                    meter_w,
                    meter_h,
                    meter_h * 0.5,
                    argb(p.meter_track),
                );
            }
            let pct = (level.clamp(8, 100) as f32) / 100.0;
            let fill_w = (meter_w * pct).max(meter_h);
            let clip_path = unsafe { make_rounded_path(card.x + pad_x, meter_y, meter_w, meter_h, meter_h * 0.5) };
            let fill_path = unsafe { make_rounded_path(card.x + pad_x, meter_y, fill_w, meter_h, meter_h * 0.5) };
            if !clip_path.is_null() && !fill_path.is_null() {
                let grad_rect = GpRectF {
                    x: card.x + pad_x,
                    y: meter_y,
                    width: fill_w.max(1.0),
                    height: meter_h,
                };
                let mut brush: *mut c_void = ptr::null_mut();
                if unsafe {
                    GdipCreateLineBrushFromRect(
                        &grad_rect,
                        argb(p.good),
                        argb(p.accent),
                        LINEAR_GRADIENT_HORIZONTAL,
                        0,
                        &mut brush,
                    )
                } == 0
                    && !brush.is_null()
                {
                    unsafe {
                        GdipSetClipPath(g, clip_path, 0);
                        GdipFillPath(g, brush, fill_path);
                        GdipResetClip(g);
                        GdipDeleteBrush(brush);
                    }
                }
            }
            if !clip_path.is_null() {
                unsafe { GdipDeletePath(clip_path) };
            }
            if !fill_path.is_null() {
                unsafe { GdipDeletePath(fill_path) };
            }
        }
    }

    unsafe fn paint_toast(
        g: *mut c_void,
        font_family: *mut c_void,
        card: GpRectF,
        p: &NativeHudPalette,
        message: &str,
        is_error: bool,
    ) {
        let col = if is_error { argb(p.bad_ink) } else { argb(p.ink) };
        unsafe {
            draw_text(
                g,
                font_family,
                message,
                GpRectF {
                    x: card.x + 20.0,
                    y: card.y + 10.0,
                    width: card.width - 40.0,
                    height: card.height - 20.0,
                },
                14.0,
                true,
                col,
                STRING_ALIGN_CENTER,
                STRING_ALIGN_CENTER,
                true,
            );
        }
    }

    unsafe fn paint_app_switcher(
        g: *mut c_void,
        font_family: *mut c_void,
        card: GpRectF,
        p: &NativeHudPalette,
        text: &str,
    ) {
        let bar_x = card.x + 18.0;
        let bar_y = card.y + (card.height - 18.0) * 0.5;
        unsafe {
            fill_rounded_rect(g, bar_x, bar_y, 4.0, 18.0, 2.0, argb(p.accent));
            draw_text(
                g,
                font_family,
                text,
                GpRectF {
                    x: bar_x + 14.0,
                    y: card.y + 8.0,
                    width: (card.x + card.width) - 18.0 - (bar_x + 14.0),
                    height: card.height - 16.0,
                },
                14.0,
                true,
                argb(p.ink),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_mouse_move(
        g: *mut c_void,
        font_family: *mut c_void,
        card: GpRectF,
        p: &NativeHudPalette,
        title: &str,
        status: &str,
        hint: &str,
        exit_text: &str,
        up: bool,
        down: bool,
        left: bool,
        right: bool,
        dragging: bool,
    ) {
        let dpad_x = card.x + 14.0;
        let dpad_y = card.y + (card.height - 58.0) * 0.5;
        let keys = [
            (1, 0, "↑", up, false),
            (0, 1, "←", left, false),
            (1, 1, "●", false, dragging),
            (2, 1, "→", right, false),
            (1, 2, "↓", down, false),
        ];
        for (col, row, glyph, lit, drag) in keys {
            let kx = dpad_x + (col as f32) * 20.0;
            let ky = dpad_y + (row as f32) * 20.0;
            let bg = if drag {
                argb(p.warn)
            } else if lit {
                argb(p.accent)
            } else {
                argb(p.dpad_bg)
            };
            let fg = if drag || lit {
                0xFFFF_FFFF
            } else {
                argb(p.muted)
            };
            unsafe {
                fill_rounded_rect(g, kx, ky, 18.0, 18.0, 5.0, bg);
                draw_text(
                    g,
                    font_family,
                    glyph,
                    GpRectF {
                        x: kx,
                        y: ky,
                        width: 18.0,
                        height: 18.0,
                    },
                    11.0,
                    true,
                    fg,
                    STRING_ALIGN_CENTER,
                    STRING_ALIGN_CENTER,
                    false,
                );
            }
        }

        let main_x = dpad_x + 58.0 + 12.0;
        let main_w = (card.x + card.width) - 14.0 - main_x;
        let head_y = card.y + 12.0;

        let dot_rgb = if dragging { p.warn } else { p.accent };
        unsafe {
            fill_circle(g, main_x + 5.0, head_y + 10.0, 7.0, argb_with_alpha(dot_rgb, 62));
            fill_circle(g, main_x + 5.0, head_y + 10.0, 4.0, argb(dot_rgb));
        }

        let title_x = main_x + 16.0;
        let title_w = unsafe { measure_single_line_width(g, font_family, title, 14.0, true) }.ceil() + 4.0;
        unsafe {
            draw_text(
                g,
                font_family,
                title,
                GpRectF {
                    x: title_x,
                    y: head_y,
                    width: title_w,
                    height: 20.0,
                },
                14.0,
                true,
                argb(p.ink),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }

        let pill_text_w = unsafe { measure_single_line_width(g, font_family, status, 11.0, true) }.ceil();
        let pill_w = pill_text_w + 16.0;
        let pill_x = title_x + title_w + 6.0;
        unsafe {
            fill_rounded_rect(
                g,
                pill_x,
                head_y + 1.0,
                pill_w,
                18.0,
                9.0,
                argb(if dragging { p.warn_soft } else { p.accent_soft }),
            );
            draw_text(
                g,
                font_family,
                status,
                GpRectF {
                    x: pill_x,
                    y: head_y + 1.0,
                    width: pill_w,
                    height: 18.0,
                },
                11.0,
                true,
                argb(if dragging { p.warn_ink } else { p.accent_deep }),
                STRING_ALIGN_CENTER,
                STRING_ALIGN_CENTER,
                false,
            );

            draw_text(
                g,
                font_family,
                hint,
                GpRectF {
                    x: main_x,
                    y: head_y + 25.0,
                    width: main_w,
                    height: 17.0,
                },
                11.5,
                false,
                argb(p.muted),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
            draw_text(
                g,
                font_family,
                exit_text,
                GpRectF {
                    x: main_x,
                    y: head_y + 44.0,
                    width: main_w,
                    height: 16.0,
                },
                11.0,
                false,
                argb_with_alpha(p.muted, 215),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_nine_key(
        g: *mut c_void,
        font_family: *mut c_void,
        card: GpRectF,
        p: &NativeHudPalette,
        title: &str,
        mode_label: &str,
        preview: &str,
        placeholder: bool,
        candidates: &[NativeNineKeyCandidate],
        hint: &str,
        compact: bool,
        keypad: &[NativeNineKeyKey],
        lit_digit: Option<&str>,
    ) {
        let mut main_x = card.x + 16.0;
        if !compact && !keypad.is_empty() {
            let pad_x = card.x + 16.0;
            let pad_y = card.y + 14.0;
            let key_w = 46.0f32;
            let key_h = 40.0f32;
            let gap = 5.0f32;
            for (i, k) in keypad.iter().take(12).enumerate() {
                let col = (i % 3) as f32;
                let row = (i / 3) as f32;
                let kx = pad_x + col * (key_w + gap);
                let ky = pad_y + row * (key_h + gap);
                let is_lit = lit_digit == Some(k.digit.as_str());
                unsafe {
                    fill_rounded_rect(
                        g,
                        kx,
                        ky,
                        key_w,
                        key_h,
                        8.0,
                        argb(if is_lit { p.accent } else { p.sunken_bg }),
                    );
                    stroke_rounded_rect(
                        g,
                        kx,
                        ky,
                        key_w,
                        key_h,
                        8.0,
                        1.0,
                        argb(if is_lit { p.accent } else { p.line_strong }),
                    );
                    draw_text(
                        g,
                        font_family,
                        &k.digit,
                        GpRectF {
                            x: kx,
                            y: ky + 4.0,
                            width: key_w,
                            height: 17.0,
                        },
                        14.0,
                        true,
                        if is_lit { 0xFFFF_FFFF } else { argb(p.ink) },
                        STRING_ALIGN_CENTER,
                        STRING_ALIGN_CENTER,
                        false,
                    );
                    draw_text(
                        g,
                        font_family,
                        &k.letters,
                        GpRectF {
                            x: kx,
                            y: ky + 21.0,
                            width: key_w,
                            height: 14.0,
                        },
                        10.0,
                        false,
                        if is_lit { 0xFFFF_FFFF } else { argb(p.muted) },
                        STRING_ALIGN_CENTER,
                        STRING_ALIGN_CENTER,
                        false,
                    );
                }
            }
            main_x = pad_x + 3.0 * key_w + 2.0 * gap + 16.0;
        }

        let main_w = (card.x + card.width) - 18.0 - main_x;
        let mut y = card.y + 14.0;

        // Header
        let title_w = unsafe { measure_single_line_width(g, font_family, title, 14.0, true) }.ceil() + 4.0;
        let pill_text_w = unsafe { measure_single_line_width(g, font_family, mode_label, 11.0, true) }.ceil();
        let pill_w = pill_text_w + 16.0;
        unsafe {
            fill_rounded_rect(g, main_x, y + 1.0, 4.0, 18.0, 2.0, argb(p.accent));
            draw_text(
                g,
                font_family,
                title,
                GpRectF {
                    x: main_x + 12.0,
                    y,
                    width: title_w,
                    height: 20.0,
                },
                14.0,
                true,
                argb(p.ink),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
            let pill_x = main_x + 12.0 + title_w + 6.0;
            fill_rounded_rect(g, pill_x, y + 1.0, pill_w, 18.0, 9.0, argb(p.accent_soft));
            draw_text(
                g,
                font_family,
                mode_label,
                GpRectF {
                    x: pill_x,
                    y: y + 1.0,
                    width: pill_w,
                    height: 18.0,
                },
                11.0,
                true,
                argb(p.accent_deep),
                STRING_ALIGN_CENTER,
                STRING_ALIGN_CENTER,
                false,
            );
        }

        // Composition box
        y += 29.0;
        unsafe {
            fill_rounded_rect(g, main_x, y, main_w, 38.0, 10.0, argb(p.sunken_bg));
            stroke_rounded_rect(g, main_x, y, main_w, 38.0, 10.0, 1.0, argb(p.line));
            draw_text(
                g,
                font_family,
                preview,
                GpRectF {
                    x: main_x + 12.0,
                    y: y + 2.0,
                    width: main_w - 24.0,
                    height: 34.0,
                },
                if placeholder { 15.0 } else { 17.0 },
                !placeholder,
                argb(if placeholder { p.faint } else { p.ink }),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }

        // 4 candidate buttons
        y += 48.0;
        let cand_gap = 6.0f32;
        let cand_w = ((main_w - cand_gap * 3.0) / 4.0).floor();
        let cand_h = 36.0f32;
        for (i, c) in candidates.iter().take(4).enumerate() {
            if c.empty {
                continue;
            }
            let cx = main_x + (i as f32) * (cand_w + cand_gap);
            unsafe {
                fill_rounded_rect(
                    g,
                    cx,
                    y,
                    cand_w,
                    cand_h,
                    8.0,
                    argb(if c.selected { p.accent } else { p.panel_bg }),
                );
                stroke_rounded_rect(
                    g,
                    cx,
                    y,
                    cand_w,
                    cand_h,
                    8.0,
                    1.0,
                    argb(if c.selected { p.accent } else { p.line_strong }),
                );
                draw_text(
                    g,
                    font_family,
                    &c.text,
                    GpRectF {
                        x: cx + 4.0,
                        y: y + 2.0,
                        width: cand_w - 8.0,
                        height: cand_h - 4.0,
                    },
                    16.0,
                    c.selected,
                    if c.selected { 0xFFFF_FFFF } else { argb(p.ink) },
                    STRING_ALIGN_CENTER,
                    STRING_ALIGN_CENTER,
                    false,
                );
            }
        }

        // Hint line at bottom
        let hint_y = card.y + card.height - 14.0 - 17.0;
        unsafe {
            draw_text(
                g,
                font_family,
                hint,
                GpRectF {
                    x: main_x,
                    y: hint_y,
                    width: main_w,
                    height: 17.0,
                },
                12.0,
                false,
                argb(p.muted),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }
    }

    unsafe fn paint_grid(
        g: *mut c_void,
        font_family: *mut c_void,
        card: GpRectF,
        p: &NativeHudPalette,
        title: &str,
        cells: &[NativeGridCell],
        hover_cell: Option<usize>,
    ) {
        let head_x = card.x + 16.0;
        let head_y = card.y + 16.0;
        unsafe {
            fill_rounded_rect(g, head_x, head_y + 2.0, 4.0, 18.0, 2.0, argb(p.accent));
            draw_text(
                g,
                font_family,
                title,
                GpRectF {
                    x: head_x + 12.0,
                    y: head_y,
                    width: card.width - 44.0,
                    height: 22.0,
                },
                15.0,
                true,
                argb(p.ink),
                STRING_ALIGN_NEAR,
                STRING_ALIGN_CENTER,
                false,
            );
        }

        for cell in cells {
            let [rx, ry, rw, rh] = cell.rect;
            let (x, y, w, h) = (rx as f32, ry as f32, rw as f32, rh as f32);
            let hovered = !cell.empty && hover_cell == Some(cell.index);
            let scale_a = |rgba: [u8; 4]| -> u32 {
                if cell.empty {
                    argb_with_alpha(rgba, ((rgba[3] as f32) * 0.45).round() as u8)
                } else {
                    argb(rgba)
                }
            };
            let bg = if cell.active {
                scale_a(p.accent_soft)
            } else {
                scale_a(p.sunken_bg)
            };
            let border = if cell.active {
                scale_a(p.accent)
            } else if hovered {
                scale_a(p.line_hover)
            } else {
                scale_a(p.line)
            };
            let border_w = if cell.active || hovered { 1.5 } else { 1.0 };
            let num_col = if cell.active {
                scale_a(p.accent_deep)
            } else {
                scale_a(p.muted)
            };
            let text_col = if cell.active {
                scale_a(p.accent_deep)
            } else {
                scale_a(p.ink)
            };
            let num_str = cell.display_num.to_string();

            unsafe {
                fill_rounded_rect(g, x, y, w, h, 9.0, bg);
                stroke_rounded_rect(g, x, y, w, h, 9.0, border_w, border);
                draw_text(
                    g,
                    font_family,
                    &num_str,
                    GpRectF {
                        x: x + 10.0,
                        y: y + 8.0,
                        width: w - 20.0,
                        height: 15.0,
                    },
                    11.0,
                    true,
                    num_col,
                    STRING_ALIGN_NEAR,
                    STRING_ALIGN_NEAR,
                    false,
                );
                draw_text(
                    g,
                    font_family,
                    &cell.title,
                    GpRectF {
                        x: x + 10.0,
                        y: y + 26.0,
                        width: w - 20.0,
                        height: h - 32.0,
                    },
                    13.0,
                    true,
                    text_col,
                    STRING_ALIGN_NEAR,
                    STRING_ALIGN_NEAR,
                    true,
                );
            }
        }
    }

    /// Detect whether Windows apps are currently set to Dark Mode.
    pub fn windows_is_dark_mode() -> bool {
        let subkey = utf16_z("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        let value = utf16_z("AppsUseLightTheme");
        let mut data: u32 = 1;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_DWORD,
                ptr::null_mut(),
                (&mut data as *mut u32).cast(),
                &mut size,
            )
        };
        status == 0 && data == 0
    }
}

#[cfg(target_os = "windows")]
pub use imp::{WinNativeHud, windows_is_dark_mode};

#[cfg(not(target_os = "windows"))]
pub fn windows_is_dark_mode() -> bool {
    false
}
