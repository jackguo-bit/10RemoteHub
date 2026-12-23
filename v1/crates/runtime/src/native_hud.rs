//! Pure-Rust layout, theme palette, localization, and hit-testing model for native OS HUD overlays.
//!
//! Six high-frequency HUDs (`VoiceStatus`, `Toast`, `MouseMove`, `NineKey`, `Grid`, `AppSwitcher`)
//! render via lightweight native OS windows on macOS (AppKit `NSPanel`) and Windows (Win32 layered
//! window + GDI+), keeping resident memory minimal (~1–2 MB) with instant (<10 ms) display even
//! when low-memory mode has released all WebViews. Rare `CheatSheet` (remote photo + SVG callouts)
//! continues to use the lazy WebView HUD.

use crate::overlays::HudSnapshot;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Transparent outer margin around the rounded card so soft drop shadows never clip.
pub const HUD_CARD_MARGIN: f64 = 12.0;

/// Duration (ms) a pressed Nine-Key keypad button stays highlighted on the HUD.
pub const NINE_KEY_HIGHLIGHT_MS: u64 = 160;

const CANDIDATES_PER_PAGE: usize = 4;

/// Whether `snap` is rendered by the native OS HUD on macOS / Windows instead of a WebView.
pub fn hud_uses_native(snap: &HudSnapshot) -> bool {
    matches!(
        snap,
        HudSnapshot::VoiceStatus { .. }
            | HudSnapshot::Toast { .. }
            | HudSnapshot::MouseMove { .. }
            | HudSnapshot::NineKey { .. }
            | HudSnapshot::Grid { .. }
            | HudSnapshot::AppSwitcher
    )
}

/// Runtime presentation preferences read from `library.settings` + OS appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeHudOptions {
    pub english: bool,
    pub dark: bool,
    /// Card background opacity in `0.65..=1.0` (matches `settings.input_overlays.opacity`, default 0.88).
    pub opacity: f32,
    /// Compact single-column T9 overlay without the 3×4 keypad (`settings.input_overlays.nine_compact`).
    pub nine_key_compact: bool,
}

impl Default for NativeHudOptions {
    fn default() -> Self {
        Self {
            english: false,
            dark: false,
            opacity: 0.88,
            nine_key_compact: false,
        }
    }
}

impl NativeHudOptions {
    pub fn from_settings(settings: &Map<String, Value>, english: bool, os_dark: bool) -> Self {
        let dark = match settings
            .get("theme")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("dark") => true,
            Some("light") => false,
            _ => os_dark,
        };
        let overlays = settings.get("input_overlays");
        let opacity_pct = overlays
            .and_then(|o| o.get("opacity"))
            .and_then(Value::as_f64)
            .unwrap_or(88.0)
            .clamp(65.0, 100.0);
        let nine_key_compact = overlays
            .and_then(|o| o.get("nine_compact"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Self {
            english,
            dark,
            opacity: (opacity_pct / 100.0) as f32,
            nine_key_compact,
        }
    }
}

/// RGBA color table (`[r, g, b, a]`, 0..=255) matching `styles.css` light & dark workbench tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeHudPalette {
    pub card_bg: [u8; 4],
    pub card_border: [u8; 4],
    pub shadow: [u8; 4],
    pub sunken_bg: [u8; 4],
    pub panel_bg: [u8; 4],
    pub line: [u8; 4],
    pub line_strong: [u8; 4],
    pub line_hover: [u8; 4],
    pub ink: [u8; 4],
    pub muted: [u8; 4],
    pub faint: [u8; 4],
    pub accent: [u8; 4],
    pub accent_deep: [u8; 4],
    pub accent_soft: [u8; 4],
    pub good: [u8; 4],
    pub warn: [u8; 4],
    pub warn_soft: [u8; 4],
    pub warn_ink: [u8; 4],
    pub warn_border: [u8; 4],
    pub bad: [u8; 4],
    pub bad_ink: [u8; 4],
    pub bad_border: [u8; 4],
    pub meter_track: [u8; 4],
    pub dpad_bg: [u8; 4],
}

impl NativeHudPalette {
    pub fn for_theme(dark: bool, opacity: f32) -> Self {
        let a = (opacity.clamp(0.65, 1.0) * 255.0).round() as u8;
        if dark {
            Self {
                card_bg: [44, 44, 46, a],
                card_border: [72, 72, 74, 235],
                shadow: [0, 0, 0, 120],
                sunken_bg: [37, 37, 40, 245],
                panel_bg: [44, 44, 46, 250],
                line: [58, 58, 60, 255],
                line_strong: [72, 72, 74, 255],
                line_hover: [90, 90, 94, 255],
                ink: [242, 242, 247, 255],
                muted: [174, 174, 178, 255],
                faint: [115, 115, 120, 255],
                accent: [10, 132, 255, 255],
                accent_deep: [74, 163, 255, 255],
                accent_soft: [18, 48, 79, 255],
                good: [50, 215, 75, 255],
                warn: [255, 159, 10, 255],
                warn_soft: [255, 159, 10, 52],
                warn_ink: [255, 179, 64, 255],
                warn_border: [255, 159, 10, 150],
                bad: [255, 69, 58, 255],
                bad_ink: [255, 105, 97, 255],
                bad_border: [255, 69, 58, 150],
                meter_track: [235, 235, 245, 36],
                dpad_bg: [142, 142, 147, 56],
            }
        } else {
            Self {
                card_bg: [255, 255, 255, a],
                card_border: [216, 218, 225, 235],
                shadow: [28, 28, 30, 52],
                sunken_bg: [247, 248, 250, 245],
                panel_bg: [255, 255, 255, 250],
                line: [225, 227, 234, 255],
                line_strong: [216, 218, 225, 255],
                line_hover: [198, 201, 210, 255],
                ink: [28, 28, 30, 255],
                muted: [98, 98, 104, 255],
                faint: [168, 168, 174, 255],
                accent: [10, 132, 255, 255],
                accent_deep: [0, 102, 204, 255],
                accent_soft: [230, 241, 255, 255],
                good: [52, 199, 89, 255],
                warn: [255, 149, 0, 255],
                warn_soft: [255, 149, 0, 46],
                warn_ink: [178, 92, 0, 255],
                warn_border: [255, 149, 0, 140],
                bad: [255, 59, 48, 255],
                bad_ink: [215, 0, 21, 255],
                bad_border: [255, 69, 58, 140],
                meter_track: [28, 28, 30, 31],
                dpad_bg: [120, 120, 128, 36],
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNineKeyKey {
    pub digit: String,
    pub letters: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNineKeyCandidate {
    pub text: String,
    pub selected: bool,
    pub empty: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeGridCell {
    /// 0-based index passed back to `RuntimeEngine::click_grid_cell`.
    pub index: usize,
    /// 1-based number displayed in the top-left corner of the cell.
    pub display_num: usize,
    pub title: String,
    pub active: bool,
    pub empty: bool,
    /// Window-local logical bounding rect `[x, y, w, h]` (already offset by `margin`).
    pub rect: [f64; 4],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NativeHudContent {
    VoiceStatus {
        label: String,
        remote_mic: bool,
        show_meter: bool,
        level: u8,
    },
    Toast {
        message: String,
        is_error: bool,
    },
    MouseMove {
        title: String,
        status: String,
        hint: String,
        exit_text: String,
        up: bool,
        down: bool,
        left: bool,
        right: bool,
        dragging: bool,
    },
    NineKey {
        title: String,
        mode_label: String,
        preview: String,
        placeholder: bool,
        candidates: Vec<NativeNineKeyCandidate>,
        hint: String,
        compact: bool,
        keypad: Vec<NativeNineKeyKey>,
        highlight: String,
    },
    Grid {
        title: String,
        cells: Vec<NativeGridCell>,
    },
    AppSwitcher {
        text: String,
    },
}

/// Complete, platform-neutral native HUD render model shared by macOS and Windows backends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeHudModel {
    /// Outer window logical width (card width + `2 * margin`).
    pub width: f64,
    /// Outer window logical height (card height + `2 * margin`).
    pub height: f64,
    pub margin: f64,
    pub corner_radius: f64,
    /// `true` only for `Grid` (accepts mouse hover/clicks); all other HUDs are click-through.
    pub clickable: bool,
    pub dark: bool,
    pub palette: NativeHudPalette,
    pub content: NativeHudContent,
}

impl NativeHudModel {
    /// Build a native HUD render model from a runtime `HudSnapshot`.
    /// Returns `None` for `Hidden` and `CheatSheet` (handled by the lazy WebView HUD).
    pub fn from_snapshot(snap: &HudSnapshot, opts: &NativeHudOptions) -> Option<Self> {
        let en = opts.english;
        let palette = NativeHudPalette::for_theme(opts.dark, opts.opacity);
        let m = HUD_CARD_MARGIN;

        match snap {
            HudSnapshot::Hidden | HudSnapshot::CheatSheet { .. } => None,

            HudSnapshot::VoiceStatus {
                label,
                remote_mic,
                show_meter,
                level,
            } => {
                let localized = localize_voice_label(label, en);
                let text_w = estimate_text_width(&localized, 13.5);
                let card_w = (16.0 + 18.0 + 10.0 + text_w + 22.0).clamp(248.0, 368.0);
                let card_h = if *show_meter { 58.0 } else { 46.0 };
                Some(Self {
                    width: (card_w + 2.0 * m).ceil(),
                    height: (card_h + 2.0 * m).ceil(),
                    margin: m,
                    corner_radius: 16.0,
                    clickable: false,
                    dark: opts.dark,
                    palette,
                    content: NativeHudContent::VoiceStatus {
                        label: localized,
                        remote_mic: *remote_mic,
                        show_meter: *show_meter,
                        level: (*level).clamp(8, 100),
                    },
                })
            }

            HudSnapshot::Toast { message, is_error } => {
                let localized = localize_hud_message(message, en);
                let max_text_w = 400.0;
                let (used_w, lines) = estimate_wrapped_box(&localized, 14.0, max_text_w);
                let card_w = (used_w + 42.0).clamp(240.0, 444.0);
                let card_h = (28.0 + (lines as f64) * 22.0).clamp(50.0, 220.0);
                Some(Self {
                    width: (card_w + 2.0 * m).ceil(),
                    height: (card_h + 2.0 * m).ceil(),
                    margin: m,
                    corner_radius: 14.0,
                    clickable: false,
                    dark: opts.dark,
                    palette,
                    content: NativeHudContent::Toast {
                        message: localized,
                        is_error: *is_error,
                    },
                })
            }

            HudSnapshot::MouseMove {
                active_dir,
                left_held,
                opener_label,
                ok_label,
                back_label,
            } => {
                let dir = active_dir.as_str();
                let up = dir.contains("up");
                let down = dir.contains("down");
                let left = dir.contains("left");
                let right = dir.contains("right");
                let dragging = *left_held;

                let ok_default = if en { "OK" } else { "确定" };
                let opener_default = if en { "Opener" } else { "触发键" };
                let ok_name = truncate_chars(
                    if ok_label.is_empty() { ok_default } else { ok_label },
                    6,
                );
                let opener_name = truncate_chars(
                    if opener_label.is_empty() { opener_default } else { opener_label },
                    8,
                );
                let back_name = truncate_chars(back_label, 6);

                let title = if en { "Mouse Move Mode" } else { "鼠标移动模式" }.to_string();
                let status = if dragging {
                    if en { "Dragging" } else { "拖拽中" }
                } else if !dir.is_empty() {
                    if en { "Moving" } else { "移动中" }
                } else if en {
                    "Active"
                } else {
                    "已开启"
                }
                .to_string();

                let hint = if en {
                    format!("D-pad moves (hold to accelerate) · {ok_name}: Click / Hold Drag / Double-Click")
                } else {
                    format!("方向键移动（长按加速） · {ok_name}左击 / 长按拖拽 / 连按双击")
                };
                let exit_text = if !back_name.is_empty() {
                    if en {
                        format!("Press \"{opener_name}\" or \"{back_name}\" to exit")
                    } else {
                        format!("再按「{opener_name}」或「{back_name}」退出")
                    }
                } else if en {
                    format!("Press \"{opener_name}\" to exit")
                } else {
                    format!("再按「{opener_name}」退出")
                };

                let hint_w = estimate_text_width(&hint, 11.5);
                let exit_w = estimate_text_width(&exit_text, 11.0);
                let main_w = hint_w.max(exit_w).max(260.0);
                let card_w = (14.0 + 58.0 + 12.0 + main_w + 18.0).clamp(360.0, 520.0);
                let card_h = 84.0;
                Some(Self {
                    width: (card_w + 2.0 * m).ceil(),
                    height: (card_h + 2.0 * m).ceil(),
                    margin: m,
                    corner_radius: 16.0,
                    clickable: false,
                    dark: opts.dark,
                    palette,
                    content: NativeHudContent::MouseMove {
                        title,
                        status,
                        hint,
                        exit_text,
                        up,
                        down,
                        left,
                        right,
                        dragging,
                    },
                })
            }

            HudSnapshot::NineKey {
                mode_label,
                draft,
                candidates,
                selected,
                symbol_mode,
                notice,
                pinyin,
                highlight,
                key_names,
            } => {
                let compact = opts.nine_key_compact;
                let title = if en { "9-Key Input" } else { "九键输入" }.to_string();
                let display_mode = match mode_label.as_str() {
                    "拼音" => if en { "Pinyin" } else { "拼音" }.to_string(),
                    "标点" => if en { "Symbols" } else { "标点" }.to_string(),
                    other => other.to_string(),
                };

                let start = (*selected / CANDIDATES_PER_PAGE) * CANDIDATES_PER_PAGE;
                let mut cand_slots = Vec::with_capacity(CANDIDATES_PER_PAGE);
                for i in 0..CANDIDATES_PER_PAGE {
                    let text = candidates.get(start + i).cloned().unwrap_or_default();
                    let empty = text.is_empty();
                    cand_slots.push(NativeNineKeyCandidate {
                        text,
                        selected: !empty && start + i == *selected,
                        empty,
                    });
                }

                let (preview, placeholder) = if *symbol_mode {
                    (
                        if en {
                            "Choose punctuation or symbol"
                        } else {
                            "选择标点和符号"
                        }
                        .to_string(),
                        false,
                    )
                } else if !draft.is_empty() {
                    if !pinyin.is_empty() {
                        (format!("{draft}  ·  {pinyin}"), false)
                    } else {
                        (draft.clone(), false)
                    }
                } else {
                    (nine_key_prompt_for_mode(mode_label, en).to_string(), true)
                };

                let hint = if !notice.is_empty() {
                    localize_hud_message(notice, en)
                } else {
                    build_nine_key_controls_hint(candidates.len(), *selected, *symbol_mode, key_names, en)
                };

                let keypad = if compact {
                    Vec::new()
                } else {
                    nine_key_keypad(en)
                };

                let (card_w, card_h) = if compact { (416.0, 162.0) } else { (556.0, 204.0) };

                Some(Self {
                    width: (card_w + 2.0 * m).ceil(),
                    height: (card_h + 2.0 * m).ceil(),
                    margin: m,
                    corner_radius: 16.0,
                    clickable: false,
                    dark: opts.dark,
                    palette,
                    content: NativeHudContent::NineKey {
                        title,
                        mode_label: display_mode,
                        preview,
                        placeholder,
                        candidates: cand_slots,
                        hint,
                        compact,
                        keypad,
                        highlight: highlight.clone(),
                    },
                })
            }

            HudSnapshot::Grid {
                title,
                cells,
                selected,
            } => {
                let card_w = 456.0;
                let pad_x = 16.0;
                let pad_top = 16.0;
                let header_h = 24.0;
                let grid_gap_top = 12.0;
                let cell_gap = 8.0;
                let cols = 3usize;
                let rows = cells.len().div_ceil(cols).max(1);
                let cell_w = (card_w - 2.0 * pad_x - cell_gap * ((cols - 1) as f64)) / (cols as f64);
                let cell_h = 74.0;
                let grid_h = (rows as f64) * cell_h + ((rows.saturating_sub(1)) as f64) * cell_gap;
                let card_h = pad_top + header_h + grid_gap_top + grid_h + 16.0;

                let grid_origin_x = m + pad_x;
                let grid_origin_y = m + pad_top + header_h + grid_gap_top;

                let mut out_cells = Vec::with_capacity(cells.len());
                for (idx, cell) in cells.iter().enumerate() {
                    let col = idx % cols;
                    let row = idx / cols;
                    let rx = grid_origin_x + (col as f64) * (cell_w + cell_gap);
                    let ry = grid_origin_y + (row as f64) * (cell_h + cell_gap);
                    out_cells.push(NativeGridCell {
                        index: idx,
                        display_num: cell.index,
                        title: localize_hud_message(&cell.title, en),
                        active: idx == *selected,
                        empty: cell.empty,
                        rect: [rx, ry, cell_w, cell_h],
                    });
                }

                let display_title = if title.trim().is_empty() {
                    if en { "9-Grid Panel" } else { "九宫格面板" }.to_string()
                } else {
                    localize_hud_message(title, en)
                };

                Some(Self {
                    width: (card_w + 2.0 * m).ceil(),
                    height: (card_h + 2.0 * m).ceil(),
                    margin: m,
                    corner_radius: 16.0,
                    clickable: true,
                    dark: opts.dark,
                    palette,
                    content: NativeHudContent::Grid {
                        title: display_title,
                        cells: out_cells,
                    },
                })
            }

            HudSnapshot::AppSwitcher => {
                let text = if en {
                    "Arrows switch apps · OK confirms · Back cancels"
                } else {
                    "方向键切换应用 · 确定键选择 · 返回键取消"
                }
                .to_string();
                let text_w = estimate_text_width(&text, 14.0);
                let card_w = (18.0 + 4.0 + 10.0 + text_w + 22.0).clamp(360.0, 480.0);
                let card_h = 54.0;
                Some(Self {
                    width: (card_w + 2.0 * m).ceil(),
                    height: (card_h + 2.0 * m).ceil(),
                    margin: m,
                    corner_radius: 16.0,
                    clickable: false,
                    dark: opts.dark,
                    palette,
                    content: NativeHudContent::AppSwitcher { text },
                })
            }
        }
    }

    /// Hit-test a window-local logical coordinate (`(0, 0)` = top-left of HUD window) against
    /// clickable Grid cells. Returns the 0-based cell index for non-empty cells.
    pub fn grid_cell_at(&self, local_x: f64, local_y: f64) -> Option<usize> {
        let NativeHudContent::Grid { cells, .. } = &self.content else {
            return None;
        };
        cells.iter().find_map(|cell| {
            if cell.empty {
                return None;
            }
            let [x, y, w, h] = cell.rect;
            (local_x >= x && local_x <= x + w && local_y >= y && local_y <= y + h)
                .then_some(cell.index)
        })
    }
}

fn nine_key_prompt_for_mode(mode_label: &str, en: bool) -> &'static str {
    match mode_label {
        "拼音" => if en { "Press digits for Pinyin" } else { "按数字键输入拼音" },
        "ABC" => if en { "Press repeatedly to cycle letters" } else { "重复按同键切换字母" },
        "123" => if en { "Enter digits" } else { "输入数字" },
        _ => if en { "Press digits to type" } else { "按数字键输入" },
    }
}

fn nine_key_keypad(en: bool) -> Vec<NativeNineKeyKey> {
    let items: [(&str, &str, &str); 12] = [
        ("1", "选词", "Pick"),
        ("2", "ABC", "ABC"),
        ("3", "DEF", "DEF"),
        ("4", "GHI", "GHI"),
        ("5", "JKL", "JKL"),
        ("6", "MNO", "MNO"),
        ("7", "PQRS", "PQRS"),
        ("8", "TUV", "TUV"),
        ("9", "WXYZ", "WXYZ"),
        ("*", "标点", "Sym"),
        ("0", "空格", "Space"),
        ("#", "切换", "Mode"),
    ];
    items
        .into_iter()
        .map(|(digit, zh, en_l)| NativeNineKeyKey {
            digit: digit.to_string(),
            letters: if en { en_l } else { zh }.to_string(),
        })
        .collect()
}

fn build_nine_key_controls_hint(
    cand_count: usize,
    selected: usize,
    symbol_mode: bool,
    names: &std::collections::BTreeMap<String, String>,
    en: bool,
) -> String {
    let mut controls = Vec::new();
    if cand_count > 0 {
        if let (Some(left), Some(right)) = (names.get("left"), names.get("right")) {
            if !left.is_empty() && !right.is_empty() {
                controls.push(format!(
                    "{}/{} {}",
                    truncate_chars(left, 5),
                    truncate_chars(right, 5),
                    if en { "Select" } else { "选择" }
                ));
            }
        }
    }
    let confirm_default = if en { "OK" } else { "确定" };
    let confirm = names
        .get("confirm")
        .filter(|s| !s.is_empty())
        .map(String::as_str)
        .unwrap_or(confirm_default);
    controls.push(format!(
        "{} {}",
        truncate_chars(confirm, 6),
        if en { "Confirm" } else { "上屏" }
    ));
    if !symbol_mode {
        if let Some(mode) = names.get("mode").filter(|s| !s.is_empty()) {
            controls.push(format!(
                "{} {}",
                truncate_chars(mode, 5),
                if en { "Mode" } else { "切换" }
            ));
        }
    }
    let exit = names.get("exit").filter(|s| !s.is_empty());
    if cand_count > CANDIDATES_PER_PAGE {
        controls.push(format!("{}/{}", selected + 1, cand_count));
    } else if cand_count == 0 && exit.is_none() {
        let back_default = if en { "Back" } else { "返回" };
        let back = names
            .get("back")
            .filter(|s| !s.is_empty())
            .map(String::as_str)
            .unwrap_or(back_default);
        controls.push(format!(
            "{} {}",
            truncate_chars(back, 7),
            if en { "Del/Exit" } else { "退格/退出" }
        ));
    }
    if let Some(exit_name) = exit {
        let prefix = if names.get("exit_mode").map(String::as_str) == Some("hold") {
            if en { "Hold " } else { "长按" }
        } else {
            ""
        };
        controls.push(format!(
            "{prefix}{} {}",
            truncate_chars(exit_name, 7),
            if en { "Exit" } else { "退出" }
        ));
    }
    controls.join("   ")
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

fn char_advance(ch: char, font_size: f64) -> f64 {
    if ch.is_ascii() {
        if ch.is_ascii_uppercase() || matches!(ch, 'm' | 'w' | 'M' | 'W' | '@' | '%') {
            font_size * 0.64
        } else if matches!(ch, 'i' | 'l' | 'I' | '1' | '.' | ',' | ':' | ';' | ' ' | '|' | '!') {
            font_size * 0.34
        } else {
            font_size * 0.56
        }
    } else {
        font_size * 1.02
    }
}

fn estimate_text_width(text: &str, font_size: f64) -> f64 {
    text.chars().map(|ch| char_advance(ch, font_size)).sum()
}

fn estimate_wrapped_box(text: &str, font_size: f64, max_line_w: f64) -> (f64, usize) {
    let mut max_seen = 0.0f64;
    let mut lines = 0usize;
    for raw_line in text.split('\n') {
        let mut cur_w = 0.0f64;
        lines += 1;
        for ch in raw_line.chars() {
            let adv = char_advance(ch, font_size);
            if cur_w > 0.0 && cur_w + adv > max_line_w {
                max_seen = max_seen.max(cur_w);
                lines += 1;
                cur_w = adv;
            } else {
                cur_w += adv;
            }
        }
        max_seen = max_seen.max(cur_w);
    }
    (max_seen, lines.max(1))
}

fn localize_voice_label(label: &str, en: bool) -> String {
    if !en {
        return label.to_string();
    }
    match label.trim() {
        "正在录音…" => "Listening…".to_string(),
        "遥控器收音中…" => "Remote mic active…".to_string(),
        "正在识别…" => "Processing…".to_string(),
        "电脑麦克风" => "Computer Mic".to_string(),
        "遥控器麦克风" => "Remote Mic".to_string(),
        other => localize_hud_message(other, true),
    }
}

/// Translate common backend HUD/toast/grid strings into English when English UI is active.
pub fn localize_hud_message(raw: &str, en: bool) -> String {
    if !en || raw.is_empty() {
        return raw.to_string();
    }
    let trimmed = raw.trim();
    match trimmed {
        "九键词库未加载（可正常使用 ABC 和数字模式）" => {
            return "Pinyin dictionary not loaded (ABC and 123 modes work normally)".to_string();
        }
        "已停止录音测试" => return "Recording test stopped.".to_string(),
        "录音测试播放完毕：请看识别软件是否写出了文字" => {
            return "Recording test finished playing — check whether your dictation app typed the text.".to_string();
        }
        "已停止当前语音会话并释放快捷键" => {
            return "Voice session stopped and shortcut released.".to_string();
        }
        "遥控器已暂停响应并释放按键（可从托盘菜单恢复）" => {
            return "Remotes paused and keys released (resume from the tray menu).".to_string();
        }
        "遥控器已恢复响应" => return "Remotes resumed.".to_string(),
        "这只遥控器不支持遥控器麦克风" => {
            return "This remote does not support a built-in remote microphone.".to_string();
        }
        "虚拟麦克风尚未就绪，请在「语音」页检查虚拟麦克风或改选「用电脑麦克风」。" => {
            return "Virtual microphone is not ready — check Voice settings or switch to Computer Microphone.".to_string();
        }
        "遥控器语音采集通道暂未就绪，请检查接收器连接或改选「用电脑麦克风」。" => {
            return "Remote voice channel is not ready — check receiver connection or switch to Computer Microphone.".to_string();
        }
        "按住语音键期间没有收到遥控器的声音。有一批接收器要松开语音键后才开始传声音，用不了「按住说话」：请到语音设置把录音方式改成「按一下开始，再按结束」再试。" => {
            return "No remote audio arrived while the voice key was held. Switch recording mode to Press to Toggle in Voice Settings and try again.".to_string();
        }
        "电脑蓝牙已关闭，遥控器麦克风暂不可用。" | "电脑蓝牙已关闭：遥控器麦克风需要打开蓝牙。" => {
            return "Bluetooth is off — remote microphone is temporarily unavailable.".to_string();
        }
        "没有蓝牙权限，遥控器麦克风不可用。"
        | "遥控器麦克风需要蓝牙权限：请在「系统设置 → 隐私与安全性 → 蓝牙」里允许 10RemoteHub。" => {
            return "Bluetooth permission is required for the remote microphone.".to_string();
        }
        _ => {}
    }

    if let Some(rest) = trimmed.strip_prefix("格位 ") {
        if rest.chars().all(|c| c.is_ascii_digit()) && !rest.is_empty() {
            return format!("Slot {rest}");
        }
    }
    if let Some(inner) = trimmed
        .strip_prefix("已切换到遥控器「")
        .and_then(|s| s.strip_suffix('」'))
    {
        return format!("Switched to remote \"{inner}\"");
    }
    if let Some(inner) = trimmed
        .strip_prefix("已切换到配置方案「")
        .and_then(|s| s.strip_suffix('」'))
        .or_else(|| {
            trimmed
                .strip_prefix("已切换到方案「")
                .and_then(|s| s.strip_suffix('」'))
        })
    {
        return format!("Switched to profile \"{inner}\"");
    }
    if let Some(inner) = trimmed
        .strip_prefix("未找到指定的音频输出设备「")
        .and_then(|s| s.strip_suffix("」，请检查音频路由设置或改选「用电脑麦克风」。"))
    {
        return format!(
            "Audio output device \"{inner}\" not found — check Voice Settings or switch to Computer Microphone."
        );
    }
    if let Some(rest) = trimmed.strip_prefix("虚拟麦克风未就绪：") {
        return format!("Virtual microphone is not ready: {rest}");
    }
    if let Some(rest) = trimmed.strip_prefix("无法触发语音输入法快捷键：") {
        return format!("Could not trigger voice shortcut: {rest}");
    }
    if let Some(rest) = trimmed.strip_prefix("释放语音快捷键失败：") {
        return format!("Failed to release voice shortcut: {rest}");
    }
    if let Some(rest) = trimmed.strip_prefix("遥控器音频写入失败：") {
        return format!("Failed to write remote audio: {rest}");
    }
    if trimmed.starts_with("应用切换器被系统拦截") {
        return "App Switcher was blocked by Windows (foreground window is elevated).".to_string();
    }
    if trimmed.starts_with("缺少辅助功能权限") {
        return "Accessibility permission is required in System Settings.".to_string();
    }
    if trimmed.starts_with("未安装虚拟麦克风") {
        return "Virtual microphone is not installed.".to_string();
    }
    if let Some(rest) = trimmed.strip_prefix("未检测到遥控器") {
        if let Some(id_end) = rest.find('）') {
            let id = rest[..id_end].trim_start_matches('（');
            return format!(
                "USB microphone for remote ({id}) not detected — check that the receiver is plugged in securely."
            );
        }
    }

    raw.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlays::HudGridCell;
    use std::collections::BTreeMap;

    #[test]
    fn hud_uses_native_splits_high_freq_overlays_from_cheatsheet() {
        assert!(!hud_uses_native(&HudSnapshot::Hidden));
        assert!(!hud_uses_native(&HudSnapshot::CheatSheet {
            remote_name: "R".into(),
            profile_name: "P".into(),
            entries: vec![],
            remote_id: "r1".into(),
            profile_id: "p1".into(),
            layer_id: String::new(),
        }));
        assert!(hud_uses_native(&HudSnapshot::AppSwitcher));
        assert!(hud_uses_native(&HudSnapshot::VoiceStatus {
            label: "正在录音…".into(),
            remote_mic: true,
            show_meter: true,
            level: 40,
        }));
        assert!(hud_uses_native(&HudSnapshot::Toast {
            message: "ok".into(),
            is_error: false,
        }));
        assert!(hud_uses_native(&HudSnapshot::MouseMove {
            active_dir: String::new(),
            left_held: false,
            opener_label: String::new(),
            ok_label: String::new(),
            back_label: String::new(),
        }));
        assert!(hud_uses_native(&HudSnapshot::NineKey {
            mode_label: "拼音".into(),
            draft: String::new(),
            candidates: vec![],
            selected: 0,
            symbol_mode: false,
            notice: String::new(),
            pinyin: String::new(),
            highlight: String::new(),
            key_names: BTreeMap::new(),
        }));
        assert!(hud_uses_native(&HudSnapshot::Grid {
            title: String::new(),
            cells: vec![],
            selected: 0,
        }));
    }

    #[test]
    fn options_parse_theme_opacity_and_compact_from_settings() {
        let mut map = Map::new();
        map.insert("theme".into(), serde_json::json!("dark"));
        map.insert(
            "input_overlays".into(),
            serde_json::json!({ "opacity": 72, "nine_compact": true }),
        );
        let opts = NativeHudOptions::from_settings(&map, true, false);
        assert!(opts.english);
        assert!(opts.dark);
        assert!((opts.opacity - 0.72).abs() < 0.001);
        assert!(opts.nine_key_compact);

        // "auto" inherits OS appearance; opacity clamps to [65%, 100%].
        map.insert("theme".into(), serde_json::json!("auto"));
        map.insert("input_overlays".into(), serde_json::json!({ "opacity": 20 }));
        let auto_opts = NativeHudOptions::from_settings(&map, false, true);
        assert!(auto_opts.dark);
        assert!((auto_opts.opacity - 0.65).abs() < 0.001);
        assert!(!auto_opts.nine_key_compact);
    }

    #[test]
    fn voice_and_toast_models_localize_and_size_cleanly() {
        let opts_en = NativeHudOptions {
            english: true,
            dark: true,
            opacity: 0.9,
            nine_key_compact: false,
        };
        let voice = NativeHudModel::from_snapshot(
            &HudSnapshot::VoiceStatus {
                label: "正在录音…".into(),
                remote_mic: true,
                show_meter: true,
                level: 2,
            },
            &opts_en,
        )
        .unwrap();
        assert!(!voice.clickable);
        assert!(voice.width >= 272.0);
        assert_eq!(voice.height, 58.0 + 24.0);
        match voice.content {
            NativeHudContent::VoiceStatus { label, level, show_meter, remote_mic } => {
                assert_eq!(label, "Listening…");
                assert_eq!(level, 8);
                assert!(show_meter);
                assert!(remote_mic);
            }
            other => panic!("unexpected content: {other:?}"),
        }

        let toast = NativeHudModel::from_snapshot(
            &HudSnapshot::Toast {
                message: "已切换到配置方案「默认方案」".into(),
                is_error: false,
            },
            &opts_en,
        )
        .unwrap();
        match toast.content {
            NativeHudContent::Toast { message, is_error } => {
                assert_eq!(message, "Switched to profile \"默认方案\"");
                assert!(!is_error);
            }
            other => panic!("unexpected content: {other:?}"),
        }
    }

    #[test]
    fn nine_key_full_vs_compact_and_pagination_match_overlay() {
        let mut key_names = BTreeMap::new();
        key_names.insert("left".into(), "左".into());
        key_names.insert("right".into(), "右".into());
        key_names.insert("confirm".into(), "确定".into());
        let snap = HudSnapshot::NineKey {
            mode_label: "拼音".into(),
            draft: "64".into(),
            candidates: vec!["你".into(), "泥".into(), "拟".into(), "逆".into(), "尼".into()],
            selected: 4,
            symbol_mode: false,
            notice: String::new(),
            pinyin: "ni".into(),
            highlight: "4".into(),
            key_names,
        };

        let full = NativeHudModel::from_snapshot(&snap, &NativeHudOptions::default()).unwrap();
        assert_eq!(full.width, 556.0 + 24.0);
        assert_eq!(full.height, 204.0 + 24.0);
        if let NativeHudContent::NineKey {
            preview,
            candidates,
            keypad,
            highlight,
            hint,
            ..
        } = full.content
        {
            assert_eq!(preview, "64  ·  ni");
            assert_eq!(keypad.len(), 12);
            assert_eq!(highlight, "4");
            assert_eq!(candidates.len(), 4);
            assert_eq!(candidates[0].text, "尼");
            assert!(candidates[0].selected);
            assert!(candidates[1].empty);
            assert!(hint.contains("5/5"));
        } else {
            panic!("expected NineKey");
        }

        let compact = NativeHudModel::from_snapshot(
            &snap,
            &NativeHudOptions {
                nine_key_compact: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(compact.width, 416.0 + 24.0);
        if let NativeHudContent::NineKey { keypad, compact: c, .. } = compact.content {
            assert!(c);
            assert!(keypad.is_empty());
        } else {
            panic!("expected compact NineKey");
        }
    }

    #[test]
    fn grid_hit_testing_clicks_only_non_empty_cells() {
        let cells: Vec<HudGridCell> = (0..9)
            .map(|i| HudGridCell {
                index: i + 1,
                title: format!("格位 {}", i + 1),
                action_kind: if i == 4 { "复制".into() } else { String::new() },
                empty: i != 4,
            })
            .collect();
        let model = NativeHudModel::from_snapshot(
            &HudSnapshot::Grid {
                title: String::new(),
                cells,
                selected: 4,
            },
            &NativeHudOptions {
                english: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(model.clickable);
        let NativeHudContent::Grid { cells, title } = &model.content else {
            panic!("expected Grid");
        };
        assert_eq!(title, "9-Grid Panel");
        assert_eq!(cells[4].title, "Slot 5");
        assert!(cells[4].active);
        let [cx, cy, cw, ch] = cells[4].rect;
        assert_eq!(model.grid_cell_at(cx + cw / 2.0, cy + ch / 2.0), Some(4));

        // Empty cell (index 0) must NOT hit-test as clickable.
        let [ex, ey, ew, eh] = cells[0].rect;
        assert_eq!(model.grid_cell_at(ex + ew / 2.0, ey + eh / 2.0), None);
        // Outside card margin must not hit-test.
        assert_eq!(model.grid_cell_at(2.0, 2.0), None);
    }

    #[test]
    fn mouse_move_and_app_switcher_build_and_roundtrip_json() {
        let mm = NativeHudModel::from_snapshot(
            &HudSnapshot::MouseMove {
                active_dir: "up_right".into(),
                left_held: true,
                opener_label: "菜单".into(),
                ok_label: "确定".into(),
                back_label: "返回".into(),
            },
            &NativeHudOptions {
                english: false,
                dark: true,
                opacity: 0.88,
                nine_key_compact: false,
            },
        )
        .unwrap();
        let json = serde_json::to_string(&mm).unwrap();
        let decoded: NativeHudModel = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, mm);
        if let NativeHudContent::MouseMove {
            up,
            right,
            down,
            left,
            dragging,
            status,
            exit_text,
            ..
        } = decoded.content
        {
            assert!(up && right && !down && !left && dragging);
            assert_eq!(status, "拖拽中");
            assert!(exit_text.contains("菜单") && exit_text.contains("返回"));
        } else {
            panic!("expected MouseMove");
        }

        let sw = NativeHudModel::from_snapshot(
            &HudSnapshot::AppSwitcher,
            &NativeHudOptions {
                english: true,
                dark: false,
                opacity: 0.92,
                nine_key_compact: false,
            },
        )
        .unwrap();
        let sw_json = serde_json::to_string(&sw).unwrap();
        let sw_dec: NativeHudModel = serde_json::from_str(&sw_json).unwrap();
        assert_eq!(sw_dec, sw);
        assert!(!sw_dec.clickable);
    }
}
