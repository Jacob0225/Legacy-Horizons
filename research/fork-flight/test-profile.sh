#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 3 ]]; then
    echo "Usage: $0 HORIZON_CHECKOUT HORIZON_MIXINS PREPARED_GAME_RESOURCES" >&2
    exit 2
fi

profile_dir=$(cd "$(dirname "$0")" && pwd)
checkout=$(realpath "$1")
mixins=$(realpath "$2")
resources=$(realpath "$3")
revision=$(git -C "$checkout" rev-parse HEAD)
expected=$(sed -n 's/^horizon_revision = "\(.*\)"$/\1/p' "$profile_dir/legacy-flight/horizon-mixin.toml")
if [[ "$revision" != "$expected" ]]; then
    printf 'Profile requires Horizon %s, checkout has %s\n' "$expected" "$revision" >&2
    exit 2
fi

scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir -p "$scratch/source" "$scratch/mods/legacy-flight"
git -C "$checkout" archive "$revision" | tar -x -C "$scratch/source"
# The standalone transformer rejects symlinks, including documentation aliases.
find "$scratch/source" -type l -delete
printf '%s' "$revision" > "$scratch/source/.horizon-revision"

# The SDK normally turns its replaceable markers into native function slots.
# For this source-stage test, the transformer gets the original function bodies.
motion="$scratch/source/crates/horizon-client/src/motion.rs"
sed -i '/^#\[horizon_mod_api_macros::replaceable\]$/d' "$motion"

cp "$profile_dir/legacy-flight/horizon-mixin.toml" "$scratch/mods/legacy-flight/"
for helper in "$profile_dir"/legacy-flight/*.rs.txt; do
    name=${helper##*/}
    cp "$helper" "$scratch/mods/legacy-flight/${name%.txt}"
done
"$mixins" apply --workspace "$scratch/source" --mods "$scratch/mods" --out "$scratch/patched"
cat "$profile_dir/motion-test.rs.txt" >> "$scratch/patched/crates/horizon-client/src/motion/tests.rs"

cd "$scratch/patched"
export HORIZON_TEST_RESOURCES="$resources"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$checkout/target}"
for enabled in 1 0; do
    LEGACY_HORIZONS_FLIGHT=$enabled cargo test --locked -p horizon-client-lib --lib legacy_profile_respects_collision_and_local_flight_permissions
done
