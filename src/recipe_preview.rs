//! Map the engine's compact ingredient list onto the visible crafting grid.
use mod_api::serde_json::Value;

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
    use super::cells;
    use mod_api::serde_json::json;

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
