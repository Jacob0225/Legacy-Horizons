# Test Legacy Horizons

## Latest state (2026-12-13, Dec 6 pin)

Pinned to the 2026-12-06 Nightly SDK (`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`);
the Nov 21 pin can no longer be resolved by launcher 0.2.109. HUD mixins target
`Game::hud_layers_into` (16 `gui_layer` calls) with `&*batch` parameter
bindings. 68 standalone tests pass on the stock Dec 6 SDK (66 prior + 2
crosshair inverted-blend tests; the fork-feature suite passes the same 68).
Container slot layouts (chest family, furnaces,
brewing, workstations, beacon, merchant, crafter, personal inventory, and
mount inventories via `horizon:mount<n>`) are
implemented behind the fork-only `fork-screen-slots` feature using
`set_screen_slot`; stock builds keep vanilla layouts. Panels, titles and
labels for those screens are still vanilla, and live in-game verification of
the fork layouts awaits an MCP-capable host. Book/sign editor redraws and
the exit-book confirmation are implemented against the stock Dec 6 hooks;
live editor checks are likewise pending. The Dec 6 SDK's stock
`request_title`, title splash, graceful quit and closing-save drawing
surfaces are now compiled ungated (Play Game destination button routes
to Horizon's built-in world/create/server screens); the
`GuiPlayerProfile` preview stays behind `fork-title-api` and the
crafting-table slot hook behind `fork-crafting-slots`. Routes are
unit-tested only; live checks pending. The fork test script
(`scripts/test-fork-sdk.sh ../horizon-legacy-fork`) exercises the committed
tree against the fork SDK.

## Latest GUI build (2026-11-25)

The same **Legacy Horizons - PR Test** instance selected
`native-f037744-36ead2a807e4` at the time, with the Game Options reference pass.
Open **Play → Help & Options → Settings → Game Options**.

- Panel/control positions follow `game-options-fd4b123910a6b1ab.png` at
  2560×1440 and GUI scale 4. The screenshot is
  `gui-game-options-reference-progress.png`; it is an actual Horizon capture.
- Auto-Jump and View Bobbing were toggled through Horizon MCP and their
  effective values were read on returning from Languages. They were then
  checked after a full client restart.
- Languages and Mods open the real built-in Horizon pages. Done/Back returns
  to Game Options. These destinations do not yet have Legacy appearance.
- Click **O Show Advanced Options** (or press O on a physical keyboard) for
  the retained extra settings; controller Back returns to Game Options.
- Flying View Rolling, Hints, Autosave Interval and Difficulty are disabled.
  No slider thumb or saved value is invented for these unimplemented settings.
- Checkbox records use button semantics in the pinned DrawContext API.
  Font, panorama, in-game prompt glyphs and button artwork differ from
  Legacy4J; How To Play articles draw active input glyphs (live check pending).

36 standalone tests passed against the pinned SDK, including a reference-derived
layout check. The development-only lock expansion was tested with `--locked
--offline`, then the native package lock was restored. Native build passed.
Older captures and build identifiers below document earlier test sessions.

## Ready-to-play instance on Jacob's computer

In Horizon Launcher, select **Legacy Horizons - PR Test** in the
**Legacy Horizons** group (crafting-table icon). It is already selected.

- Press **Play** to test the title/help/settings menus.
- For the in-game HUD and pause menu, use the launcher's **Worlds** page,
  select **Legacy Horizons Demo** and press **Play** there. The replacement
  title's own world-selection flow is still unfinished.
- The demo is a separate Peaceful/Survival world with a stone-brick platform,
  crafting table, furnace, chest, materials, tools, armor and XP. None of the
  owner's existing worlds were copied or changed.
- Press **Escape** to open the Legacy pause menu. Test Resume Game, Exit Game,
  Cancel, and the final Exit Game confirmation. Confirmed exit saves the world
  and returns to the title screen.
- Gamepad confirm/back and up/down navigation were tested through Horizon
  MCP's virtual controller. Physical gamepads and multiplayer were not tested
  in this integration session.

The instance is pinned to native build `native-f037744-7009c0f7c971`, based on
Horizon Nightly 2026-11-21 `f037744a79f9982c47876f49c5a3067279f88706`.
This is a local setup, not an instance/world bundled in the Git repository.

## What was merged and checked

PRs [#1](https://github.com/Jacob0225/Legacy-Horizons/pull/1),
[#2](https://github.com/Jacob0225/Legacy-Horizons/pull/2),
[#3](https://github.com/Jacob0225/Legacy-Horizons/pull/3) and
[#4](https://github.com/Jacob0225/Legacy-Horizons/pull/4) form a stack.
They were reviewed and tested together, then merged in order with merge
commits and exact-head checks. Merged revision `331a14d` has the same tree as
the reviewed PR #4 head `7157778`.

- 35 unit tests passed against the pinned SDK in an isolated checkout.
- Native build accepted the declared patches and installed successfully on Linux.
- Live MCP inspection showed the new HUD with items/counts, armor, health,
  hunger and XP at 1280×720, GUI scale 2.
- Pause-menu Resume, confirmation Cancel/back, and confirmed Exit were tested
  with the virtual gamepad. The saved world was reopened through the launcher;
  position `[-31.5, 81, 0.5]`, survival mode and level 12 plus XP progress remained.
- The production native package was rebuilt from the merged main checkout.

Actual captures:

![Integrated Legacy HUD](gameplay-merged-pr-hud.png)

![Integrated pause menu](gui-merged-pr-pause.png)

This remains a partial port. The pause menu's Help & Options, Leaderboards,
Advancements and Save Game destinations are disabled. Confirmed Exit saves a
single-player world; the disabled Save Game button is a separate unfinished
action. Stock controller prompts and some HUD artwork remain. See the README
checklist and `GAMEPLAY-STATUS.md` for the full limitations.

## Rebuild and standalone test notes

From the port's main folder, with the pinned nightly installed:

```sh
horizon-launcher native-build --instance legacy-horizons-pr-test --version nightly-2026-11-21-f037744 .
```

The installed native game contains the packaged mod; normal play does not
depend on the temporary review checkout. Rebuilding selects the resulting
native version for this instance without upgrading other instances.

The native package uses a registry-only lockfile. A standalone `cargo test`
against a full-source SDK may need extra generator/build dependencies and
reject that lock with `--locked`. For this review, the lock was expanded only
in the disposable checkout, all 35 tests passed, and the original package lock
was restored before checking/merging the tree. No existing registry version
was upgraded by that expansion. Do not commit a development-only lock graph
over the launcher package lock. SDK generation also writes a report under its
source tree: use a writable disposable SDK copy, not a read-only/shared cache.

The tests' first launch attempts lacked a working Linux display. Visual checks
then used a temporary isolated Weston display; these environment variables
were not saved into the user's instance. Normal launches use the desktop's
display. Test worlds, account information, build caches and SDK files are not
committed to this repository.
