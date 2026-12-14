//! Legacy4J for Horizon.
//!
//! The GUI is ported first. This first slice owns the title screen's drawing,
//! using Legacy4J's original resources and measurements instead of approximated
//! replacement art.

use mod_api::client::hud_layout::PoseOp;
use mod_api::{
    ClientHost, ClientTickPreEvent, ControllerButton, DimensionTransition,
    DimensionTransitionReason, DimensionTransitionScreen, DimensionTransitionScreenDrawEvent,
    DrawContext, EditorOverlayView, Flow, GuiDraw, Hooks, Identifier, InputGlyph, PackType,
    RegisterDimensionTransitionScreenEvent, RegistrationContext, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, ScreenRenderPreEvent, SoundPlay, Text,
};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

mod audio;
mod book_sign;
mod client_options;
mod containers;
mod controller;
mod credits;
mod flight_camera;
#[cfg(test)]
mod flight_math;
mod game_options;
mod hud;
mod interface;
mod mobcaps;
mod pause_menu;
mod play_menu;
#[cfg(test)]
#[allow(dead_code)]
mod potion_math;
mod recipe_preview;

static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);

pub use client_options::take as take_client_option_change;

pub use hud::{
    alpha as legacy_hud_alpha, autosave_places as legacy_hud_autosave_places,
    autosave_visible as legacy_hud_autosave_visible, begin as legacy_hud_begin,
    effect_point as legacy_hud_effect_point, end as legacy_hud_end, fade as legacy_hud_fade,
    inverted_crosshair as legacy_hud_inverted_crosshair, lift as legacy_hud_lift,
    point as legacy_hud_point,
};

/// Consumed by the native event-loop mixin; follows Horizon's normal shutdown path.
pub fn take_quit_request() -> bool {
    QUIT_REQUESTED.swap(false, Ordering::Relaxed)
}

pub use controller::{
    input_active as legacy_controller_input_active, local_server as legacy_controller_local_server,
    look as legacy_controller_look, report_inverted_look as legacy_controller_report_inverted_look,
    set_input as legacy_controller_set_input,
    take_invert_request as legacy_controller_take_invert_request,
    vector as legacy_controller_vector,
};
pub use controller::{
    menu_key as legacy_title_controller_key, title_active as legacy_title_controller_active,
};

fn now_millis() -> usize {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as usize)
}

/// Epoch milliseconds for the mixins (the auto-save arrow's bounce clock).
pub fn legacy_now_millis() -> u64 {
    now_millis() as u64
}

const TITLE_SCREEN: &str = "title";
const LOADING_ENTER_NETHER: &str = "legacy:loading/enter_nether";
const LOADING_ENTER_END: &str = "legacy:loading/enter_end";
const LOADING_LEAVE_NETHER: &str = "legacy:loading/leave_nether";
const LOADING_LEAVE_END: &str = "legacy:loading/leave_end";
const LOADING_RESPAWN: &str = "legacy:loading/respawn";
const PANORAMA_DAY: &str = "legacy:gui/title/panorama_day";
const PANORAMA_WIDTH: f32 = 1230.0;
const PANORAMA_HEIGHT: f32 = 216.0;
const BUTTON_WIDTH: f32 = 225.0;
const BUTTON_HEIGHT: f32 = 20.0;
const BUTTON_GAP: f32 = 5.0;
const BUTTONS: [&str; 5] = [
    "Play Game",
    "Leaderboards",
    "Help & Options",
    "Minecraft Store",
    "Exit Game",
];
const BUTTON_KEYS: [&str; 5] = [
    "legacy.menu.play_game",
    "legacy.menu.leaderboards",
    "",
    "legacy.menu.store",
    "",
];
const HELP_AND_OPTIONS_BUTTONS: [&str; 5] = [
    "Change Skin",
    "How To Play",
    "Controls",
    "Settings",
    "Credits",
];
const HELP_AND_OPTIONS_KEYS: [&str; 5] = [
    "legacy.menu.change_skin",
    "legacy.menu.how_to_play",
    "controls.title",
    "legacy.menu.settings",
    "credits_and_attribution.button.credits",
];
const CONTROLS_BUTTONS: [&str; 3] = ["Mouse Settings", "Key Binds", "Controller"];
const CONTROLS_KEYS: [&str; 3] = [
    "options.mouse_settings.title",
    "controls.keybinds.title",
    "legacy.options.selectedController",
];
const SETTINGS_BUTTONS: [&str; 5] = [
    "Game Options",
    "Audio",
    "Graphics",
    "User Interface",
    "Reset to Defaults",
];
const SETTINGS_KEYS: [&str; 5] = [
    "legacy.menu.game_options",
    "legacy.menu.audio",
    "legacy.menu.graphics",
    "legacy.menu.user_interface",
    "legacy.menu.reset_defaults",
];
const PLAY_GAME_TABS: [&str; 3] = ["Load", "Create", "Join"];
const PLAY_GAME_KEYS: [&str; 3] = ["legacy.menu.load", "legacy.menu.create", "legacy.menu.join"];
const STORE_BUTTONS: [&str; 7] = [
    "STARTERPACKS",
    "Skin Packs",
    "Community Skin Packs",
    "Mash-up Packs",
    "Bundle Packs",
    "Soundtracks",
    "Legacy4J",
];
#[cfg(not(feature = "fork-title-api"))]
const CHANGE_SKIN_BUTTONS: [&str; 5] = [
    "TU3 Change Skin Screen: OFF",
    "Smooth Preview Scroll: ON",
    "Hide Armor: OFF",
    "Skin Animations: ON",
    "Custom Pack Options Tooltips: ON",
];
const CREDITS_BUTTONS: [&str; 3] = ["Credits", "Attribution", "Licenses"];
const CREDITS_KEYS: [&str; 3] = [
    "credits_and_attribution.button.credits",
    "credits_and_attribution.button.attribution",
    "credits_and_attribution.button.licenses",
];
const EXIT_BUTTONS: [&str; 2] = ["Cancel", "Quit Game"];
const MOUSE_OPTIONS: [&str; 10] = [
    "Sensitivity: 100%",
    "Scroll Sensitivity: 100%",
    "Invert Mouse X: OFF",
    "Invert Mouse Y: OFF",
    "System Cursor: OFF",
    "Allow Cursor Changes: ON",
    "Cursor At First Inventory Slot: ON",
    "Raw Input: ON",
    "Discrete Scrolling: OFF",
    "Touchscreen Mode: OFF",
];
const KEY_BIND_OPTIONS: [&str; 12] = [
    "Attack/Destroy: Left Button",
    "Pick Block: Middle Button",
    "Use Item/Place Block: Right Button",
    "Move Forward: W",
    "Move Left: A",
    "Move Backward: S",
    "Move Right: D",
    "Jump/Fly Up: Space",
    "Sneak/Fly Down: Left Shift",
    "Sprint: Left Control",
    "Open Inventory: E",
    "Drop Item: Q",
];
const CONTROLLER_OPTIONS: [&str; 9] = [
    "Selected Controller: PS4 Controller",
    "Controller Cursor: ON",
    "Interface Sensitivity: 100%",
    "Invert Look: OFF",
    "Auto Aim: ON",
    "Left Stick Dead Zone: 15%",
    "Right Stick Dead Zone: 34%",
    "Reset Controller Binds",
    "Smooth Movement: ON",
];
const ADVANCED_GAME_OPTIONS: [&str; 11] = [
    "Auto Jump: ON",
    "View Bobbing: ON",
    "Flying View Rolling: ON",
    "Hints: ON",
    "Death Messages: ON",
    "Language",
    "Autosave Interval: 15 minutes",
    "Look Sensitivity: 100%",
    "Difficulty: Normal",
    "Announce Advancements: OFF",
    "Inverted Crosshair: OFF",
];
const GAME_OPTIONS: [&str; 8] = [
    "Auto-Jump",
    "View Bobbing",
    "Flying View Rolling",
    "Hints",
    "Autosave Interval: Unavailable",
    "Difficulty: Unavailable",
    "Languages",
    "Mods",
];
const AUDIO_OPTIONS: [&str; 4] = [
    "Music: 100%",
    "Sound: 100%",
    "Cave Sounds: ON",
    "Minecart Sounds: ON",
];
const GRAPHICS_OPTIONS: [&str; 4] = [
    "Render Clouds: ON",
    "Skin Animations: ON",
    "Legacy Gamma: 50%",
    "Graphics Preset: Default",
];
const USER_INTERFACE_OPTIONS: [&str; 13] = [
    "Display HUD: ON",
    "Display Hand: ON",
    "Display Game Messages: ON",
    "Autosave Indicator: ON",
    "HUD Opacity: 100%",
    "In-Game Tooltips: ON",
    "Animated Character: ON",
    "Interface Sensitivity: 100%",
    "Online IDs: ON",
    "Classic Crafting: ON",
    "HUD Size: Default",
    "Interface Distance: 100%",
    "Advanced Options",
];
const RESET_SETTINGS_BUTTONS: [&str; 2] = ["Cancel", "Reset to Defaults"];
const HOW_TO_PLAY_SECTIONS: [&str; 43] = [
    "What's New",
    "Basics",
    "Creative Mode",
    "Inventory",
    "Chests",
    "Crafting",
    "Furnace",
    "Dispenser",
    "Brewing",
    "Enchantment",
    "Anvil",
    "Farming Animals",
    "Breeding Animals",
    "Trading",
    "Horses",
    "Beacons",
    "Fireworks",
    "Banners",
    "Hoppers",
    "Droppers",
    "Nether Portal",
    "The End",
    "End Cities",
    "Elytra",
    "Oceans",
    "Ocean Mobs",
    "Conduit",
    "Scaffolding",
    "Raids",
    "Bees",
    "Piglins",
    "Netherite",
    "Sculk Sensor",
    "The Deep Dark",
    "Archaeology",
    "Armor Trims",
    "Trial Chambers",
    "Crafter",
    "Bundles",
    "The Pale Gardens",
    "Happy Ghast",
    "Copper Golem",
    "Host and Player Options",
];
const HOW_TO_PLAY_IDS: [&str; 43] = [
    "whats_new",
    "basics",
    "creative",
    "inventory",
    "chest",
    "crafting",
    "furnace",
    "dispenser",
    "brewing",
    "enchantment",
    "anvil",
    "farming-animals",
    "breeding-animals",
    "trading",
    "horses",
    "beacon",
    "firework",
    "banner",
    "hopper",
    "dropper",
    "nether-portal",
    "the-end",
    "end-cities",
    "elytra",
    "oceans",
    "ocean-mobs",
    "conduit",
    "scaffolding",
    "raids",
    "bees",
    "piglins",
    "netherite",
    "sculk-sensor",
    "deep-dark",
    "archaeology",
    "armor-trims",
    "trial-chamber",
    "autocrafter",
    "bundle",
    "pale-garden",
    "happy-ghast",
    "copper-golem",
    "host-and-player-options",
];
const HOW_TO_PLAY_KEYS: [&str; 43] = [
    "legacy.menu.how_to_play.whats_new",
    "legacy.menu.how_to_play.basics",
    "legacy.menu.how_to_play.creative",
    "container.inventory",
    "legacy.menu.how_to_play.chests",
    "legacy.menu.how_to_play.crafting",
    "legacy.menu.how_to_play.furnace",
    "legacy.menu.how_to_play.dispenser",
    "legacy.menu.how_to_play.brewing",
    "legacy.menu.how_to_play.enchantment",
    "legacy.menu.how_to_play.anvil",
    "legacy.menu.how_to_play.farming-animals",
    "legacy.menu.how_to_play.breeding-animals",
    "legacy.menu.how_to_play.trading",
    "legacy.menu.how_to_play.horses",
    "legacy.menu.how_to_play.beacons",
    "legacy.menu.how_to_play.fireworks",
    "legacy.menu.how_to_play.banners",
    "legacy.menu.how_to_play.hoppers",
    "legacy.menu.how_to_play.droppers",
    "legacy.menu.how_to_play.nether-portal",
    "legacy.menu.how_to_play.the-end",
    "legacy.menu.how_to_play.end-cities",
    "legacy.menu.how_to_play.elytra",
    "legacy.menu.how_to_play.oceans",
    "legacy.menu.how_to_play.ocean-mobs",
    "legacy.menu.how_to_play.conduit",
    "legacy.menu.how_to_play.scaffolding",
    "legacy.menu.how_to_play.raids",
    "legacy.menu.how_to_play.bees",
    "legacy.menu.how_to_play.piglins",
    "legacy.menu.how_to_play.netherite",
    "legacy.menu.how_to_play.sculk-sensor",
    "legacy.menu.how_to_play.deep-dark",
    "legacy.menu.how_to_play.archaeology",
    "legacy.menu.how_to_play.armor-trims",
    "legacy.menu.how_to_play.trial-chamber",
    "legacy.menu.how_to_play.crafter",
    "legacy.menu.how_to_play.bundle",
    "legacy.menu.how_to_play.pale-garden",
    "legacy.menu.how_to_play.happy-ghast",
    "legacy.menu.how_to_play.copper-golem",
    "legacy.menu.how_to_play.host-and-player-options",
];
const MAX_VISIBLE_LIST_ROWS: usize = 7;

const PAGE_TITLE: usize = 0;
const PAGE_HELP_AND_OPTIONS: usize = 1;
const PAGE_CONTROLS: usize = 2;
const PAGE_SETTINGS: usize = 3;
const PAGE_PLAY_GAME: usize = 4;
const PAGE_LEADERBOARDS: usize = 5;
const PAGE_STORE: usize = 6;
const PAGE_CHANGE_SKIN: usize = 7;
const PAGE_HOW_TO_PLAY: usize = 8;
const PAGE_HOW_TO_PLAY_ARTICLE: usize = 9;
const PAGE_CREDITS: usize = 10;
const PAGE_EXIT: usize = 11;
const PAGE_MOUSE_SETTINGS: usize = 12;
const PAGE_KEY_BINDS: usize = 13;
const PAGE_CONTROLLER: usize = 14;
const PAGE_GAME_OPTIONS: usize = 15;
const PAGE_AUDIO: usize = 16;
const PAGE_GRAPHICS: usize = 17;
const PAGE_USER_INTERFACE: usize = 18;
const PAGE_RESET_SETTINGS: usize = 19;
const PAGE_STORE_CATEGORY: usize = 20;
const PAGE_CREDITS_ROLL: usize = 21;
const PAGE_ADVANCED_GAME_OPTIONS: usize = 22;

static NATIVE_OPTIONS_PAGE: AtomicUsize = AtomicUsize::new(0);
pub fn take_native_options_page() -> usize {
    NATIVE_OPTIONS_PAGE.swap(0, Ordering::Relaxed)
}

#[derive(Default)]
pub struct LegacyHorizon {
    page: AtomicUsize,
    keyboard_focus: AtomicUsize,
    how_to_play_section: AtomicUsize,
    article_scroll: AtomicUsize,
    store_category: AtomicUsize,
    crafting_focus: AtomicUsize,
    crafting_scroll: AtomicUsize,
    crafting_request: std::sync::Mutex<Option<String>>,
    crafting_panel: std::sync::Mutex<Option<CraftingPanel>>,
    crafting_status: AtomicUsize,
    crafting_category: AtomicUsize,
    crafting_craftable_only: AtomicBool,
    play_tab: AtomicUsize,
    play_request: AtomicUsize,
    credits_started: AtomicUsize,
    credits_clock: std::sync::Mutex<credits::RollClock>,
    /// The `book_edit` pages as first seen, so an Escape can ask before
    /// the engine discards unsaved edits (Legacy4J's `BookEditScreenMixin`
    /// snapshot). `None` when no tracked edit is open.
    book_tracker: std::sync::Mutex<Option<book_sign::BookEditTracker>>,
    /// Whether the exit-book confirmation is showing over the book editor.
    book_exit_confirm: AtomicBool,
    /// Queued exit-book discard: input handlers see `&dyn ClientHost` and
    /// cannot call `close_screen()` (which needs `&mut`), so the OK press
    /// sets this and `client_tick_pre` performs the close.
    book_close_request: AtomicBool,
    /// Last GUI window size seen by a screen draw; editor overlays report
    /// a `ScreenView.rect` that excludes the full window, and the
    /// confirmation hitboxes need the real window size.
    window_size: std::sync::Mutex<[f32; 2]>,
    audio: audio::Options,
    interface: interface::Options,
    mobcaps: mobcaps::Policy,
    pause: pause_menu::PauseMenu,
}

impl LegacyHorizon {
    fn visible_crafting_panel(&self, container: [f32; 4]) -> Option<[f32; 4]> {
        (*self.crafting_panel.lock().unwrap())
            .filter(|panel| panel.container == container)
            .map(|panel| panel.rect)
    }

    /// Observe the live editor snapshot for the exit-book guard: a
    /// `BookEdit` starts (or feeds) the tracker; anything else ends the
    /// session and drops a stale confirmation.
    fn track_book_edit(&self, overlay: &Option<EditorOverlayView>) {
        match overlay {
            Some(EditorOverlayView::BookEdit {
                page,
                page_count,
                text,
                ..
            }) => {
                let mut guard = self.book_tracker.lock().unwrap();
                guard
                    .get_or_insert_with(|| book_sign::BookEditTracker::new(*page_count))
                    .observe(*page, *page_count, text);
            }
            _ => {
                *self.book_tracker.lock().unwrap() = None;
                self.book_exit_confirm.store(false, Ordering::Relaxed);
            }
        }
    }

    /// Whether the open book edit has unsaved changes on the current page.
    fn book_edit_changed(&self, page: usize, text: &str) -> bool {
        self.book_tracker
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|tracker| tracker.changed(page, text))
    }

    fn window_size(&self) -> [f32; 2] {
        *self.window_size.lock().unwrap()
    }
}

fn menu_button_rects<const N: usize>(size: [f32; 2]) -> [[f32; 4]; N] {
    let x = (size[0] / 2.0 - BUTTON_WIDTH / 2.0).floor();
    let y = (size[1] / 3.0 + 5.0).floor();
    std::array::from_fn(|index| {
        [
            x,
            y + index as f32 * (BUTTON_HEIGHT + BUTTON_GAP),
            BUTTON_WIDTH,
            BUTTON_HEIGHT,
        ]
    })
}

fn submenu_button_rect(size: [f32; 2], index: usize) -> [f32; 4] {
    [
        (size[0] / 2.0).floor() - 112.0,
        (size[1] / 3.0 + 5.0).floor() + index as f32 * (BUTTON_HEIGHT + BUTTON_GAP),
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
    ]
}

fn how_to_play_panel_rect(size: [f32; 2], visible_count: usize) -> [f32; 4] {
    let height = visible_count as f32 * (BUTTON_HEIGHT + BUTTON_GAP) + 24.0;
    [
        ((size[0] - 240.0) / 2.0).floor(),
        ((size[1] - height) / 2.0).floor() + 20.0,
        240.0,
        height,
    ]
}

fn how_to_play_button_rect(size: [f32; 2], index: usize, visible_count: usize) -> [f32; 4] {
    let panel = how_to_play_panel_rect(size, visible_count);
    [
        panel[0] + 8.0,
        panel[1] + 8.0 + index as f32 * (BUTTON_HEIGHT + BUTTON_GAP),
        panel[2] - 16.0,
        BUTTON_HEIGHT,
    ]
}

fn contains(rect: [f32; 4], point: [f32; 2]) -> bool {
    point[0] >= rect[0]
        && point[1] >= rect[1]
        && point[0] < rect[0] + rect[2]
        && point[1] < rect[1] + rect[3]
}

fn play_button_sound(host: &dyn ClientHost) {
    let _ = host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
}

fn translated_format(host: &dyn ClientHost, key: &str, fallback: &str, value: &str) -> String {
    translated_label(host, key, fallback).replace("%s", value)
}

fn transition_header(
    host: &dyn ClientHost,
    screen: &str,
    _reason: DimensionTransitionReason,
) -> String {
    if screen == LOADING_RESPAWN {
        return translated_label(host, "legacy.menu.respawning", "Respawning");
    }
    match screen {
        LOADING_ENTER_NETHER => translated_format(
            host,
            "legacy.menu.entering",
            "Entering %s",
            &translated_label(host, "dimension.minecraft.the_nether", "The Nether"),
        ),
        LOADING_ENTER_END => translated_format(
            host,
            "legacy.menu.entering",
            "Entering %s",
            &translated_label(host, "dimension.minecraft.the_end", "The End"),
        ),
        LOADING_LEAVE_NETHER => translated_format(
            host,
            "legacy.menu.leaving",
            "Leaving %s",
            &translated_label(host, "dimension.minecraft.the_nether", "The Nether"),
        ),
        LOADING_LEAVE_END => translated_format(
            host,
            "legacy.menu.leaving",
            "Leaving %s",
            &translated_label(host, "dimension.minecraft.the_end", "The End"),
        ),
        _ => String::new(),
    }
}

fn draw_generic_loading(draw: &mut dyn DrawContext, x: f32, y: f32, millis: f32) {
    const BLOCK_SIZE: f32 = 21.0;
    const BLOCK_DISTANCE: f32 = 6.0;
    let block_d = BLOCK_SIZE + BLOCK_DISTANCE;
    let phase = (millis / 4.0).rem_euclid(1000.0);
    for index in 0..8 {
        let v = (index + 1) as f32 * 100.0;
        let n = (index + 3) as f32 * 100.0;
        let alpha = if phase >= v - 100.0 {
            if phase <= v {
                phase / v
            } else {
                (n - phase) / 200.0
            }
        } else {
            0.0
        }
        .clamp(0.0, 1.0);
        if alpha <= 0.0 {
            continue;
        }
        let column = if index <= 2 {
            index
        } else if index >= 4 {
            if index == 7 { 0 } else { 6 - index }
        } else {
            2
        } as f32;
        let row = if index <= 2 {
            0
        } else if index == 3 || index == 7 {
            1
        } else {
            2
        } as f32;
        let rect = [
            x + column * block_d,
            y + row * block_d,
            BLOCK_SIZE,
            BLOCK_SIZE,
        ];
        let alpha_byte = (alpha * 255.0).round() as u32;
        if !draw.sprite(
            "legacy:gui/sprites/widget/loading_block",
            [0.0, 0.0, 21.0, 21.0],
            rect,
            Some((alpha_byte << 24) | 0x00FF_FFFF),
        ) {
            draw.fill(rect, (alpha_byte << 24) | 0x00E0_E0E0);
        }
    }
}

fn draw_dimension_loading(
    host: &dyn ClientHost,
    event: &mut DimensionTransitionScreenDrawEvent<'_>,
) {
    // Stock Dec 6 SDK: the cause read is public in the pinned API, so no
    // fork gate is needed here.
    let header = match event.cause(host) {
        Some(mod_api::DimensionTransitionCause::DeathRespawn) => {
            translated_label(host, "legacy.menu.respawning", "Respawning")
        }
        Some(mod_api::DimensionTransitionCause::Login) => {
            translated_label(host, "menu.loadingLevel", "Loading world")
        }
        Some(mod_api::DimensionTransitionCause::Travel) if event.screen == LOADING_RESPAWN => {
            translated_label(host, "menu.loadingLevel", "Loading world")
        }
        _ => transition_header(host, event.screen, event.reason),
    };
    if header.is_empty() {
        return;
    }
    let [width, height] = event.draw.size();
    event
        .draw
        .fill_gradient([0.0, 0.0, width, height], 0xFF18_1818, 0xFF08_0808);

    let header_width = event.draw.text_width(&header) * 2.0;
    let _ = event.draw.gui_paint(&[
        GuiDraw::Push(vec![
            PoseOp::Translate((width - header_width) / 2.0, height / 2.0 - 23.0),
            PoseOp::Scale(2.0, 2.0),
        ]),
        GuiDraw::Text {
            text: Text::literal(header),
            x: 0,
            y: 0,
            color: 0xFFFF_FFFF,
            shadow: true,
        },
        GuiDraw::Pop,
    ]);

    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |duration| duration.as_millis() as f32);
    draw_generic_loading(
        event.draw,
        ((width - 75.0) / 2.0).floor(),
        (height / 2.0).floor(),
        millis,
    );
}

fn request_exit_game(host: &dyn ClientHost) {
    let _ = host.request_client_quit();
}

fn draw_title_background(event: &mut ScreenRenderPostEvent<'_>) {
    let size = event.draw.size();

    // LogoRenderer: Minecraft's top 44 of 64 rows. Legacy4J also draws the
    // Java Edition banner here, but Horizon replaces gui/title/edition with
    // its own Rust Edition art. Drawing that fallback would be visibly wrong;
    // use Legacy4J's namespaced banner once Horizon exposes native-mod GUI
    // textures in the title atlas (see HORIZON_BLOCKER.md).
    let logo_x = (size[0] / 2.0).floor() - 128.0;
    let _ = event.draw.sprite(
        "gui/title/minecraft",
        [0.0, 0.0, 1024.0, 176.0],
        [logo_x, 30.0, 256.0, 44.0],
        None,
    );
    let _ = event.draw.sprite(
        "gui/title/edition",
        [0.0, 0.0, 512.0, 56.0],
        [(size[0] / 2.0).floor() - 64.0, 67.0, 128.0, 14.0],
        None,
    );
}

fn translated_label(host: &dyn ClientHost, key: &str, fallback: &str) -> String {
    if key.is_empty() {
        fallback.to_owned()
    } else {
        host.translate(key).unwrap_or_else(|| fallback.to_owned())
    }
}

fn draw_menu(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    labels: &[&str],
    keys: &[&str],
    keyboard_focus: usize,
    title_screen: bool,
    title: Option<(&str, &str)>,
) {
    let size = event.draw.size();
    draw_legacy_panorama(event, size);

    if let Some((title_key, title_fallback)) = title {
        let button_x = submenu_button_rect(size, 0)[0];
        let button_y = (size[1] / 3.0 + 5.0).floor();
        let panel = [
            button_x - 8.0,
            button_y - 24.0,
            BUTTON_WIDTH + 16.0,
            labels.len() as f32 * (BUTTON_HEIGHT + BUTTON_GAP) + 24.0,
        ];
        let title = translated_label(host, title_key, title_fallback);
        let title_width = event.draw.text_width(&title);
        event.draw.text(
            &title,
            [(size[0] - title_width) / 2.0, panel[1] + 8.0],
            0xFFFF_FFFF,
            true,
        );
    } else if title_screen {
        draw_title_background(event);
        if let Some(splash) = host.title_splash() {
            let lines = wrap_text(event, &splash, (size[0] - 24.0).min(300.0));
            let buttons = menu_button_rects::<7>(size);
            let first = buttons[0][1];
            let last = buttons[labels.len() - 1][1];
            let (start, limit) = if first >= 93.0 {
                (83.0, first)
            } else {
                (last + BUTTON_HEIGHT + 4.0, size[1] - 10.0)
            };
            for (i, line) in lines.iter().take(2).enumerate() {
                let y = start + i as f32 * 10.0;
                if y + 9.0 >= limit {
                    break;
                }
                let x = (size[0] - event.draw.text_width(line)) / 2.0;
                event.draw.text(line, [x, y], 0xFFFF_D65A, true);
            }
        }
    }

    for (index, label) in labels.iter().enumerate() {
        let rect = if title_screen {
            menu_button_rects::<7>(size)[index]
        } else {
            submenu_button_rect(size, index)
        };
        let highlighted = contains(rect, event.screen.mouse) || index == keyboard_focus;
        let label = translated_label(host, keys.get(index).copied().unwrap_or_default(), label);
        let _ = event
            .draw
            .widget_button(rect, &Text::literal(label), true, highlighted);
    }
}

fn draw_how_to_play_index(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    keyboard_focus: usize,
) {
    let size = event.draw.size();
    draw_legacy_panorama(event, size);
    let (start, count) = list_window(keyboard_focus, HOW_TO_PLAY_SECTIONS.len());
    let panel = how_to_play_panel_rect(size, count);
    let title = translated_label(host, "legacy.menu.how_to_play", "How To Play");
    let title_width = event.draw.text_width(&title);
    event.draw.text(
        &title,
        [(size[0] - title_width) / 2.0, panel[1] - 14.0],
        0xFFFF_FFFF,
        true,
    );
    for visible_index in 0..count {
        let index = start + visible_index;
        let rect = how_to_play_button_rect(size, visible_index, count);
        let highlighted = contains(rect, event.screen.mouse) || index == keyboard_focus;
        let label = translated_label(host, HOW_TO_PLAY_KEYS[index], HOW_TO_PLAY_SECTIONS[index]);
        let _ = event
            .draw
            .widget_button(rect, &Text::literal(label), true, highlighted);
    }
}

fn option_page(page: usize) -> Option<(&'static [&'static str], &'static str)> {
    match page {
        PAGE_MOUSE_SETTINGS => Some((&MOUSE_OPTIONS, "Mouse Settings")),
        PAGE_KEY_BINDS => Some((&KEY_BIND_OPTIONS, "Key Binds")),
        PAGE_CONTROLLER => Some((&CONTROLLER_OPTIONS, "Controller")),
        PAGE_GAME_OPTIONS => Some((&GAME_OPTIONS, "Game Options")),
        PAGE_ADVANCED_GAME_OPTIONS => Some((&ADVANCED_GAME_OPTIONS, "Advanced Game Options")),
        PAGE_AUDIO => Some((&AUDIO_OPTIONS, "Audio")),
        PAGE_GRAPHICS => Some((&GRAPHICS_OPTIONS, "Graphics")),
        PAGE_USER_INTERFACE => Some((&USER_INTERFACE_OPTIONS, "User Interface")),
        _ => None,
    }
}

fn option_panel_rect(size: [f32; 2]) -> [f32; 4] {
    [
        ((size[0] - 250.0) / 2.0).floor(),
        ((size[1] - 215.0) / 2.0).floor() + 20.0,
        250.0,
        215.0,
    ]
}

fn option_button_rect(size: [f32; 2], visible_index: usize) -> [f32; 4] {
    let panel = option_panel_rect(size);
    [
        panel[0] + 15.0,
        panel[1] + 18.0 + visible_index as f32 * 25.0,
        panel[2] - 30.0,
        BUTTON_HEIGHT,
    ]
}

fn draw_option_page(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    labels: &[&str],
    title: &str,
    keyboard_focus: usize,
    page: usize,
    audio: &audio::Options,
    interface: &interface::Options,
) {
    let size = event.draw.size();
    draw_legacy_panorama(event, size);
    let panel = option_panel_rect(size);
    let title_width = event.draw.text_width(title);
    event.draw.text(
        title,
        [(size[0] - title_width) / 2.0, panel[1] - 14.0],
        0xFFFF_FFFF,
        true,
    );
    let (start, count) = list_window(keyboard_focus, labels.len());
    for visible_index in 0..count {
        let index = start + visible_index;
        let rect = option_button_rect(size, visible_index);
        let highlighted = contains(rect, event.screen.mouse) || index == keyboard_focus;
        let label = option_label(host, page, index, labels[index], audio, interface);
        let enabled = (page == PAGE_AUDIO && index >= 2)
            || (page == PAGE_CONTROLLER && index == 3)
            || vanilla_bool_setting(host, page, index).is_some()
            || interface_setting(page, index).is_some()
            || (page == PAGE_USER_INTERFACE && hud::label(index).is_some());
        let _ = event
            .draw
            .widget_button(rect, &Text::literal(label), enabled, highlighted);
    }
    if start > 0 {
        event.draw.text(
            "▲",
            [panel[0] + panel[2] - 16.0, panel[1] + 4.0],
            0xFFFF_FFFF,
            true,
        );
    }
    if start + count < labels.len() {
        event.draw.text(
            "▼",
            [panel[0] + panel[2] - 16.0, panel[1] + panel[3] - 13.0],
            0xFFFF_FFFF,
            true,
        );
    }
}

fn on_off(on: bool) -> &'static str {
    if on { "ON" } else { "OFF" }
}

fn vanilla_bool_setting(
    host: &dyn ClientHost,
    page: usize,
    index: usize,
) -> Option<(&'static str, bool)> {
    let input = host.input_options();
    Some(match (page, index) {
        (PAGE_MOUSE_SETTINGS, 2) => ("invertXMouse", input.invert_x),
        (PAGE_MOUSE_SETTINGS, 3) => ("invertYMouse", input.invert_y),
        (PAGE_MOUSE_SETTINGS, 8) => ("discrete_mouse_scroll", input.discrete_scroll),
        (PAGE_GAME_OPTIONS | PAGE_ADVANCED_GAME_OPTIONS, 0) => ("autoJump", input.auto_jump),
        (PAGE_GAME_OPTIONS | PAGE_ADVANCED_GAME_OPTIONS, 1) => {
            ("bobView", host.graphics_options().view_bobbing)
        }
        _ => return None,
    })
}

fn interface_setting(page: usize, index: usize) -> Option<interface::Setting> {
    use interface::Setting::*;
    match (page, index) {
        (PAGE_USER_INTERFACE, 0) => Some(Hud),
        (PAGE_USER_INTERFACE, 1) => Some(Hand),
        (PAGE_USER_INTERFACE, 2) => Some(GameMessages),
        (PAGE_ADVANCED_GAME_OPTIONS, 4) => Some(DeathMessages),
        (PAGE_ADVANCED_GAME_OPTIONS, 9) => Some(AdvancementMessages),
        (PAGE_CONTROLLER, 8) => Some(SmoothControllerMovement),
        (PAGE_GAME_OPTIONS, 2) => Some(FlyingViewRolling),
        (PAGE_ADVANCED_GAME_OPTIONS, 10) => Some(InvertedCrosshair),
        _ => None,
    }
}

fn option_label(
    host: &dyn ClientHost,
    page: usize,
    index: usize,
    fallback: &str,
    audio: &audio::Options,
    interface: &interface::Options,
) -> String {
    let input = host.input_options();
    if let Some(setting) = interface_setting(page, index) {
        return format!(
            "{}: {}",
            fallback.split(':').next().unwrap_or(fallback),
            on_off(interface.enabled(setting))
        );
    }
    let value = match (page, index) {
        (PAGE_USER_INTERFACE, row) if hud::label(row).is_some() => hud::label(row),
        (PAGE_CONTROLLER, 3) => Some(on_off(controller::inverted_look()).into()),
        (PAGE_CONTROLLER, 5) => Some("25%".into()),
        (PAGE_CONTROLLER, 6) => Some("34%".into()),
        (PAGE_MOUSE_SETTINGS, 0) | (PAGE_ADVANCED_GAME_OPTIONS, 7) => {
            Some(format!("{}%", (input.sensitivity * 200.0).round()))
        }
        (PAGE_MOUSE_SETTINGS, 1) => Some(format!(
            "{}%",
            (input.mouse_wheel_sensitivity * 100.0).round()
        )),
        (PAGE_MOUSE_SETTINGS, 2) => Some(on_off(input.invert_x).into()),
        (PAGE_MOUSE_SETTINGS, 3) => Some(on_off(input.invert_y).into()),
        (PAGE_MOUSE_SETTINGS, 8) => Some(on_off(input.discrete_scroll).into()),
        (PAGE_GAME_OPTIONS | PAGE_ADVANCED_GAME_OPTIONS, 0) => Some(on_off(input.auto_jump).into()),
        (PAGE_GAME_OPTIONS | PAGE_ADVANCED_GAME_OPTIONS, 1) => {
            Some(on_off(host.graphics_options().view_bobbing).into())
        }
        (PAGE_AUDIO, 1) => Some(format!(
            "{}%",
            (host.audio_options().master_volume * 100.0).round()
        )),
        (PAGE_AUDIO, 2..=3) => Some(on_off(audio.enabled(index - 2)).into()),
        _ => None,
    };
    if page == PAGE_KEY_BINDS {
        const KEYS: [&str; 12] = [
            "key.attack",
            "key.pickItem",
            "key.use",
            "key.forward",
            "key.left",
            "key.back",
            "key.right",
            "key.jump",
            "key.sneak",
            "key.sprint",
            "key.inventory",
            "key.drop",
        ];
        if let Ok(Some(mapping)) = host.mapping(KEYS[index]) {
            if let Ok(label) = host.text_string(&mapping.label) {
                return format!(
                    "{}: {}",
                    fallback.split(':').next().unwrap_or(fallback),
                    label
                );
            }
        }
    }
    let name = fallback.split(':').next().unwrap_or(fallback);
    match value {
        Some(value) => format!("{name}: {value}"),
        None => format!("{name}: Unavailable"),
    }
}

fn crafting_recipe_rect(panel: [f32; 4], visible_index: usize) -> [f32; 4] {
    let column = visible_index % 5;
    let row = visible_index / 5;
    [
        panel[0] + 9.0 + column as f32 * 28.0,
        panel[1] + 40.0 + row as f32 * 28.0,
        27.0,
        27.0,
    ]
}

fn crafting_category_matches(recipe: &mod_api::Recipe, category: usize) -> bool {
    if recipe.results.is_empty() {
        return false;
    }
    let category_name = recipe
        .json
        .get("category")
        .and_then(|value| value.as_str())
        .unwrap_or("misc");
    category_name == ["building", "redstone", "equipment", "misc"][category.min(3)]
}

fn crafting_recipes<'a>(
    host: &dyn ClientHost,
    recipes: &'a [mod_api::Recipe],
    category: usize,
    craftable_only: bool,
    materials: Option<&[recipe_preview::Material]>,
) -> Vec<&'a mod_api::Recipe> {
    recipes
        .iter()
        .filter(|recipe| crafting_category_matches(recipe, category))
        .filter(|recipe| {
            !craftable_only
                || materials
                    .and_then(|materials| recipe_preview::missing(host, recipe, materials))
                    .is_some_and(|missing| !missing.into_iter().any(|cell| cell))
        })
        .collect()
}

const CRAFTING_PANEL_WIDTH: f32 = 154.0;
const CRAFTING_PANEL_HEIGHT: f32 = 215.0;
const CRAFTING_PANEL_GAP: f32 = 6.0;

#[derive(Clone, Copy)]
struct CraftingPanel {
    container: [f32; 4],
    rect: [f32; 4],
}

fn crafting_panel_rect(container: [f32; 4], viewport: [f32; 2]) -> Option<CraftingPanel> {
    let [x, y, width, height] = container;
    let [screen_width, screen_height] = viewport;
    let panel_x = if cfg!(feature = "fork-crafting-slots") {
        x - CRAFTING_PANEL_WIDTH - CRAFTING_PANEL_GAP
    } else {
        x + width + CRAFTING_PANEL_GAP
    };
    if panel_x < 1.0
        || panel_x + CRAFTING_PANEL_WIDTH + 1.0 > screen_width
        || screen_height < CRAFTING_PANEL_HEIGHT + 2.0
    {
        return None;
    }
    let panel_y = (y + (height - CRAFTING_PANEL_HEIGHT) / 2.0)
        .floor()
        .clamp(1.0, screen_height - CRAFTING_PANEL_HEIGHT - 1.0);
    Some(CraftingPanel {
        container,
        rect: [
            panel_x,
            panel_y,
            CRAFTING_PANEL_WIDTH,
            CRAFTING_PANEL_HEIGHT,
        ],
    })
}

fn crafting_tab_rect(panel: [f32; 4], index: usize) -> [f32; 4] {
    [
        panel[0] + 13.0 + index as f32 * 34.0,
        panel[1] + 22.0,
        30.0,
        17.0,
    ]
}

fn draw_crafting_menu(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    focus: usize,
    scroll: usize,
    status: usize,
    category: usize,
    craftable_only: bool,
    panel: Option<CraftingPanel>,
) {
    let Some(CraftingPanel { rect: panel, .. }) = panel else {
        let [_, height] = event.draw.size();
        event.draw.text(
            "Recipe browser needs more screen space",
            [8.0, height - 18.0],
            0xFFFF_FFFF,
            true,
        );
        return;
    };
    let recipes = host.recipes_of_type("minecraft:crafting");
    let materials = recipe_preview::materials(host);
    let visible = crafting_recipes(
        host,
        &recipes,
        category,
        craftable_only,
        materials.as_deref(),
    );
    let _ = host.apply_screen_blur();
    play_menu::bevel(event.draw, panel, false);
    event
        .draw
        .fill([panel[0], panel[1], panel[2], 1.0], 0xFF70_7070);
    event.draw.fill(
        [panel[0], panel[1] + panel[3] - 1.0, panel[2], 1.0],
        0xFF30_3030,
    );
    let title = ["Building", "Redstone", "Equipment", "Miscellaneous"][category.min(3)];
    let title_width = event.draw.text_width(title);
    event.draw.text(
        title,
        [panel[0] + (panel[2] - title_width) / 2.0, panel[1] + 7.0],
        0xFF48_4848,
        false,
    );

    for (index, id) in [
        "minecraft:bricks",
        "minecraft:redstone",
        "minecraft:golden_sword",
        "minecraft:lava_bucket",
    ]
    .iter()
    .enumerate()
    {
        let tab = crafting_tab_rect(panel, index);
        event.draw.fill(
            tab,
            if index == category {
                0xFF9A_AC96
            } else {
                0xFFAA_AAAA
            },
        );
        if let Ok(identifier) = Identifier::parse(id) {
            if let Some(item) = host.item_key(&identifier) {
                let _ = event.draw.item(item, [tab[0] + 7.0, tab[1]], 16.0);
            }
        }
    }

    let filter_hint = if craftable_only {
        "O: Show all recipes"
    } else {
        "O: Show craftable recipes"
    };
    event.draw.text(
        filter_hint,
        [panel[0] + 8.0, panel[1] + 195.0],
        0xFF48_4848,
        false,
    );
    if visible.is_empty() {
        event.draw.text(
            if craftable_only {
                "No craftable recipes"
            } else {
                "No recipes in this category"
            },
            [panel[0] + 5.0, panel[1] + 50.0],
            0xFF48_4848,
            false,
        );
        return;
    }
    let start = scroll.min(visible.len().saturating_sub(1));
    let count = (visible.len() - start).min(10);
    for visible_index in 0..count {
        let recipe_index = start + visible_index;
        let rect = crafting_recipe_rect(panel, visible_index);
        let highlighted = contains(rect, event.screen.mouse) || recipe_index == focus;
        event.draw.fill(
            rect,
            if highlighted {
                0xFF8A_8A8A
            } else {
                0xFF45_4545
            },
        );
        event
            .draw
            .fill([rect[0], rect[1], rect[2], 1.0], 0xFFB0_B0B0);
        let _ = event.draw.item_stack(
            &visible[recipe_index].results[0],
            [rect[0] + 5.5, rect[1] + 5.5],
            16.0,
        );
    }

    let selected = focus.min(visible.len() - 1);
    let recipe = visible[selected];
    let result = &recipe.results[0];
    let name = host.hover_name(result);
    let name_width = event.draw.text_width(&name);
    event.draw.text(
        &name,
        [
            panel[0] + ((panel[2] - name_width) / 2.0).max(4.0),
            panel[1] + 102.0,
        ],
        0xFF48_4848,
        false,
    );
    event.draw.fill(
        [panel[0] + 8.0, panel[1] + 115.0, panel[2] - 16.0, 91.0],
        0xFFB0_B0B0,
    );
    let cells = recipe_preview::cells(&recipe.json, recipe.ingredients.len());
    let missing = materials
        .as_deref()
        .and_then(|materials| recipe_preview::missing(host, recipe, materials));
    for (index, ingredient_index) in cells.into_iter().enumerate() {
        let x = panel[0] + 17.0 + (index % 3) as f32 * 24.0;
        let y = panel[1] + 124.0 + (index / 3) as f32 * 24.0;
        let unavailable =
            ingredient_index.is_some_and(|index| missing.is_some_and(|missing| missing[index]));
        event.draw.fill(
            [x, y, 20.0, 20.0],
            if unavailable {
                0xFF9D_4242
            } else {
                0xFF45_4545
            },
        );
        let Some(ingredient) = ingredient_index.and_then(|index| recipe.ingredients.get(index))
        else {
            continue;
        };
        if let Some(id) = ingredient.order.first() {
            if let Ok(identifier) = Identifier::parse(id) {
                if let Some(item) = host.item_key(&identifier) {
                    let _ = event.draw.item(item, [x + 2.0, y + 2.0], 16.0);
                }
            }
        }
        if unavailable {
            event.draw.text("!", [x + 14.0, y + 1.0], 0xFFFF_D46B, true);
        }
    }
    let footer = match status {
        2 => "Recipe placement requested",
        3 => "Recipe could not be placed",
        4 => "Recipe transfer requested",
        _ => "Enter: select recipe",
    };
    event.draw.text(
        footer,
        [panel[0] + 8.0, panel[1] + panel[3] - 9.0],
        0xFF48_4848,
        false,
    );
}

fn crafting_input_recipes<'a>(
    state: &LegacyHorizon,
    host: &dyn ClientHost,
    recipes: &'a [mod_api::Recipe],
) -> Vec<&'a mod_api::Recipe> {
    let craftable_only = state.crafting_craftable_only.load(Ordering::Relaxed);
    let materials = if craftable_only {
        recipe_preview::materials(host)
    } else {
        None
    };
    crafting_recipes(
        host,
        recipes,
        state.crafting_category.load(Ordering::Relaxed),
        craftable_only,
        materials.as_deref(),
    )
}

fn list_window(selected: usize, count: usize) -> (usize, usize) {
    let selected = selected.min(count.saturating_sub(1));
    let start = selected
        .saturating_sub(MAX_VISIBLE_LIST_ROWS - 1)
        .min(count.saturating_sub(MAX_VISIBLE_LIST_ROWS));
    (start, (count - start).min(MAX_VISIBLE_LIST_ROWS))
}

fn scroll_list_focus(selected: usize, count: usize, scroll_y: f64) -> usize {
    if scroll_y < 0.0 {
        (selected + 1).min(count.saturating_sub(1))
    } else if scroll_y > 0.0 {
        selected.saturating_sub(1)
    } else {
        selected
    }
}

// The SDK pin's `DrawContext` has no player-profile preview (fork-only
// `GuiPlayerProfile`); the stock build keeps the button-list placeholder.
#[cfg(feature = "fork-title-api")]
fn draw_skin_preview(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    use mod_api::{GuiEntityLook, GuiEntityView, GuiPlayerProfile, GuiPlayerProfileError};

    let size @ [width, height] = event.draw.size();
    draw_legacy_panorama(event, size);
    let title = translated_label(host, "legacy.menu.change_skin", "Change Skin");
    let subtitle = "Current skin";
    for (text, y) in [(&title[..], 24.0), (subtitle, 38.0)] {
        let x = (width - event.draw.text_width(text)) / 2.0;
        event.draw.text(text, [x, y], 0xFFFF_FFFF, true);
    }

    let top = 56.0;
    let bottom = height - 36.0;
    if bottom <= top {
        return;
    }
    let half_width = (width / 2.0 - 12.0).min(78.0);
    if half_width <= 0.0 {
        return;
    }
    let view = GuiEntityView::new(
        [
            width / 2.0 - half_width,
            top,
            width / 2.0 + half_width,
            bottom,
        ],
        ((bottom - top) / 2.6).min(58.0),
        0.0625,
        GuiEntityLook::At(event.screen.mouse),
    );
    if let Err(error) = event.draw.player_profile(&GuiPlayerProfile::Local, view) {
        let status = match error {
            GuiPlayerProfileError::Pending => "Loading skin preview…",
            _ => "Skin preview unavailable",
        };
        let x = (width - event.draw.text_width(status)) / 2.0;
        event
            .draw
            .text(status, [x, (top + bottom) / 2.0], 0xFFFF_FFFF, true);
    }
}

fn draw_panel_message(event: &mut ScreenRenderPostEvent<'_>, title: &str, message: &str) {
    let [width, height] = event.draw.size();
    draw_legacy_panorama(event, [width, height]);
    let rect = [28.0, 92.0, width - 56.0, height - 122.0];
    play_menu::bevel(event.draw, rect, false);
    let title_width = event.draw.text_width(title);
    event.draw.text(
        title,
        [(width - title_width) / 2.0, 78.0],
        0xFFFF_FFFF,
        true,
    );
    event.draw.text(
        message,
        [rect[0] + 12.0, rect[1] + 12.0],
        0xFF48_4848,
        false,
    );
}

fn confirmation_button_rect(size: [f32; 2], index: usize) -> [f32; 4] {
    let x = ((size[0] - 230.0) / 2.0).floor();
    let y = ((size[1] - 145.0) / 2.0).floor();
    [
        x + 15.0,
        y + 145.0 - 52.0 + index as f32 * 22.0,
        200.0,
        20.0,
    ]
}

fn draw_confirmation(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    reset: bool,
    focus: usize,
) {
    let size = event.draw.size();
    draw_legacy_panorama(event, size);
    let panel = [
        ((size[0] - 230.0) / 2.0).floor(),
        ((size[1] - 145.0) / 2.0).floor(),
        230.0,
        145.0,
    ];
    play_menu::bevel(event.draw, panel, false);
    let title = translated_label(
        host,
        if reset {
            "legacy.menu.reset_settings"
        } else {
            "menu.quit"
        },
        if reset { "Reset Settings" } else { "Exit Game" },
    );
    event.draw.text(
        &title,
        [panel[0] + 15.0, panel[1] + 15.0],
        0xFF48_4848,
        false,
    );
    let message = translated_label(
        host,
        if reset {
            "legacy.menu.reset_message"
        } else {
            "legacy.menu.gameExitMessage"
        },
        if reset {
            "Are you sure you would like to reset your settings to their default values?"
        } else {
            "Are you sure you want to exit the game?"
        },
    );
    for (index, line) in wrap_text(event, &message, 200.0).iter().enumerate() {
        event.draw.text(
            line,
            [panel[0] + 15.0, panel[1] + 35.0 + index as f32 * 12.0],
            0xFF48_4848,
            false,
        );
    }
    for (index, label) in [
        "Cancel",
        if reset {
            "Reset to Defaults"
        } else {
            "Quit Game"
        },
    ]
    .iter()
    .enumerate()
    {
        let rect = confirmation_button_rect(size, index);
        let _ = event.draw.widget_button(
            rect,
            &Text::literal(*label),
            index == 0 || !reset,
            focus == index || contains(rect, event.screen.mouse),
        );
    }
}

/// One piece of a Legacy4J common icon (`CommonIcon`): a physical
/// keyboard/mouse key, a controller button, or literal text such as `+`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum CommonPart {
    Physical(&'static str),
    Pad(ControllerButton),
    Literal(&'static str),
}

/// The keyboard/mouse side of a Legacy4J common icon. Physical names are
/// Horizon's (`key.keyboard.left.shift`, `key.mouse.left`, ...). The
/// menu-tab/page defaults are Legacy4J's own binding defaults (`[`, `]`,
/// arrow keys); Horizon has no mapping registered for them yet.
fn common_keyboard_parts(name: &str) -> &'static [CommonPart] {
    use CommonPart::{Literal, Physical};
    match name {
        "player_movement" => &[
            Physical("key.keyboard.w"),
            Physical("key.keyboard.a"),
            Physical("key.keyboard.s"),
            Physical("key.keyboard.d"),
        ],
        "camera_movement" | "pointer_movement" => &[Physical("key.mouse.left")],
        "menu_quick_action" => &[
            Physical("key.mouse.left"),
            Literal("+"),
            Physical("key.keyboard.left.shift"),
        ],
        "navigation" => &[
            Physical("key.keyboard.up"),
            Physical("key.keyboard.left"),
            Physical("key.keyboard.down"),
            Physical("key.keyboard.right"),
        ],
        "horizontal_navigation" => &[
            Physical("key.keyboard.left"),
            Physical("key.keyboard.right"),
        ],
        "vertical_navigation" => &[
            Physical("key.keyboard.up"),
            Physical("key.keyboard.down"),
        ],
        "control_page" => &[
            Physical("key.keyboard.left.shift"),
            Literal("+"),
            Physical("key.keyboard.left"),
            Literal("  "),
            Physical("key.keyboard.right"),
        ],
        "control_tab" => &[
            Physical("key.keyboard.left.bracket"),
            Literal("  "),
            Physical("key.keyboard.right.bracket"),
        ],
        "control_type" => &[
            Physical("key.keyboard.left.shift"),
            Literal("+"),
            Physical("key.keyboard.left.bracket"),
            Literal("  "),
            Physical("key.keyboard.right.bracket"),
        ],
        "left_crafting_type" => &[
            Physical("key.keyboard.left.shift"),
            Literal("+"),
            Physical("key.keyboard.left.bracket"),
        ],
        "right_crafting_type" => &[
            Physical("key.keyboard.left.shift"),
            Literal("+"),
            Physical("key.keyboard.right.bracket"),
        ],
        "bundle_selection" => &[
            Physical("key.keyboard.1"),
            Literal("  "),
            Physical("key.keyboard.9"),
            Literal("  "),
            Physical("key.mouse.left"),
        ],
        "press" => &[Physical("key.keyboard.enter")],
        "option" => &[Physical("key.keyboard.o")],
        "extra" => &[Physical("key.keyboard.x")],
        "menu_main_action" => &[Physical("key.mouse.left")],
        "menu_off_action" => &[Physical("key.mouse.right")],
        "left_tab" => &[Physical("key.keyboard.left.bracket")],
        "right_tab" => &[Physical("key.keyboard.right.bracket")],
        "cancel_binding" => &[Physical("key.keyboard.escape")],
        _ => &[],
    }
}

/// The controller side of a Legacy4J common icon. Face buttons are named by
/// position (`South` is the confirm face, `North` the top face), matching
/// Horizon's glyph families. Stick entries are stick *clicks*: Horizon has
/// no stick-tilt glyph, so movement prompts show the click art instead of
/// Legacy4J's tilt art.
fn common_controller_parts(name: &str) -> &'static [CommonPart] {
    use CommonPart::{Literal, Pad};
    match name {
        "player_movement" | "camera_movement" | "pointer_movement" | "navigation"
        | "horizontal_navigation" | "vertical_navigation" => &[Pad(ControllerButton::LeftStick)],
        "control_page" => &[Pad(ControllerButton::RightStick)],
        "bundle_selection" => &[Pad(ControllerButton::RightStick)],
        "menu_quick_action" | "option" => &[Pad(ControllerButton::North)],
        "control_tab" => &[
            Pad(ControllerButton::LeftBumper),
            Literal("  "),
            Pad(ControllerButton::RightBumper),
        ],
        "control_type" => &[
            Pad(ControllerButton::LeftTrigger),
            Literal("  "),
            Pad(ControllerButton::RightTrigger),
        ],
        "left_crafting_type" => &[Pad(ControllerButton::LeftTrigger)],
        "right_crafting_type" => &[Pad(ControllerButton::RightTrigger)],
        "press" | "menu_main_action" => &[Pad(ControllerButton::South)],
        "extra" | "menu_off_action" => &[Pad(ControllerButton::West)],
        "left_tab" => &[Pad(ControllerButton::LeftBumper)],
        "right_tab" => &[Pad(ControllerButton::RightBumper)],
        "cancel_binding" => &[Pad(ControllerButton::Select)],
        _ => &[],
    }
}

/// A vanilla gameplay mapping behind a `controlIcon.key.<action>` name.
/// `input_glyph` resolves it against the active device, so one table serves
/// keyboard and controller alike.
fn icon_mapping_action(name: &str) -> Option<&'static str> {
    Some(match name.strip_prefix("key.")? {
        "attack" => "key.attack",
        "pickItem" => "key.pickItem",
        "use" => "key.use",
        "forward" => "key.forward",
        "left" => "key.left",
        "back" => "key.back",
        "right" => "key.right",
        "jump" => "key.jump",
        "sneak" => "key.sneak",
        "sprint" => "key.sprint",
        "inventory" => "key.inventory",
        "drop" => "key.drop",
        "swapOffhand" => "key.swapOffhand",
        "chat" => "key.chat",
        "advancements" => "key.advancements",
        "playerlist" => "key.playerlist",
        "screenshot" => "key.screenshot",
        "togglePerspective" => "key.togglePerspective",
        _ => return None,
    })
}

/// Legacy4J's own key mappings (`controlIcon.legacy.key.*`): the crafting
/// key and the four creative-flight keys, plus held-item cycling. The
/// inventory key is a vanilla mapping and goes through `icon_mapping_action`'s
/// sibling path instead.
fn legacy_key_icon(
    host: &dyn ClientHost,
    name: &str,
    controller_driving: bool,
) -> Option<Vec<ResolvedIcon>> {
    let glyph = |glyph: Option<InputGlyph>| {
        Some(vec![glyph.map_or(ResolvedIcon::Text("□".into()), ResolvedIcon::Glyph)])
    };
    match name {
        "legacy.key.crafting" => {
            // Legacy4J defaults crafting to E; its controller default is the
            // left face button (its `LEFT_BUTTON` binding).
            if controller_driving {
                glyph(host.controller_input_glyph(ControllerButton::West))
            } else {
                glyph(host.key_input_glyph("key.keyboard.e"))
            }
        }
        "legacy.key.inventory" => glyph(host.input_glyph("key.inventory")),
        "legacy.key.flyUp" => {
            fly_key(host, controller_driving, "key.keyboard.up", ControllerButton::DPadUp)
        }
        "legacy.key.flyDown" => {
            fly_key(host, controller_driving, "key.keyboard.down", ControllerButton::DPadDown)
        }
        "legacy.key.flyLeft" => {
            fly_key(host, controller_driving, "key.keyboard.left", ControllerButton::DPadLeft)
        }
        "legacy.key.flyRight" => {
            fly_key(
                host,
                controller_driving,
                "key.keyboard.right",
                ControllerButton::DPadRight,
            )
        }
        "legacy.key.cycleHeldLeft" => {
            // Legacy4J defaults held-item cycling to PageDown/PageUp.
            if controller_driving {
                glyph(host.controller_input_glyph(ControllerButton::LeftBumper))
            } else {
                glyph(host.key_input_glyph("key.keyboard.page.down"))
            }
        }
        "legacy.key.cycleHeldRight" => {
            if controller_driving {
                glyph(host.controller_input_glyph(ControllerButton::RightBumper))
            } else {
                glyph(host.key_input_glyph("key.keyboard.page.up"))
            }
        }
        _ => None,
    }
}

fn fly_key(
    host: &dyn ClientHost,
    controller_driving: bool,
    physical: &str,
    button: ControllerButton,
) -> Option<Vec<ResolvedIcon>> {
    let glyph = if controller_driving {
        host.controller_input_glyph(button)
    } else {
        host.key_input_glyph(physical)
    };
    Some(vec![glyph.map_or(ResolvedIcon::Text("□".into()), ResolvedIcon::Glyph)])
}

/// Whether controller glyphs are driving right now, probed through a bound
/// action both devices share (`key.jump`): in controller mode the probe
/// carries controller artwork, otherwise a keyboard keycap.
fn controller_driving_glyphs(host: &dyn ClientHost) -> bool {
    matches!(host.input_glyph("key.jump"), Some(glyph) if glyph.controller().is_some())
}

#[derive(Clone, Debug, PartialEq)]
enum ResolvedIcon {
    Glyph(InputGlyph),
    Text(String),
}

/// Resolve one `controlIcon.*` element the way Legacy4J's
/// `LegacyGuiElements` does: common icons switch with the active control
/// type, and `controlIcon.key.*` / `controlIcon.legacy.key.*` follow the
/// mapping's current binding. `None` means the name is unknown here.
fn resolve_control_icon(host: &dyn ClientHost, id: &str) -> Option<Vec<ResolvedIcon>> {
    let name = id.strip_prefix("controlIcon.").unwrap_or(id);
    if let Some(action) = icon_mapping_action(name) {
        return Some(vec![
            host.input_glyph(action)
                .map_or(ResolvedIcon::Text("□".into()), ResolvedIcon::Glyph),
        ]);
    }
    let driving = controller_driving_glyphs(host);
    if let Some(parts) = legacy_key_icon(host, name, driving) {
        return Some(parts);
    }
    let parts = if driving {
        common_controller_parts(name)
    } else {
        common_keyboard_parts(name)
    };
    if parts.is_empty() {
        return None;
    }
    Some(
        parts
            .iter()
            .map(|part| match *part {
                CommonPart::Physical(key) => host
                    .key_input_glyph(key)
                    .map_or(ResolvedIcon::Text("□".into()), ResolvedIcon::Glyph),
                CommonPart::Pad(button) => host
                    .controller_input_glyph(button)
                    .map_or(ResolvedIcon::Text("□".into()), ResolvedIcon::Glyph),
                CommonPart::Literal(text) => ResolvedIcon::Text(text.to_owned()),
            })
            .collect(),
    )
}

/// A `(translate key, ordered control-icon args)` pair from a UI definition.
/// Legacy4J repeats messages across scale branches, sometimes with
/// different args, so deduplication keeps the pair, not just the key.
#[derive(Clone, Debug, PartialEq)]
struct MessageComponent {
    key: String,
    args: Vec<String>,
}

fn collect_message_components(value: &Value, out: &mut Vec<MessageComponent>) {
    match value {
        Value::Object(object) => {
            if let Some(key) = object.get("translate").and_then(Value::as_str)
                && key.contains("_message")
            {
                let args = object
                    .get("args")
                    .and_then(Value::as_array)
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(|arg| arg.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                let component = MessageComponent {
                    key: key.to_owned(),
                    args,
                };
                if !out.contains(&component) {
                    out.push(component);
                }
            }
            for child in object.values() {
                collect_message_components(child, out);
            }
        }
        Value::Array(values) => {
            for child in values {
                collect_message_components(child, out);
            }
        }
        _ => {}
    }
}

fn strip_legacy_formatting(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            let _ = chars.next();
        } else {
            plain.push(c);
        }
    }
    plain
}

/// One piece of a help-article paragraph: literal text, or a `controlIcon.*`
/// element standing in for one `%s` placeholder.
#[derive(Clone, Debug, PartialEq)]
enum ArticleSegment {
    Text(String),
    Icon(String),
}

/// Substitute `icons` into the `%s` placeholders of `text` in order. A
/// placeholder with no icon left shows Legacy4J's missing-glyph box; icons
/// beyond the placeholder count are dropped, as an unused translation
/// argument would be.
fn split_message(text: &str, icons: &[String]) -> Vec<ArticleSegment> {
    let mut segments = Vec::new();
    let mut placeholders = text.split("%s");
    let Some(first) = placeholders.next() else {
        return segments;
    };
    if !first.is_empty() {
        segments.push(ArticleSegment::Text(first.to_owned()));
    }
    for (index, piece) in placeholders.enumerate() {
        match icons.get(index) {
            Some(icon) => segments.push(ArticleSegment::Icon(icon.clone())),
            None => segments.push(ArticleSegment::Text("□".into())),
        }
        if !piece.is_empty() {
            segments.push(ArticleSegment::Text(piece.to_owned()));
        }
    }
    segments
}

/// Split substituted segments into paragraphs at the translation's newlines.
fn paragraphize(segments: Vec<ArticleSegment>) -> Vec<Vec<ArticleSegment>> {
    let mut paragraphs: Vec<Vec<ArticleSegment>> = vec![Vec::new()];
    for segment in segments {
        match segment {
            ArticleSegment::Text(text) => {
                let mut pieces = text.split('\n');
                if let Some(first) = pieces.next() {
                    if !first.is_empty() {
                        paragraphs
                            .last_mut()
                            .expect("paragraphs starts with one")
                            .push(ArticleSegment::Text(first.to_owned()));
                    }
                }
                for piece in pieces {
                    paragraphs.push(Vec::new());
                    if !piece.is_empty() {
                        paragraphs
                            .last_mut()
                            .expect("just pushed")
                            .push(ArticleSegment::Text(piece.to_owned()));
                    }
                }
            }
            icon @ ArticleSegment::Icon(_) => {
                paragraphs
                    .last_mut()
                    .expect("paragraphs starts with one")
                    .push(icon);
            }
        }
    }
    paragraphs
}

fn how_to_play_paragraphs(
    host: &dyn ClientHost,
    section: usize,
) -> Vec<Vec<ArticleSegment>> {
    let section = section.min(HOW_TO_PLAY_IDS.len() - 1);
    let resource = format!(
        "legacy:ui_definitions/how_to_play/{}.json",
        HOW_TO_PLAY_IDS[section]
    );
    let Ok(id) = Identifier::parse(&resource) else {
        return Vec::new();
    };
    let Some(bytes) = host.resource(PackType::ClientResources, &id) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    let mut components = Vec::new();
    collect_message_components(&value, &mut components);
    let mut segments = Vec::new();
    for component in &components {
        let Some(text) = host.translate(&component.key) else {
            continue;
        };
        if !segments.is_empty() {
            segments.push(ArticleSegment::Text("\n\n".into()));
        }
        segments.extend(split_message(
            &strip_legacy_formatting(&text),
            &component.args,
        ));
    }
    if segments.is_empty() {
        return Vec::new();
    }
    paragraphize(segments)
}

/// A word or a resolved input glyph laid out on one article line.
#[derive(Clone, Debug, PartialEq)]
enum ArticleItem {
    Word(String),
    Glyph(InputGlyph),
}

struct ArticleLine {
    items: Vec<ArticleItem>,
    height: f32,
}

fn article_item_width(event: &ScreenRenderPostEvent<'_>, item: &ArticleItem) -> f32 {
    match item {
        ArticleItem::Word(word) => event.draw.text_width(word),
        ArticleItem::Glyph(glyph) => glyph.size()[0],
    }
}

/// Wrap article paragraphs (with `controlIcon.*` segments resolved through
/// the host) to `width`. Glyphs keep their SDK layout size; a line grows to
/// the tallest glyph on it. Unresolvable icons fall back to the
/// missing-glyph box Legacy4J shows for an absent element.
fn wrap_article(
    host: &dyn ClientHost,
    event: &ScreenRenderPostEvent<'_>,
    paragraphs: &[Vec<ArticleSegment>],
    width: f32,
) -> Vec<ArticleLine> {
    let space = event.draw.text_width(" ");
    let mut lines = Vec::new();
    for paragraph in paragraphs {
        let mut items: Vec<ArticleItem> = Vec::new();
        for segment in paragraph {
            match segment {
                ArticleSegment::Text(text) => {
                    items.extend(text.split_whitespace().map(|word| ArticleItem::Word(word.to_owned())));
                }
                ArticleSegment::Icon(id) => match resolve_control_icon(host, id) {
                    Some(parts) => items.extend(parts.into_iter().map(|part| match part {
                        ResolvedIcon::Glyph(glyph) => ArticleItem::Glyph(glyph),
                        ResolvedIcon::Text(text) => ArticleItem::Word(text),
                    })),
                    None => items.push(ArticleItem::Word("□".into())),
                },
            }
        }
        if items.is_empty() {
            lines.push(ArticleLine { items, height: 10.0 });
            continue;
        }
        let mut line: Vec<ArticleItem> = Vec::new();
        let mut line_width = 0.0;
        for item in items {
            let item_width = article_item_width(event, &item);
            let needed = if line.is_empty() { item_width } else { line_width + space + item_width };
            if !line.is_empty() && needed > width {
                lines.push(article_line(std::mem::take(&mut line)));
                line_width = item_width;
            } else {
                line_width = needed;
            }
            line.push(item);
        }
        if !line.is_empty() {
            lines.push(article_line(line));
        }
    }
    lines
}

fn article_line(items: Vec<ArticleItem>) -> ArticleLine {
    let height = items
        .iter()
        .map(|item| match item {
            ArticleItem::Word(_) => 10.0,
            ArticleItem::Glyph(glyph) => glyph.size()[1].max(10.0),
        })
        .fold(10.0, f32::max);
    ArticleLine { items, height }
}

fn wrap_text(event: &ScreenRenderPostEvent<'_>, text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && event.draw.text_width(&candidate) > width {
                lines.push(std::mem::take(&mut line));
                line.push_str(word);
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

fn draw_how_to_play_article(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    section: usize,
    scroll: usize,
) {
    let [width, height] = event.draw.size();
    draw_legacy_panorama(event, [width, height]);
    let section = section.min(HOW_TO_PLAY_SECTIONS.len() - 1);
    let rect = [28.0, 92.0, width - 56.0, height - 122.0];
    let title = translated_label(
        host,
        HOW_TO_PLAY_KEYS[section],
        HOW_TO_PLAY_SECTIONS[section],
    );
    let title_width = event.draw.text_width(&title);
    event.draw.text(
        &title,
        [(width - title_width) / 2.0, 78.0],
        0xFF80_FF80,
        true,
    );
    let paragraphs = how_to_play_paragraphs(host, section);
    let fallback = "This Legacy4J help page has no readable text in the active resource packs.";
    let paragraphs = if paragraphs.is_empty() {
        vec![vec![ArticleSegment::Text(fallback.into())]]
    } else {
        paragraphs
    };
    let lines = wrap_article(host, event, &paragraphs, rect[2] - 24.0);
    let space = event.draw.text_width(" ");
    let mut y = rect[1] + 10.0;
    for line in lines.iter().skip(scroll) {
        if y + line.height > rect[1] + rect[3] - 14.0 {
            break;
        }
        let mut x = rect[0] + 12.0;
        for item in &line.items {
            match item {
                ArticleItem::Word(word) => {
                    event.draw.text(word, [x, y], 0xFFFF_FFFF, true);
                    x += event.draw.text_width(word);
                }
                ArticleItem::Glyph(glyph) => {
                    let drawn = event.draw.input_glyph(glyph, [x, y], 0xFFFF_FFFF);
                    if !drawn {
                        event.draw.text(glyph.label(), [x, y], 0xFFFF_FFFF, true);
                    }
                    x += glyph.size()[0];
                }
            }
            x += space;
        }
        y += line.height;
    }
    let max_lines = ((rect[3] - 24.0) / 10.0).max(1.0) as usize;
    let arrow_y = rect[1] + rect[3] + 3.0;
    if scroll > 0
        && !event.draw.sprite(
            "legacy:gui/sprites/widget/scroll_up",
            [0.0, 0.0, 13.0, 7.0],
            [rect[0] + rect[2] - 29.0, arrow_y, 13.0, 7.0],
            None,
        )
    {
        event.draw.quad(
            [
                [rect[0] + rect[2] - 22.5, arrow_y],
                [rect[0] + rect[2] - 29.0, arrow_y + 7.0],
                [rect[0] + rect[2] - 16.0, arrow_y + 7.0],
                [rect[0] + rect[2] - 22.5, arrow_y],
            ],
            0xFFFF_FFFF,
        );
    }
    if scroll + max_lines < lines.len()
        && !event.draw.sprite(
            "legacy:gui/sprites/widget/scroll_down",
            [0.0, 0.0, 13.0, 7.0],
            [rect[0] + rect[2] - 13.0, arrow_y, 13.0, 7.0],
            None,
        )
    {
        event.draw.quad(
            [
                [rect[0] + rect[2] - 13.0, arrow_y],
                [rect[0] + rect[2], arrow_y],
                [rect[0] + rect[2] - 6.5, arrow_y + 7.0],
                [rect[0] + rect[2] - 13.0, arrow_y],
            ],
            0xFFFF_FFFF,
        );
    }
}

fn draw_page(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    page: usize,
    keyboard_focus: usize,
    how_to_play_section: usize,
    article_scroll: usize,
    store_category: usize,
    play_tab: usize,
    audio: &audio::Options,
    interface: &interface::Options,
) {
    match page {
        PAGE_HELP_AND_OPTIONS => draw_menu(
            host,
            event,
            &HELP_AND_OPTIONS_BUTTONS,
            &HELP_AND_OPTIONS_KEYS,
            keyboard_focus,
            false,
            None,
        ),
        PAGE_CONTROLS => draw_menu(
            host,
            event,
            &CONTROLS_BUTTONS,
            &CONTROLS_KEYS,
            keyboard_focus,
            false,
            None,
        ),
        PAGE_SETTINGS => draw_menu(
            host,
            event,
            &SETTINGS_BUTTONS,
            &SETTINGS_KEYS,
            keyboard_focus,
            false,
            None,
        ),
        PAGE_PLAY_GAME => play_menu::draw(host, event, play_tab),
        PAGE_LEADERBOARDS => draw_panel_message(
            event,
            "Leaderboards",
            "Overall                         My Score",
        ),
        PAGE_STORE => draw_menu(
            host,
            event,
            &STORE_BUTTONS,
            &[],
            keyboard_focus,
            false,
            Some(("legacy.menu.store", "Minecraft Store")),
        ),
        #[cfg(feature = "fork-title-api")]
        PAGE_CHANGE_SKIN => draw_skin_preview(host, event),
        #[cfg(not(feature = "fork-title-api"))]
        PAGE_CHANGE_SKIN => draw_menu(
            host,
            event,
            &CHANGE_SKIN_BUTTONS,
            &[],
            keyboard_focus,
            false,
            Some(("legacy.menu.change_skin", "Change Skin")),
        ),
        PAGE_HOW_TO_PLAY => draw_how_to_play_index(host, event, keyboard_focus),
        PAGE_HOW_TO_PLAY_ARTICLE => {
            draw_how_to_play_article(host, event, how_to_play_section, article_scroll)
        }
        PAGE_CREDITS => draw_menu(
            host,
            event,
            &CREDITS_BUTTONS,
            &CREDITS_KEYS,
            keyboard_focus,
            false,
            None,
        ),
        PAGE_EXIT | PAGE_RESET_SETTINGS => {
            draw_confirmation(host, event, page == PAGE_RESET_SETTINGS, keyboard_focus)
        }
        PAGE_STORE_CATEGORY => {
            let category = STORE_BUTTONS[store_category.min(STORE_BUTTONS.len() - 1)];
            draw_panel_message(
                event,
                category,
                "No installed Legacy4J store content was found in this category.",
            );
        }
        PAGE_GAME_OPTIONS => game_options::draw(host, event, keyboard_focus, interface),
        page if option_page(page).is_some() => {
            let (labels, title) = option_page(page).expect("checked above");
            draw_option_page(
                host,
                event,
                labels,
                title,
                keyboard_focus,
                page,
                audio,
                interface,
            );
        }
        _ => draw_menu(
            host,
            event,
            &BUTTONS,
            &BUTTON_KEYS,
            keyboard_focus,
            true,
            None,
        ),
    }
}

fn page_button_count(page: usize) -> usize {
    match page {
        PAGE_HELP_AND_OPTIONS => HELP_AND_OPTIONS_BUTTONS.len(),
        PAGE_CONTROLS => CONTROLS_BUTTONS.len(),
        PAGE_SETTINGS => SETTINGS_BUTTONS.len(),
        PAGE_PLAY_GAME => PLAY_GAME_TABS.len(),
        PAGE_STORE => STORE_BUTTONS.len(),
        #[cfg(feature = "fork-title-api")]
        PAGE_CHANGE_SKIN => 0,
        #[cfg(not(feature = "fork-title-api"))]
        PAGE_CHANGE_SKIN => CHANGE_SKIN_BUTTONS.len(),
        PAGE_HOW_TO_PLAY => HOW_TO_PLAY_SECTIONS.len(),
        PAGE_HOW_TO_PLAY_ARTICLE | PAGE_LEADERBOARDS | PAGE_CREDITS_ROLL => 0,
        PAGE_CREDITS => CREDITS_BUTTONS.len(),
        PAGE_EXIT => EXIT_BUTTONS.len(),
        PAGE_RESET_SETTINGS => RESET_SETTINGS_BUTTONS.len(),
        PAGE_STORE_CATEGORY => 0,
        page if option_page(page).is_some() => {
            option_page(page).map_or(0, |(labels, _)| labels.len())
        }
        _ => BUTTONS.len(),
    }
}

fn parent_page(page: usize) -> Option<(usize, usize)> {
    match page {
        PAGE_HELP_AND_OPTIONS => Some((PAGE_TITLE, 2)),
        PAGE_CONTROLS => Some((PAGE_HELP_AND_OPTIONS, 2)),
        PAGE_SETTINGS => Some((PAGE_HELP_AND_OPTIONS, 3)),
        PAGE_PLAY_GAME => Some((PAGE_TITLE, 0)),
        PAGE_LEADERBOARDS => Some((PAGE_TITLE, 1)),
        PAGE_STORE => Some((PAGE_TITLE, 3)),
        PAGE_CHANGE_SKIN => Some((PAGE_HELP_AND_OPTIONS, 0)),
        PAGE_HOW_TO_PLAY => Some((PAGE_HELP_AND_OPTIONS, 1)),
        PAGE_HOW_TO_PLAY_ARTICLE => Some((PAGE_HOW_TO_PLAY, 0)),
        PAGE_CREDITS => Some((PAGE_HELP_AND_OPTIONS, 4)),
        PAGE_CREDITS_ROLL => Some((PAGE_CREDITS, 0)),
        PAGE_EXIT => Some((PAGE_TITLE, 4)),
        PAGE_MOUSE_SETTINGS => Some((PAGE_CONTROLS, 0)),
        PAGE_KEY_BINDS => Some((PAGE_CONTROLS, 1)),
        PAGE_CONTROLLER => Some((PAGE_CONTROLS, 2)),
        PAGE_GAME_OPTIONS => Some((PAGE_SETTINGS, 0)),
        PAGE_ADVANCED_GAME_OPTIONS => Some((PAGE_GAME_OPTIONS, 0)),
        PAGE_AUDIO => Some((PAGE_SETTINGS, 1)),
        PAGE_GRAPHICS => Some((PAGE_SETTINGS, 2)),
        PAGE_USER_INTERFACE => Some((PAGE_SETTINGS, 3)),
        PAGE_RESET_SETTINGS => Some((PAGE_SETTINGS, 4)),
        PAGE_STORE_CATEGORY => Some((PAGE_STORE, 0)),
        _ => None,
    }
}

fn child_page(page: usize, index: usize) -> Option<usize> {
    match (page, index) {
        (PAGE_TITLE, 0) => Some(PAGE_PLAY_GAME),
        (PAGE_TITLE, 1) => Some(PAGE_LEADERBOARDS),
        (PAGE_TITLE, 2) => Some(PAGE_HELP_AND_OPTIONS),
        (PAGE_TITLE, 3) => Some(PAGE_STORE),
        (PAGE_TITLE, 4) => Some(PAGE_EXIT),
        (PAGE_HELP_AND_OPTIONS, 0) => Some(PAGE_CHANGE_SKIN),
        (PAGE_HELP_AND_OPTIONS, 1) => Some(PAGE_HOW_TO_PLAY),
        (PAGE_HELP_AND_OPTIONS, 2) => Some(PAGE_CONTROLS),
        (PAGE_HELP_AND_OPTIONS, 3) => Some(PAGE_SETTINGS),
        (PAGE_HELP_AND_OPTIONS, 4) => Some(PAGE_CREDITS),
        (PAGE_CREDITS, 0) => Some(PAGE_CREDITS_ROLL),
        (PAGE_CONTROLS, 0) => Some(PAGE_MOUSE_SETTINGS),
        (PAGE_CONTROLS, 1) => Some(PAGE_KEY_BINDS),
        (PAGE_CONTROLS, 2) => Some(PAGE_CONTROLLER),
        (PAGE_SETTINGS, 0) => Some(PAGE_GAME_OPTIONS),
        (PAGE_SETTINGS, 1) => Some(PAGE_AUDIO),
        (PAGE_SETTINGS, 2) => Some(PAGE_GRAPHICS),
        (PAGE_SETTINGS, 3) => Some(PAGE_USER_INTERFACE),
        (PAGE_SETTINGS, 4) => Some(PAGE_RESET_SETTINGS),
        (PAGE_STORE, _) => Some(PAGE_STORE_CATEGORY),
        (PAGE_HOW_TO_PLAY, _) => Some(PAGE_HOW_TO_PLAY_ARTICLE),
        (PAGE_RESET_SETTINGS, 0 | 1) => Some(PAGE_SETTINGS),
        (PAGE_EXIT, 0) => Some(PAGE_TITLE),
        _ => None,
    }
}

fn visible_button_window(page: usize, focus: usize) -> (usize, usize) {
    if page == PAGE_GAME_OPTIONS {
        (0, GAME_OPTIONS.len())
    } else if page == PAGE_HOW_TO_PLAY {
        list_window(focus, HOW_TO_PLAY_SECTIONS.len())
    } else if let Some((labels, _)) = option_page(page) {
        list_window(focus, labels.len())
    } else {
        (0, page_button_count(page))
    }
}

fn draw_legacy_panorama(event: &mut ScreenRenderPostEvent<'_>, size: [f32; 2]) {
    // Legacy4J treats the 1230x216 strip as an 820:144 scrolling panorama.
    // Convert its virtual source rectangle back into the texture's real pixels.
    let virtual_width = size[1] * 820.0 / 144.0;
    let source_width = (PANORAMA_WIDTH * size[0] / virtual_width).min(PANORAMA_WIDTH);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |duration| duration.as_millis() as f32);
    let source_x =
        (millis * PANORAMA_WIDTH * 144.0 / (360.0 * 66.32 * 820.0)).rem_euclid(PANORAMA_WIDTH);
    let first_width = source_width.min(PANORAMA_WIDTH - source_x);
    let first_dst = size[0] * first_width / source_width;
    let _ = event.draw.sprite(
        PANORAMA_DAY,
        [source_x, 0.0, first_width, PANORAMA_HEIGHT],
        [0.0, 0.0, first_dst, size[1]],
        None,
    );
    let remaining = source_width - first_width;
    if remaining > 0.0 {
        let _ = event.draw.sprite(
            PANORAMA_DAY,
            [0.0, 0.0, remaining, PANORAMA_HEIGHT],
            [first_dst, 0.0, size[0] - first_dst, size[1]],
            None,
        );
    }
}

#[mod_api::horizon_mod]
impl Hooks for LegacyHorizon {
    fn register_commands(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(mod_api::Command::new("legacy_mobcaps"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("legacy_mobcaps") {
            return Flow::Continue;
        }
        if let Some(dimension) = event.command.dimension.id(host) {
            let message = self.mobcaps.status(host, &dimension);
            let _ = host.commands().feedback(Text::literal(message));
        }
        Flow::Cancel
    }

    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &RegistrationContext) {
        self.mobcaps.register(registrar);
    }

    fn potential_spawns(
        &self,
        host: &dyn mod_api::Host,
        event: &mut mod_api::PotentialSpawnsEvent<'_>,
    ) -> Flow {
        self.mobcaps.observe(host, event);
        Flow::Continue
    }

    fn mob_spawn_position_check(
        &self,
        host: &dyn mod_api::Host,
        event: &mut mod_api::MobSpawnPositionCheckEvent<'_>,
    ) {
        self.mobcaps.check(host, event);
    }

    fn entity_enter_love_mode_pre(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::EntityEnterLoveModePreEvent,
    ) -> Flow {
        let mut canceled = false;
        self.mobcaps.check_love_entry(
            host,
            event.animal,
            event.level,
            event.feeder,
            &mut canceled,
        );
        if canceled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn entity_join_level(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::EntityJoinLevelEvent<'_>,
    ) -> Flow {
        self.mobcaps.invalidate(event.dimension);
        Flow::Continue
    }

    fn entity_leave_level(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::EntityLeaveLevelEvent<'_>,
    ) {
        self.mobcaps.invalidate(event.dimension);
    }

    fn server_tick(
        &self,
        host: &mut dyn mod_api::ServerHost,
        _: &mut mod_api::ServerTickEvent<'_>,
    ) {
        self.mobcaps.next_tick();
        self.mobcaps.sync_creature_limit(host);
        controller::set_server(true);
    }

    fn server_stopped(&self, _: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        self.mobcaps.clear();
        controller::set_server(false);
    }
    fn customize_boss_event_progress(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::CustomizeBossEventProgressEvent<'_>,
    ) -> Flow {
        event.y += hud::boss_bar_drop();
        Flow::Continue
    }

    fn customize_chat_overlay(
        &self,
        _: &mut dyn ClientHost,
        event: &mut mod_api::CustomizeChatOverlayEvent,
    ) {
        // The open chat's input box stays put, so its lines do too.
        if !event.focused {
            let [x, y] = hud::chat_offset();
            event.x += x;
            event.y += y;
        }
    }

    fn render_gui_pre(&self, _: &dyn ClientHost, _: &mut mod_api::RenderGuiPreEvent) -> Flow {
        if self.interface.enabled(interface::Setting::Hud) {
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }

    fn block_highlight(&self, _: &dyn ClientHost, _: &mut mod_api::BlockHighlightEvent) -> Flow {
        if self.interface.enabled(interface::Setting::Hud) {
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }

    fn client_chat_received(
        &self,
        _: &mut dyn ClientHost,
        event: &mut mod_api::ClientChatReceivedEvent<'_>,
    ) -> Flow {
        if self.interface.suppress_message(event.system, event.message) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn render_tooltip_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::RenderTooltipPreEvent<'_>,
    ) -> mod_api::Flow {
        // Draw the Legacy-style pointer panel for tooltips.
        // The pointer panel sprite key is "legacy:gui/sprites/tiles/pointer_panel"
        // (24x24 logical size; the atlas resolves it as a 24x24 sprite).
        let _ = event.draw.sprite(
            "legacy:gui/sprites/tiles/pointer_panel",
            [0.0, 0.0, 24.0, 24.0],
            [
                event.place.x as f32,
                event.place.y as f32,
                24.0,
                24.0,
            ],
            Some(0xFFFFFFFF),
        );
        // Cancel the engine's default tooltip draw so our custom rendering
        // (pointer panel + any additional elements) is the only thing shown.
        Flow::Cancel
    }
    fn render_hand(&self, _: &dyn ClientHost, _: &mut mod_api::RenderHandEvent<'_, '_>) -> Flow {
        if self.interface.display_hand() {
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }
    fn play_sound(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::PlaySoundEvent<'_>) {
        self.audio.filter(event.sound);
    }

    fn camera_roll(&self, host: &dyn ClientHost, event: &mut mod_api::CameraRollEvent) {
        if self
            .interface
            .enabled(interface::Setting::FlyingViewRolling)
        {
            event.roll += flight_camera::bank(host);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        // Keep the exit-book snapshot current and perform a confirmed
        // discard (`close_screen` needs `&mut dyn ClientHost`, which the
        // input handlers do not have; the Escape path discards unsaved
        // book edits exactly as Legacy4J's confirmation does).
        let overlay = host.editor_overlay();
        self.track_book_edit(&overlay);
        if self.book_close_request.swap(false, Ordering::Relaxed)
            && matches!(overlay, Some(EditorOverlayView::BookEdit { .. }))
        {
            self.book_exit_confirm.store(false, Ordering::Relaxed);
            let _ = host.close_screen();
        }
        self.pause.tick(host);
        {
            let request = self.play_request.swap(0, Ordering::Relaxed);
            if request != 0
                && self.page.load(Ordering::Relaxed) == PAGE_PLAY_GAME
                && host
                    .observed_screen_id()
                    .is_some_and(|screen| screen.id == TITLE_SCREEN)
            {
                let _ = host.request_title(play_menu::destination(request - 1));
            }
        }
        match host.observed_screen_id() {
            None => {
                self.pause.reset();
                controller::set_title_active(false);
            }
            Some(screen) if screen.id != pause_menu::SCREEN => self.pause.reset(),
            Some(_) => {}
        }
        self.audio.sync(host);
        self.interface.sync(host);
        hud::sync(host);
        let Some(recipe_id) = self.crafting_request.lock().unwrap().take() else {
            return;
        };
        if !host
            .observed_screen_id()
            .is_some_and(|screen| screen.id == "inventory")
        {
            return;
        }
        if !host
            .current_screen()
            .is_some_and(|screen| screen.menu.as_deref() == Some("minecraft:crafting"))
        {
            return;
        }
        if !host
            .recipes_of_type("minecraft:crafting")
            .iter()
            .any(|recipe| recipe.id == recipe_id)
        {
            self.crafting_status.store(3, Ordering::Relaxed);
            return;
        }
        let book_ids = host.recipe_book_ids(&recipe_id);
        if let Some(book_id) = book_ids.first() {
            let status = match host.place_recipe(*book_id, false) {
                Ok(()) => 2,
                Err(error) => {
                    eprintln!(
                        "Legacy Horizon: place_recipe refused {}: {error}",
                        recipe_id
                    );
                    3
                }
            };
            self.crafting_status.store(status, Ordering::Relaxed);
        } else {
            host.transfer_recipe_id(&recipe_id, false);
            self.crafting_status.store(4, Ordering::Relaxed);
        }
    }

    fn register_dimension_transition_screen(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDimensionTransitionScreenEvent<'_>,
    ) {
        let mut conditional = |screen: &str, to: &str, from: &str| {
            event.screens.push(DimensionTransitionScreen {
                screen: screen.to_owned(),
                transition: DimensionTransition::Conditional {
                    to: to.to_owned(),
                    from: from.to_owned(),
                },
            });
        };

        conditional(
            LOADING_ENTER_NETHER,
            "minecraft:the_nether",
            "minecraft:overworld",
        );
        conditional(
            LOADING_ENTER_NETHER,
            "minecraft:the_nether",
            "minecraft:the_end",
        );
        conditional(
            LOADING_ENTER_END,
            "minecraft:the_end",
            "minecraft:overworld",
        );
        conditional(
            LOADING_ENTER_END,
            "minecraft:the_end",
            "minecraft:the_nether",
        );
        conditional(
            LOADING_LEAVE_NETHER,
            "minecraft:overworld",
            "minecraft:the_nether",
        );
        conditional(
            LOADING_LEAVE_END,
            "minecraft:overworld",
            "minecraft:the_end",
        );
        for dimension in [
            "minecraft:overworld",
            "minecraft:the_nether",
            "minecraft:the_end",
        ] {
            conditional(LOADING_RESPAWN, dimension, dimension);
        }
    }

    fn closing_save_screen_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ClosingSaveScreenDrawEvent<'_>,
    ) -> Option<()> {
        let [width, height] = event.draw.size();
        let center = height / 2.0;
        event.draw.fill([0.0, 0.0, width, height], 0xFF18_1B20);
        let message = translated_label(host, "menu.savingLevel", "Saving world");
        let text_width = event.draw.text_width(&message);
        event.draw.text(
            &message,
            [(width - text_width) / 2.0, center - 12.0],
            0xFFFF_FFFF,
            false,
        );
        if let Some(progress) = event.progress.filter(|value| value.is_finite()) {
            let bar = width.min(200.0) * 0.8;
            let x = (width - bar) / 2.0;
            event.draw.fill([x, center + 6.0, bar, 3.0], 0xFF44_4B56);
            event.draw.fill(
                [x, center + 6.0, bar * progress.clamp(0.0, 1.0), 3.0],
                0xFF9B_DDAB,
            );
        }
        Some(())
    }

    fn dimension_transition_screen_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut DimensionTransitionScreenDrawEvent<'_>,
    ) {
        draw_dimension_loading(host, event);
    }

    #[cfg(feature = "fork-crafting-slots")]
    fn crafting_table_slots(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::CraftingTableSlotsEvent<'_>,
    ) {
        for (index, position) in event.positions[..9].iter_mut().enumerate() {
            *position = [
                30.0 + (index % 3) as f32 * 22.0,
                16.0 + (index / 3) as f32 * 19.0,
            ];
        }
        event.positions[9] = [132.0, 35.0];
    }

    #[cfg(feature = "fork-crafting-slots")]
    fn screen_room_left(&self, _: &dyn ClientHost, event: &mut mod_api::ScreenRoomLeftEvent<'_>) {
        if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting") {
            event.left = event
                .left
                .max(CRAFTING_PANEL_WIDTH + CRAFTING_PANEL_GAP + 2.0);
        }
    }

    #[cfg(not(feature = "fork-crafting-slots"))]
    fn screen_room(&self, _: &dyn ClientHost, event: &mut mod_api::ScreenRoomEvent<'_>) {
        if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting") {
            event.right = event
                .right
                .max(CRAFTING_PANEL_WIDTH + CRAFTING_PANEL_GAP + 2.0);
        }
    }

    fn screen_closing(&self, _: &dyn ClientHost, event: &mut mod_api::ScreenClosingEvent<'_>) {
        if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting") {
            self.crafting_request.lock().unwrap().take();
            self.crafting_panel.lock().unwrap().take();
            self.crafting_status.store(0, Ordering::Relaxed);
            self.crafting_craftable_only.store(false, Ordering::Relaxed);
        }
    }

    fn screen_render_pre(&self, _: &dyn ClientHost, event: &mut ScreenRenderPreEvent<'_>) -> Flow {
        if event.screen.id == TITLE_SCREEN
            || event.screen.id == pause_menu::SCREEN
            || book_sign::is_editor_id(event.screen.id)
        {
            // The title's, the pause menu's and the book/sign editors'
            // normal drawing is replaced, then screen_render_post paints
            // Legacy4J's over the same hitboxes. Toasts stay above it.
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        *self.window_size.lock().unwrap() = event.draw.size();
        controller::set_title_active(
            event.screen.id == TITLE_SCREEN || event.screen.id == pause_menu::SCREEN,
        );
        if book_sign::is_editor_id(event.screen.id) {
            if let Some(overlay) = host.editor_overlay() {
                let confirming = self.book_exit_confirm.load(Ordering::Relaxed);
                book_sign::draw_editor(host, event, &overlay, confirming);
            }
            return;
        }
        if event.screen.id == TITLE_SCREEN || event.screen.id == pause_menu::SCREEN {
            while let Some(key) = controller::take_menu_key() {
                let mut input = ScreenKeyPressedPreEvent {
                    screen: event.screen,
                    key,
                    repeat: false,
                    modifiers: 0,
                    cancelled: false,
                };
                self.screen_key_pressed_pre(host, &mut input);
            }
        }
        self.audio.sync(host);
        self.interface.sync(host);
        hud::sync(host);
        #[cfg(feature = "fork-screen-slots")]
        if event.screen.id == "inventory"
            && let Some(menu) = event.screen.menu
        {
            containers::apply(host, menu);
        }
        if event.screen.id == TITLE_SCREEN {
            if self.page.load(Ordering::Relaxed) == PAGE_CREDITS_ROLL {
                credits::draw(
                    host,
                    event,
                    self.credits_started.load(Ordering::Relaxed),
                    &self.credits_clock,
                );
            } else {
                draw_page(
                    host,
                    event,
                    self.page.load(Ordering::Relaxed),
                    self.keyboard_focus.load(Ordering::Relaxed),
                    self.how_to_play_section.load(Ordering::Relaxed),
                    self.article_scroll.load(Ordering::Relaxed),
                    self.store_category.load(Ordering::Relaxed),
                    self.play_tab.load(Ordering::Relaxed),
                    &self.audio,
                    &self.interface,
                );
            }
            if self.page.load(Ordering::Relaxed) != PAGE_TITLE {
                let size = event.draw.size();
                event
                    .draw
                    .text("< Back", [16.0, size[1] - 18.0], 0xFFFF_FFFF, true);
            }
        } else if event.screen.id == pause_menu::SCREEN {
            self.pause.draw(host, event);
        } else if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting")
        {
            let panel = crafting_panel_rect(event.screen.rect, event.draw.size());
            let panel = panel.filter(|panel| {
                let [x, y, w, h] = panel.rect;
                !host
                    .screen_exclusion()
                    .into_iter()
                    .any(|[a, b, c, d]| x < a + c && x + w > a && y < b + d && y + h > b)
            });
            *self.crafting_panel.lock().unwrap() = panel;
            draw_crafting_menu(
                host,
                event,
                self.crafting_focus.load(Ordering::Relaxed),
                self.crafting_scroll.load(Ordering::Relaxed),
                self.crafting_status.load(Ordering::Relaxed),
                self.crafting_category.load(Ordering::Relaxed),
                self.crafting_craftable_only.load(Ordering::Relaxed),
                panel,
            );
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == pause_menu::SCREEN {
            return self.pause.mouse_pressed(host, event);
        }
        if book_sign::is_editor_id(event.screen.id)
            && self.book_exit_confirm.load(Ordering::Relaxed)
        {
            // The exit-book confirmation is modal: its buttons take the
            // click (queued close on OK), every other click is swallowed
            // so the hidden stock editor underneath cannot act.
            let size = self.window_size();
            if event.button == 0 {
                if contains(confirmation_button_rect(size, 1), event.screen.mouse) {
                    play_button_sound(host);
                    self.book_close_request.store(true, Ordering::Relaxed);
                } else if contains(confirmation_button_rect(size, 0), event.screen.mouse) {
                    play_button_sound(host);
                    self.book_exit_confirm.store(false, Ordering::Relaxed);
                }
            }
            return Flow::Cancel;
        }
        if event.button != 0 {
            return Flow::Continue;
        }
        if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting") {
            let Some(panel) = self.visible_crafting_panel(event.screen.rect) else {
                return Flow::Continue;
            };
            let recipes = host.recipes_of_type("minecraft:crafting");
            let visible = crafting_input_recipes(self, host, &recipes);
            let count = visible.len();
            let start = self
                .crafting_scroll
                .load(Ordering::Relaxed)
                .min(count.saturating_sub(1));
            let visible_count = (count - start).min(10);
            for category in 0..4 {
                if contains(crafting_tab_rect(panel, category), event.screen.mouse) {
                    self.crafting_request.lock().unwrap().take();
                    self.crafting_category.store(category, Ordering::Relaxed);
                    self.crafting_focus.store(0, Ordering::Relaxed);
                    self.crafting_scroll.store(0, Ordering::Relaxed);
                    self.crafting_status.store(0, Ordering::Relaxed);
                    play_button_sound(host);
                    return Flow::Cancel;
                }
            }
            if let Some(visible_index) = (0..visible_count)
                .position(|index| contains(crafting_recipe_rect(panel, index), event.screen.mouse))
            {
                self.crafting_focus
                    .store(start + visible_index, Ordering::Relaxed);
                *self.crafting_request.lock().unwrap() =
                    Some(visible[start + visible_index].id.clone());
                play_button_sound(host);
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        if event.screen.id != TITLE_SCREEN {
            return Flow::Continue;
        }
        let size = [event.screen.rect[2], event.screen.rect[3]];
        let page = self.page.load(Ordering::Relaxed);
        let focus = self.keyboard_focus.load(Ordering::Relaxed);
        if page != PAGE_TITLE && contains([12.0, size[1] - 27.0, 86.0, 24.0], event.screen.mouse) {
            let (parent, focus) = parent_page(page).unwrap_or((PAGE_TITLE, 0));
            self.page.store(parent, Ordering::Relaxed);
            self.keyboard_focus.store(focus, Ordering::Relaxed);
            play_button_sound(host);
            return Flow::Cancel;
        }
        if page == PAGE_GAME_OPTIONS
            && contains(game_options::advanced_rect(size), event.screen.mouse)
        {
            self.page
                .store(PAGE_ADVANCED_GAME_OPTIONS, Ordering::Relaxed);
            self.keyboard_focus.store(0, Ordering::Relaxed);
            return Flow::Cancel;
        }
        if page == PAGE_PLAY_GAME {
            if contains([12.0, size[1] - 27.0, 86.0, 24.0], event.screen.mouse) {
                self.page.store(PAGE_TITLE, Ordering::Relaxed);
                self.keyboard_focus.store(0, Ordering::Relaxed);
                play_button_sound(host);
                return Flow::Cancel;
            }
            if contains(play_menu::destination_rect(size), event.screen.mouse) {
                self.play_request
                    .store(self.play_tab.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
                play_button_sound(host);
                return Flow::Cancel;
            }
            for tab in 0..3 {
                if contains(play_menu::tab_rect(size, tab), event.screen.mouse) {
                    self.play_tab.store(tab, Ordering::Relaxed);
                    play_button_sound(host);
                    return Flow::Cancel;
                }
            }
            return Flow::Cancel;
        }
        #[cfg(feature = "fork-title-api")]
        if page == PAGE_CHANGE_SKIN {
            return Flow::Cancel;
        }
        let (start, visible_count) = visible_button_window(page, focus);
        let clicked = (0..visible_count).position(|visible_index| {
            let rect = if page == PAGE_TITLE {
                menu_button_rects::<7>(size)[visible_index]
            } else if page == PAGE_HOW_TO_PLAY {
                how_to_play_button_rect(size, visible_index, visible_count)
            } else if page == PAGE_GAME_OPTIONS {
                game_options::control_rect(size, visible_index)
            } else if option_page(page).is_some() {
                option_button_rect(size, visible_index)
            } else if page == PAGE_EXIT || page == PAGE_RESET_SETTINGS {
                confirmation_button_rect(size, visible_index)
            } else {
                submenu_button_rect(size, visible_index)
            };
            contains(rect, event.screen.mouse)
        });
        if let Some(visible_index) = clicked {
            let index = start + visible_index;
            if page == PAGE_GAME_OPTIONS && (3..6).contains(&index) {
                return Flow::Cancel;
            }
            if page == PAGE_GAME_OPTIONS && index >= 6 {
                NATIVE_OPTIONS_PAGE.store(index - 5, Ordering::Relaxed);
            }
            if page == PAGE_AUDIO && index >= 2 {
                self.audio.toggle(index - 2);
            }
            if let Some(setting) = interface_setting(page, index) {
                self.interface.toggle(setting);
            }
            if page == PAGE_USER_INTERFACE {
                hud::step(index);
            }
            if page == PAGE_CONTROLLER && index == 3 {
                controller::request_invert_look();
            }
            if let Some((key, value)) = vanilla_bool_setting(host, page, index) {
                client_options::toggle(key, value);
            }
            if page == PAGE_EXIT && index == 1 {
                request_exit_game(host);
                return Flow::Cancel;
            }
            if page == PAGE_RESET_SETTINGS && index == 1 {
                return Flow::Cancel;
            }
            play_button_sound(host);
            self.keyboard_focus.store(index, Ordering::Relaxed);
            if page == PAGE_HOW_TO_PLAY {
                self.how_to_play_section.store(index, Ordering::Relaxed);
                self.article_scroll.store(0, Ordering::Relaxed);
            }
            if page == PAGE_STORE {
                self.store_category.store(index, Ordering::Relaxed);
            }
            if let Some(child) = child_page(page, index) {
                if child == PAGE_CREDITS_ROLL {
                    self.credits_started.store(now_millis(), Ordering::Relaxed);
                }
                self.page.store(child, Ordering::Relaxed);
                self.keyboard_focus.store(
                    if page == PAGE_EXIT && index == 0 {
                        4
                    } else {
                        0
                    },
                    Ordering::Relaxed,
                );
            }
            // Do not let the hidden Horizon title activate a different button.
            return Flow::Cancel;
        }
        if page == PAGE_GAME_OPTIONS || page == PAGE_ADVANCED_GAME_OPTIONS {
            // The owned page covers the title: clicks in its gaps must not
            // activate hidden stock title buttons.
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if event.scroll[1] == 0.0 {
            return Flow::Continue;
        }
        if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting") {
            if !self
                .visible_crafting_panel(event.screen.rect)
                .is_some_and(|rect| contains(rect, event.screen.mouse))
            {
                return Flow::Continue;
            }
            let recipes = host.recipes_of_type("minecraft:crafting");
            let count = crafting_input_recipes(self, host, &recipes).len();
            if count <= 10 {
                return Flow::Continue;
            }
            let current = self.crafting_scroll.load(Ordering::Relaxed);
            let next = if event.scroll[1] < 0.0 {
                (current + 5).min(count - 10)
            } else {
                current.saturating_sub(5)
            };
            self.crafting_scroll.store(next, Ordering::Relaxed);
            self.crafting_focus.store(next, Ordering::Relaxed);
            return Flow::Cancel;
        }
        if event.screen.id != TITLE_SCREEN {
            return Flow::Continue;
        }
        if self.page.load(Ordering::Relaxed) == PAGE_HOW_TO_PLAY {
            let current = self.keyboard_focus.load(Ordering::Relaxed);
            self.keyboard_focus.store(
                scroll_list_focus(current, HOW_TO_PLAY_SECTIONS.len(), event.scroll[1]),
                Ordering::Relaxed,
            );
            return Flow::Cancel;
        }
        if let Some((labels, _)) = option_page(self.page.load(Ordering::Relaxed)) {
            let current = self.keyboard_focus.load(Ordering::Relaxed);
            self.keyboard_focus.store(
                scroll_list_focus(current, labels.len(), event.scroll[1]),
                Ordering::Relaxed,
            );
            return Flow::Cancel;
        }
        if self.page.load(Ordering::Relaxed) != PAGE_HOW_TO_PLAY_ARTICLE {
            return Flow::Continue;
        }
        if event.scroll[1] < 0.0 {
            self.article_scroll.fetch_add(1, Ordering::Relaxed);
        } else {
            let _ =
                self.article_scroll
                    .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                        Some(value.saturating_sub(1))
                    });
        }
        Flow::Cancel
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == pause_menu::SCREEN {
            return self.pause.key_pressed(host, event);
        }
        if book_sign::is_editor_id(event.screen.id) {
            // While the exit-book confirmation is up it owns the keyboard:
            // Enter discards (queued close), Escape resumes editing, and
            // every other key is swallowed so the book underneath stays
            // untouched. Repeat presses of Escape/Enter are swallowed too:
            // a held key must not fall through to the stock editor.
            if self.book_exit_confirm.load(Ordering::Relaxed) {
                match event.key {
                    "key.keyboard.enter" | "key.keyboard.keypad.enter" if !event.repeat => {
                        play_button_sound(host);
                        self.book_close_request.store(true, Ordering::Relaxed);
                    }
                    "key.keyboard.escape" => {
                        self.book_exit_confirm.store(false, Ordering::Relaxed);
                    }
                    _ => {}
                }
                return Flow::Cancel;
            }
            // Legacy4J's BookEditScreenMixin: Escape from an edited book
            // asks first, because the stock close discards without saving.
            if event.screen.id == "book_edit"
                && event.key == "key.keyboard.escape"
                && !event.repeat
                && let Some(EditorOverlayView::BookEdit { page, text, .. }) =
                    host.editor_overlay()
                && self.book_edit_changed(page, &text)
            {
                self.book_exit_confirm.store(true, Ordering::Relaxed);
                play_button_sound(host);
                return Flow::Cancel;
            }
            // Every other editor key (typing, page turns, sign lines)
            // stays with the stock editor: it owns those actions and the
            // redraw kept its hitboxes.
            return Flow::Continue;
        }
        if event.repeat {
            return Flow::Continue;
        }
        if event.screen.id == "inventory" && event.screen.menu == Some("minecraft:crafting") {
            if self.visible_crafting_panel(event.screen.rect).is_none() {
                return Flow::Continue;
            }
            if event.key == "key.keyboard.o" {
                self.crafting_craftable_only
                    .fetch_xor(true, Ordering::Relaxed);
                self.crafting_request.lock().unwrap().take();
                self.crafting_focus.store(0, Ordering::Relaxed);
                self.crafting_scroll.store(0, Ordering::Relaxed);
                self.crafting_status.store(0, Ordering::Relaxed);
                play_button_sound(host);
                return Flow::Cancel;
            }
            let recipes = host.recipes_of_type("minecraft:crafting");
            let visible = crafting_input_recipes(self, host, &recipes);
            let count = visible.len();
            if count == 0 {
                return Flow::Continue;
            }
            let current = self.crafting_focus.load(Ordering::Relaxed).min(count - 1);
            if matches!(
                event.key,
                "key.keyboard.enter" | "key.keyboard.keypad.enter"
            ) {
                *self.crafting_request.lock().unwrap() = Some(visible[current].id.clone());
                play_button_sound(host);
                return Flow::Cancel;
            }
            let next = match event.key {
                "key.keyboard.left" => Some(current.saturating_sub(1)),
                "key.keyboard.right" => Some((current + 1).min(count - 1)),
                "key.keyboard.up" => Some(current.saturating_sub(5)),
                "key.keyboard.down" => Some((current + 5).min(count - 1)),
                _ => None,
            };
            if let Some(next) = next {
                self.crafting_focus.store(next, Ordering::Relaxed);
                let scroll = self.crafting_scroll.load(Ordering::Relaxed);
                if next < scroll {
                    self.crafting_scroll.store(next, Ordering::Relaxed);
                } else if next >= scroll + 10 {
                    self.crafting_scroll
                        .store(next.saturating_sub(9), Ordering::Relaxed);
                }
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        if event.screen.id != TITLE_SCREEN {
            return Flow::Continue;
        }
        let page = self.page.load(Ordering::Relaxed);
        let count = page_button_count(page);
        if page == PAGE_GAME_OPTIONS && event.key == "key.keyboard.o" {
            self.page
                .store(PAGE_ADVANCED_GAME_OPTIONS, Ordering::Relaxed);
            self.keyboard_focus.store(0, Ordering::Relaxed);
            return Flow::Cancel;
        }
        if page == PAGE_PLAY_GAME {
            let tab = self.play_tab.load(Ordering::Relaxed).min(2);
            match event.key {
                "key.keyboard.left" | "key.keyboard.left.bracket" => {
                    self.play_tab.store((tab + 2) % 3, Ordering::Relaxed);
                }
                "key.keyboard.right" | "key.keyboard.right.bracket" | "key.keyboard.tab" => {
                    self.play_tab.store((tab + 1) % 3, Ordering::Relaxed);
                }
                "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                    self.play_request.store(tab + 1, Ordering::Relaxed);
                }
                "key.keyboard.escape" => {
                    self.page.store(PAGE_TITLE, Ordering::Relaxed);
                    self.keyboard_focus.store(0, Ordering::Relaxed);
                    return Flow::Cancel;
                }
                _ => return Flow::Cancel,
            }
            play_button_sound(host);
            return Flow::Cancel;
        }
        if count == 0 {
            if page == PAGE_HOW_TO_PLAY_ARTICLE {
                let section = self.how_to_play_section.load(Ordering::Relaxed);
                match event.key {
                    "key.keyboard.up" => {
                        let _ = self.article_scroll.fetch_update(
                            Ordering::Relaxed,
                            Ordering::Relaxed,
                            |value| Some(value.saturating_sub(1)),
                        );
                        return Flow::Cancel;
                    }
                    "key.keyboard.down" => {
                        self.article_scroll.fetch_add(1, Ordering::Relaxed);
                        return Flow::Cancel;
                    }
                    "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.right"
                        if section + 1 < HOW_TO_PLAY_SECTIONS.len() =>
                    {
                        play_button_sound(host);
                        self.how_to_play_section
                            .store(section + 1, Ordering::Relaxed);
                        self.article_scroll.store(0, Ordering::Relaxed);
                        return Flow::Cancel;
                    }
                    "key.keyboard.x" | "key.keyboard.left" if section > 0 => {
                        play_button_sound(host);
                        self.how_to_play_section
                            .store(section - 1, Ordering::Relaxed);
                        self.article_scroll.store(0, Ordering::Relaxed);
                        return Flow::Cancel;
                    }
                    _ => {}
                }
            }
            if event.key == "key.keyboard.escape" {
                let (parent, parent_focus) = if page == PAGE_HOW_TO_PLAY_ARTICLE {
                    (
                        PAGE_HOW_TO_PLAY,
                        self.how_to_play_section.load(Ordering::Relaxed),
                    )
                } else if let Some(parent) = parent_page(page) {
                    parent
                } else {
                    return Flow::Continue;
                };
                self.page.store(parent, Ordering::Relaxed);
                self.keyboard_focus.store(parent_focus, Ordering::Relaxed);
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        let current = self.keyboard_focus.load(Ordering::Relaxed).min(count - 1);
        let next = match event.key {
            "key.keyboard.up" => Some(current.checked_sub(1).unwrap_or(count - 1)),
            "key.keyboard.down" => Some((current + 1) % count),
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                if page == PAGE_GAME_OPTIONS && (3..6).contains(&current) {
                    return Flow::Cancel;
                }
                if page == PAGE_GAME_OPTIONS && current >= 6 {
                    NATIVE_OPTIONS_PAGE.store(current - 5, Ordering::Relaxed);
                    return Flow::Cancel;
                }
                if let Some((key, value)) = vanilla_bool_setting(host, page, current) {
                    client_options::toggle(key, value);
                    play_button_sound(host);
                    return Flow::Cancel;
                }
                if page == PAGE_CONTROLLER && current == 3 {
                    controller::request_invert_look();
                    play_button_sound(host);
                    return Flow::Cancel;
                }
                if let Some(setting) = interface_setting(page, current) {
                    self.interface.toggle(setting);
                    play_button_sound(host);
                    return Flow::Cancel;
                }
                if page == PAGE_USER_INTERFACE && hud::step(current) {
                    play_button_sound(host);
                    return Flow::Cancel;
                }
                if page == PAGE_AUDIO && current >= 2 {
                    self.audio.toggle(current - 2);
                    play_button_sound(host);
                    return Flow::Cancel;
                }
                if page == PAGE_EXIT && current == 1 {
                    request_exit_game(host);
                    return Flow::Cancel;
                }
                if page == PAGE_RESET_SETTINGS && current == 1 {
                    return Flow::Cancel;
                }
                if page == PAGE_HOW_TO_PLAY {
                    self.how_to_play_section.store(current, Ordering::Relaxed);
                    self.article_scroll.store(0, Ordering::Relaxed);
                }
                child_page(page, current).map(|child| {
                    if child == PAGE_CREDITS_ROLL {
                        self.credits_started.store(now_millis(), Ordering::Relaxed);
                    }
                    play_button_sound(host);
                    self.page.store(child, Ordering::Relaxed);
                    if page == PAGE_EXIT && current == 0 {
                        4
                    } else {
                        0
                    }
                })
            }
            "key.keyboard.escape" => parent_page(page).map(|(parent, parent_focus)| {
                self.page.store(parent, Ordering::Relaxed);
                parent_focus
            }),
            _ => None,
        };
        if let Some(next) = next {
            self.keyboard_focus.store(next, Ordering::Relaxed);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_char_typed_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        // A cancelled key press still delivers its characters, so while
        // the exit-book confirmation owns the editor, typed characters
        // must be dropped here or they would reach the book underneath.
        if book_sign::is_editor_id(event.screen.id)
            && self.book_exit_confirm.load(Ordering::Relaxed)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_layout_matches_legacy4j_measurements() {
        let buttons = menu_button_rects::<5>([854.0, 480.0]);
        assert_eq!(buttons[0], [314.0, 165.0, 225.0, 20.0]);
        assert_eq!(buttons[4], [314.0, 265.0, 225.0, 20.0]);
    }

    #[test]
    fn button_edges_do_not_overlap() {
        let buttons = menu_button_rects::<5>([640.0, 360.0]);
        assert!(contains(buttons[0], [buttons[0][0], buttons[0][1]]));
        assert!(!contains(
            buttons[0],
            [buttons[0][0], buttons[0][1] + BUTTON_HEIGHT]
        ));
    }

    #[test]
    fn help_and_options_uses_the_legacy_vertical_list_layout() {
        assert_eq!(
            submenu_button_rect([512.0, 320.0], 0),
            [144.0, 111.0, 225.0, 20.0]
        );
        assert_eq!(
            submenu_button_rect([512.0, 320.0], 4),
            [144.0, 211.0, 225.0, 20.0]
        );
        assert_eq!(HELP_AND_OPTIONS_BUTTONS.len(), 5);
    }

    #[test]
    fn how_to_play_uses_legacy4j_options_panel_geometry() {
        assert_eq!(
            how_to_play_panel_rect([512.0, 320.0], 7),
            [136.0, 80.0, 240.0, 199.0]
        );
        assert_eq!(
            how_to_play_button_rect([512.0, 320.0], 0, 7),
            [144.0, 88.0, 224.0, 20.0]
        );
    }

    #[test]
    fn nested_legacy_menus_return_to_their_calling_button() {
        assert_eq!(child_page(PAGE_TITLE, 2), Some(PAGE_HELP_AND_OPTIONS));
        assert_eq!(child_page(PAGE_HELP_AND_OPTIONS, 2), Some(PAGE_CONTROLS));
        assert_eq!(child_page(PAGE_HELP_AND_OPTIONS, 3), Some(PAGE_SETTINGS));
        assert_eq!(parent_page(PAGE_CONTROLS), Some((PAGE_HELP_AND_OPTIONS, 2)));
        assert_eq!(parent_page(PAGE_SETTINGS), Some((PAGE_HELP_AND_OPTIONS, 3)));
        assert_eq!(child_page(PAGE_CONTROLS, 0), Some(PAGE_MOUSE_SETTINGS));
        assert_eq!(parent_page(PAGE_MOUSE_SETTINGS), Some((PAGE_CONTROLS, 0)));
        assert_eq!(child_page(PAGE_SETTINGS, 3), Some(PAGE_USER_INTERFACE));
        assert_eq!(parent_page(PAGE_USER_INTERFACE), Some((PAGE_SETTINGS, 3)));
    }

    #[test]
    fn options_panels_and_crafting_buttons_use_legacy_spacing() {
        // 427 GUI pixels at the default automatic scale. The 162-pixel
        // reservation moves the table 81 pixels toward the opposite side.
        let (table, expected) = if cfg!(feature = "fork-crafting-slots") {
            ([206.0, 37.0, 176.0, 166.0], [46.0, 12.0, 154.0, 215.0])
        } else {
            ([44.0, 37.0, 176.0, 166.0], [226.0, 12.0, 154.0, 215.0])
        };
        assert_eq!(
            crafting_panel_rect(table, [427.0, 240.0]).unwrap().rect,
            expected
        );
        assert!(crafting_panel_rect([72.0, 37.0, 176.0, 166.0], [320.0, 240.0]).is_none());
        assert!(crafting_panel_rect(table, [427.0, 200.0]).is_none());
        assert_eq!(
            option_panel_rect([512.0, 320.0]),
            [131.0, 72.0, 250.0, 215.0]
        );
        assert_eq!(
            option_button_rect([512.0, 320.0], 0),
            [146.0, 90.0, 220.0, 20.0]
        );
        assert_eq!(
            crafting_recipe_rect([8.0, 52.0, 154.0, 215.0], 0),
            [17.0, 92.0, 27.0, 27.0]
        );
        assert_eq!(
            crafting_recipe_rect([8.0, 52.0, 154.0, 215.0], 9),
            [129.0, 120.0, 27.0, 27.0]
        );
    }

    #[test]
    fn every_title_button_has_a_ported_destination() {
        assert_eq!(child_page(PAGE_TITLE, 0), Some(PAGE_PLAY_GAME));
        assert_eq!(child_page(PAGE_TITLE, 1), Some(PAGE_LEADERBOARDS));
        assert_eq!(child_page(PAGE_TITLE, 2), Some(PAGE_HELP_AND_OPTIONS));
        assert_eq!(child_page(PAGE_TITLE, 3), Some(PAGE_STORE));
        assert_eq!(child_page(PAGE_TITLE, 4), Some(PAGE_EXIT));
    }

    #[test]
    fn how_to_play_index_matches_valid_legacy4j_sections() {
        assert_eq!(HOW_TO_PLAY_SECTIONS.len(), 43);
        assert_eq!(HOW_TO_PLAY_SECTIONS[0], "What's New");
        assert_eq!(HOW_TO_PLAY_SECTIONS[42], "Host and Player Options");
        assert_eq!(list_window(0, 43), (0, 7));
        assert_eq!(list_window(42, 43), (36, 7));
    }

    #[test]
    fn repeated_ui_definition_branches_do_not_duplicate_help_paragraphs() {
        let definition = serde_json::json!({
            "first": {"translate": "legacy.menu.how_to_play.basics_message"},
            "nested": [
                {"translate": "legacy.menu.how_to_play.basics_message_1"},
                {"translate": "legacy.menu.how_to_play.basics_message"}
            ],
            "title": {"translate": "legacy.menu.how_to_play.basics"}
        });
        let mut components = Vec::new();
        collect_message_components(&definition, &mut components);
        let keys: Vec<&str> = components
            .iter()
            .map(|component| component.key.as_str())
            .collect();
        assert_eq!(
            keys,
            [
                "legacy.menu.how_to_play.basics_message",
                "legacy.menu.how_to_play.basics_message_1"
            ]
        );
    }

    #[test]
    fn message_components_keep_their_ordered_icon_args() {
        let definition = serde_json::json!({
            "first": {
                "translate": "legacy.menu.how_to_play.basics_message",
                "args": ["controlIcon.camera_movement", "controlIcon.player_movement", "controlIcon.key.jump"]
            },
            "second": {
                "translate": "legacy.menu.how_to_play.basics_message_1",
                "args": ["controlIcon.key.forward"]
            },
            "repeat": {
                "translate": "legacy.menu.how_to_play.basics_message",
                "args": ["controlIcon.camera_movement", "controlIcon.player_movement", "controlIcon.key.jump"]
            }
        });
        let mut components = Vec::new();
        collect_message_components(&definition, &mut components);
        assert_eq!(components.len(), 2);
        assert_eq!(components[0].key, "legacy.menu.how_to_play.basics_message");
        assert_eq!(
            components[0].args,
            [
                "controlIcon.camera_movement",
                "controlIcon.player_movement",
                "controlIcon.key.jump"
            ]
        );
        assert_eq!(components[1].args, ["controlIcon.key.forward"]);
    }

    #[test]
    fn same_key_with_different_args_is_not_a_duplicate() {
        // Legacy4J's ender-chest definition repeats the key once without
        // args and once with the use icon: both branches must survive.
        let definition = serde_json::json!({
            "a": {"translate": "legacy.menu.how_to_play.ender-chest_message"},
            "b": {"translate": "legacy.menu.how_to_play.ender-chest_message", "args": ["controlIcon.key.use"]}
        });
        let mut components = Vec::new();
        collect_message_components(&definition, &mut components);
        assert_eq!(components.len(), 2);
        assert!(components[0].args.is_empty());
        assert_eq!(components[1].args, ["controlIcon.key.use"]);
    }

    #[test]
    fn placeholders_take_icons_in_arg_order() {
        let segments = split_message(
            "Use %s to look around. Press %s to jump.",
            &["controlIcon.camera_movement".into(), "controlIcon.key.jump".into()],
        );
        assert_eq!(
            segments,
            [
                ArticleSegment::Text("Use ".into()),
                ArticleSegment::Icon("controlIcon.camera_movement".into()),
                ArticleSegment::Text(" to look around. Press ".into()),
                ArticleSegment::Icon("controlIcon.key.jump".into()),
                ArticleSegment::Text(" to jump.".into()),
            ]
        );
    }

    #[test]
    fn placeholder_without_an_icon_shows_the_missing_glyph_box() {
        let segments = split_message("Press %s now.", &[]);
        assert_eq!(
            segments,
            [
                ArticleSegment::Text("Press ".into()),
                ArticleSegment::Text("□".into()),
                ArticleSegment::Text(" now.".into()),
            ]
        );
    }

    #[test]
    fn extra_icons_beyond_the_placeholders_are_dropped() {
        let segments = split_message("Press %s.", &["controlIcon.press".into(), "controlIcon.option".into()]);
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[1], ArticleSegment::Icon("controlIcon.press".into()));
    }

    #[test]
    fn paragraphize_splits_translated_newlines() {
        let mut segments = split_message(
            &strip_legacy_formatting("§2TITLE§f\n\nFirst %s line. done.\nSecond."),
            &["controlIcon.key.jump".into()],
        );
        // split_message keeps the text after the placeholder in one piece.
        assert_eq!(segments[2], ArticleSegment::Text(" line. done.\nSecond.".into()));
        segments[2] = ArticleSegment::Text(" line.".into());
        segments.push(ArticleSegment::Text("\nSecond.".into()));
        let paragraphs = paragraphize(segments);
        assert_eq!(paragraphs.len(), 4);
        assert_eq!(paragraphs[0], [ArticleSegment::Text("TITLE".into())]);
        assert!(paragraphs[1].is_empty());
        assert_eq!(
            paragraphs[2],
            [
                ArticleSegment::Text("First ".into()),
                ArticleSegment::Icon("controlIcon.key.jump".into()),
                ArticleSegment::Text(" line.".into()),
            ]
        );
        assert_eq!(paragraphs[3], [ArticleSegment::Text("Second.".into())]);
    }

    #[test]
    fn common_icons_match_legacy4j_parts() {
        use CommonPart::{Literal, Pad, Physical};
        assert_eq!(
            common_keyboard_parts("player_movement"),
            &[
                Physical("key.keyboard.w"),
                Physical("key.keyboard.a"),
                Physical("key.keyboard.s"),
                Physical("key.keyboard.d"),
            ]
        );
        assert_eq!(
            common_keyboard_parts("menu_quick_action"),
            &[
                Physical("key.mouse.left"),
                Literal("+"),
                Physical("key.keyboard.left.shift"),
            ]
        );
        assert_eq!(
            common_controller_parts("control_tab"),
            &[
                Pad(ControllerButton::LeftBumper),
                Literal("  "),
                Pad(ControllerButton::RightBumper),
            ]
        );
        assert_eq!(
            common_controller_parts("press"),
            &[Pad(ControllerButton::South)]
        );
        assert_eq!(
            common_controller_parts("option"),
            &[Pad(ControllerButton::North)]
        );
        assert!(common_keyboard_parts("nope").is_empty());
        assert!(common_controller_parts("nope").is_empty());
    }

    #[test]
    fn vanilla_mapping_icons_keep_their_action_ids() {
        assert_eq!(icon_mapping_action("key.jump"), Some("key.jump"));
        assert_eq!(icon_mapping_action("key.forward"), Some("key.forward"));
        assert_eq!(icon_mapping_action("key.attack"), Some("key.attack"));
        assert_eq!(icon_mapping_action("key.use"), Some("key.use"));
        assert_eq!(icon_mapping_action("key.sneak"), Some("key.sneak"));
        assert_eq!(icon_mapping_action("key.inventory"), Some("key.inventory"));
        assert_eq!(icon_mapping_action("player_movement"), None);
        assert_eq!(icon_mapping_action("legacy.key.crafting"), None);
        assert_eq!(icon_mapping_action("key.notarealaction"), None);
    }

    #[test]
    fn how_to_play_wheel_focus_stays_inside_the_section_list() {
        assert_eq!(scroll_list_focus(0, 43, 1.0), 0);
        assert_eq!(scroll_list_focus(0, 43, -1.0), 1);
        assert_eq!(scroll_list_focus(42, 43, -1.0), 42);
        assert_eq!(scroll_list_focus(42, 43, 1.0), 41);
    }
}
