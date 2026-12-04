#!/bin/sh
# Tests the Deck's launcher (tools/stompy-launch.sh) against a local copy of a release, with a
# stand-in for the game: it installs a build, finds it up to date, falls back to the public
# address when the token fails, plays what it has offline, and refuses a download whose
# checksum is wrong. CI runs it; so can you, from deck-rs/ (needs python3 and curl).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'kill "$srv" 2>/dev/null || true; rm -rf "$work"' EXIT
fail() { echo "test-launch: FAIL: $*" >&2; exit 1; }
ok() { echo "test-launch: ok: $*"; }

# A release: a stand-in game that says which build it is, packed as the real one is.
mkdir -p "$work/pkg" "$work/pub/bad" "$work/home" "$work/conf"
printf '#!/bin/sh\necho "GAME RAN $(cat "$(dirname "$0")/VERSION") $*"\n' > "$work/pkg/stompy"
chmod +x "$work/pkg/stompy"
echo "build-2" > "$work/pkg/VERSION"
tar -czf "$work/pub/stompy-rs.tar.gz" -C "$work/pkg" stompy VERSION
(cd "$work/pub" && sha256sum stompy-rs.tar.gz > stompy-rs.tar.gz.sha256)
cp "$work/pub/stompy-rs.tar.gz" "$work/pub/bad/"
echo "$(printf '0%.0s' $(seq 64))  stompy-rs.tar.gz" > "$work/pub/bad/stompy-rs.tar.gz.sha256"

port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
python3 -m http.server "$port" --bind 127.0.0.1 --directory "$work/pub" >/dev/null 2>&1 &
srv=$!
i=0
until curl -fs "http://127.0.0.1:$port/stompy-rs.tar.gz.sha256" >/dev/null; do
  i=$((i + 1)); [ "$i" -lt 50 ] || fail "the local release never came up"; sleep 0.1
done

# Runs the launcher: $1 the release's address, $2 a token (or nothing); the API is nowhere.
launch() {
  env -u STOMPY_GITHUB_TOKEN XDG_CONFIG_HOME="$work/conf" STOMPY_HOME="$work/home" \
    STOMPY_UPDATE_URL="$1" STOMPY_API_URL="http://127.0.0.1:1" \
    ${2:+STOMPY_GITHUB_TOKEN="$2"} sh "$here/stompy-launch.sh" --window 2>&1
}
pub="http://127.0.0.1:$port"

out=$(launch "$pub" "")
echo "$out" | grep -q "updated to build-2" && echo "$out" | grep -q "GAME RAN build-2 --window" ||
  fail "a first start installs the build and runs it: $out"
ok "a first start installs the build and runs it"

out=$(launch "$pub" "")
echo "$out" | grep -q "updated" && fail "up to date, it downloads nothing: $out"
echo "$out" | grep -q "GAME RAN build-2" || fail "up to date, it runs the game: $out"
ok "up to date, it downloads nothing and runs the game"

# A new build, and a token that doesn't work (the API can't be reached with it): it falls back.
echo "build-3" > "$work/pkg/VERSION"
tar -czf "$work/pub/stompy-rs.tar.gz" -C "$work/pkg" stompy VERSION
(cd "$work/pub" && sha256sum stompy-rs.tar.gz > stompy-rs.tar.gz.sha256)
out=$(launch "$pub" "an-expired-token")
echo "$out" | grep -q "trying the public address" && echo "$out" | grep -q "GAME RAN build-3" ||
  fail "a token that fails falls back to the public address: $out"
ok "a token that fails falls back to the public address and updates"

out=$(launch "http://127.0.0.1:1" "an-expired-token")
echo "$out" | grep -q "no update" && echo "$out" | grep -q "GAME RAN build-3" ||
  fail "offline, it plays what it has: $out"
ok "offline, it plays what it has"

rm "$work/home/installed.sha256"
out=$(launch "$pub/bad" "")
echo "$out" | grep -q "GAME RAN build-3" && ! echo "$out" | grep -q "updated" ||
  fail "a wrong checksum is refused: $out"
ok "a wrong checksum is refused, and it plays what it has"
