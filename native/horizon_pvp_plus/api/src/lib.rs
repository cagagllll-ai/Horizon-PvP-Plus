use std::{
    collections::VecDeque,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Instant,
};

use horizon_client::mod_api::{
    CommandEvent, CommandsEvent, Corner, Flow, FrameEvent, Hooks, Host, HudEvent, KeyEvent,
    NativeMod, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    SettingsClickEvent, SettingsEvent,
};

const MOD_ID: &str = "horizon_pvp_plus";

#[cfg(test)]
fn is_right_ctrl_press(key: &str, pressed: bool) -> bool {
    key == "key.keyboard.right.control" && pressed
}

static CATEGORY: AtomicUsize = AtomicUsize::new(0);
static SELECTED_MODULE: AtomicUsize = AtomicUsize::new(0);
static MODULE_SCROLL: AtomicUsize = AtomicUsize::new(0);
static SEARCH_QUERY: Mutex<String> = Mutex::new(String::new());
static SEARCH_FOCUSED: AtomicBool = AtomicBool::new(false);
static CLOSE_REQUESTED: AtomicBool = AtomicBool::new(false);

// Keystrokes HUD state is driven by Horizon's real local input events.
static KEY_W: AtomicBool = AtomicBool::new(false);
static KEY_A: AtomicBool = AtomicBool::new(false);
static KEY_S: AtomicBool = AtomicBool::new(false);
static KEY_D: AtomicBool = AtomicBool::new(false);
static KEY_SPACE: AtomicBool = AtomicBool::new(false);
static KEY_SHIFT: AtomicBool = AtomicBool::new(false);
static KEY_CTRL: AtomicBool = AtomicBool::new(false);
static DRAG_START: Mutex<Option<[f32; 4]>> = Mutex::new(None);
static MENU_OFFSET_X: Mutex<f32> = Mutex::new(0.0);
static MENU_OFFSET_Y: Mutex<f32> = Mutex::new(0.0);

// Click timestamps are pruned every frame to calculate a rolling one-second CPS.
static CLICKS: Mutex<VecDeque<(Instant, bool)>> = Mutex::new(VecDeque::new());
static LMB_CPS: AtomicUsize = AtomicUsize::new(0);
static RMB_CPS: AtomicUsize = AtomicUsize::new(0);
static FPS: AtomicUsize = AtomicUsize::new(0);
static FRAME_TIMES: Mutex<VecDeque<Instant>> = Mutex::new(VecDeque::new());
static HUD_ANIMATION_START: OnceLock<Instant> = OnceLock::new();
static LMB_DOWN: AtomicBool = AtomicBool::new(false);
static RMB_DOWN: AtomicBool = AtomicBool::new(false);

const CATEGORIES: [&str; 7] = [
    "Combat", "Movement", "Player", "Render", "World", "Misc", "Client",
];

const MODULES: [(&str, &str, usize); 16] = [
    ("Custom Crosshair", "Reticle style and scale", 0),
    ("Hit Feedback", "Visual hit confirmation", 0),
    ("CPS Counter", "Mouse click rate display", 0),
    ("Keystrokes", "Movement key display", 1),
    ("Mouse Buttons", "Independent LMB and RMB indicators", 1),
    ("Sprint / Sneak HUD", "Movement state indicators", 1),
    ("Armor HUD", "Armor status display", 2),
    ("Potion HUD", "Active effect timers", 2),
    ("Entity Hitboxes", "Visual hitbox overlay", 3),
    ("Damage Indicators", "Visual damage feedback", 3),
    ("Coordinates", "Position and facing display", 4),
    ("Direction Compass", "Cardinal direction display", 4),
    ("FPS Counter", "Frame-rate diagnostics", 5),
    ("Ping Display", "Network latency display", 5),
    ("Theme & UI Scale", "Client appearance settings", 6),
    ("Module Profiles", "Save and switch layouts", 6),
];

pub fn hooks() -> Box<dyn Hooks> {
    Box::new(HorizonPvpPlus)
}

struct HorizonPvpPlus;

impl HorizonPvpPlus {
    fn draw_search_key(
        &self,
        host: &dyn Host,
        batch: &mut horizon_client::mod_api::HudBatch,
        label: &str,
        x: f32,
        y: f32,
        width: f32,
    ) {
        host.fill(batch, [x, y, width, 24.0], 0xCC3B4263);
        host.fill(batch, [x + 1.0, y + 1.0, width - 2.0, 22.0], 0xAA252B45);
        let text_width = label.len() as f32 * 5.0;
        host.text(
            batch,
            label,
            [x + (width - text_width).max(0.0) * 0.5, y + 8.0],
            0xFFEAF0FF,
            true,
        );
    }

    fn apply_search_key(label: &str) {
        if let Ok(mut query) = SEARCH_QUERY.lock() {
            match label {
                "DEL" => {
                    query.pop();
                }
                "CLR" => query.clear(),
                _ => {
                    if query.chars().count() < 32 {
                        query.push_str(&label.to_lowercase());
                    }
                }
            }
        }
        let query = SEARCH_QUERY
            .lock()
            .map(|value| value.to_lowercase())
            .unwrap_or_default();
        let filtered = Self::filtered_modules(CATEGORY.load(Ordering::Relaxed), &query);
        SELECTED_MODULE.store(
            filtered.first().copied().unwrap_or(usize::MAX),
            Ordering::Relaxed,
        );
        MODULE_SCROLL.store(0, Ordering::Relaxed);
    }

    fn draw(&self, host: &dyn Host, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }

        // NativeScreenView.rect is the open screen's GUI rectangle.
        // Layout values are GUI pixels and will be tuned after device testing.
        let rect = event.screen.rect;
        let width = rect[2].max(1.0);
        let height = rect[3].max(1.0);
        let panel_w = (width - 32.0).min(820.0).max(1.0);
        let panel_h = (height - 32.0).min(500.0).max(1.0);
        let (offset_x, offset_y) = (
            MENU_OFFSET_X.lock().map(|v| *v).unwrap_or(0.0),
            MENU_OFFSET_Y.lock().map(|v| *v).unwrap_or(0.0),
        );
        let left = (rect[0] + (width - panel_w) * 0.5 + offset_x)
            .clamp(rect[0], rect[0] + width - panel_w);
        let top = (rect[1] + (height - panel_h) * 0.5 + offset_y)
            .clamp(rect[1], rect[1] + height - panel_h);

        // Backdrop and main glass surface.
        host.fill(event.batch, [rect[0], rect[1], width, height], 0x66060916);
        host.fill(event.batch, [left, top, panel_w, panel_h], 0xE61A1C32);
        host.fill(event.batch, [left, top, panel_w, 48.0], 0xF0262946);
        host.fill(event.batch, [left, top + 46.0, panel_w, 2.0], 0xFF7968FF);

        host.text(
            event.batch,
            "HORIZON PvP+",
            [left + 18.0, top + 15.0],
            0xFFFFFFFF,
            true,
        );
        host.text(
            event.batch,
            "v0.1.4  /  MOBILE CLIENT",
            [left + 180.0, top + 18.0],
            0xFFB8C5F5,
            false,
        );
        host.fill(
            event.batch,
            [left + panel_w - 38.0, top + 10.0, 28.0, 28.0],
            0x664A4E70,
        );
        host.text(
            event.batch,
            "X",
            [left + panel_w - 29.0, top + 17.0],
            0xFFFFFFFF,
            true,
        );

        let nav_w = if panel_w < 500.0 { 90.0 } else { 142.0 };
        let list_w = if panel_w < 500.0 { 125.0 } else { 226.0 };
        let body_y = top + 60.0;
        let body_h = panel_h - 74.0;

        host.fill(
            event.batch,
            [left + 10.0, body_y, nav_w, body_h],
            0xAA101426,
        );
        host.fill(
            event.batch,
            [left + nav_w + 18.0, body_y, list_w, body_h],
            0xAA111629,
        );
        host.fill(
            event.batch,
            [
                left + nav_w + list_w + 28.0,
                body_y,
                (panel_w - nav_w - list_w - 46.0).max(1.0),
                body_h,
            ],
            0xAA111629,
        );

        for (i, label) in CATEGORIES.iter().enumerate() {
            let y = body_y + 12.0 + i as f32 * 34.0;
            let active = CATEGORY.load(Ordering::Relaxed) == i;
            if active {
                host.fill(
                    event.batch,
                    [left + 16.0, y - 5.0, nav_w - 12.0, 28.0],
                    0xFF6654D9,
                );
            }
            host.text(
                event.batch,
                label,
                [left + 28.0, y],
                if active { 0xFFFFFFFF } else { 0xFFB8BCD0 },
                false,
            );
        }

        let category = CATEGORY.load(Ordering::Relaxed);
        let search_query = SEARCH_QUERY
            .lock()
            .map(|query| query.to_lowercase())
            .unwrap_or_default();
        let mobile_client_settings = category == 6 && panel_w < 500.0;
        host.text(
            event.batch,
            if mobile_client_settings {
                "CLIENT"
            } else {
                "MODULES"
            },
            [left + nav_w + 30.0, body_y + 12.0],
            0xFF9FA9CE,
            false,
        );
        if !mobile_client_settings {
            let search_x = left + nav_w + 24.0;
            let search_y = body_y + 31.0;
            host.fill(
                event.batch,
                [search_x, search_y, list_w - 12.0, 27.0],
                if SEARCH_FOCUSED.load(Ordering::Relaxed) {
                    0xCC353A5D
                } else {
                    0xAA20263D
                },
            );
            let search_label = if search_query.is_empty() {
                "Search modules..."
            } else {
                // The actual query is drawn below; this keeps an empty query readable.
                ""
            };
            host.text(
                event.batch,
                search_label,
                [search_x + 8.0, search_y + 9.0],
                0xFF9EA7C1,
                false,
            );
            if !search_query.is_empty() {
                let search_display = search_query.chars().take(14).collect::<String>();
                host.text(
                    event.batch,
                    &search_display,
                    [search_x + 8.0, search_y + 9.0],
                    0xFFEAF0FF,
                    false,
                );
            }
            host.text(
                event.batch,
                "X",
                [search_x + list_w - 30.0, search_y + 9.0],
                0xFFB8C5F5,
                true,
            );
        }
        let filtered = Self::filtered_modules(category, &search_query);
        let scroll = MODULE_SCROLL.load(Ordering::Relaxed).min(filtered.len());
        let visible_rows = ((body_h - 112.0) / 58.0).max(1.0) as usize;
        if !mobile_client_settings {
            for (row, index) in filtered.iter().enumerate().skip(scroll).take(visible_rows) {
                let (name, description, _) = MODULES[*index];
                let y = body_y + 68.0 + (row - scroll) as f32 * 58.0;
                let selected = SELECTED_MODULE.load(Ordering::Relaxed) == *index;
                if selected {
                    host.fill(
                        event.batch,
                        [left + nav_w + 24.0, y - 7.0, list_w - 12.0, 50.0],
                        0xFF303454,
                    );
                }
                host.text(
                    event.batch,
                    name,
                    [left + nav_w + 34.0, y],
                    0xFFFFFFFF,
                    false,
                );
                host.text(
                    event.batch,
                    description,
                    [left + nav_w + 34.0, y + 19.0],
                    0xFF9EA7C1,
                    false,
                );
            }
            if filtered.is_empty() {
                host.text(
                    event.batch,
                    "No matching modules",
                    [left + nav_w + 30.0, body_y + 82.0],
                    0xFFB6BED6,
                    false,
                );
            }
        }

        let selected = SELECTED_MODULE.load(Ordering::Relaxed);
        let settings_x = if panel_w < 500.0 {
            left + nav_w + 26.0
        } else {
            left + nav_w + list_w + 42.0
        };
        if category == 6 {
            host.text(
                event.batch,
                "CLIENT SETTINGS",
                [settings_x, body_y + 16.0],
                0xFFFFFFFF,
                true,
            );
            host.text(
                event.batch,
                "Live controls for your PvP HUD",
                [settings_x, body_y + 37.0],
                0xFFB6BED6,
                false,
            );
            let rows = [
                format!(
                    "Keystrokes HUD: {}",
                    if Self::setting_enabled(host, "show_keystrokes") {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
                format!(
                    "Mouse Buttons: {}",
                    if Self::setting_enabled(host, "show_mouse_buttons") {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
                format!(
                    "CPS Counter: {}",
                    if Self::setting_enabled(host, "show_cps") {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
                format!(
                    "FPS Counter: {}",
                    if Self::setting(host, "show_fps", "false") == "true" {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
                format!(
                    "Performance Mode: {}",
                    if Self::setting(host, "performance_mode", "false") == "true" {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
                format!("HUD Position: {}", Self::hud_position(host)),
                format!(
                    "Coordinates HUD: {}",
                    if Self::setting(host, "show_coordinates", "false") == "true" {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
                format!(
                    "Direction Compass: {}",
                    if Self::setting(host, "show_compass", "false") == "true" {
                        "ON"
                    } else {
                        "OFF"
                    }
                ),
            ];
            let row_gap = if panel_w < 500.0 { 29.0 } else { 44.0 };
            let row_height = if panel_w < 500.0 { 26.0 } else { 38.0 };
            for (i, label) in rows.iter().enumerate() {
                let y = body_y + 58.0 + i as f32 * row_gap;
                let row_w = if panel_w < 500.0 {
                    (panel_w - nav_w - 42.0).max(90.0)
                } else {
                    (panel_w - nav_w - list_w - 66.0).max(90.0)
                };
                host.fill(
                    event.batch,
                    [settings_x, y - 4.0, row_w, row_height],
                    0xAA272C46,
                );
                host.fill(
                    event.batch,
                    [settings_x + 1.0, y - 3.0, row_w - 2.0, row_height - 2.0],
                    0x88343A58,
                );
                host.text(
                    event.batch,
                    label,
                    [settings_x + 10.0, y + 5.0],
                    0xFFEAF0FF,
                    false,
                );
            }
            host.text(
                event.batch,
                "Tap a row to toggle or cycle its value",
                [settings_x, top + panel_h - 38.0],
                0xFF9EA7C1,
                false,
            );
        } else if let Some((name, description, _group)) =
            MODULES.get(selected).filter(|m| m.2 == category)
        {
            host.text(
                event.batch,
                name,
                [settings_x, body_y + 18.0],
                0xFFFFFFFF,
                true,
            );
            host.text(
                event.batch,
                description,
                [settings_x, body_y + 42.0],
                0xFFB6BED6,
                false,
            );
            host.text(
                event.batch,
                "MODULE STATUS",
                [settings_x, body_y + 92.0],
                0xFF9FA9CE,
                false,
            );
            host.fill(
                event.batch,
                [settings_x, body_y + 112.0, 190.0, 32.0],
                0xFF3C405A,
            );
            let status = if Self::module_setting(selected).is_some() {
                "SOURCE IMPLEMENTED — DEVICE TEST PENDING"
            } else {
                "PLANNED — NOT ACTIVE"
            };
            host.text(
                event.batch,
                status,
                [settings_x + 10.0, body_y + 122.0],
                0xFFFFFFFF,
                false,
            );
            if Self::module_setting(selected).is_some() {
                let enabled = Self::module_enabled(host, selected);
                let toggle_width = (panel_w - nav_w - list_w - 66.0).clamp(80.0, 190.0);
                host.fill(
                    event.batch,
                    [settings_x, body_y + 164.0, toggle_width, 32.0],
                    if enabled { 0xFF394E67 } else { 0xFF3C405A },
                );
                host.text(
                    event.batch,
                    if enabled { "ENABLED" } else { "DISABLED" },
                    [settings_x + 9.0, body_y + 176.0],
                    0xFFFFFFFF,
                    true,
                );
            }
        } else {
            host.text(
                event.batch,
                "More modules coming soon",
                [settings_x, body_y + 24.0],
                0xFFB6BED6,
                true,
            );
            host.text(
                event.batch,
                "This category has no prototype entries yet.",
                [settings_x, body_y + 48.0],
                0xFF9EA7C1,
                false,
            );
        }

        if SEARCH_FOCUSED.load(Ordering::Relaxed) {
            let keyboard_x = left + (panel_w - 310.0) * 0.5;
            let keyboard_y = top + panel_h - 96.0;
            host.fill(
                event.batch,
                [keyboard_x, keyboard_y, 310.0, 88.0],
                0xF0181D31,
            );
            host.fill(
                event.batch,
                [keyboard_x + 1.0, keyboard_y + 1.0, 308.0, 86.0],
                0xCC252B45,
            );
            for (index, label) in ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"]
                .iter()
                .enumerate()
            {
                self.draw_search_key(
                    host,
                    event.batch,
                    label,
                    keyboard_x + 7.0 + index as f32 * 30.0,
                    keyboard_y + 8.0,
                    26.0,
                );
            }
            for (index, label) in ["A", "S", "D", "F", "G", "H", "J", "K", "L"]
                .iter()
                .enumerate()
            {
                self.draw_search_key(
                    host,
                    event.batch,
                    label,
                    keyboard_x + 22.0 + index as f32 * 30.0,
                    keyboard_y + 34.0,
                    26.0,
                );
            }
            for (index, label) in ["Z", "X", "C", "V", "B", "N", "M"].iter().enumerate() {
                self.draw_search_key(
                    host,
                    event.batch,
                    label,
                    keyboard_x + 16.0 + index as f32 * 30.0,
                    keyboard_y + 60.0,
                    26.0,
                );
            }
            self.draw_search_key(
                host,
                event.batch,
                "DEL",
                keyboard_x + 226.0,
                keyboard_y + 60.0,
                34.0,
            );
            self.draw_search_key(
                host,
                event.batch,
                "CLR",
                keyboard_x + 264.0,
                keyboard_y + 60.0,
                34.0,
            );
        }
        if !SEARCH_FOCUSED.load(Ordering::Relaxed) {
            host.text(
                event.batch,
                "Drag the header to move  |  Right Ctrl toggles the menu",
                [left + 18.0, top + panel_h - 18.0],
                0xFF9EA7C1,
                false,
            );
        }
    }

    fn setting(host: &dyn Host, key: &str, default: &str) -> String {
        host.setting(MOD_ID, key)
            .unwrap_or_else(|| default.to_owned())
    }

    fn setting_enabled(host: &dyn Host, key: &str) -> bool {
        Self::setting(host, key, "true") == "true"
    }

    fn module_setting(index: usize) -> Option<&'static str> {
        match index {
            2 => Some("show_cps"),
            3 => Some("show_keystrokes"),
            4 => Some("show_mouse_buttons"),
            10 => Some("show_coordinates"),
            11 => Some("show_compass"),
            12 => Some("show_fps"),
            _ => None,
        }
    }

    fn module_enabled(host: &dyn Host, index: usize) -> bool {
        match Self::module_setting(index) {
            Some("show_fps") | Some("show_coordinates") | Some("show_compass") => {
                Self::setting(host, Self::module_setting(index).unwrap(), "false") == "true"
            }
            Some(key) => Self::setting_enabled(host, key),
            None => false,
        }
    }

    fn toggle_module(host: &dyn Host, index: usize) {
        if let Some(key) = Self::module_setting(index) {
            let next = if Self::module_enabled(host, index) {
                "false"
            } else {
                "true"
            };
            host.set_setting(MOD_ID, key, next);
        }
    }

    fn filtered_modules(category: usize, query: &str) -> Vec<usize> {
        let query = query.to_lowercase();
        MODULES
            .iter()
            .enumerate()
            .filter_map(|(index, (name, description, group))| {
                let matches = query.is_empty()
                    || name.to_lowercase().contains(&query)
                    || description.to_lowercase().contains(&query);
                if *group == category && matches {
                    Some(index)
                } else {
                    None
                }
            })
            .collect()
    }

    fn compass_direction(yaw: f32) -> &'static str {
        const DIRECTIONS: [&str; 8] = ["S", "SW", "W", "NW", "N", "NE", "E", "SE"];
        let index = ((yaw.rem_euclid(360.0) + 22.5) / 45.0).floor() as usize % DIRECTIONS.len();
        DIRECTIONS[index]
    }

    fn hud_position(host: &dyn Host) -> &'static str {
        match Self::setting(host, "hud_position", "Top Left").as_str() {
            "Top Center" => "Top Center",
            "Top Right" => "Top Right",
            _ => "Top Left",
        }
    }

    fn hud_place(event: &mut HudEvent<'_>, position: &str, width: f32, height: f32) -> (f32, f32) {
        match position {
            "Top Right" => event.corners.place(Corner::TopRight, width, height),
            "Top Center" => {
                let (left, y) = event.corners.place(Corner::TopLeft, width, height);
                let (right, _) = event.corners.place(Corner::TopRight, width, height);
                ((left + right) * 0.5 - width * 0.5, y)
            }
            _ => event.corners.place(Corner::TopLeft, width, height),
        }
    }

    fn draw_key(
        &self,
        host: &dyn Host,
        batch: &mut horizon_client::mod_api::HudBatch,
        label: &str,
        x: f32,
        y: f32,
        width: f32,
        active: bool,
        pulse: f32,
        performance_mode: bool,
    ) {
        // Layered translucent fills create a glass tile; performance mode skips
        // the extra glow layers and reflection to minimize this mod's HUD work.
        if active && !performance_mode {
            let alpha = (34.0 + pulse * 42.0) as u32;
            let glow = (alpha << 24) | 0x007F68FF;
            let halo = (((alpha / 2) << 24) | 0x00A58BFF) as u32;
            host.fill(batch, [x - 2.0, y - 2.0, width + 4.0, 23.0], halo);
            host.fill(batch, [x - 1.0, y - 1.0, width + 2.0, 21.0], glow);
        }

        let edge = if performance_mode {
            if active { 0xFF8F80E8 } else { 0x665D668A }
        } else if active {
            0xBCAFA0FF
        } else {
            0x665D668A
        };
        let glass = if performance_mode {
            if active { 0xA34D3C9C } else { 0x56343A58 }
        } else if active {
            0xA34D3C9C
        } else {
            0x56343A58
        };
        host.fill(batch, [x, y, width, 19.0], edge);
        host.fill(batch, [x + 1.0, y + 1.0, width - 2.0, 17.0], glass);
        if !performance_mode {
            // A fine top reflection gives the tile a frosted-glass highlight.
            host.fill(
                batch,
                [x + 2.0, y + 2.0, width - 4.0, 1.0],
                if active { 0xA9E9DFFF } else { 0x4DFFFFFF },
            );
        }
        let text_width = label.len() as f32 * 5.0;
        host.text(
            batch,
            label,
            [x + (width - text_width).max(0.0) * 0.5, y + 5.0],
            if active { 0xFFFFFFFF } else { 0xDDE8F5FF },
            true,
        );
    }

    fn draw_hud(&self, host: &dyn Host, event: &mut HudEvent<'_>) {
        // Keep the overlay unobtrusive and let Horizon stack it around other HUD panels.
        let position = Self::hud_position(host);
        let performance_mode = Self::setting(host, "performance_mode", "false") == "true";
        let pulse = if performance_mode {
            0.0
        } else {
            let started = HUD_ANIMATION_START.get_or_init(Instant::now);
            let phase = started.elapsed().as_secs_f32() * std::f32::consts::TAU / 3.2;
            (phase.sin() + 1.0) * 0.5
        };
        if Self::setting_enabled(host, "show_keystrokes") {
            let (x, y) = Self::hud_place(event, position, 132.0, 110.0);
            // Translucent glass panel with a quiet violet edge and soft top reflection.
            if performance_mode {
                host.fill(event.batch, [x, y, 132.0, 110.0], 0x68101828);
            } else {
                host.fill(event.batch, [x - 1.0, y - 1.0, 134.0, 112.0], 0x665F57A8);
                host.fill(event.batch, [x, y, 112.0, 91.0], 0x68101828);
                host.fill(event.batch, [x + 1.0, y + 1.0, 130.0, 1.0], 0x38FFFFFF);
                host.fill(event.batch, [x, y, 112.0, 1.0], 0x887F70D8);
            }
            host.text(
                event.batch,
                "HORIZON  /  INPUT",
                [x + 7.0, y + 6.0],
                0xFFD8D2FF,
                true,
            );

            let key_w = 24.0;
            let gap = 4.0;
            let start_x = x + 28.0;
            let top_y = y + 21.0;
            self.draw_key(
                host,
                event.batch,
                "W",
                start_x + key_w + gap,
                top_y,
                key_w,
                KEY_W.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "A",
                start_x,
                top_y + 26.0,
                key_w,
                KEY_A.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "S",
                start_x + key_w + gap,
                top_y + 26.0,
                key_w,
                KEY_S.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "D",
                start_x + (key_w + gap) * 2.0,
                top_y + 26.0,
                key_w,
                KEY_D.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "SPACE",
                x + 6.0,
                y + 85.0,
                54.0,
                KEY_SPACE.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "SHIFT",
                x + 64.0,
                y + 85.0,
                31.0,
                KEY_SHIFT.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "CTRL",
                x + 99.0,
                y + 85.0,
                27.0,
                KEY_CTRL.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
        }
        if Self::setting(host, "show_fps", "false") == "true" {
            let (fx, fy) = Self::hud_place(event, position, 76.0, 25.0);
            if !performance_mode {
                host.fill(event.batch, [fx - 1.0, fy - 1.0, 78.0, 27.0], 0x665F57A8);
            }
            host.fill(event.batch, [fx, fy, 76.0, 25.0], 0x68101828);
            host.text(
                event.batch,
                &format!("FPS {}", FPS.load(Ordering::Relaxed)),
                [fx + 7.0, fy + 8.0],
                0xFFEAF0FF,
                true,
            );
        }
        if Self::setting(host, "show_coordinates", "false") == "true" {
            if let Some(camera) = host.camera() {
                let (px, py) = Self::hud_place(event, position, 150.0, 25.0);
                host.fill(event.batch, [px, py, 150.0, 25.0], 0x68101828);
                host.text(
                    event.batch,
                    &format!(
                        "XYZ  {:.1}  {:.1}  {:.1}",
                        camera.position[0], camera.position[1], camera.position[2]
                    ),
                    [px + 7.0, py + 8.0],
                    0xFFEAF0FF,
                    true,
                );
            }
        }
        if Self::setting(host, "show_compass", "false") == "true" {
            if let Some(camera) = host.camera() {
                let (dx, dy) = Self::hud_place(event, position, 92.0, 25.0);
                host.fill(event.batch, [dx, dy, 92.0, 25.0], 0x68101828);
                host.text(
                    event.batch,
                    &format!("FACING  {}", Self::compass_direction(camera.yaw)),
                    [dx + 7.0, dy + 8.0],
                    0xFFEAF0FF,
                    true,
                );
            }
        }
        if Self::setting_enabled(host, "show_mouse_buttons") {
            let (cx, cy) = Self::hud_place(event, position, 116.0, 27.0);
            if performance_mode {
                host.fill(event.batch, [cx, cy, 116.0, 27.0], 0x68101828);
            } else {
                host.fill(event.batch, [cx - 1.0, cy - 1.0, 118.0, 29.0], 0x665F57A8);
                host.fill(event.batch, [cx, cy, 116.0, 27.0], 0x68101828);
                host.fill(event.batch, [cx + 1.0, cy + 1.0, 114.0, 1.0], 0x38FFFFFF);
                host.fill(event.batch, [cx, cy, 2.0, 27.0], 0x887F70D8);
            }
            let lmb_down = LMB_DOWN.load(Ordering::Relaxed);
            let rmb_down = RMB_DOWN.load(Ordering::Relaxed);
            let lmb_text = if Self::setting_enabled(host, "show_cps") {
                format!("LMB {}", LMB_CPS.load(Ordering::Relaxed))
            } else {
                "LMB".to_owned()
            };
            let rmb_text = if Self::setting_enabled(host, "show_cps") {
                format!("RMB {}", RMB_CPS.load(Ordering::Relaxed))
            } else {
                "RMB".to_owned()
            };
            let tile = |batch: &mut horizon_client::mod_api::HudBatch,
                        label: &str,
                        x: f32,
                        active: bool| {
                host.fill(
                    batch,
                    [x, cy + 2.0, 54.0, 22.0],
                    if active { 0xE8AFA0FF } else { 0x665D668A },
                );
                host.fill(
                    batch,
                    [x + 1.0, cy + 3.0, 52.0, 20.0],
                    if active { 0xB34D3C9C } else { 0x56343A58 },
                );
                if active && !performance_mode {
                    host.fill(batch, [x + 1.0, cy + 3.0, 52.0, 2.0], 0x887F70D8);
                }
                host.text(batch, label, [x + 5.0, cy + 9.0], 0xFFEAF0FF, true);
            };
            tile(event.batch, &lmb_text, cx + 2.0, lmb_down);
            tile(event.batch, &rmb_text, cx + 60.0, rmb_down);
        }
    }
}

impl Hooks for HorizonPvpPlus {
    fn mods(&self, _host: &mut dyn Host, event: &mut horizon_client::mod_api::ModsEvent<'_>) {
        event.mods.push(NativeMod {
            id: MOD_ID.to_owned(),
            title: "Horizon PvP+ v0.1.4 — Module Toggles Rev 6".to_owned(),
            description: "A touch-friendly PvP HUD and client utility suite".to_owned(),
            keys: vec![[
                "open_menu".to_owned(),
                "Open Horizon PvP+ Menu".to_owned(),
                "key.keyboard.right.control".to_owned(),
            ]],
        });
    }

    fn settings(&self, host: &mut dyn Host, event: &mut SettingsEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        let position = Self::hud_position(host);
        let mouse = if Self::setting_enabled(host, "show_mouse_buttons") {
            "ON"
        } else {
            "OFF"
        };
        let cps = if Self::setting_enabled(host, "show_cps") {
            "ON"
        } else {
            "OFF"
        };
        let keys = if Self::setting_enabled(host, "show_keystrokes") {
            "ON"
        } else {
            "OFF"
        };
        let performance = if Self::setting(host, "performance_mode", "false") == "true" {
            "ON (reduced HUD effects)"
        } else {
            "OFF"
        };
        event.buttons.push("Open Horizon PvP+ Menu".to_owned());
        event.buttons.push(format!(
            "HUD Position: {position} (Top Center / Top Left / Top Right)"
        ));
        event
            .buttons
            .push(format!("Show LMB / RMB buttons: {mouse}"));
        event.buttons.push(format!("Show CPS counter: {cps}"));
        event.buttons.push(format!("Show Keystrokes HUD: {keys}"));
        event
            .buttons
            .push(format!("Performance Mode: {performance}"));
        let fps = if Self::setting(host, "show_fps", "false") == "true" {
            "ON"
        } else {
            "OFF"
        };
        event.buttons.push(format!("Show FPS Counter: {fps}"));
        event.buttons.push(format!(
            "Show Coordinates HUD: {}",
            if Self::setting(host, "show_coordinates", "false") == "true" {
                "ON"
            } else {
                "OFF"
            }
        ));
        event.buttons.push(format!(
            "Show Direction Compass: {}",
            if Self::setting(host, "show_compass", "false") == "true" {
                "ON"
            } else {
                "OFF"
            }
        ));
    }

    fn settings_click(&self, host: &mut dyn Host, event: &mut SettingsClickEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        match event.button {
            0 => {
                let _ = host.mod_screen_open(MOD_ID);
            }
            1 => {
                let current = Self::hud_position(host);
                let next = match current {
                    "Top Left" => "Top Center",
                    "Top Center" => "Top Right",
                    _ => "Top Left",
                };
                host.set_setting(MOD_ID, "hud_position", next);
            }
            2 => {
                let next = if Self::setting_enabled(host, "show_mouse_buttons") {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_mouse_buttons", next);
            }
            3 => {
                let next = if Self::setting_enabled(host, "show_cps") {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_cps", next);
            }
            4 => {
                let next = if Self::setting_enabled(host, "show_keystrokes") {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_keystrokes", next);
            }
            5 => {
                let next = if Self::setting(host, "performance_mode", "false") == "true" {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "performance_mode", next);
            }
            6 => {
                let next = if Self::setting(host, "show_fps", "false") == "true" {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_fps", next);
            }
            7 => {
                let next = if Self::setting(host, "show_coordinates", "false") == "true" {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_coordinates", next);
            }
            8 => {
                let next = if Self::setting(host, "show_compass", "false") == "true" {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_compass", next);
            }
            _ => {}
        }
    }

    fn frame(&self, host: &mut dyn Host, _event: &mut FrameEvent) {
        if CLOSE_REQUESTED.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(MOD_ID);
        }

        let now = Instant::now();
        if let Ok(mut frames) = FRAME_TIMES.lock() {
            frames.push_back(now);
            frames.retain(|at| now.duration_since(*at).as_secs_f32() < 1.0);
            FPS.store(frames.len(), Ordering::Relaxed);
        }
        if let Ok(mut clicks) = CLICKS.lock() {
            clicks.retain(|(at, _)| now.duration_since(*at).as_secs_f32() < 1.0);
            let left = clicks.iter().filter(|(_, left)| *left).count();
            let right = clicks.len().saturating_sub(left);
            LMB_CPS.store(left, Ordering::Relaxed);
            RMB_CPS.store(right, Ordering::Relaxed);
        }
    }

    fn hud(&self, host: &mut dyn Host, event: &mut HudEvent<'_>) {
        self.draw_hud(host, event);
    }

    fn key(&self, host: &mut dyn Host, event: &mut KeyEvent<'_>) {
        let pressed = event.pressed;
        let open_key = host.mod_key(MOD_ID, "open_menu", "key.keyboard.right.control");
        if event.key == open_key && pressed {
            if host.mod_screen() == Some(MOD_ID) {
                SEARCH_FOCUSED.store(false, Ordering::Relaxed);
                host.mod_screen_close(MOD_ID);
            } else {
                let _ = host.mod_screen_open(MOD_ID);
            }
            return;
        }
        match event.key {
            "key.keyboard.w" => KEY_W.store(pressed, Ordering::Relaxed),
            "key.keyboard.a" => KEY_A.store(pressed, Ordering::Relaxed),
            "key.keyboard.s" => KEY_S.store(pressed, Ordering::Relaxed),
            "key.keyboard.d" => KEY_D.store(pressed, Ordering::Relaxed),
            "key.keyboard.space" => KEY_SPACE.store(pressed, Ordering::Relaxed),
            "key.keyboard.left.shift" | "key.keyboard.right.shift" => {
                KEY_SHIFT.store(pressed, Ordering::Relaxed);
            }
            "key.keyboard.left.control" | "key.keyboard.right.control" => {
                KEY_CTRL.store(pressed, Ordering::Relaxed);
            }
            "key.mouse.left" => {
                LMB_DOWN.store(pressed, Ordering::Relaxed);
                if pressed {
                    if let Ok(mut clicks) = CLICKS.lock() {
                        clicks.push_back((Instant::now(), true));
                    }
                }
            }
            "key.mouse.right" => {
                RMB_DOWN.store(pressed, Ordering::Relaxed);
                if pressed {
                    if let Ok(mut clicks) = CLICKS.lock() {
                        clicks.push_back((Instant::now(), false));
                    }
                }
            }
            _ => {}
        }
    }

    fn commands(&self, _host: &mut dyn Host, event: &mut CommandsEvent<'_>) {
        if !event.commands.contains(&"horizonpvp") {
            event.commands.push("horizonpvp");
        }
    }

    fn command(&self, host: &mut dyn Host, event: &mut CommandEvent<'_>) -> Flow {
        if event.command.trim() == "horizonpvp" {
            if host.mod_screen_open(MOD_ID) {
                Flow::Cancel
            } else {
                Flow::Continue
            }
        } else {
            Flow::Continue
        }
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn Host,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        match event.key {
            "key.keyboard.escape" => {
                CLOSE_REQUESTED.store(true, Ordering::Relaxed);
                SEARCH_FOCUSED.store(false, Ordering::Relaxed);
                Flow::Cancel
            }
            "key.keyboard.backspace" if SEARCH_FOCUSED.load(Ordering::Relaxed) => {
                if let Ok(mut query) = SEARCH_QUERY.lock() {
                    query.pop();
                }
                let query = SEARCH_QUERY
                    .lock()
                    .map(|value| value.to_lowercase())
                    .unwrap_or_default();
                let filtered = Self::filtered_modules(CATEGORY.load(Ordering::Relaxed), &query);
                SELECTED_MODULE.store(
                    filtered.first().copied().unwrap_or(usize::MAX),
                    Ordering::Relaxed,
                );
                MODULE_SCROLL.store(0, Ordering::Relaxed);
                Flow::Cancel
            }
            "key.keyboard.enter" => {
                SEARCH_FOCUSED.store(false, Ordering::Relaxed);
                Flow::Cancel
            }
            _ => Flow::Cancel,
        }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn Host,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) || !SEARCH_FOCUSED.load(Ordering::Relaxed) {
            return Flow::Cancel;
        }
        if !event.c.is_control() {
            if let Ok(mut query) = SEARCH_QUERY.lock() {
                if query.chars().count() < 32 {
                    query.push(event.c);
                }
            }
            let query = SEARCH_QUERY
                .lock()
                .map(|value| value.to_lowercase())
                .unwrap_or_default();
            let filtered = Self::filtered_modules(CATEGORY.load(Ordering::Relaxed), &query);
            SELECTED_MODULE.store(
                filtered.first().copied().unwrap_or(usize::MAX),
                Ordering::Relaxed,
            );
            MODULE_SCROLL.store(0, Ordering::Relaxed);
        }
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn Host,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if SEARCH_FOCUSED.load(Ordering::Relaxed) {
            return Flow::Continue;
        }
        let rect = event.screen.rect;
        let width = rect[2].max(1.0);
        let height = rect[3].max(1.0);
        let panel_w = (width - 32.0).min(820.0).max(1.0);
        let panel_h = (height - 32.0).min(500.0).max(1.0);
        let (offset_x, offset_y) = (
            MENU_OFFSET_X.lock().map(|value| *value).unwrap_or(0.0),
            MENU_OFFSET_Y.lock().map(|value| *value).unwrap_or(0.0),
        );
        let left = (rect[0] + (width - panel_w) * 0.5 + offset_x)
            .clamp(rect[0], rect[0] + width - panel_w);
        let top = (rect[1] + (height - panel_h) * 0.5 + offset_y)
            .clamp(rect[1], rect[1] + height - panel_h);
        let nav_w = if panel_w < 500.0 { 90.0 } else { 142.0 };
        let list_w = if panel_w < 500.0 { 125.0 } else { 226.0 };
        let body_y = top + 60.0;
        let body_h = panel_h - 74.0;
        let [mouse_x, mouse_y] = event.screen.mouse;
        let category = CATEGORY.load(Ordering::Relaxed);
        if category == 6 && panel_w < 500.0 {
            return Flow::Continue;
        }
        if mouse_x < left + nav_w + 18.0
            || mouse_x > left + nav_w + list_w + 18.0
            || mouse_y < body_y + 62.0
            || mouse_y > body_y + body_h
        {
            return Flow::Continue;
        }
        let query = SEARCH_QUERY
            .lock()
            .map(|value| value.to_lowercase())
            .unwrap_or_default();
        let filtered = Self::filtered_modules(category, &query);
        let visible_rows = ((body_h - 112.0) / 58.0).max(1.0) as usize;
        let max_scroll = filtered.len().saturating_sub(visible_rows);
        let delta = if event.scroll[1] < 0.0 {
            1isize
        } else if event.scroll[1] > 0.0 {
            -1isize
        } else {
            0isize
        };
        let current = MODULE_SCROLL.load(Ordering::Relaxed) as isize;
        MODULE_SCROLL.store(
            (current + delta).clamp(0, max_scroll as isize) as usize,
            Ordering::Relaxed,
        );
        Flow::Cancel
    }

    fn screen_render_post(&self, host: &dyn Host, event: &mut ScreenRenderPostEvent<'_>) {
        if event.screen.id == "mod" {
            self.draw(host, event);
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn Host,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) || event.button != 0 {
            return Flow::Continue;
        }
        if let Ok(mut drag) = DRAG_START.lock() {
            if let Some([start_x, start_y, offset_x, offset_y]) = drag.take() {
                if let Ok(mut x) = MENU_OFFSET_X.lock() {
                    *x = offset_x + event.screen.mouse[0] - start_x;
                }
                if let Ok(mut y) = MENU_OFFSET_Y.lock() {
                    *y = offset_y + event.screen.mouse[1] - start_y;
                }
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn Host,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if event.button != 0 {
            return Flow::Continue;
        }

        let [mouse_x, mouse_y] = event.screen.mouse;
        let rect = event.screen.rect;
        let width = rect[2].max(1.0);
        let height = rect[3].max(1.0);
        let panel_w = (width - 32.0).min(820.0).max(1.0);
        let panel_h = (height - 32.0).min(500.0).max(1.0);
        let (offset_x, offset_y) = (
            MENU_OFFSET_X.lock().map(|v| *v).unwrap_or(0.0),
            MENU_OFFSET_Y.lock().map(|v| *v).unwrap_or(0.0),
        );
        let left = (rect[0] + (width - panel_w) * 0.5 + offset_x)
            .clamp(rect[0], rect[0] + width - panel_w);
        let top = (rect[1] + (height - panel_h) * 0.5 + offset_y)
            .clamp(rect[1], rect[1] + height - panel_h);

        let nav_w = if panel_w < 500.0 { 90.0 } else { 142.0 };
        let list_w = if panel_w < 500.0 { 125.0 } else { 226.0 };
        let body_y = top + 60.0;
        let body_h = panel_h - 74.0;

        if mouse_x >= left + 12.0
            && mouse_x <= left + panel_w - 48.0
            && mouse_y >= top + 4.0
            && mouse_y <= top + 44.0
        {
            if let Ok(mut drag) = DRAG_START.lock() {
                *drag = Some([mouse_x, mouse_y, offset_x, offset_y]);
            }
            return Flow::Cancel;
        }

        if mouse_x >= left + panel_w - 42.0
            && mouse_x <= left + panel_w - 8.0
            && mouse_y >= top + 8.0
            && mouse_y <= top + 42.0
        {
            SEARCH_FOCUSED.store(false, Ordering::Relaxed);
            CLOSE_REQUESTED.store(true, Ordering::Relaxed);
            return Flow::Cancel;
        }

        if SEARCH_FOCUSED.load(Ordering::Relaxed) {
            let keyboard_x = left + (panel_w - 310.0) * 0.5;
            let keyboard_y = top + panel_h - 96.0;
            let row = if mouse_y >= keyboard_y + 8.0 && mouse_y <= keyboard_y + 32.0 {
                Some(0usize)
            } else if mouse_y >= keyboard_y + 34.0 && mouse_y <= keyboard_y + 58.0 {
                Some(1usize)
            } else if mouse_y >= keyboard_y + 60.0 && mouse_y <= keyboard_y + 84.0 {
                Some(2usize)
            } else {
                None
            };
            if let Some(row) =
                row.filter(|_| mouse_x >= keyboard_x && mouse_x <= keyboard_x + 310.0)
            {
                let label = if row == 0 {
                    let index = ((mouse_x - keyboard_x - 7.0) / 30.0).floor() as isize;
                    if (0..10).contains(&index)
                        && mouse_x >= keyboard_x + 7.0 + index as f32 * 30.0
                        && mouse_x <= keyboard_x + 33.0 + index as f32 * 30.0
                    {
                        Some(["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"][index as usize])
                    } else {
                        None
                    }
                } else if row == 1 {
                    let index = ((mouse_x - keyboard_x - 22.0) / 30.0).floor() as isize;
                    if (0..9).contains(&index)
                        && mouse_x >= keyboard_x + 22.0 + index as f32 * 30.0
                        && mouse_x <= keyboard_x + 48.0 + index as f32 * 30.0
                    {
                        Some(["A", "S", "D", "F", "G", "H", "J", "K", "L"][index as usize])
                    } else {
                        None
                    }
                } else {
                    let index = ((mouse_x - keyboard_x - 16.0) / 30.0).floor() as isize;
                    if (0..7).contains(&index)
                        && mouse_x >= keyboard_x + 16.0 + index as f32 * 30.0
                        && mouse_x <= keyboard_x + 42.0 + index as f32 * 30.0
                    {
                        Some(["Z", "X", "C", "V", "B", "N", "M"][index as usize])
                    } else if mouse_x >= keyboard_x + 226.0 && mouse_x <= keyboard_x + 260.0 {
                        Some("DEL")
                    } else if mouse_x >= keyboard_x + 264.0 && mouse_x <= keyboard_x + 298.0 {
                        Some("CLR")
                    } else {
                        None
                    }
                };
                if let Some(label) = label {
                    Self::apply_search_key(label);
                }
                return Flow::Cancel;
            }
            let search_left = left + nav_w + 24.0;
            let search_top = body_y + 31.0;
            if mouse_x < search_left
                || mouse_x > search_left + list_w - 12.0
                || mouse_y < search_top
                || mouse_y > search_top + 27.0
            {
                SEARCH_FOCUSED.store(false, Ordering::Relaxed);
            }
        }

        if mouse_x >= left + 16.0
            && mouse_x <= left + nav_w + 4.0
            && mouse_y >= body_y
            && mouse_y <= body_y + 7.0 * 34.0 + 12.0
        {
            let row = ((mouse_y - body_y - 12.0) / 34.0).floor().max(0.0) as usize;
            if row < CATEGORIES.len() {
                CATEGORY.store(row, Ordering::Relaxed);
                MODULE_SCROLL.store(0, Ordering::Relaxed);
                SEARCH_FOCUSED.store(false, Ordering::Relaxed);
                let query = SEARCH_QUERY
                    .lock()
                    .map(|value| value.to_lowercase())
                    .unwrap_or_default();
                let filtered = Self::filtered_modules(row, &query);
                SELECTED_MODULE.store(
                    filtered.first().copied().unwrap_or(usize::MAX),
                    Ordering::Relaxed,
                );
            }
            return Flow::Cancel;
        }

        let selected = SELECTED_MODULE.load(Ordering::Relaxed);
        if CATEGORY.load(Ordering::Relaxed) != 6
            && Self::module_setting(selected).is_some()
            && mouse_x >= left + nav_w + list_w + 36.0
            && mouse_x <= left + panel_w - 12.0
            && mouse_y >= body_y + 154.0
            && mouse_y <= body_y + 200.0
        {
            Self::toggle_module(host, selected);
            return Flow::Cancel;
        }

        if !(CATEGORY.load(Ordering::Relaxed) == 6 && panel_w < 500.0)
            && mouse_x >= left + nav_w + 24.0
            && mouse_x <= left + nav_w + list_w + 12.0
            && mouse_y >= body_y + 29.0
            && mouse_y <= body_y + 58.0
        {
            if mouse_x >= left + nav_w + list_w - 22.0 {
                if let Ok(mut query) = SEARCH_QUERY.lock() {
                    query.clear();
                }
                let filtered = Self::filtered_modules(CATEGORY.load(Ordering::Relaxed), "");
                SELECTED_MODULE.store(
                    filtered.first().copied().unwrap_or(usize::MAX),
                    Ordering::Relaxed,
                );
                MODULE_SCROLL.store(0, Ordering::Relaxed);
                SEARCH_FOCUSED.store(false, Ordering::Relaxed);
            } else {
                SEARCH_FOCUSED.store(true, Ordering::Relaxed);
            }
            return Flow::Cancel;
        }

        if CATEGORY.load(Ordering::Relaxed) == 6
            && mouse_x
                >= (if panel_w < 500.0 {
                    left + nav_w + 20.0
                } else {
                    left + nav_w + list_w + 36.0
                })
            && mouse_x <= left + panel_w - 12.0
            && mouse_y >= body_y + 55.0
            && mouse_y <= body_y + 55.0 + 8.0 * (if panel_w < 500.0 { 29.0 } else { 44.0 })
        {
            let row_gap = if panel_w < 500.0 { 29.0 } else { 44.0 };
            let row = ((mouse_y - body_y - 55.0) / row_gap).floor() as usize;
            match row {
                0 => host.set_setting(
                    MOD_ID,
                    "show_keystrokes",
                    if Self::setting_enabled(host, "show_keystrokes") {
                        "false"
                    } else {
                        "true"
                    },
                ),
                1 => host.set_setting(
                    MOD_ID,
                    "show_mouse_buttons",
                    if Self::setting_enabled(host, "show_mouse_buttons") {
                        "false"
                    } else {
                        "true"
                    },
                ),
                2 => host.set_setting(
                    MOD_ID,
                    "show_cps",
                    if Self::setting_enabled(host, "show_cps") {
                        "false"
                    } else {
                        "true"
                    },
                ),
                3 => host.set_setting(
                    MOD_ID,
                    "show_fps",
                    if Self::setting(host, "show_fps", "false") == "true" {
                        "false"
                    } else {
                        "true"
                    },
                ),
                4 => host.set_setting(
                    MOD_ID,
                    "performance_mode",
                    if Self::setting(host, "performance_mode", "false") == "true" {
                        "false"
                    } else {
                        "true"
                    },
                ),
                5 => {
                    let next = match Self::hud_position(host) {
                        "Top Left" => "Top Center",
                        "Top Center" => "Top Right",
                        _ => "Top Left",
                    };
                    host.set_setting(MOD_ID, "hud_position", next);
                }
                6 => host.set_setting(
                    MOD_ID,
                    "show_coordinates",
                    if Self::setting(host, "show_coordinates", "false") == "true" {
                        "false"
                    } else {
                        "true"
                    },
                ),
                7 => host.set_setting(
                    MOD_ID,
                    "show_compass",
                    if Self::setting(host, "show_compass", "false") == "true" {
                        "false"
                    } else {
                        "true"
                    },
                ),
                _ => {}
            }
            return Flow::Cancel;
        }

        if !(CATEGORY.load(Ordering::Relaxed) == 6 && panel_w < 500.0)
            && mouse_x >= left + nav_w + 24.0
            && mouse_x <= left + nav_w + list_w + 12.0
            && mouse_y >= body_y + 62.0
            && mouse_y <= body_y + body_h
        {
            let query = SEARCH_QUERY
                .lock()
                .map(|value| value.to_lowercase())
                .unwrap_or_default();
            let filtered = Self::filtered_modules(CATEGORY.load(Ordering::Relaxed), &query);
            let row = ((mouse_y - body_y - 68.0) / 58.0).floor().max(0.0) as usize
                + MODULE_SCROLL.load(Ordering::Relaxed);
            if let Some(index) = filtered.get(row) {
                SELECTED_MODULE.store(*index, Ordering::Relaxed);
            }
            SEARCH_FOCUSED.store(false, Ordering::Relaxed);
            return Flow::Cancel;
        }

        SEARCH_FOCUSED.store(false, Ordering::Relaxed);
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::{CATEGORIES, HorizonPvpPlus, MODULES, is_right_ctrl_press};

    #[test]
    fn right_control_toggle_requires_exact_key_and_key_down() {
        assert!(is_right_ctrl_press("key.keyboard.right.control", true));
        assert!(!is_right_ctrl_press("key.keyboard.right.control", false));
        assert!(!is_right_ctrl_press("key.keyboard.left.control", true));
        assert!(!is_right_ctrl_press("key.keyboard.right.alt", true));
    }

    #[test]
    fn module_search_filters_by_category_and_case_insensitive_text() {
        assert_eq!(HorizonPvpPlus::filtered_modules(4, "coord"), vec![10]);
        assert_eq!(HorizonPvpPlus::filtered_modules(4, "DIRECTION"), vec![11]);
        assert!(HorizonPvpPlus::filtered_modules(0, "not-a-module").is_empty());
    }

    #[test]
    fn compass_heading_maps_minecraft_yaw_to_cardinal_directions() {
        assert_eq!(HorizonPvpPlus::compass_direction(0.0), "S");
        assert_eq!(HorizonPvpPlus::compass_direction(90.0), "W");
        assert_eq!(HorizonPvpPlus::compass_direction(180.0), "N");
        assert_eq!(HorizonPvpPlus::compass_direction(270.0), "E");
        assert_eq!(HorizonPvpPlus::compass_direction(-90.0), "E");
    }

    #[test]
    fn catalog_entries_have_valid_categories_and_labels() {
        assert_eq!(MODULES.len(), 16);
        for (name, description, category) in MODULES {
            assert!(!name.trim().is_empty());
            assert!(!description.trim().is_empty());
            assert!(category < CATEGORIES.len());
        }
    }

    #[test]
    fn every_category_has_at_least_one_module() {
        for category in 0..CATEGORIES.len() {
            assert!(
                MODULES.iter().any(|module| module.2 == category),
                "empty category: {}",
                CATEGORIES[category]
            );
        }
    }
}
