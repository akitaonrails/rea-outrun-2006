#!/bin/sh
# The GPL-3.0 notice shipped as tweaks/NOTICE.txt must describe the
# OutRun2006Tweaks build packaging/tweaks.txt pins (docs/TWEAKS.md,
# "Before merging an update"): sh packaging/tests/tweaks-notice.sh
set -u
ROOT=$(dirname "$(dirname "$(dirname "$(readlink -f "$0")")")")
NOTICE=$ROOT/packaging/tweaks/NOTICE.txt
fails=0
check() { # name, then a command that must succeed
  name=$1; shift
  if "$@" > /dev/null 2>&1; then echo "ok   $name"; else echo "FAIL $name"; fails=$((fails + 1)); fi
}
short=$(sed -n 's/^# Commit \([0-9a-f]\{8\}\) .*/\1/p' "$ROOT/packaging/tweaks.txt")
check "tweaks.txt names a commit" test -n "$short"
check "the pin is the tweaks-$short release" \
  grep -q "/releases/download/tweaks-$short/OutRun2006Tweaks-$short.zip " "$ROOT/packaging/tweaks.txt"
check "NOTICE.txt exists" test -s "$NOTICE"
check "NOTICE.txt names the pinned commit" \
  grep -Eq "github.com/emoose/OutRun2006Tweaks/commit/$short[0-9a-f]{32}\$" "$NOTICE"
check "NOTICE.txt points at the kept source archive" \
  grep -q "releases/download/tweaks-$short/OutRun2006Tweaks-$short-source.tar.gz" "$NOTICE"
no_crlf() { ! grep -q "$(printf '\r')" "$NOTICE"; }
check "NOTICE.txt carries no Windows line endings" no_crlf
check "package.sh ships it" grep -q 'packaging/tweaks/NOTICE.txt" "$OUT/tweaks/NOTICE.txt"' "$ROOT/packaging/package.sh"
check "the package allowlist has it" grep -qx 'tweaks/NOTICE.txt' "$ROOT/packaging/package.allow"
[ "$fails" = 0 ] && echo "all passed" || { echo "$fails failed"; exit 1; }
