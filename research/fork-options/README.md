# Pause Options integration

The `fork-pause-options` Cargo feature enables **Help & Options** in the
Legacy Horizons pause menu. It queues Horizon's built-in Options page using
`ClientHost::request_pause_options_page("main".into())`. Escaping Options
uses Horizon's normal return to pause. The preference and return path belong
to Horizon, so this needs no extra native function replacement.

This is an opt-in source build profile. With the matching SDK from
[Horizon fork PR #1](https://github.com/Jacob0225/horizon/pull/1) at
`.horizon/sdk/api`, run `cargo test --features fork-pause-options`. The
default build remains compatible with the original pinned SDK.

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
