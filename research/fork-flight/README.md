# Creative flight profile for the Horizon fork

The four native replacements in this folder target the engine branch in
[Horizon fork PR #1](https://github.com/Jacob0225/horizon/pull/1). They provide
an opt-in local creative-flight prototype with jump and crouch speed, a
ten-tick sprint boost, a higher step while sprinting and ascending, and
continued flight after ground contact. The engine processes the resulting
move through its normal collision path.

Enable the profile with `LEGACY_HORIZONS_FLIGHT=1` in a build that applies
these replacements. The profile returns ordinary Horizon values when switched
off or connected to a remote server. It uses Horizon's existing flight
permission and takeoff toggle. Independent flight keys and directional
snapping still need integration.

The prototype uses a source-stage build against the exact fork revision in
`legacy-flight/horizon-mixin.toml`. The normal project manifest continues to
target the stock SDK. The helper templates use `.rs.txt` so the stock package
builder does not try to compile them against that older engine.

Run the integration test with the standalone Horizon mixin transformer and
a prepared Minecraft 26.3 resource directory:

```sh
./test-profile.sh /path/to/horizon-fork /path/to/horizon-mixins /path/to/prepared/26.3
```

The script stages the committed engine source, applies all four replacements
and runs the same motion fixture with the profile enabled and disabled.
It checks local ascent and descent, normal floor collision and landing
behavior, and stock ascent on the remote-client path. It reads the prepared
game data from disk. It does not need a player world.

Verified on the fork at `620ae7b`. Both client crates passed a compile check.
The staged motion test passed with the profile enabled and disabled. It also
checked the step-height adjustment and sprint boost at ticks 1, 5, and 10.
A full game launch and installation as a launcher mod are still pending.

🤖 Agent: GPT-6.2-Sol via Codex wrote the flight profile and ran the motion tests.
