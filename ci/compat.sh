#!/usr/bin/env bash
# compat.sh TAG COMMIT OUT : build this mod against Horizon build TAG the way the launcher does for a player
# (install the build, prepare it, apply the mixins, compile the mod against the prebuilt game), with a copy of
# the mod re-pinned to COMMIT (a short or full horizon-rust/horizon commit). Writes OUT/result.json
# ({tag, commit, minecraft, ok, patched, error}) and OUT/build.log, and exits 0 when the mod builds.
#
# Needs: horizon-launcher on PATH (or $HORIZON_LAUNCHER), python3 (3.11+), gh (GH_TOKEN) to resolve COMMIT.
# Minecraft's client jar and libraries come from Mojang's public servers (ci/mc-fetch.py), only to prepare the
# build: CI never plays the game and nothing of Minecraft is kept or published.
set -uo pipefail
TAG=$1; SHORT=$2; OUT=$3
ROOT=$(cd "$(dirname "$0")/.." && pwd)
L=${HORIZON_LAUNCHER:-horizon-launcher}
DATA=${XDG_DATA_HOME:-$HOME/.local/share}/horizon-launcher
WORK=$(mktemp -d)
mkdir -p "$OUT"

result() { # result OK PATCHED ERROR
  python3 - "$OUT/result.json" "$TAG" "${FULL:-$SHORT}" "${MCV:-}" "$1" "$2" "$3" <<'EOF'
import json, sys
path, tag, commit, mc, ok, patched, error = sys.argv[1:]
json.dump({'tag': tag, 'commit': commit, 'minecraft': mc, 'ok': ok == 'true', 'patched': patched,
           'error': error}, open(path, 'w'), indent=2)
EOF
}
fail() { echo "::error::$TAG: $1"; result false "" "$1"; exit 1; }

FULL=$(gh api "repos/horizon-rust/horizon/commits/$SHORT" -q .sha 2>/dev/null) || fail "commit $SHORT not found"
echo "== $TAG ($FULL)"

$L install "$TAG" > "$WORK/install.log" 2>&1 || { cat "$WORK/install.log"; fail "install failed"; }
MCV=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["minecraft"]["version"])' \
  "$DATA/versions/$TAG/research-lock.json") || fail "no Minecraft version in the build"
echo "Minecraft $MCV"

python3 "$ROOT/ci/mc-fetch.py" "$MCV" "$WORK/minecraft" || fail "Minecraft $MCV download failed"
$L prepare --minecraft "$WORK/minecraft" --version "$TAG" > "$WORK/prepare.log" 2>&1 \
  || { tail -20 "$WORK/prepare.log"; fail "prepare failed"; }

# The mod as a player installs it, re-pinned to this build.
MOD=$WORK/mod; mkdir -p "$MOD"
cp -r "$ROOT/horizon-mod.toml" "$ROOT/Cargo.toml" "$ROOT/Cargo.lock" "$ROOT/src" "$ROOT/assets" "$MOD/"
python3 - "$MOD/horizon-mod.toml" "$FULL" "$MCV" <<'EOF'
import re, sys
path, commit, mc = sys.argv[1:]
s = open(path).read()
s = re.sub(r'(?m)^horizon = "[0-9a-f]+"', f'horizon = "{commit}"', s, count=1)
s = re.sub(r'(?m)^game = "[^"]*"', f'game = "{mc}"', s, count=1)
open(path, 'w').write(s)
EOF

$L native-build "$MOD" --version "$TAG" --trust-native-code > "$WORK/native-build.out" 2>&1
status=$?
cat "$WORK/native-build.out"
cp "$DATA/native/build.log" "$OUT/build.log" 2>/dev/null || true
patched=$(grep -o '[0-9]* functions patched by [0-9]* mixins' "$OUT/build.log" 2>/dev/null | tail -1)
if [ $status -eq 0 ] && grep -q 'built and selected' "$WORK/native-build.out" && ! grep -q 'left out of this build' "$WORK/native-build.out"; then
  result true "$patched" ""
  echo "OK: $TAG: $patched"
else
  # The mixin refusals (`E_UNSUPPORTED_SITE: …`) and the compiler's errors (`error[E0061]: …`), not the commands.
  err=$( { grep -h -o -E '\bE_[A-Z]+(_[A-Z]+)*: [^"]{0,200}|error\[E[0-9]+\]: .{0,200}|left out of this build: .{0,200}' \
    "$WORK/native-build.out" "$OUT/build.log" 2>/dev/null || true; } | awk '!seen[$0]++' | head -5 | paste -sd ';' -)
  fail "${err:-native-build failed}"
fi
