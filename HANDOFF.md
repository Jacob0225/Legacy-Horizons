# Legacy Horizons development handoff

Port Legacy4J to Horizon, starting with GUI behavior and appearance, then
continue with gameplay. This is a work in progress. Use this handoff for the
current state and [AGENT-README.md](AGENT-README.md) for the project workflow.

## Repositories and references

| Location | Purpose |
|---|---|
| `Legacy Horizon/`, branch `main` | The mod. Push port changes here. [Legacy Horizons on GitHub](https://github.com/Jacob0225/Legacy-Horizons) |
| `horizon-legacy-fork/`, branch `legacy-horizons/mod-support` | Engine changes needed by the mod. Push tested API commits directly to this branch. [Horizon fork branch](https://github.com/Jacob0225/horizon/tree/legacy-horizons/mod-support) |
| `horizon-rust/horizon`, branch `main` | Canonical upstream for updates, existing issues and API review. [Upstream Horizon](https://github.com/horizon-rust/horizon) |
| `Legacy4j/`, `doc/`, and the mod's `Reference-Images/` | Reference source, documentation and screenshots. Identify the exact screen or behavior before changing it. |
| `neolegacy/` | Optional reference for behavior. Keep its console code and assets out of the published mod. |

The previous failed translation and duplicate checkouts are historical.
Begin with `git status -sb` in both active repositories. Preserve local work
from other sessions, including untracked files and deletions. Stage focused
hunks or build from a clean checkout when changes share a file.

## Continue from here

- **Crafting table.** The stock SDK places the recipe browser on the right.
  The fork can reserve room on the left and uses
  `Hooks::crafting_table_slots` to reposition the nine inputs and result.
  The fork's integration test passed for moved click targets, stock personal
  crafting, and the built-in recipe book. The new browser filter uses
  **O** to switch between all recipes and craftable recipes. Missing inputs
  in the selected recipe preview have a red cell and warning marker. The
  check reads the inventory and cursor and uses Horizon's ingredient
  predicates. It covers recipes with a fixed ingredient list. Verify the
  filter and the new fork layout live before marking them complete.
- **Other containers.** Player inventory and the chest, furnace-family and
  utility screens still need their own layouts. Keep the table menu out of
  personal crafting. Upstream has an open general slot move/hide API to
  review and adopt when ready. The table-only fork hook covers a smaller
  surface. [Slot issue #18397](https://github.com/horizon-rust/horizon/issues/18397)
  and [upstream PR #19502](https://github.com/horizon-rust/horizon/pull/19502).
- **Title, world, server and settings screens.** Continue from the
  [GUI checklist](README.md#port-progress-checklist). Keep the current
  Rust Edition subtitle. Transparent screens such as How to Play should
  stay transparent. Use a panel where the matching reference has one.
  Test the existing navigation to built-in pages and the skin preview
  before marking upstream closures as integrated.
- **Gameplay.** [GAMEPLAY-STATUS.md](GAMEPLAY-STATUS.md) tracks creative
  flight, elytra, mob caps, potion/cauldron behavior and controller
  movement. Camera banking, sound and input adaptations have existing
  implementations. Verify the physics separately. Test-only arithmetic
  and archived native-mixin attempts are preparation. Check the
  [creative flight issue #18811](https://github.com/horizon-rust/horizon/issues/18811)
  before extending motion APIs.

## Sync upstream and decide where to implement

1. Fetch upstream `main` and compare it with the fork development branch.
   Merge only when upstream has advanced. Keep the fork's base branch and
   existing contributors' history intact.
2. At the start of each development pass and before adding a hook, recheck the
   [issue ledger](github%20issues/README.md), linked comments and open PRs. A
   GitHub closure establishes report status. Check the linked fix, whether
   the selected build contains it, and whether the mod exercises it.
3. Prefer the existing API. Look at the mod's exact SDK in
   `horizon-mod.toml`, then inspect the fork's generated API. Keep game
   validation, server authority, persistence and ordinary input paths in
   place.
4. When the API lacks a capability, add the smallest general-purpose
   surface on the fork. Follow its `AGENTS.md` and modding documentation.
   Keep changes additive, state their lifecycle, test the default behavior
   and cover the new behavior through the normal entry point. Keep the
   mod's layout and settings in the mod. Push the engine commit before
   dependent mod commits. The owner asked for direct fork pushes. Keep the
   patch reviewable for upstream and use the existing issue if one exists.
5. If a boundary still needs reporting, use `gh` with the user's configured
   account. Check for duplicates, keep the local numbered Markdown file,
   use the heading without `#` as the GitHub title, start API titles with
   `mod API:`, and identify agent-authored text with `🤖 Agent:` following
   the target repository's rules. Do not refile existing reports.

### Upstream snapshot

The check on 2026-12-13 UTC found upstream `main` at `318fc416`,
already included in the fork. Fourteen of the nineteen reports were closed
as completed. Local reports **02, 07, 08, 09 and 15** remained open.
[The upstream API tracker #21441](https://github.com/horizon-rust/horizon/issues/21441)
was also open. The closed crafting placement report points to
[upstream PR #18174](https://github.com/horizon-rust/horizon/pull/18174).
This does not establish a successful ingredient transfer in the mod's
installed Nightly. Check it with a learned recipe and enough ingredients.

## Build and verify

- **Stock SDK.** Provision the exact SDK pin from `horizon-mod.toml`.
  Follow [TESTING.md](TESTING.md) for the disposable launcher instance,
  testing a full-source SDK, and preserving the native package lockfile.
- **Fork SDK.** From the mod, run
  `scripts/test-fork-sdk.sh ../horizon-legacy-fork` with the supported Rust
  toolchain. The script tests the committed mod in a temporary checkout.
  For uncommitted changes, use a clean temporary copy of the relevant
  changes with the same setup. The fork-only adapter features belong in
  the temporary test manifest. The launcher rejects feature declarations
  in the distributable manifest. Keep the stock SDK pin and package lock
  unless doing an explicit, tested migration.
- **Engine.** Run the targeted Horizon client check and affected tests.
  Tests marked `daily` can require `HORIZON_TEST_RESOURCES` pointing to
  prepared data from the user's own installation. Follow the fork's
  isolation rules for builds and runs.
- **Live verification.** Use the Horizon MCP to launch a disposable
  instance, check screen state and exercise real controls. For fork-only
  changes, build and install the fork as a developer base and supply the
  matching prebuilt SDK. See the fork's
  [developer installation guide](https://github.com/Jacob0225/horizon/blob/legacy-horizons/mod-support/docs/modding/src/how-to/native-mods/07-local-developer-builds.md).
  Test the craftable filter both with and without the ingredients, keyboard
  and mouse activation, a stock recipe-book toggle, and a separate check in
  personal inventory. Capture actual PNGs at a known GUI scale. Record
  visual, input and gameplay results separately.
- **Publish.** Inspect the diff and run `git diff --check`, then commit just
  the work from the pass. Verify the destination and push result. Summarize
  what was tested, what remains blocked, and which existing issues cover
  it. Only use `[x]` in the progress checklist after in-game verification.
