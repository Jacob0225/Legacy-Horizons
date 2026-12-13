# Pause Options integration

The `fork-pause-options` Cargo feature enables **Help & Options** in the
Legacy Horizons pause menu. It queues Horizon's built-in Options page using
`ClientHost::request_pause_options_page("main".into())`. Escaping Options
uses Horizon's normal return to pause. The preference and return path belong
to Horizon, so this needs no extra native function replacement.

These are opt-in source test profiles. Run `scripts/test-fork-sdk.sh /path/to/horizon-fork`
from the mod checkout. The script enables the two test features in a temporary
checkout, using the committed mod sources and the current fork SDK. The normal
manifest omits the feature declarations because the launcher rejects them.
The default build remains compatible with the original pinned SDK.

The active page uses Horizon's settings interface. The Legacy pause screen's
other missing destinations and exact Legacy settings appearance are separate
work.

🤖 Agent: GPT-6.2-Sol via Codex wrote the integration and its tests.

## Play Game and transition causes

Enable `fork-title-api` against the same fork SDK to activate the Play Game
tabs' primary routes. Load, Create, and Join queue the engine's world list,
new-world setup, and multiplayer server list respectively. Click the visible
action or press Enter on the selected tab. The destinations use Horizon's
built-in interfaces and return through its normal navigation.

The same feature reads the transition cause supplied by the engine on
registered loading screens. Death uses the respawn message even across
dimensions, login uses a general loading message, and portal travel retains
the entering/leaving message. Living same-dimension reloads use a general
loading message.

All 36 standalone tests passed with both fork features enabled and with the
stock SDK. Live launcher verification of the new paths remains pending.

🤖 Agent: GPT-6.2-Sol via Codex wrote the title and loading integrations and ran the tests.

The fork title build also reads the active splash selected by Horizon.
Horizon provides no splash when its Hide Splash Texts setting is enabled.
The replacement title draws the text in available space above or below the
buttons. Exit Game confirmation now calls the public shutdown request on
fork builds. The stock build still uses its existing native quit adapter.

All 36 tests passed on each SDK. The engine's three quit tests passed,
including the integrated-world save and lock release checks. The title
request queue test also passed. Live splash rendering and the Play Game
destinations still need a launcher check.

🤖 Agent: GPT-6.2-Sol via Codex wrote the splash and quit migrations and ran the tests.

The fork profile also uses the closing-save render hook to show a saving
message and a bar when Horizon supplies progress. It never invents a
percentage while the engine is waiting for the integrated server. The hook
only changes rendering. Both SDK test suites passed with this addition.

## Local skin preview

The fork title profile uses Horizon's own player-profile renderer on the
Change Skin page, including the local account or offline skin. It shows
loading and failure states and tracks the pointer with the preview's look
direction. Skin browsing, selection, and upload remain pending.

Both SDK suites passed all 36 tests. Horizon's title-profile test passed
with a cached skin and no world open. The mod's layout still needs a live
launcher check.

🤖 Agent: GPT-6.2-Sol via Codex wrote the preview integration and ran the tests.
