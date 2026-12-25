#!/usr/bin/env bash
# Starts a built Mac app and fails unless it comes up: it still runs 25 seconds later, and its
# caption overlay has become a panel. macos.yml runs this on both variants of a test build, and the
# mac-disk-image action on the signed app, a release's before its disk image is attached.
#
#   bash scripts/check-mac-start.sh "<folder>/Live Translation.app"
#
# A runner has a logged-in desktop, so the app starts for real: the windows open, the webview
# loads, the tray icon is made. It is run straight from the executable so its log is kept; macOS
# applies the signature's sandbox all the same.
set -euo pipefail

app=$1
name=$(basename "$app")
exe="$app/Contents/MacOS/$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$app/Contents/Info.plist")"
log=$(mktemp)

RUST_LOG=live_translation_lib=debug,warn "$exe" > "$log" 2>&1 &
pid=$!
sleep 25
running=yes
kill "$pid" 2>/dev/null || running=no
wait "$pid" 2>/dev/null || true
echo "== $name log"
cat "$log"

if [ "$running" = no ]; then
  echo "::error::$name exited during startup."
  exit 1
fi
# The overlay becomes a non-activating panel so it stays over full-screen apps. When a tao update
# changes its window class, that step backs off with a warning and nothing else fails: 1.17.0 to
# 1.18.0 shipped that way.
if grep -q 'overlay stays a window' "$log"; then
  echo "::error::$name: the overlay did not become a panel and will vanish over full-screen apps (overlay.rs, make_panel)."
  exit 1
fi
