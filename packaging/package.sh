#!/bin/sh
# Assembles the Windows package folder: OutRunLauncher.exe and the pinned
# third-party components in the folders it reads beside itself.
#
#   packaging/package.sh <output-folder>
#
# Build the launcher first (cargo build --release --target
# i686-pc-windows-gnu). Every download comes from packaging/<name>.txt and
# is checked by SHA-256; they are kept in $OR_CACHE (default
# ~/.cache/or-package). The community HD texture pack is not bundled: it
# is a separate download the launcher links to (docs/HD_TEXTURES.md).
#
# Needs curl, unzip, tar, cabextract and sha256sum.
set -eu
ROOT=$(dirname "$(dirname "$(readlink -f "$0")")")
CACHE=${OR_CACHE:-$HOME/.cache/or-package}
# Pins are packaging/<name>.txt (dxvk and vcredist with mirror
# fallbacks), fetched and checked by the SDK's pins.sh.
. "$ROOT/sdk/packaging/pins.sh"
PIN_FILE='' PIN_DIR=$ROOT/packaging PIN_CACHE=$CACHE
# fetch <name>: the pinned download's path (stops the script on failure).
fetch() { pin_fetch "$1" "$CACHE/files" || exit 1; }

[ $# -eq 1 ] || { echo "usage: $0 <output-folder>"; exit 2; }
OUT=$1
EXE=$ROOT/target/i686-pc-windows-gnu/release/OutRunLauncher.exe
[ -f "$EXE" ] || { echo "build the launcher first: $EXE is missing"; exit 1; }
for tool in curl unzip tar cabextract sha256sum; do
  command -v "$tool" >/dev/null || { echo "$tool is needed"; exit 1; }
done

rm -rf "$OUT"
mkdir -p "$OUT/tweaks" "$OUT/vc" "$OUT/linux" "$OUT/soundtrack"
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT

cp "$EXE" "$OUT/"
cp "$ROOT/README.md" "$ROOT/THIRD_PARTY.md" "$ROOT/LICENSE-MIT" "$ROOT/LICENSE-APACHE" "$OUT/"
# or-play and the shared play library it sources (rea-launcher-sdk).
cp "$ROOT/linux/or-play" "$ROOT/linux/README.md" "$ROOT/sdk/rea-play.sh" "$OUT/linux/"
chmod +x "$OUT/linux/or-play"

# OutRun2006Tweaks: the replacement EXE, dinput8.dll, its two INI files,
# and the licence and source notes of the build (docs/TWEAKS.md), plus our
# GPL-3.0 notice: the corresponding source and the bundled libraries'
# licences (packaging/tweaks/NOTICE.txt).
unzip -q -j -o "$(fetch tweaks)" dinput8.dll OR2006C2C.exe \
  OutRun2006Tweaks.ini OutRun2006Tweaks.lods.ini LICENSE.md SOURCE.txt -d "$OUT/tweaks"
cp "$ROOT/packaging/tweaks/NOTICE.txt" "$OUT/tweaks/NOTICE.txt"

# Virtual DirectInput wheel + FFB layer (rea-launcher-dinput, built by packaging/build-dlls.sh).
DLL_DIR=${REA_DLL_DIR:-$ROOT/target/i686-pc-windows-gnu/dll}
if [ -f "$DLL_DIR/rea_dinput.dll" ]; then
  cp "$DLL_DIR/rea_dinput.dll" "$OUT/tweaks/rea_dinput.dll"
elif [ "${REA_STANDIN_COMPONENTS:-}" = 1 ]; then
  printf 'stand-in\n' > "$OUT/tweaks/rea_dinput.dll"
else
  echo "build the wheel layer first: $DLL_DIR/rea_dinput.dll is missing (sh packaging/build-dlls.sh)" >&2
  exit 1
fi

# The soundtrack fix and the xdelta3 that applies it.
unzip -q -j -o "$(fetch soundtrack)" 14_Rush_a_Difficulty_1989.ogg.vcdiff \
  xdelta3-3.1.0-i686.exe -d "$OUT/soundtrack"
mv "$OUT/soundtrack/xdelta3-3.1.0-i686.exe" "$OUT/soundtrack/xdelta3.exe"

# DXVK's 32-bit d3d9.dll.
tar -xzf "$(fetch dxvk)" -C "$WORK" --wildcards '*/x32/d3d9.dll'
mv "$WORK"/*/x32/d3d9.dll "$OUT/linux/d3d9.dll"

# The VC++ runtime: the installer is a cab bundle; one inner cab (its name
# changes between versions) holds the DLLs as <name>_x86.
cabextract -q -d "$WORK/vc" "$(fetch vcredist)"
for cab in "$WORK"/vc/a*; do
  if cabextract -l "$cab" 2>/dev/null | grep -q 'vcruntime140.dll_x86'; then
    cabextract -q -d "$WORK/vcdll" -F 'msvcp140.dll_x86' -F 'vcruntime140.dll_x86' \
      -F 'vcomp140.dll_x86' "$cab"
    break
  fi
done
for dll in msvcp140 vcruntime140 vcomp140; do
  [ -f "$WORK/vcdll/$dll.dll_x86" ] || { echo "VC++ runtime: $dll.dll not found"; exit 1; }
  mv "$WORK/vcdll/$dll.dll_x86" "$OUT/vc/$dll.dll"
done

# The HD pack's swarm pin and the headless seeder, together or not at all
# (docs/HD_TEXTURES.md): the .torrent is committed metadata — piece
# hashes, no pack bytes — and rea-seed is the same engine without a
# window, for the machines that stay on. Until the owner records the
# sharing decision and runs packaging/update-hd-pack-torrent.sh, neither
# ships and the window keeps the single Download button.
if [ -f "$ROOT/packaging/hd-pack.torrent" ]; then
  cp "$ROOT/packaging/hd-pack.torrent" "$OUT/hd-pack.torrent"
  SEED=$ROOT/target/i686-pc-windows-gnu/release/rea-seed.exe
  if [ -f "$SEED" ]; then
    cp "$SEED" "$OUT/rea-seed.exe"
  elif [ "${REA_STANDIN_COMPONENTS:-}" = 1 ]; then
    printf 'stand-in\n' > "$OUT/rea-seed.exe"
  else
    echo "build the seeder first: cargo build --release --target i686-pc-windows-gnu -p rea-launcher-torrent --bin rea-seed" >&2
    exit 1
  fi
fi

echo "packaged $OUT"
