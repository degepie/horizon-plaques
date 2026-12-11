#!/usr/bin/env bash
# get-launcher.sh DIR : the newest Horizon launcher for Linux x86_64 from horizon-rust/horizon's releases, checked
# against the release's SHA256SUMS, unpacked into DIR. Prints its version. Needs gh (GH_TOKEN).
set -euo pipefail
DIR=$1; mkdir -p "$DIR"
TAG=$(gh release list --repo horizon-rust/horizon --limit 50 --json tagName \
  -q '[.[] | select(.tagName | startswith("launcher@"))][0].tagName')
TMP=$(mktemp -d)
gh release download "$TAG" --repo horizon-rust/horizon --dir "$TMP" \
  --pattern 'horizon-launcher-linux-x86_64.tar.gz' --pattern SHA256SUMS
(cd "$TMP" && grep ' horizon-launcher-linux-x86_64.tar.gz$' SHA256SUMS | sha256sum -c - >&2)
tar -xzf "$TMP/horizon-launcher-linux-x86_64.tar.gz" -C "$DIR"
echo "$TAG"
