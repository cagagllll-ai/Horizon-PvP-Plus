use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use horizon_client::mod_api::{
    CommandEvent, CommandsEvent, Flow, FrameEvent, Hooks, Host, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent,
};

const MOD_ID: &str = "horizon_pvp_plus";

static CATEGORY: AtomicUsize = AtomicUsize::new(0);
static SELECTED_MODULE: AtomicUsize = AtomicUsize::new(0);
static CLOSE_REQUESTED: AtomicBool = AtomicBool::new(false);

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
        let left = rect[0] + (width - panel_w) * 0.5;
        let top = rect[1] + (height - panel_h) * 0.5;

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
            "ONE CLIENT. YOUR MODULES.",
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

        host.text(
            event.batch,
            "MODULES",
            [left + nav_w + 30.0, body_y + 12.0],
            0xFF9FA9CE,
            false,
        );
        let category = CATEGORY.load(Ordering::Relaxed);
        let mut row = 0usize;
        for (index, (name, description, group)) in MODULES.iter().enumerate() {
            if *group != category {
                continue;
            }
            let y = body_y + 42.0 + row as f32 * 58.0;
            let selected = SELECTED_MODULE.load(Ordering::Relaxed) == index;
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
            row += 1;
        }

        let selected = SELECTED_MODULE.load(Ordering::Relaxed);
        let settings_x = left + nav_w + list_w + 42.0;
        if let Some((name, description, group)) = MODULES.get(selected).filter(|m| m.2 == category)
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
            host.text(
                event.batch,
                "PLANNED — NOT ACTIVE",
                [settings_x + 10.0, body_y + 122.0],
                0xFFFFFFFF,
                false,
            );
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

        host.text(
            event.batch,
            "Prototype screen: module actions are placeholders.",
            [settings_x, top + panel_h - 38.0],
            0xFF9EA7C1,
            false,
        );
        host.text(
            event.batch,
            "Type /horizonpvp in chat to open. Tap X or press ESC to close.",
            [left + 18.0, top + panel_h - 18.0],
            0xFF9EA7C1,
            false,
        );
    }
}

impl Hooks for HorizonPvpPlus {
    fn frame(&self, host: &mut dyn Host, _event: &mut FrameEvent) {
        if CLOSE_REQUESTED.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(MOD_ID);
        }
    }

    fn commands(&self, _host: &mut dyn Host, event: &mut CommandsEvent<'_>) {
        if !event.commands.contains(&"horizonpvp") {
            event.commands.push("horizonpvp");
        }
    }

    fn command(&self, host: &mut dyn Host, event: &mut CommandEvent<'_>) -> Flow {
        if event.command.trim() == "horizonpvp" {
            let _ = host.mod_screen_open(MOD_ID);
            Flow::Cancel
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

        // The prototype intentionally consumes clicks over its own screen.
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
