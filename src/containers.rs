//! Legacy4J's container slot layouts (non-SD, HD) on top of Horizon's
//! `set_screen_slot` (fork; upstream issue #18397, PR #19502).
//!
//! Legacy4J lays slots out on a 21 px grid inside its own wider panels
//! (215 px for the chest family, 207–260 px for the workstations); Horizon
//! centres a narrower window (176 px wide, the merchant's 276 and the
//! beacon's 230 included) on the same screen centre. A Legacy4J slot at
//! `x` in a panel of width `w` therefore lands at `x - (w - window) / 2`
//! in Horizon's `Slot.x`/`Slot.y` frame (pixels from the window's
//! `leftPos`/`topPos`), and `y` carries over unchanged because neither
//! game shifts the window vertically for these screens. The player rows
//! keep their Legacy4J heights relative to the title band, so they follow
//! the container grid rather than the window's bottom. Indexed by menu
//! slot (the order `MenuRef::slot_boxes` uses): container slots first,
//! then the player's main inventory, then the hotbar.
//!
//! Only slot places move here; the background panel, title and labels stay
//! vanilla's until a pixel-panel pass draws them (API 01), and stock builds
//! keep vanilla's layout entirely.

#[cfg(feature = "fork-screen-slots")]
use mod_api::ClientHost;

/// Legacy4J's slot pitch outside SD mode.
const PITCH: f32 = 21.0;

/// Horizon's window width for the menus it centres at 176 (`container_image_parts`).
const WINDOW: f32 = 176.0;

/// Legacy4J x in a panel of width `panel_w` as Horizon's `Slot.x` in a
/// `window`-wide window centred on the same screen centre.
fn centred(x: f32, panel_w: f32, window: f32) -> f32 {
    x - (panel_w - window) / 2.0
}

/// A wide-panel family: container specials at fixed places, then the
/// player rows at Legacy4J heights.
struct Family {
    /// Legacy4J's image width.
    panel_w: f32,
    /// Horizon's window width for this screen.
    window: f32,
    /// (menu index, x, y) for the specials, in Legacy4J panel coordinates.
    specials: &'static [(usize, f32, f32)],
    /// Player main-inventory row 0 (menu index base in `player_base`).
    inv_x: f32,
    inv_y: f32,
    hotbar_y: f32,
}

impl Family {
    fn build(&self, player_base: usize) -> Vec<(usize, [f32; 2])> {
        let mut out: Vec<(usize, [f32; 2])> = self
            .specials
            .iter()
            .map(|&(i, x, y)| (i, [centred(x, self.panel_w, self.window), y]))
            .collect();
        for i in 0..27 {
            out.push((
                player_base + i,
                [
                    centred(self.inv_x + (i % 9) as f32 * PITCH, self.panel_w, self.window),
                    self.inv_y + (i / 9) as f32 * PITCH,
                ],
            ));
        }
        for i in 0..9 {
            out.push((
                player_base + 27 + i,
                [
                    centred(self.inv_x + i as f32 * PITCH, self.panel_w, self.window),
                    self.hotbar_y,
                ],
            ));
        }
        out
    }
}

/// Chest family (`ContainerScreenMixin`, also the shulker box): container
/// rows from y=26 at x=14; player rows from y=107 (3-row form), hotbar
/// y=177, both shifting one pitch per row past three (`yDiff`). Hopper
/// (5 columns) and dispenser (3 columns) centre their grid in the panel.
fn chest_family(rows: usize, columns: usize, hopper_centred: bool) -> Vec<(usize, [f32; 2])> {
    let panel_w = 215.0;
    let x0 = if hopper_centred {
        (panel_w - columns as f32 * PITCH) / 2.0
    } else {
        14.0
    };
    let y_diff = (rows as f32 - 3.0) * PITCH;
    let mut out: Vec<(usize, [f32; 2])> = (0..rows * columns)
        .map(|i| {
            (
                i,
                [
                    centred(x0 + (i % columns) as f32 * PITCH, panel_w, WINDOW),
                    26.0 + (i / columns) as f32 * PITCH,
                ],
            )
        })
        .collect();
    let family = Family {
        panel_w,
        window: WINDOW,
        specials: &[],
        inv_x: 14.0,
        inv_y: 107.0 + y_diff,
        hotbar_y: 177.0 + y_diff,
    };
    out.extend(family.build(rows * columns));
    out
}

/// Furnace family (`AbstractFurnaceScreenMixin`; blast furnace and smoker
/// share it): input [77, 25], fuel [77, 72], result [155, 44].
fn furnace() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 77.0, 25.0), (1, 77.0, 72.0), (2, 155.0, 44.0)];
    Family {
        panel_w: 214.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 14.0,
        inv_y: 111.0,
        hotbar_y: 180.0,
    }
    .build(3)
}

/// Brewing stand (`BrewingStandScreenMixin`): bottles at (60, 76), (94, 87),
/// (129, 76), ingredient (94, 25), fuel (19, 25); player rows at 126/195.
fn brewing() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[
        (0, 60.0, 76.0),
        (1, 94.0, 87.0),
        (2, 129.0, 76.0),
        (3, 94.0, 25.0),
        (4, 19.0, 25.0),
    ];
    Family {
        panel_w: 213.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 13.0,
        inv_y: 126.0,
        hotbar_y: 195.0,
    }
    .build(5)
}

/// Enchanting table: book slot (19, 66), lapis (50, 66); player 115/185.
fn enchanting() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 19.0, 66.0), (1, 50.0, 66.0)];
    Family {
        panel_w: 215.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 14.0,
        inv_y: 115.0,
        hotbar_y: 185.0,
    }
    .build(2)
}

/// Anvil: inputs (15, 56), (84, 56), result (167, 56); player 116/185 at
/// x=10.
fn anvil() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 15.0, 56.0), (1, 84.0, 56.0), (2, 167.0, 56.0)];
    Family {
        panel_w: 207.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 10.0,
        inv_y: 116.0,
        hotbar_y: 185.0,
    }
    .build(3)
}

/// Smithing table: template (10, 60), base (31, 60), additional (52, 60),
/// result (127, 56); player 116/185 at x=10.
fn smithing() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[
        (0, 10.0, 60.0),
        (1, 31.0, 60.0),
        (2, 52.0, 60.0),
        (3, 127.0, 56.0),
    ];
    Family {
        panel_w: 207.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 10.0,
        inv_y: 116.0,
        hotbar_y: 185.0,
    }
    .build(4)
}

/// Grindstone: inputs (41, 30), (41, 65), result (138, 46); player 116/185
/// at x=10.
fn grindstone() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 41.0, 30.0), (1, 41.0, 65.0), (2, 138.0, 46.0)];
    Family {
        panel_w: 207.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 10.0,
        inv_y: 116.0,
        hotbar_y: 185.0,
    }
    .build(3)
}

/// Stonecutter: input (31, 45), result (166, 41); player 108/178.
fn stonecutter() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 31.0, 45.0), (1, 166.0, 41.0)];
    Family {
        panel_w: 215.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 14.0,
        inv_y: 108.0,
        hotbar_y: 178.0,
    }
    .build(2)
}

/// Loom: banner (19, 41), dye (45, 41), pattern (32, 66), result
/// (166, 75); player 115/185.
fn loom() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[
        (0, 19.0, 41.0),
        (1, 45.0, 41.0),
        (2, 32.0, 66.0),
        (3, 166.0, 75.0),
    ];
    Family {
        panel_w: 215.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 14.0,
        inv_y: 115.0,
        hotbar_y: 185.0,
    }
    .build(4)
}

/// Cartography table: map (10, 62), extra (10, 105), result (166, 82);
/// player 156/225 at x=10.
fn cartography() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 10.0, 62.0), (1, 10.0, 105.0), (2, 166.0, 82.0)];
    Family {
        panel_w: 207.0,
        window: WINDOW,
        specials: SPECIALS,
        inv_x: 10.0,
        inv_y: 156.0,
        hotbar_y: 225.0,
    }
    .build(3)
}

/// Beacon: payment slot (141, 129) in a 260-wide panel; Horizon's beacon
/// window is 230 wide, so the shift is (260 − 230) / 2 = 15. Player rows
/// at x=36, 155/223.
fn beacon() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 141.0, 129.0)];
    Family {
        panel_w: 260.0,
        window: 230.0,
        specials: SPECIALS,
        inv_x: 36.0,
        inv_y: 155.0,
        hotbar_y: 223.0,
    }
    .build(1)
}

/// Villager trading (`MerchantScreenMixin`): cost A (165, 44), cost B
/// (195, 44), result (258, 39) in a 330-wide panel; Horizon's merchant
/// window is 276 wide. Player rows at x=132, 98/166.
fn merchant() -> Vec<(usize, [f32; 2])> {
    const SPECIALS: &[(usize, f32, f32)] = &[(0, 165.0, 44.0), (1, 195.0, 44.0), (2, 258.0, 39.0)];
    Family {
        panel_w: 330.0,
        window: 276.0,
        specials: SPECIALS,
        inv_x: 132.0,
        inv_y: 98.0,
        hotbar_y: 166.0,
    }
    .build(3)
}

/// Crafter (`CrafterScreenMixin`): 3×3 grid at (34, 23), result (150, 39);
/// player 102/171. Horizon's crafter menu puts its result after the
/// player rows, at menu index 45.
fn crafter() -> Vec<(usize, [f32; 2])> {
    let mut out: Vec<(usize, [f32; 2])> = (0..9)
        .map(|i| {
            (
                i,
                [
                    centred(34.0 + (i % 3) as f32 * PITCH, 215.0, WINDOW),
                    23.0 + (i / 3) as f32 * PITCH,
                ],
            )
        })
        .collect();
    out.push((45, [centred(150.0, 215.0, WINDOW), 39.0]));
    let family = Family {
        panel_w: 215.0,
        window: WINDOW,
        specials: &[],
        inv_x: 14.0,
        inv_y: 102.0,
        hotbar_y: 171.0,
    };
    out.extend(family.build(9));
    out
}

/// Mount inventory (`AbstractMountInventoryScreenMixin`): saddle (14, 21),
/// body armor (14, 42); the chest grid (mount's column count, 3 rows) from
/// (98, 21); player rows at 104/174. Horizon's mount menu is
/// `horizon:mount<columns>`: saddle 0, armor 1, chest 2.., then inventory.
fn mount(columns: usize) -> Vec<(usize, [f32; 2])> {
    let mut out = vec![
        (0, [centred(14.0, 215.0, WINDOW), 21.0]),
        (1, [centred(14.0, 215.0, WINDOW), 42.0]),
    ];
    for i in 0..columns * 3 {
        out.push((
            2 + i,
            [
                centred(98.0 + (i % columns) as f32 * PITCH, 215.0, WINDOW),
                21.0 + (i / columns) as f32 * PITCH,
            ],
        ));
    }
    let family = Family {
        panel_w: 215.0,
        window: WINDOW,
        specials: &[],
        inv_x: 14.0,
        inv_y: 104.0,
        hotbar_y: 174.0,
    };
    out.extend(family.build(2 + columns * 3));
    out
}

/// Personal inventory (`InventoryScreenMixin`, classic crafting on):
/// result (180, 40); 2×2 grid at (111, 30) by row (container slots 0–3 are
/// grid slots 1–4 in menu order); armor down x=14 from y=14 (head y=14,
/// feet y=77); offhand (111, 77); player rows 116/186.
fn personal_inventory() -> Vec<(usize, [f32; 2])> {
    let shift = (215.0 - WINDOW) / 2.0;
    let mut out = vec![(0usize, [180.0 - shift, 40.0])];
    for i in 1..5 {
        let grid = i - 1;
        out.push((
            i,
            [111.0 - shift + (grid % 2) as f32 * PITCH, 30.0 + (grid / 2) as f32 * PITCH],
        ));
    }
    for i in 5..9 {
        // Menu 5..8 are head..feet (container slots 39..36); Legacy4J
        // indexes them 0..3 down from y=14, so menu i maps to row i-5.
        out.push((i, [14.0 - shift, 14.0 + (i - 5) as f32 * PITCH]));
    }
    out.push((45, [111.0 - shift, 77.0]));
    for i in 0..27 {
        out.push((9 + i, [14.0 - shift + (i % 9) as f32 * PITCH, 116.0 + (i / 9) as f32 * PITCH]));
    }
    for i in 0..9 {
        out.push((36 + i, [14.0 - shift + i as f32 * PITCH, 186.0]));
    }
    out
}

/// Every menu slot's place for `menu`, or None where the layout is not
/// ported (the screen keeps vanilla's).
pub(super) fn layout(menu: &str) -> Option<Vec<(usize, [f32; 2])>> {
    Some(match menu {
        "minecraft:generic_9x1" => chest_family(1, 9, false),
        "minecraft:generic_9x2" => chest_family(2, 9, false),
        "minecraft:generic_9x3" => chest_family(3, 9, false),
        "minecraft:generic_9x4" => chest_family(4, 9, false),
        "minecraft:generic_9x5" => chest_family(5, 9, false),
        "minecraft:generic_9x6" => chest_family(6, 9, false),
        "minecraft:shulker_box" => chest_family(3, 9, false),
        "minecraft:furnace" | "minecraft:blast_furnace" | "minecraft:smoker" => furnace(),
        "minecraft:hopper" => chest_family(1, 5, true),
        "minecraft:generic_3x3" => chest_family(3, 3, true),
        "minecraft:brewing_stand" => brewing(),
        "minecraft:enchantment" => enchanting(),
        "minecraft:anvil" => anvil(),
        "minecraft:smithing" => smithing(),
        "minecraft:grindstone" => grindstone(),
        "minecraft:stonecutter" => stonecutter(),
        "minecraft:loom" => loom(),
        "minecraft:cartography_table" => cartography(),
        "minecraft:beacon" => beacon(),
        "minecraft:merchant" => merchant(),
        "minecraft:crafter_3x3" => crafter(),
        "inventory" => personal_inventory(),
        m if m.starts_with("horizon:mount") => match m["horizon:mount".len()..].parse() {
            // `horizon:mount<n>` carries the mount's chest column count.
            Ok(columns) => {
                return Some(mount(columns));
            }
            Err(_) => return None,
        },
        "minecraft:crafting" => return None,
        _ => return None,
    })
}

/// Applies [`layout`] to the open screen. Repeating a slot's current place
/// is a no-op in the engine, so this runs every frame; refusals (no screen,
/// a slot the menu doesn't have) change nothing and are ignored.
#[cfg(feature = "fork-screen-slots")]
pub(super) fn apply(host: &dyn ClientHost, menu: &str) {
    if let Some(slots) = layout(menu) {
        for (index, pos) in slots {
            let _ = host.set_screen_slot(index, Some(pos));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(slots: &[(usize, [f32; 2])], index: usize) -> [f32; 2] {
        slots.iter().find(|(i, _)| *i == index).unwrap().1
    }

    /// The centre shift for a 215-wide panel in Horizon's 176 window.
    const S215: f32 = 19.5;

    #[test]
    fn chest_grid_follows_legacy4j_centred_in_horizons_window() {
        let slots = layout("minecraft:generic_9x3").unwrap();
        assert_eq!(slots.len(), 27 + 36);
        // Container rows: Legacy4J x=14, y=26, pitch 21, less the 19.5 shift.
        assert_eq!(at(&slots, 0), [14.0 - S215, 26.0]);
        assert_eq!(at(&slots, 8), [14.0 - S215 + 8.0 * 21.0, 26.0]);
        assert_eq!(at(&slots, 9), [14.0 - S215, 26.0 + 21.0]);
        assert_eq!(at(&slots, 26), [14.0 - S215 + 8.0 * 21.0, 26.0 + 2.0 * 21.0]);
        // Player inventory from y=107 (menu 27..53), hotbar at y=177
        // (menu 54..62).
        assert_eq!(at(&slots, 27), [14.0 - S215, 107.0]);
        assert_eq!(at(&slots, 45), [14.0 - S215, 107.0 + 2.0 * 21.0]);
        assert_eq!(at(&slots, 53), [14.0 - S215 + 8.0 * 21.0, 107.0 + 2.0 * 21.0]);
        assert_eq!(at(&slots, 54), [14.0 - S215, 177.0]);
    }

    #[test]
    fn taller_chests_shift_the_player_rows_down() {
        let slots = layout("minecraft:generic_9x6").unwrap();
        assert_eq!(slots.len(), 54 + 36);
        assert_eq!(at(&slots, 0), [14.0 - S215, 26.0]);
        assert_eq!(at(&slots, 54), [14.0 - S215, 170.0]);
        assert_eq!(at(&slots, 81), [14.0 - S215, 240.0]);
        // One row: inventory at 107 - 2*21, hotbar at 177 - 2*21.
        let one = layout("minecraft:generic_9x1").unwrap();
        assert_eq!(at(&one, 9), [14.0 - S215, 65.0]);
        assert_eq!(at(&one, 36), [14.0 - S215, 135.0]);
    }

    #[test]
    fn hopper_and_dispenser_centre_their_grids_in_the_panel() {
        let hopper = layout("minecraft:hopper").unwrap();
        assert_eq!(hopper.len(), 5 + 36);
        // Panel-centred x0 = (215 - 105) / 2 = 55, less the window shift.
        assert_eq!(at(&hopper, 0), [55.0 - S215, 26.0]);
        assert_eq!(at(&hopper, 4), [55.0 - S215 + 4.0 * 21.0, 26.0]);
        assert_eq!(at(&hopper, 5), [14.0 - S215, 65.0]);

        let dispenser = layout("minecraft:generic_3x3").unwrap();
        assert_eq!(dispenser.len(), 9 + 36);
        // (215 - 63) / 2 = 76.
        assert_eq!(at(&dispenser, 0), [76.0 - S215, 26.0]);
        assert_eq!(at(&dispenser, 8), [76.0 - S215 + 2.0 * 21.0, 26.0 + 2.0 * 21.0]);
        assert_eq!(at(&dispenser, 9), [14.0 - S215, 107.0]);
    }

    #[test]
    fn furnace_slots_are_legacy4js_in_the_214_panel() {
        let slots = layout("minecraft:furnace").unwrap();
        assert_eq!(slots.len(), 39);
        // (214 - 176) / 2 = 19.
        assert_eq!(at(&slots, 0), [77.0 - 19.0, 25.0]);
        assert_eq!(at(&slots, 1), [77.0 - 19.0, 72.0]);
        assert_eq!(at(&slots, 2), [155.0 - 19.0, 44.0]);
        assert_eq!(at(&slots, 3), [14.0 - 19.0, 111.0]);
        assert_eq!(at(&slots, 38), [14.0 - 19.0 + 8.0 * 21.0, 180.0]);
        assert!(layout("minecraft:blast_furnace").is_some());
        assert!(layout("minecraft:smoker").is_some());
    }

    #[test]
    fn workstations_follow_their_legacy4j_places() {
        // 207-wide panels in a 176 window: shift 15.5.
        let anvil = layout("minecraft:anvil").unwrap();
        assert_eq!(anvil.len(), 39);
        assert_eq!(at(&anvil, 0), [15.0 - 15.5, 56.0]);
        assert_eq!(at(&anvil, 2), [167.0 - 15.5, 56.0]);
        assert_eq!(at(&anvil, 3), [10.0 - 15.5, 116.0]);

        let smithing = layout("minecraft:smithing").unwrap();
        assert_eq!(at(&smithing, 0), [10.0 - 15.5, 60.0]);
        assert_eq!(at(&smithing, 2), [52.0 - 15.5, 60.0]);
        assert_eq!(at(&smithing, 3), [127.0 - 15.5, 56.0]);

        let grind = layout("minecraft:grindstone").unwrap();
        assert_eq!(at(&grind, 1), [41.0 - 15.5, 65.0]);
        assert_eq!(at(&grind, 2), [138.0 - 15.5, 46.0]);

        let carto = layout("minecraft:cartography_table").unwrap();
        assert_eq!(at(&carto, 1), [10.0 - 15.5, 105.0]);
        assert_eq!(at(&carto, 2), [166.0 - 15.5, 82.0]);
        assert_eq!(at(&carto, 3), [10.0 - 15.5, 156.0]);

        // 215-wide panels.
        let brewing = layout("minecraft:brewing_stand").unwrap();
        assert_eq!(brewing.len(), 41);
        // (213 - 176) / 2 = 18.5.
        assert_eq!(at(&brewing, 0), [60.0 - 18.5, 76.0]);
        assert_eq!(at(&brewing, 4), [19.0 - 18.5, 25.0]);
        assert_eq!(at(&brewing, 5), [13.0 - 18.5, 126.0]);
        assert_eq!(at(&brewing, 40), [13.0 - 18.5 + 8.0 * 21.0, 195.0]);

        let enchant = layout("minecraft:enchantment").unwrap();
        assert_eq!(at(&enchant, 1), [50.0 - S215, 66.0]);
        assert_eq!(at(&enchant, 2), [14.0 - S215, 115.0]);

        let cutter = layout("minecraft:stonecutter").unwrap();
        assert_eq!(at(&cutter, 0), [31.0 - S215, 45.0]);
        assert_eq!(at(&cutter, 1), [166.0 - S215, 41.0]);

        let loom = layout("minecraft:loom").unwrap();
        assert_eq!(at(&loom, 2), [32.0 - S215, 66.0]);
        assert_eq!(at(&loom, 3), [166.0 - S215, 75.0]);
        assert_eq!(at(&loom, 4), [14.0 - S215, 115.0]);
    }

    #[test]
    fn beacon_and_merchant_use_their_wider_windows() {
        // (260 - 230) / 2 = 15; the engine adds its own merchant/beacon
        // origin shift on top of the mod's place.
        let beacon = layout("minecraft:beacon").unwrap();
        assert_eq!(at(&beacon, 0), [141.0 - 15.0, 129.0]);
        assert_eq!(at(&beacon, 1), [36.0 - 15.0, 155.0]);
        // Payment slot + 27 inventory + 9 hotbar: last hotbar slot is 36.
        assert_eq!(at(&beacon, 36), [36.0 - 15.0 + 8.0 * 21.0, 223.0]);

        // (330 - 276) / 2 = 27.
        let merchant = layout("minecraft:merchant").unwrap();
        assert_eq!(at(&merchant, 0), [165.0 - 27.0, 44.0]);
        assert_eq!(at(&merchant, 2), [258.0 - 27.0, 39.0]);
        assert_eq!(at(&merchant, 3), [132.0 - 27.0, 98.0]);
        assert_eq!(at(&merchant, 38), [132.0 - 27.0 + 8.0 * 21.0, 166.0]);
    }

    #[test]
    fn crafter_grid_and_result_follow_legacy4j() {
        let slots = layout("minecraft:crafter_3x3").unwrap();
        assert_eq!(slots.len(), 10 + 36);
        assert_eq!(at(&slots, 0), [34.0 - S215, 23.0]);
        assert_eq!(at(&slots, 8), [34.0 - S215 + 2.0 * 21.0, 23.0 + 2.0 * 21.0]);
        // Player rows run 9..44; the result follows them at menu 45.
        assert_eq!(at(&slots, 9), [14.0 - S215, 102.0]);
        assert_eq!(at(&slots, 36), [14.0 - S215, 171.0]);
        assert_eq!(at(&slots, 44), [14.0 - S215 + 8.0 * 21.0, 171.0]);
        assert_eq!(at(&slots, 45), [150.0 - S215, 39.0]);
    }

    #[test]
    fn personal_inventory_keeps_classic_crafting_places() {
        let slots = layout("inventory").unwrap();
        assert_eq!(slots.len(), 46);
        assert_eq!(at(&slots, 0), [180.0 - S215, 40.0]);
        // 2x2 grid by row from (111, 30).
        assert_eq!(at(&slots, 1), [111.0 - S215, 30.0]);
        assert_eq!(at(&slots, 2), [111.0 - S215 + 21.0, 30.0]);
        assert_eq!(at(&slots, 3), [111.0 - S215, 51.0]);
        assert_eq!(at(&slots, 4), [111.0 - S215 + 21.0, 51.0]);
        // Armor: head (menu 5) at y=14, feet (menu 8) at y=77.
        assert_eq!(at(&slots, 5), [14.0 - S215, 14.0]);
        assert_eq!(at(&slots, 8), [14.0 - S215, 77.0]);
        assert_eq!(at(&slots, 45), [111.0 - S215, 77.0]);
        assert_eq!(at(&slots, 9), [14.0 - S215, 116.0]);
        assert_eq!(at(&slots, 44), [14.0 - S215 + 8.0 * 21.0, 186.0]);
    }

    #[test]
    fn mount_inventory_follows_legacy4j() {
        // Chestless mount: saddle, armor, 27 inventory, 9 hotbar.
        let plain = layout("horizon:mount0").unwrap();
        assert_eq!(plain.len(), 38);
        assert_eq!(at(&plain, 0), [14.0 - S215, 21.0]);
        assert_eq!(at(&plain, 1), [14.0 - S215, 42.0]);
        assert_eq!(at(&plain, 2), [14.0 - S215, 104.0]);
        assert_eq!(at(&plain, 29), [14.0 - S215, 174.0]);

        // 5-column chest (donkey/mule): grid from (98, 21), 3 rows.
        let chest = layout("horizon:mount5").unwrap();
        assert_eq!(chest.len(), 2 + 15 + 36);
        assert_eq!(at(&chest, 2), [98.0 - S215, 21.0]);
        assert_eq!(at(&chest, 6), [98.0 - S215 + 4.0 * 21.0, 21.0]);
        assert_eq!(at(&chest, 7), [98.0 - S215, 42.0]);
        assert_eq!(at(&chest, 16), [98.0 - S215 + 4.0 * 21.0, 63.0]);
        // Player rows follow the chest.
        assert_eq!(at(&chest, 17), [14.0 - S215, 104.0]);
        assert_eq!(at(&chest, 44), [14.0 - S215, 174.0]);

        // Llama strength 3: 3 columns.
        let llama = layout("horizon:mount3").unwrap();
        assert_eq!(llama.len(), 2 + 9 + 36);
        assert_eq!(at(&llama, 4), [98.0 - S215 + 2.0 * 21.0, 21.0]);
        assert_eq!(at(&llama, 5), [98.0 - S215, 42.0]);

        assert!(layout("horizon:mount").is_none());
        assert!(layout("horizon:mountx").is_none());
    }

    #[test]
    fn the_table_keeps_its_own_hook_and_unknowns_keep_vanillas() {
        assert!(layout("minecraft:crafting").is_none());
        assert!(layout("minecraft:unknown_mod_menu").is_none());
    }
}
