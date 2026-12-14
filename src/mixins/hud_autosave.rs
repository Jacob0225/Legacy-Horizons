fn legacy_hud_autosave(
    game: &Game<'_>,
    batch: &mut HudBatch,
) -> ::core::ops::ControlFlow<Result<()>> {
    use horizon_client::{hud_layout, text::Text};
    // Legacy4J replaces the vanilla fading "Saving world" text with the
    // save chest plus its bouncing arrow (top right). The stock indicator's
    // fade is only observable through its public `draw`: a visible fade
    // shows up as the (white) text colour's alpha byte. Probe it the same
    // way the stock body does, then either cancel and paint the Legacy
    // icon or let the stock text run (option off, no fade yet).
    if !game.settings.autosave_indicator {
        return ::core::ops::ControlFlow::Continue(());
    }
    let draws = game.saving_indicator.draw(
        batch.width as i32,
        batch.height as i32,
        game.clock.fraction() as f32,
        &game.gui.atlas.font,
        Text::literal(
            game.translate_with_fallback("menu.savingLevel", "Saving world"),
        ),
        game.settings.text_background(0.0),
    );
    let alpha = draws.iter().find_map(|draw| match draw {
        hud_layout::GuiDraw::Text { color, .. } => Some(color >> 24),
        _ => None,
    });
    let Some(alpha) = alpha else {
        // The stock text would draw nothing this frame; nothing to replace.
        return ::core::ops::ControlFlow::Continue(());
    };
    if !legacy_horizon::legacy_hud_autosave_visible(alpha) {
        return ::core::ops::ControlFlow::Continue(());
    }
    let width = batch.width as i32;
    let (chest, arrow) =
        legacy_horizon::legacy_hud_autosave_places(width, legacy_horizon::legacy_now_millis());
    let tint = hud_layout::argb(alpha, 255, 255, 255);
    // `paint` would prefix the names with `gui/sprites/` and miss the mod's
    // namespaced sprites, so paint the atlas entries directly (verbatim keys,
    // as `native_sprite` looks them up).
    batch.sprite_scaled(
        &game.gui.atlas,
        "legacy:gui/sprites/hud/save_chest",
        chest[0] as f32,
        chest[1] as f32,
        24.0,
        24.0,
        tint,
    );
    batch.sprite_scaled(
        &game.gui.atlas,
        "legacy:gui/sprites/hud/save_arrow",
        arrow[0] as f32,
        arrow[1] as f32,
        13.0,
        16.0,
        tint,
    );
    ::core::ops::ControlFlow::Break(Ok(()))
}
