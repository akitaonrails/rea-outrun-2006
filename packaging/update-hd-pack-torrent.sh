#!/bin/sh
# Builds packaging/hd-pack.torrent: the swarm pin for the HD texture pack.
#
# Fetches the pinned release zip (the same URL and SHA-256 the launcher's
# Download button uses), unpacks it exactly the way the launcher does
# (including the .complete marker, which carries the zip's SHA-256 — so a
# pack that arrives from other players is recognized as installed with no
# zip ever downloaded), and torrents the tree. The .torrent is metadata
# only: names, sizes and piece hashes, never pack bytes.
#
# Run it only when the pack's pin moves to a new version: the infohash is
# the swarm's identity, and a rebuilt payload breaks it. Record the
# sharing decision (the pack has no licence) in AGENTS.md first — see
# docs/HD_TEXTURES.md.
#
#   sh packaging/update-hd-pack-torrent.sh
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd -P)
PIN=$ROOT/packaging/hd-pack.txt
OUT=$ROOT/packaging/hd-pack.torrent

# The open trackers the pin carries, from the one list every pin shares
# (packaging/swarm-trackers.txt). DHT alone finds peers, but the trackers
# make a small swarm meet faster. udp:// or http:// only: the engine is
# built without TLS.
TRACKERS=$(grep -v '^#' "$ROOT/packaging/swarm-trackers.txt" | grep -v '^$' | tr '\n' ' ')

line=$(grep -v '^#' "$PIN" | grep -v '^$' | head -n 1)
url=$(echo "$line" | awk '{print $1}')
sha=$(echo "$line" | awk '{print $2}')
name=$(basename "$url" | sed 's/\.[^.]*$//')
[ -n "$url" ] && [ -n "$sha" ] || { echo "$PIN does not hold a pin"; exit 1; }
for tool in curl unzip sha256sum; do
  command -v "$tool" >/dev/null || { echo "$tool is needed"; exit 1; }
done

WORK=$(mktemp -d "${TMPDIR:-/tmp}/or-hdpack-torrent.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

echo "fetching $url"
curl -fL -o "$WORK/pack.zip" "$url"
echo "$sha  $WORK/pack.zip" | sha256sum -c - || { echo "the zip's hash does not match the pin"; exit 1; }

# The tree exactly as the launcher installs it: the zip's contents in
# hd-pack/<name>, with the marker.
TREE=$WORK/$name
unzip -q "$WORK/pack.zip" -d "$TREE"
printf '%s' "$sha" > "$TREE/.complete"

# The seeder lives in the SDK's crate (a dependency, not a workspace
# member), so it is built and run from the workspace's target folder.
cargo build --locked -p rea-launcher-torrent --bin rea-seed
"$ROOT/target/debug/rea-seed" --create-torrent "$TREE" "$OUT" $TRACKERS
echo "committed $OUT — record the infohash in the release notes"
