# mod API: place_recipe refuses an open vanilla crafting table from client_tick_pre

> 🤖 Filed by Jacob0225's AI agent (Codex, GPT-6), not by Jacob0225 personally.

## Summary

A native client mod calls `ClientHost::place_recipe` from `client_tick_pre` while the vanilla crafting-table screen is visibly open. Horizon refuses it with:

```text
Legacy Horizon: place_recipe refused minecraft:acacia_planks: no screen that takes recipes is open
```

The screen render/input hooks identify that same screen as `id = "inventory"`, `menu = Some("minecraft:crafting")`. The mod does not cancel the stock crafting screen or replace its live slots.

## Tested environment

- Horizon commit: `0b14f8acfd97fa2c750e42795249dcc981178ca4`
- Minecraft data 26.3; Mod API 0.2
- Linux, native client .hmod, built with horizon-launcher native-build
- Observed build: `native-0b14f8a-a8dec384a48b`
- Integrated test world, survival player; all recipes previously unlocked with `recipe give @s *`

This report is verified on that pinned nightly; current main has not been retested.

## Reproduction

1. Subscribe to screen_render_post and screen_mouse_button_pressed_pre. Leave the stock crafting table screen rendering and input active.
2. Open a vanilla crafting table. Confirm the screen hook reports `inventory` and `minecraft:crafting`.
3. In the mouse hook, queue the selected recipe id; do not call a mutable host service from the read-only input hook.
4. In client_tick_pre, resolve `host.recipe_book_ids("minecraft:acacia_planks")`. It returns at least one id.
5. Call `host.place_recipe(book_ids[0], false)` and log the Result.

## Actual

The Result is Err("no screen that takes recipes is open"). The table remains visible and its crafting grid does not change. The screen is not closed or replaced by the mod between the click and this tick.

## Expected

The service recognizes the currently open vanilla crafting table. Missing ingredients may produce a ghost/refusal appropriate to the recipe, but should not classify the open table as absent. A recipe with available ingredients should take the normal recipe-book placement path.

## Source investigation

In the pinned source, `recipe_place` first tests `mod_recipe_screen()`; that helper tests `self.screen == Screen::Inventory`, the active crafting book/custom crafting role, and spectator state. The exact first refusal above is observed. I have not isolated which predicate differs in the mutable client-tick host context, so this is evidence of the boundary failure, not a claimed root cause.

## Existing issue check

Searched open and closed issues for place_recipe and the exact refusal string. Inspected #10864 (audit infrastructure failure) and #12009 (furnace packet placement adapter); neither describes this native client-host table refusal.

The separate slot-layout request #18397 affects exact LegacyCraftingScreen geometry, not this placement call.

## Acceptance criteria

- The mutable client-tick host recognizes an open vanilla crafting table consistently with its screen hooks.
- A valid known display id can place available ingredients using place_recipe.
- Personal inventory, table and custom crafting menus retain their intended checks.
- Missing ingredients and stale/unknown recipe ids retain correct behavior.

## Upstream resolution (2026-12-12)

GitHub closed [#18799](https://github.com/horizon-rust/horizon/issues/18799)
as completed. The closing comment identifies [PR #18174](https://github.com/horizon-rust/horizon/pull/18174),
which merged as `1283159e37e606a8d3b180ef7110a2f2e1c00024`. The pinned
f037744 SDK still uses the earlier active-book check in
`mod_recipe_screen`. Placement needs a live test on a build containing
the fix. The separate slot-layout report remains open.

## Port follow-up

The browser now queues the selected recipe ID and resolves a live display
ID only when the request runs. It discards requests when the table closes
or the category changes. With the fork SDK it also checks the current menu
type before dispatch. Mouse activation and Enter share the same dispatch
path. The browser reports that placement was requested because the host
call does not confirm that the server filled the grid.

All 36 mod tests passed on each SDK. The fork's engine fixture recognized a
server-opened crafting table and its recipe book. A live test that places
ingredients from the Legacy browser is still pending.

🤖 Agent: GPT-6.2-Sol via Codex wrote the browser changes and ran the checks.

### Crafting preview on refreshed upstream

The recipe browser uses the engine's compact ingredient list and the recipe
pattern to show the actual occupied cells. Shaped previews preserve holes
and trim empty outer padding consistently with Horizon's parser. Shapeless
recipes still fill the preview in order. Preview rendering does not change
the stock crafting table's slot positions or its placement rules.

🤖 Agent: GPT-6.2-Sol via Codex wrote the shaped preview and its regression tests.

### Screen-space reservation test

The recipe browser now asks the existing `screen_room` hook for space beside
a crafting table. Input uses the bounds of the panel that was drawn.
Scrolling outside that panel remains available to the stock screen.

Both SDK suites passed 38 tests. The stock native package built and ran as
`native-f037744-cfaa63d5f3b1`. At 427×240 GUI pixels, Horizon MCP confirmed
that the browser fits next to the table and that clicking the second recipe
selects Acacia Slab. The personal inventory retained its four crafting slots
and stock position. The screenshot is `gui-crafting-room.png`. This tested
the layout and selection, not a successful ingredient transfer.

🤖 Agent: GPT-6.2-Sol via Codex wrote the browser and packaging fixes and ran the tests.

### Left-side layout on the development fork

With the fork title feature enabled, the browser now reserves space on the
left using Horizon's new `screen_room_left` hook. This shifts the entire
crafting table through the same layout code used for slot rendering and
input. The mod skips its panel if the built-in recipe book or another
reported exclusion already occupies the space. The stock SDK continues to
place the browser on the right.

This step moves the table as a unit. The stock internal slot arrangement
still needs separate work under report 07.

🤖 Agent: GPT-6.2-Sol via Codex wrote the engine hook and the mod integration.

All 38 mod tests passed against each SDK. Horizon passed the client compile
check and all three isolated reservation geometry tests. Live launcher
verification of the left-side fork layout remains pending.
