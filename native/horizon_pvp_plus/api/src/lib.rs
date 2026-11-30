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
    NativeMod, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent,
    SettingsClickEvent, SettingsEvent,
};

const MOD_ID: &str = "horizon_pvp_plus";

static CATEGORY: AtomicUsize = AtomicUsize::new(0);
static SELECTED_MODULE: AtomicUsize = AtomicUsize::new(0);
static CLOSE_REQUESTED: AtomicBool = AtomicBool::new(false);

// Keystrokes HUD state is driven by Horizon's real local input events.
static KEY_W: AtomicBool = AtomicBool::new(false);
static KEY_A: AtomicBool = AtomicBool::new(false);
static KEY_S: AtomicBool = AtomicBool::new(false);
static KEY_D: AtomicBool = AtomicBool::new(false);
static KEY_SPACE: AtomicBool = AtomicBool::new(false);

// Click timestamps are pruned every frame to calculate a rolling one-second CPS.
static CLICKS: Mutex<VecDeque<(Instant, bool)>> = Mutex::new(VecDeque::new());
static LMB_CPS: AtomicUsize = AtomicUsize::new(0);
static RMB_CPS: AtomicUsize = AtomicUsize::new(0);
static HUD_ANIMATION_START: OnceLock<Instant> = OnceLock::new();
static LMB_DOWN: AtomicBool = AtomicBool::new(false);
static RMB_DOWN: AtomicBool = AtomicBool::new(false);

const CATEGORIES: [&str; 7] = [
    "Combat", "Movement", "Player", "Render", "World", "Misc", "Client",
];

const MODULES: [(&str, &str, usize); 15] = [
    ("Custom Crosshair", "Reticle style and scale", 0),
    ("Hit Feedback", "Visual hit confirmation", 0),
    ("CPS Counter", "Mouse click rate display", 0),
    ("Keystrokes", "Movement key display", 1),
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
    fn setting(host: &dyn Host, key: &str, default: &str) -> String {
        host.setting(MOD_ID, key)
            .unwrap_or_else(|| default.to_owned())
    }

    fn setting_enabled(host: &dyn Host, key: &str) -> bool {
        Self::setting(host, key, "true") == "true"
    }

    fn hud_corner(host: &dyn Host) -> Corner {
        match Self::setting(host, "hud_corner", "Bottom Left").as_str() {
            "Top Left" => Corner::TopLeft,
            "Top Right" => Corner::TopRight,
            "Bottom Right" => Corner::BottomRight,
            _ => Corner::BottomLeft,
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
        let corner = Self::hud_corner(host);
        let performance_mode = Self::setting(host, "performance_mode", "false") == "true";
        let pulse = if performance_mode {
            0.0
        } else {
            let started = HUD_ANIMATION_START.get_or_init(Instant::now);
            let phase = started.elapsed().as_secs_f32() * std::f32::consts::TAU / 3.2;
            (phase.sin() + 1.0) * 0.5
        };
        if Self::setting_enabled(host, "show_keystrokes") {
            let (x, y) = event.corners.place(corner, 112.0, 91.0);
            // Translucent glass panel with a quiet violet edge and soft top reflection.
            if performance_mode {
                host.fill(event.batch, [x, y, 112.0, 91.0], 0x68101828);
            } else {
                host.fill(event.batch, [x - 1.0, y - 1.0, 114.0, 93.0], 0x665F57A8);
                host.fill(event.batch, [x, y, 112.0, 91.0], 0x68101828);
                host.fill(event.batch, [x + 1.0, y + 1.0, 110.0, 1.0], 0x38FFFFFF);
                host.fill(event.batch, [x, y, 112.0, 1.0], 0x887F70D8);
            }
            host.text(
                event.batch,
                "HORIZON  /  INPUT",
                [x + 7.0, y + 6.0],
                0xFFD8D2FF,
                true,
            );

            let key_w = 22.0;
            let gap = 3.0;
            let start_x = x + 20.0;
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
                top_y + key_w,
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
                top_y + key_w,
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
                top_y + key_w,
                key_w,
                KEY_D.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
            self.draw_key(
                host,
                event.batch,
                "SPACE",
                x + 7.0,
                y + 70.0,
                98.0,
                KEY_SPACE.load(Ordering::Relaxed),
                pulse,
                performance_mode,
            );
        }
        if Self::setting_enabled(host, "show_mouse_buttons") {
            let (cx, cy) = event.corners.place(corner, 116.0, 27.0);
            if performance_mode {
                host.fill(event.batch, [cx, cy, 116.0, 27.0], 0x68101828);
            } else {
                host.fill(event.batch, [cx - 1.0, cy - 1.0, 118.0, 29.0], 0x665F57A8);
                host.fill(event.batch, [cx, cy, 116.0, 27.0], 0x68101828);
                host.fill(event.batch, [cx + 1.0, cy + 1.0, 114.0, 1.0], 0x38FFFFFF);
                host.fill(event.batch, [cx, cy, 2.0, 27.0], 0x887F70D8);
            }
            let lmb = LMB_CPS.load(Ordering::Relaxed);
            let rmb = RMB_CPS.load(Ordering::Relaxed);
            let label = if Self::setting_enabled(host, "show_cps") {
                format!("LMB {lmb}  |  RMB {rmb} CPS")
            } else {
                "LMB  |  RMB".to_owned()
            };
            let click_glow = if !performance_mode
                && (LMB_DOWN.load(Ordering::Relaxed) || RMB_DOWN.load(Ordering::Relaxed))
            {
                0x887F70D8
            } else {
                0x00FFFFFF
            };
            if click_glow != 0 {
                host.fill(event.batch, [cx, cy, 116.0, 1.0], click_glow);
            }
            host.text(
                event.batch,
                &label,
                [cx + 7.0, cy + 9.0],
                0xFFEAF0FFFF,
                true,
            );
        }
    }
}

impl Hooks for HorizonPvpPlus {
    fn mods(&self, _host: &mut dyn Host, event: &mut horizon_client::mod_api::ModsEvent<'_>) {
        event.mods.push(NativeMod {
            id: MOD_ID.to_owned(),
            title: "Horizon PvP Plus 0.1.0".to_owned(),
            description: "A touch-friendly PvP HUD and client utility suite".to_owned(),
            keys: vec![],
        });
    }

    fn settings(&self, host: &mut dyn Host, event: &mut SettingsEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        let corner = Self::setting(host, "hud_corner", "Bottom Left");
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
        event.buttons.push(format!("Corner: {corner}"));
        event
            .buttons
            .push(format!("Show LMB / RMB buttons: {mouse}"));
        event.buttons.push(format!("Show CPS counter: {cps}"));
        event.buttons.push(format!("Show Keystrokes HUD: {keys}"));
        event
            .buttons
            .push(format!("Performance Mode: {performance}"));
    }

    fn settings_click(&self, host: &mut dyn Host, event: &mut SettingsClickEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        match event.button {
            0 => {
                let current = Self::setting(host, "hud_corner", "Bottom Left");
                let next = match current.as_str() {
                    "Bottom Left" => "Bottom Right",
                    "Bottom Right" => "Top Right",
                    "Top Right" => "Top Left",
                    _ => "Bottom Left",
                };
                host.set_setting(MOD_ID, "hud_corner", next);
            }
            1 => {
                let next = if Self::setting_enabled(host, "show_mouse_buttons") {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_mouse_buttons", next);
            }
            2 => {
                let next = if Self::setting_enabled(host, "show_cps") {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_cps", next);
            }
            3 => {
                let next = if Self::setting_enabled(host, "show_keystrokes") {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "show_keystrokes", next);
            }
            4 => {
                let next = if Self::setting(host, "performance_mode", "false") == "true" {
                    "false"
                } else {
                    "true"
                };
                host.set_setting(MOD_ID, "performance_mode", next);
            }
            _ => {}
        }
    }

    fn frame(&self, host: &mut dyn Host, _event: &mut FrameEvent) {
        if CLOSE_REQUESTED.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(MOD_ID);
        }

        let now = Instant::now();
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
        match event.key {
            "key.keyboard.w" => KEY_W.store(pressed, Ordering::Relaxed),
            "key.keyboard.a" => KEY_A.store(pressed, Ordering::Relaxed),
            "key.keyboard.s" => KEY_S.store(pressed, Ordering::Relaxed),
            "key.keyboard.d" => KEY_D.store(pressed, Ordering::Relaxed),
            "key.keyboard.space" => KEY_SPACE.store(pressed, Ordering::Relaxed),
            "key.keyboard.right.control" => {
                if pressed {
                    if host.mod_screen() == Some(MOD_ID) {
                        host.mod_screen_close(MOD_ID);
                    } else {
                        let _ = host.mod_screen_open(MOD_ID);
                    }
                }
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
        if host.mod_screen() == Some(MOD_ID) && event.key == "key.keyboard.escape" {
            CLOSE_REQUESTED.store(true, Ordering::Relaxed);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_render_post(&self, host: &dyn Host, event: &mut ScreenRenderPostEvent<'_>) {
        if event.screen.id == "mod" {
            self.draw(host, event);
        }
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
            return Flow::Cancel;
        }

        let [mouse_x, mouse_y] = event.screen.mouse;
        let rect = event.screen.rect;
        let width = rect[2].max(1.0);
        let height = rect[3].max(1.0);
        let panel_w = (width - 32.0).min(820.0).max(1.0);
        let panel_h = (height - 32.0).min(500.0).max(1.0);
        let left = rect[0] + (width - panel_w) * 0.5;
        let top = rect[1] + (height - panel_h) * 0.5;

        let nav_w = if panel_w < 500.0 { 90.0 } else { 142.0 };
        let list_w = if panel_w < 500.0 { 125.0 } else { 226.0 };
        let body_y = top + 60.0;

        if mouse_x >= left + panel_w - 42.0
            && mouse_x <= left + panel_w - 8.0
            && mouse_y >= top + 8.0
            && mouse_y <= top + 42.0
        {
            CLOSE_REQUESTED.store(true, Ordering::Relaxed);
            return Flow::Cancel;
        }

        if mouse_x >= left + 16.0
            && mouse_x <= left + nav_w + 4.0
            && mouse_y >= body_y
            && mouse_y <= body_y + 7.0 * 34.0 + 12.0
        {
            let row = ((mouse_y - body_y - 12.0) / 34.0).floor().max(0.0) as usize;
            if row < CATEGORIES.len() {
                CATEGORY.store(row, Ordering::Relaxed);
                if let Some(first) = MODULES.iter().position(|m| m.2 == row) {
                    SELECTED_MODULE.store(first, Ordering::Relaxed);
                } else {
                    SELECTED_MODULE.store(usize::MAX, Ordering::Relaxed);
                }
            }
            return Flow::Cancel;
        }

        if mouse_x >= left + nav_w + 24.0
            && mouse_x <= left + nav_w + list_w + 12.0
            && mouse_y >= body_y + 34.0
            && mouse_y <= body_y + 34.0 + MODULES.len() as f32 * 58.0
        {
            let row = ((mouse_y - body_y - 34.0) / 58.0).floor().max(0.0) as usize;
            if let Some(index) = MODULES
                .iter()
                .enumerate()
                .filter(|(_, module)| module.2 == CATEGORY.load(Ordering::Relaxed))
                .map(|(index, _)| index)
                .nth(row)
            {
                SELECTED_MODULE.store(index, Ordering::Relaxed);
            }
            return Flow::Cancel;
        }

        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::{CATEGORIES, MODULES};

    #[test]
    fn catalog_entries_have_valid_categories_and_labels() {
        assert_eq!(MODULES.len(), 15);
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
