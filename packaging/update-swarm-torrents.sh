#!/bin/sh
# Builds the swarm pins for everything the launcher can share: the game
# (packaging/game.torrent) and the OutRun2006Tweaks files it plays with
# (packaging/tweaks.torrent). The HD pack has its own script
# (packaging/update-hd-pack-torrent.sh) because it must unpack the pinned
# zip first.
#
# The owner decision of 2026-12-22 (AGENTS.md, "Owner decisions") makes
# these shareable player-to-player. A .torrent is metadata only — names,
# sizes and piece hashes, never game bytes — so committing it ships no
# game data; the bytes travel between players at run time, and only from
# a copy the launcher already identifies as a known edition.
#
# Usage:
#   sh packaging/update-swarm-torrents.sh GAME_DIR [TWEAKS_ZIP]
#
# GAME_DIR is the player's own installed game folder, read-only (nothing
# is written there): build the pin from the exact edition you play, and
# note its due-version in the release notes. TWEAKS_ZIP defaults to the
# release `packaging/tweaks.txt` pins; it is unpacked in a temp folder
# with the launcher's `packaging/tweaks/NOTICE.txt` beside its files, so
# the torrent describes exactly the `tweaks/` folder a package holds.
#
# Both scripts write the tracker list from packaging/swarm-trackers.txt.
# Rebuild only for a new payload version: the infohash is the swarm's
# identity, and a rebuilt payload breaks it.
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd -P)
[ $# -ge 1 ] || { echo "usage: $0 GAME_DIR [TWEAKS_ZIP]" >&2; exit 2; }
GAME=$1
for tool in unzip sha256sum; do
  command -v "$tool" >/dev/null || { echo "$tool is needed"; exit 1; }
done
TRACKERS=$(grep -v '^#' "$ROOT/packaging/swarm-trackers.txt" | grep -v '^$' | tr '\n' ' ')

[ -d "$GAME" ] || { echo "$GAME is not a folder" >&2; exit 2; }
[ -f "$GAME/OR2006C2C.exe" ] || { echo "$GAME has no OR2006C2C.exe" >&2; exit 2; }

WORK=$(mktemp -d "${TMPDIR:-/tmp}/or-swarm-torrents.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

# The engine, built from the SDK dependency (`cargo run -p` cannot reach a
# package that is only a dependency).
cargo build --locked -p rea-launcher-torrent --bin rea-seed
SEED=$ROOT/target/debug/rea-seed

echo "game: $(sha256sum "$GAME/OR2006C2C.exe" | cut -d' ' -f1) in $GAME"
"$SEED" --create-torrent "$GAME" "$ROOT/packaging/game.torrent" $TRACKERS

if [ $# -ge 2 ]; then
  TWEAKS=$2
else
  TWEAKS=$WORK/tweaks.zip
  url=$(grep -v '^#' "$ROOT/packaging/tweaks.txt" | grep -v '^$' | head -n 1 | awk '{print $1}')
  sha=$(grep -v '^#' "$ROOT/packaging/tweaks.txt" | grep -v '^$' | head -n 1 | awk '{print $2}')
  echo "fetching $url"
  curl -fL -o "$TWEAKS" "$url"
  echo "$sha  $TWEAKS" | sha256sum -c - || { echo "the tweaks zip's hash does not match the pin"; exit 1; }
fi

# The tweaks payload is the package's own `tweaks/` folder: the release
# files plus our GPL notice.
mkdir -p "$WORK/tweaks"
unzip -q -o "$TWEAKS" -d "$WORK/tweaks"
cp "$ROOT/packaging/tweaks/NOTICE.txt" "$WORK/tweaks/"
"$SEED" --create-torrent "$WORK/tweaks" "$ROOT/packaging/tweaks.torrent" $TRACKERS
echo "record both infohashes in the release notes"
