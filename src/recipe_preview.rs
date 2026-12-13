//! Map the engine's compact ingredient list onto the visible crafting grid.
use mod_api::{ClientHost, ItemStack, Recipe, serde_json::Value};

/// Snapshot the inventory and cursor once for the visible recipe browser.
pub fn materials(host: &dyn ClientHost) -> Option<Vec<Material>> {
    let player = host.local_player()?;
    let mut stacks = player.inventory(host)?;
    if let Some(stack) = player
        .container_menu(host)
        .and_then(|menu| menu.carried(host).flatten())
    {
        stacks.push(stack);
    }
    Some(
        stacks
            .into_iter()
            .map(|mut stack| {
                let count = stack.count();
                stack.set_count(1).expect("one is a nonzero stack count");
                Material { stack, count }
            })
            .collect(),
    )
}

pub struct Material {
    stack: ItemStack,
    count: u32,
}

/// Match recipes with a fixed list of ingredients. Special recipes can depend
/// on a combination of stacks that cannot be inferred from that list.
pub fn missing(
    host: &dyn ClientHost,
    recipe: &Recipe,
    materials: &[Material],
) -> Option<[bool; 9]> {
    let size = recipe.ingredients.len();
    if size == 0 || size > 9 || recipe.rule.is_some() {
        return None;
    }
    Some(missing_ingredients(
        size,
        |ingredient, material| {
            recipe.ingredients[ingredient].test(host, &materials[material].stack)
        },
        materials.iter().map(|material| material.count),
    ))
}

fn missing_ingredients(
    size: usize,
    accepts: impl Fn(usize, usize) -> bool,
    counts: impl Iterator<Item = u32>,
) -> [bool; 9] {
    let mut counts: Vec<_> = counts.collect();
    let mut missing = [false; 9];
    for (ingredient, missing) in missing.iter_mut().take(size).enumerate() {
        if let Some((_, count)) = counts
            .iter_mut()
            .enumerate()
            .find(|(material, count)| **count > 0 && accepts(ingredient, *material))
        {
            *count -= 1;
        } else {
            *missing = true;
        }
    }
    missing
}

pub fn cells(recipe: &Value, ingredients: usize) -> [Option<usize>; 9] {
    let compact = || std::array::from_fn(|index| (index < ingredients).then_some(index));
    if recipe["type"].as_str() != Some("minecraft:crafting_shaped") {
        return compact();
    }

    let Some(rows) = recipe["pattern"].as_array() else {
        return compact();
    };
    if rows.len() > 3 {
        return compact();
    }
    let mut occupied = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        let Some(row) = row.as_str() else {
            return compact();
        };
        for (x, symbol) in row.chars().enumerate() {
            if x >= 3 {
                return compact();
            }
            if symbol != ' ' {
                occupied.push((x, y));
            }
        }
    }
    if occupied.is_empty() || occupied.len() != ingredients {
        return compact();
    }
    // Horizon trims all-empty edges before flattening the nonempty cells.
    let left = occupied.iter().map(|&(x, _)| x).min().unwrap();
    let top = occupied[0].1;
    let mut cells = [None; 9];
    for (ingredient, (x, y)) in occupied.into_iter().enumerate() {
        cells[(y - top) * 3 + x - left] = Some(ingredient);
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::{cells, missing_ingredients};
    use mod_api::serde_json::json;

    #[test]
    fn a_stack_is_only_counted_once_per_required_item() {
        let accepts = |ingredient, material| matches!((ingredient, material), (0 | 1, 0) | (2, 1));
        assert_eq!(
            missing_ingredients(3, accepts, [1, 1].into_iter()),
            [false, true, false, false, false, false, false, false, false],
        );
        assert_eq!(
            missing_ingredients(3, accepts, [2, 1].into_iter()),
            [false; 9]
        );
    }

    #[test]
    fn furnace_preview_retains_the_empty_center() {
        let recipe = json!({"type": "minecraft:crafting_shaped", "pattern": ["###", "# #", "###"]});
        assert_eq!(
            cells(&recipe, 8),
            [
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                None,
                Some(4),
                Some(5),
                Some(6),
                Some(7)
            ]
        );
    }

    #[test]
    fn padded_pattern_uses_the_engine_trimmed_origin() {
        let recipe = json!({"type": "minecraft:crafting_shaped", "pattern": ["   ", " # ", "  #"]});
        assert_eq!(
            cells(&recipe, 2),
            [Some(0), None, None, None, Some(1), None, None, None, None]
        );
    }
}
