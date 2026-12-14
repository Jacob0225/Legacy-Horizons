fn legacy_hud_crosshair(batch: &mut HudBatch) {
    let Some((vertices, _)) = legacy_horizon::legacy_hud_end() else { return };
    // Legacy4J defaults the crosshair to a plain alpha blit
    // (`LegacyOptions.invertedCrosshair` off → `RenderPipelines.GUI_TEXTURED`);
    // Horizon always paints it through its inverting `Crosshair`/`Invert` blend.
    // Stripping the `Invert` runs this layer added restores the stock Legacy
    // look. The crosshair is neither moved nor faded: Legacy4J leaves it
    // screen-centre and unscaled (only its FHD UI mode rescales it, which this
    // port does not implement), and the slot-change HUD opacity only wraps the
    // hotbar/health/experience elements.
    if !legacy_horizon::legacy_hud_inverted_crosshair() {
        batch.blends.retain(|(range, blend)| {
            range.end <= vertices as u32
                || *blend != horizon_client::hud::Blend::Invert
        });
    }
}
