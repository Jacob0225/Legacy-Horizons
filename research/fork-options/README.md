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
