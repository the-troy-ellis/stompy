#!/bin/sh
# Builds the release binary and packages it for the Deck's launcher:
#   dist/stompy-rs.tar.gz          the binary, its VERSION and the launcher
#   dist/stompy-rs.tar.gz.sha256   its checksum, which the launcher also uses as the version
# Run it from deck-rs/, inside an old-glibc environment so the binary runs on every SteamOS 3:
# CI uses Valve's Steam Runtime 3 "sniper" SDK container (glibc 2.31). It installs Rust if it is missing.
set -eu
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
  . "$HOME/.cargo/env"
fi
# The version rust-toolchain.toml names (a no-op when cargo isn't rustup's).
if command -v rustup >/dev/null 2>&1; then rustup toolchain install; fi
# Which build this is, shown on the title screen in developer mode: the commit, and the CI run's
# number when CI passes it in (STOMPY_RUN).
STOMPY_BUILD="${STOMPY_BUILD:-$(git rev-parse --short HEAD 2>/dev/null || true)}"
export STOMPY_BUILD
# What's new: the last 40 commits that touched the game, newest first (full hash, date, subject),
# baked in for its WHAT'S NEW screen (crates/game/src/changes.rs). Needs the history: CI checks
# out all of it.
STOMPY_CHANGES="${STOMPY_CHANGES:-$(git log --no-merges -n 40 --format='%H %as %s' -- . ../.github/workflows/deck-rs.yml 2>/dev/null || true)}"
export STOMPY_CHANGES
cargo build --release --locked -p stompy
rm -rf dist && mkdir -p dist/pkg
cp target/release/stompy tools/stompy-launch.sh dist/pkg/
git rev-parse --short HEAD > dist/pkg/VERSION 2>/dev/null || echo unknown > dist/pkg/VERSION
# The launcher rides along: it swaps its own newest copy in from here (tools/stompy-launch.sh).
tar -czf dist/stompy-rs.tar.gz -C dist/pkg stompy VERSION stompy-launch.sh
(cd dist && sha256sum stompy-rs.tar.gz > stompy-rs.tar.gz.sha256)
echo "glibc needed: $(objdump -T target/release/stompy | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1)"
cat dist/stompy-rs.tar.gz.sha256
