#!/bin/sh
# Stompy's launcher for the Steam Deck: add this file to Steam as a non-Steam game.
# Each start it asks GitHub whether a newer build exists, downloads it if so, checks it,
# and runs the game. Offline, or if anything fails, it runs the copy it already has.
# Nothing here needs Desktop mode after the first install (docs/deck-setup.md).
#
# The repository is public, so with no token the build is fetched from the release's public
# download address. With a read-only GitHub token kept on the Deck in
# ~/.config/stompy-rs/github-token (or STOMPY_GITHUB_TOKEN; from when the repository was private)
# it's fetched through the GitHub API instead, which also works if the repository is private.
# With a token it tries only that way: an expired one stops updates (docs/deck-setup.md).
REPO="the-troy-ellis/stompy"
TAG="deck-rs-latest"
URL="${STOMPY_UPDATE_URL:-https://github.com/$REPO/releases/download/$TAG}"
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

update() {
  if [ -n "$TOKEN" ]; then
    RELEASE=$(curl -fsSL --max-time 5 -H "Authorization: Bearer $TOKEN" \
      -H "Accept: application/vnd.github+json" \
      "https://api.github.com/repos/$REPO/releases/tags/$TAG" 2>/dev/null) ||
      { log "no update check (offline, or the token is wrong or expired)"; return; }
  fi
  # The published checksum is the version: a different one means a new build.
  want=$(fetch "$PKG.sha256" "" 5 2>/dev/null | cut -d' ' -f1)
  case "$want" in
    [0-9a-f]*) ;;
    *)
      if [ -z "$TOKEN" ]; then
        log "no update check (offline? or the repository has gone private and there's no token in $CONF/github-token)"
      else
        log "no update check (offline?)"
      fi
      return ;;
  esac
  [ "$want" = "$(cat "$DIR/installed.sha256" 2>/dev/null)" ] && [ -x "$DIR/stompy" ] && return
  tmp=$(mktemp -d) || return
  if fetch "$PKG" "$tmp/$PKG" 120 &&
     [ "$(sha256sum "$tmp/$PKG" | cut -d' ' -f1)" = "$want" ] &&
     tar -xzf "$tmp/$PKG" -C "$tmp" stompy VERSION && [ -x "$tmp/stompy" ]; then
    # Swap the new binary in whole, so a half-written file is never run.
    mv "$tmp/stompy" "$DIR/stompy.new" && mv -f "$DIR/stompy.new" "$DIR/stompy" &&
      cp "$tmp/VERSION" "$DIR/VERSION" && echo "$want" > "$DIR/installed.sha256" &&
      log "updated to $(cat "$DIR/VERSION")"
  else
    log "update failed; keeping the installed build"
  fi
  rm -rf "$tmp"
}

[ -n "${STOMPY_NO_UPDATE:-}" ] || update
if [ ! -x "$DIR/stompy" ]; then
  log "no build installed yet, and none could be downloaded"
  exit 1
fi
exec "$DIR/stompy" "$@"
