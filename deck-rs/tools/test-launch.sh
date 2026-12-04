#!/bin/sh
# Tests the Deck's launcher (tools/stompy-launch.sh) against a local copy of a release, with a
# stand-in for the game: it installs a build, finds it up to date, falls back to the public
# address when the token fails, updates itself from a package that carries a launcher (and works
# with one that doesn't), plays what it has offline, refuses a download whose checksum is wrong,
# and never overwrites itself in a checkout of the repository. CI runs it; so can you, from
# deck-rs/ (needs python3 and curl).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'kill "$srv" 2>/dev/null || true; rm -rf "$work"' EXIT
fail() { echo "test-launch: FAIL: $*" >&2; exit 1; }
ok() { echo "test-launch: ok: $*"; }

# A release: a stand-in game that says which build it is, packed as the real one is.
mkdir -p "$work/pkg" "$work/pub/bad" "$work/home" "$work/conf" "$work/install"
# Installed as on the Deck (~/Games/stompy-rs), outside any checkout.
cp "$here/stompy-launch.sh" "$work/install/"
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

# Runs a launcher: $1 the release's address, $2 a token (or nothing), $3 which launcher (the
# installed one if none); the API is nowhere.
launch() {
  env -u STOMPY_GITHUB_TOKEN XDG_CONFIG_HOME="$work/conf" STOMPY_HOME="$work/home" \
    STOMPY_UPDATE_URL="$1" STOMPY_API_URL="http://127.0.0.1:1" \
    ${2:+STOMPY_GITHUB_TOKEN="$2"} sh "${3:-$work/install/stompy-launch.sh}" --window 2>&1
}
pub="http://127.0.0.1:$port"

# (The first package carries no launcher, as before 2026-12-04.)
out=$(launch "$pub" "")
echo "$out" | grep -q "updated to build-2" && echo "$out" | grep -q "GAME RAN build-2 --window" ||
  fail "a first start installs the build and runs it: $out"
ok "a first start installs the build and runs it"

out=$(launch "$pub" "")
echo "$out" | grep -q "updated" && fail "up to date, it downloads nothing: $out"
echo "$out" | grep -q "GAME RAN build-2" || fail "up to date, it runs the game: $out"
ok "up to date, it downloads nothing and runs the game"

# A new build carrying a newer launcher, and a token that doesn't work (the API can't be reached
# with it): it falls back, updates, and swaps the new launcher in.
publish() { # $1 the build; the launcher packed is this one, marked with the build
  echo "$1" > "$work/pkg/VERSION"
  { cat "$here/stompy-launch.sh"; echo "# launcher of $1"; } > "$work/pkg/stompy-launch.sh"
  tar -czf "$work/pub/stompy-rs.tar.gz" -C "$work/pkg" stompy VERSION stompy-launch.sh
  (cd "$work/pub" && sha256sum stompy-rs.tar.gz > stompy-rs.tar.gz.sha256)
}
publish build-3
out=$(launch "$pub" "an-expired-token")
echo "$out" | grep -q "trying the public address" && echo "$out" | grep -q "GAME RAN build-3" ||
  fail "a token that fails falls back to the public address: $out"
ok "a token that fails falls back to the public address and updates"
echo "$out" | grep -q "the launcher updated itself" &&
  grep -q "# launcher of build-3" "$work/install/stompy-launch.sh" ||
  fail "a package with a launcher updates the installed one: $out"
[ -x "$work/install/stompy-launch.sh" ] || fail "the new launcher can be run"
out=$(launch "$pub" "")
echo "$out" | grep -q "GAME RAN build-3" || fail "the new launcher runs the game: $out"
ok "it updates itself, and the new launcher runs the game"

out=$(launch "http://127.0.0.1:1" "an-expired-token")
echo "$out" | grep -q "no update" && echo "$out" | grep -q "GAME RAN build-3" ||
  fail "offline, it plays what it has: $out"
ok "offline, it plays what it has"

rm "$work/home/installed.sha256"
out=$(launch "$pub/bad" "")
echo "$out" | grep -q "GAME RAN build-3" && ! echo "$out" | grep -q "updated" ||
  fail "a wrong checksum is refused: $out"
ok "a wrong checksum is refused, and it plays what it has"

# In a checkout (tools/ next to Cargo.toml) the launcher updates the game but never itself.
publish build-4
launch "$pub" "" "$here/stompy-launch.sh" >/dev/null
grep -q "# launcher of" "$here/stompy-launch.sh" && fail "the repository's launcher was overwritten"
ok "in a checkout of the repository, it never overwrites itself"
