use horizon_mod_sdk::{
    Mod, Registration,
    storage,
    ui::{self, ButtonWidget, ListWidget, Screen, TextWidget, Widget},
};

const CATEGORY_LIST: u32 = 1;
const MODULE_LIST: u32 = 2;
const TOGGLE_BUTTON: u32 = 3;
const STATUS_TEXT: u32 = 4;

#[derive(Clone, Copy)]
struct ModuleInfo {
    name: &'static str,
    category: usize,
    description: &'static str,
}

const CATEGORIES: [&str; 7] = [
    "Combat", "Movement", "Player", "Render", "World", "Misc", "Client",
];

// This first pass is deliberately honest: entries are visible in the menu,
// but only the client shell is implemented. Feature modules are future work.
const MODULES: [ModuleInfo; 12] = [
    ModuleInfo { name: "Custom Crosshair", category: 0, description: "Customizable center reticle" },
    ModuleInfo { name: "Hit Feedback", category: 0, description: "Visual hit confirmation" },
    ModuleInfo { name: "Keystrokes", category: 1, description: "Movement key display" },
    ModuleInfo { name: "Mouse CPS", category: 1, description: "Left and right click rate" },
    ModuleInfo { name: "Armor HUD", category: 2, description: "Armor status display" },
    ModuleInfo { name: "Potion HUD", category: 2, description: "Active effect display" },
    ModuleInfo { name: "Entity Visuals", category: 3, description: "Supported visual indicators" },
    ModuleInfo { name: "Particles", category: 3, description: "Particle visibility options" },
    ModuleInfo { name: "Coordinates", category: 4, description: "Position and direction HUD" },
    ModuleInfo { name: "World Info", category: 4, description: "World and environment details" },
    ModuleInfo { name: "Performance", category: 5, description: "Client performance diagnostics" },
    ModuleInfo { name: "Interface", category: 6, description: "Client appearance and layout" },
];

struct HorizonPvpPlus {
    category: usize,
    selected: usize,
    enabled: [bool; MODULES.len()],
}

impl HorizonPvpPlus {
    fn new() -> Self {
        let mut enabled = [false; MODULES.len()];
        for (i, value) in enabled.iter_mut().enumerate() {
            *value = storage::get(&format!("module_{i}"))
                .and_then(|v| String::from_utf8(v).ok())
                .is_some_and(|v| v == "true");
        }
        Self { category: 0, selected: 0, enabled }
    }

    fn visible_modules(&self) -> Vec<usize> {
        MODULES.iter().enumerate()
            .filter_map(|(i, module)| (module.category == self.category).then_some(i))
            .collect()
    }

    fn selected_visible_row(&self) -> Option<u32> {
        self.visible_modules().iter().position(|i| *i == self.selected).map(|i| i as u32)
    }

    fn open(&self) {
        let category_rows = CATEGORIES.iter().map(|s| (*s).to_string()).collect();
        let module_indices = self.visible_modules();
        let module_rows = module_indices.iter().map(|i| {
            let module = MODULES[*i];
            let state = if self.enabled[*i] { "ON" } else { "OFF" };
            format!("{}  [{}]", module.name, state)
        }).collect();

        let selected = MODULES[self.selected];
        let state = if self.enabled[self.selected] { "ON" } else { "OFF" };
        let widgets = vec![
            Widget::Text(TextWidget {
                id: STATUS_TEXT,
                text: "One client. Independent modules. Touch-friendly controls.".into(),
                color: 0xB8C7FF,
            }),
            Widget::List(ListWidget {
                id: CATEGORY_LIST,
                rows: category_rows,
                selected: Some(self.category as u32),
            }),
            Widget::List(ListWidget {
                id: MODULE_LIST,
                rows: module_rows,
                selected: self.selected_visible_row(),
            }),
            Widget::Text(TextWidget {
                id: STATUS_TEXT + 1,
                text: format!("Selected: {} — {}", selected.name, selected.description),
                color: 0xFFFFFF,
            }),
            Widget::Button(ButtonWidget {
                id: TOGGLE_BUTTON,
                label: format!("{}: {}", selected.name, state),
            }),
        ];
        ui::open_screen(&Screen {
            title: "Horizon PvP+".into(),
            widgets,
        });
    }

    fn toggle_selected(&mut self) {
        self.enabled[self.selected] = !self.enabled[self.selected];
        let value = if self.enabled[self.selected] { b"true".as_slice() } else { b"false".as_slice() };
        let _ = storage::set(&format!("module_{}", self.selected), value);
    }
}

impl Mod for HorizonPvpPlus {
    fn init() -> Result<(Self, Registration), String> {
        Ok((Self::new(), Registration::new().command("horizon")))
    }

    fn command(&mut self, _name: &str, _args: &str) -> Result<Option<String>, String> {
        self.open();
        Ok(None)
    }

    fn ui_select(&mut self, id: u32, row: u32) {
        match id {
            CATEGORY_LIST if (row as usize) < CATEGORIES.len() => {
                self.category = row as usize;
                self.selected = self.visible_modules().first().copied().unwrap_or(0);
            }
            MODULE_LIST => {
                if let Some(index) = self.visible_modules().get(row as usize) {
                    self.selected = *index;
                }
            }
            TOGGLE_BUTTON => self.toggle_selected(),
            _ => return,
        }
        self.open();
    }
}

horizon_mod_sdk::export_mod!(HorizonPvpPlus);
