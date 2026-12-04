#!/bin/sh
# Stompy's launcher for the Steam Deck: add this file to Steam as a non-Steam game.
# Each start it asks GitHub whether a newer build exists, downloads it if so, checks it,
# and runs the game. A new build brings the launcher's own newest copy, which it swaps in. Offline, or if anything fails, it runs the copy it already has.
# Nothing here needs Desktop mode after the first install (docs/deck-setup.md).
#
# The repository is public, so with no token the build is fetched from the release's public
# download address. With a read-only GitHub token kept on the Deck in
# ~/.config/stompy-rs/github-token (or STOMPY_GITHUB_TOKEN; from when the repository was private)
# it's fetched through the GitHub API instead, which also works if the repository is private.
# If that fails (the token expired, or is wrong), it tries the public address too.
REPO="the-troy-ellis/stompy"
TAG="deck-rs-latest"
URL="${STOMPY_UPDATE_URL:-https://github.com/$REPO/releases/download/$TAG}"
API="${STOMPY_API_URL:-https://api.github.com}"  # (tools/test-launch.sh points both at a local copy)
DIR="${STOMPY_HOME:-${XDG_DATA_HOME:-$HOME/.local/share}/stompy-rs}"
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/stompy-rs"
PKG="stompy-rs.tar.gz"
mkdir -p "$DIR"
log() { echo "stompy-launch: $*" >&2; }

TOKEN="${STOMPY_GITHUB_TOKEN:-$(cat "$CONF/github-token" 2>/dev/null)}"
TOKEN=$(printf '%s' "$TOKEN" | tr -d ' \r\n')

# The API address of a release file by its name, from the release's description.
asset() {
  printf '%s' "$RELEASE" | tr -d ' \r\n' | tr ',{' '\n\n' |
    awk -v want="\"name\":\"$1\"" '
      /^"url":"https:\/\/api\.github\.com\/.*\/releases\/assets\// { url = $0 }
      $0 == want { sub(/^"url":"/, "", url); sub(/"$/, "", url); print url; exit }'
}
# Fetches a release file ($1) to stdout (or to a file, $2), with the token if there is one.
fetch() {
  t=$3
  if [ -n "$TOKEN" ]; then
    a=$(asset "$1")
    [ -n "$a" ] || return 1
    curl -fsSL --max-time "$t" -H "Authorization: Bearer $TOKEN" \
      -H "Accept: application/octet-stream" "$a" ${2:+-o "$2"}
  else
    curl -fsSL --max-time "$t" "$URL/$1" ${2:+-o "$2"}
  fi
}

# The launcher itself, from a package that carries one (from 2026-12-04 on; $1 the folder it was
# unpacked to): checked for syntax and swapped in whole, so the copy running now reads on from the
# old file undisturbed and the next start runs the new one. Not in a checkout of the repository
# (tools/ next to Cargo.toml): there git owns it.
self_update() {
  new="$1/stompy-launch.sh"
  [ -f "$new" ] || return 0
  me=$(readlink -f "$0" 2>/dev/null) || return 0
  [ -f "$(dirname "$me")/../Cargo.toml" ] && return 0
  [ -w "$(dirname "$me")" ] || return 0
  [ "$(sha256sum < "$new")" = "$(sha256sum < "$me")" ] && return 0
  sh -n "$new" 2>/dev/null || { log "the new launcher doesn't parse; keeping this one"; return 0; }
  cp "$new" "$me.new" && chmod +x "$me.new" && mv -f "$me.new" "$me" &&
    log "the launcher updated itself"
}

# One try at updating, the way TOKEN says (with it through the API, or without at the public
# address): 0 if it's up to date now (or was), 1 if it couldn't check or the download failed.
try_update() {
  if [ -n "$TOKEN" ]; then
    RELEASE=$(curl -fsSL --max-time 5 -H "Authorization: Bearer $TOKEN" \
      -H "Accept: application/vnd.github+json" \
      "$API/repos/$REPO/releases/tags/$TAG" 2>/dev/null) || return 1
  fi
  # The published checksum is the version: a different one means a new build.
  want=$(fetch "$PKG.sha256" "" 5 2>/dev/null | cut -d' ' -f1)
  case "$want" in
    [0-9a-f]*) ;;
    *) return 1 ;;
  esac
  [ "$want" = "$(cat "$DIR/installed.sha256" 2>/dev/null)" ] && [ -x "$DIR/stompy" ] && return 0
  tmp=$(mktemp -d) || return 1
  ok=1
  if fetch "$PKG" "$tmp/$PKG" 120 &&
     [ "$(sha256sum "$tmp/$PKG" | cut -d' ' -f1)" = "$want" ] &&
     tar -xzf "$tmp/$PKG" -C "$tmp" stompy VERSION && [ -x "$tmp/stompy" ]; then
    # Swap the new binary in whole, so a half-written file is never run.
    mv "$tmp/stompy" "$DIR/stompy.new" && mv -f "$DIR/stompy.new" "$DIR/stompy" &&
      cp "$tmp/VERSION" "$DIR/VERSION" && echo "$want" > "$DIR/installed.sha256" &&
      log "updated to $(cat "$DIR/VERSION")" && ok=0
    tar -xzf "$tmp/$PKG" -C "$tmp" stompy-launch.sh 2>/dev/null && self_update "$tmp"
  fi
  rm -rf "$tmp"
  return $ok
}

# With a token, through the API first; if that fails for any reason (it expired, it's wrong, the
# API is down), the public address, so an old token never stops the updates while the repository
# is public.
update() {
  if [ -n "$TOKEN" ]; then
    try_update && return
    log "the token didn't work (expired or wrong?); trying the public address"
    TOKEN=""
  fi
  try_update && return
  log "no update (offline? or the repository has gone private and there's no working token in $CONF/github-token); playing the installed build"
}

[ -n "${STOMPY_NO_UPDATE:-}" ] || update
if [ ! -x "$DIR/stompy" ]; then
  log "no build installed yet, and none could be downloaded"
  exit 1
fi
exec "$DIR/stompy" "$@"
