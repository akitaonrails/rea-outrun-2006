#!/bin/sh
# Tests or-play's winebus seeding and one-time upgrade of Map Controllers=0 -> 1 (#11).
set -eu
PLAY_DIR=$(dirname "$(dirname "$(readlink -f "$0")")")
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir -p "$T/bin" "$T/prefix"
LOG="$T/reg.log"
: > "$LOG"

cat > "$T/bin/wine" <<EOF
#!/bin/sh
printf 'wine %s\n' "\$*" >> "$LOG"
if [ "\$1" = reg ] && [ "\$2" = query ]; then
  case "\$5" in
    "Map Controllers") grep -qs '"Map Controllers"=' "$T/prefix/system.reg" ;;
    *) exit 1 ;;
  esac
elif [ "\$1" = reg ] && [ "\$2" = add ]; then
  printf '"%s"=dword:0000000%s\n' "\$5" "\$9" >> "$T/prefix/system.reg"
fi
EOF
cat > "$T/bin/wineserver" <<EOF
#!/bin/sh
printf 'wineserver %s\n' "\$*" >> "$LOG"
EOF
chmod +x "$T/bin/wine" "$T/bin/wineserver"
export PATH="$T/bin:$PATH" HOME="$T" OR_PREFIX="$T/prefix"

REA_FUNCTIONS_ONLY=1 REA_PLAY_HERE=$PLAY_DIR . "$PLAY_DIR/or-play"

# Simulate an existing pre-0.6.0 prefix where SDL_ONLY left Map Controllers=0.
printf '"Map Controllers"=dword:00000000\n' > "$T/prefix/system.reg"
or_seed_winebus

grep -qs 'wine reg add .* /v Map Controllers /t REG_DWORD /d 1 /f' "$LOG" || {
  echo "FAIL: Map Controllers=0 was not upgraded to 1"
  cat "$LOG"
  exit 1
}
[ -f "$T/prefix/.or-winebus-v2" ] || {
  echo "FAIL: .or-winebus-v2 marker was not written"
  exit 1
}

# Second run: marker exists, nothing runs again.
: > "$LOG"
or_seed_winebus
[ ! -s "$LOG" ] || {
  echo "FAIL: second or_seed_winebus was not a no-op"
  cat "$LOG"
  exit 1
}
echo "ok   or-play migrates Map Controllers=0 once and seeds winebus"
