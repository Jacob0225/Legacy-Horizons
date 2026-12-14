#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 1 ]]; then
    printf 'Usage: %s HORIZON_FORK_CHECKOUT\n' "$0" >&2
    exit 2
fi
repo=$(cd "$(dirname "$0")/.." && pwd)
sdk=$(realpath "$1")
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$scratch"
mkdir -p "$scratch/.horizon/sdk"
ln -s "$sdk" "$scratch/.horizon/sdk/api"
cat >> "$scratch/Cargo.toml" <<'TOML'

[features]
fork-title-api = []
fork-crafting-slots = []
fork-pause-options = []
fork-screen-slots = []
TOML
cd "$scratch"
cargo test --features fork-title-api,fork-crafting-slots,fork-pause-options,fork-screen-slots
