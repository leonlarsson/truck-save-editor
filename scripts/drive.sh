#!/usr/bin/env bash
# Drives the dev build through a list of steps and saves the pictures it asks for: the quick way to
# look at the app (for checks while developing, and scripts/screenshots.sh).
#
# With Xvfb installed (sudo apt install xvfb), the app runs on a screen of its own that nobody
# sees: nothing opens on the desktop, and the pointer is never touched. Without it, the app opens
# under WSLg, on a screen that isn't the main one when there is one.
#
#   scripts/drive.sh <slot folder> <steps file> <out folder> [ENV=VALUE ...]
#
# <slot folder> is a copy of a save (fixtures/…, never a live save). The steps (one per line; see
# crates/app/src/dev_script.rs) run once the game's data and map have loaded:
#
#   page gallery | theme dark | run Visit every city | pick 3 | close | wait 1500 | shot gallery-dark
#
# `shot <name>` saves the app's window (less its frame) as <out folder>/<name>.png; a name can
# hold folders. Extra ENV=VALUE pairs go to the app (TSE_THEME=dark, TSE_FIND_CITY=hamburg …).
# A run of a few pictures takes seconds; the app quits when the steps are done.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
slot="${1:?usage: scripts/drive.sh <slot folder> <steps file> <out folder> [ENV=VALUE ...]}"
steps="${2:?usage: scripts/drive.sh <slot folder> <steps file> <out folder> [ENV=VALUE ...]}"
out="${3:?usage: scripts/drive.sh <slot folder> <steps file> <out folder> [ENV=VALUE ...]}"
shift 3
slot="$(cd "$slot" && pwd)"
steps="$(cd "$(dirname "$steps")" && pwd)/$(basename "$steps")"
mkdir -p "$out"

talk="$(mktemp -d)"
xvfb=""
cleanup() {
    pkill -x truck-save-edit 2>/dev/null || true
    if [ -n "$xvfb" ]; then kill "$xvfb" 2>/dev/null || true; fi
    rm -rf "$talk"
}
trap cleanup EXIT

(cd "$repo" && cargo build -q -p app)
pkill -x truck-save-edit 2>/dev/null || true

# Every picture is the app's content at 1238 × 758, whichever way it's shown, unless
# DRIVE_WINDOW names another size (DRIVE_WINDOW=1238x1400: a long page down to its foot).
window="${DRIVE_WINDOW:-1238x758}"
screen="$(( ${window%x*} + 62 ))x$(( ${window#*x} + 62 ))"
if command -v Xvfb >/dev/null; then
    # A screen of its own, a little bigger than the window, kept as a file (`-fbdir`) to take
    # pictures from, on the first display number nothing uses (WSLg has :0; Xvfb's own -displayfd
    # stops there).
    number=90
    while [ -e "/tmp/.X$number-lock" ] || [ -e "/tmp/.X11-unix/X$number" ]; do
        number=$((number + 1))
    done
    display=":$number"
    # Two screens: the pointer starts on the first, a tiny one, so nothing in the app shows as
    # hovered; the app opens on the second (`$display.1`). No pointer is drawn either way.
    Xvfb "$display" -screen 0 64x64x24 -screen 1 ${screen}x24 -nocursor -fbdir "$talk" \
        -nolisten tcp >"$talk/xvfb.txt" 2>&1 &
    xvfb=$!
    for _ in $(seq 50); do [ -s "$talk/Xvfb_screen1" ] && break; sleep 0.1; done
    if [ ! -s "$talk/Xvfb_screen1" ] || ! kill -0 "$xvfb" 2>/dev/null; then
        echo "Xvfb didn't start. Its output:" >&2
        cat "$talk/xvfb.txt" >&2
        exit 1
    fi
    # With no window manager the window has no frame: a picture is the window, found on the screen.
    (cd "$repo" && env -u WAYLAND_DISPLAY DISPLAY="$display.1" TSE_SLOT="$slot" TSE_WINDOW="$window" \
        TSE_SCRIPT="$steps" TSE_SHOT_DIR="$talk" "$@" ./target/debug/truck-save-editor \
        >"$talk/log.txt" 2>&1 &)
    take() { python3 -I "$repo/scripts/xwd-to-png.py" "$talk/Xvfb_screen1" "$1" window; }
else
    echo "Xvfb isn't installed, so the app opens under WSLg (sudo apt install xvfb keeps it off the desktop)." >&2
    xvfb=""
    (cd "$repo" && env TSE_SLOT="$slot" TSE_WINDOW=1280x800 TSE_SCRIPT="$steps" TSE_SHOT_DIR="$talk" \
        "$@" ./target/debug/truck-save-editor >"$talk/log.txt" 2>&1 &)
    # Off the main screen as soon as the window is there, where someone may be working (in the
    # background: the steps don't wait for it).
    ("$repo/scripts/look.sh" aside >/dev/null 2>&1 || true) &
    parked=""
    take() {
        # The pointer off the window first, so nothing shows as hovered.
        if [ -z "$parked" ]; then
            "$repo/scripts/look.sh" park >/dev/null && parked=1
            sleep 0.3
        fi
        # The app sits in a 21-pixel frame in its 1280×800 window: a picture is the window less that.
        "$repo/scripts/look.sh" shot "$1" 21 21 1238 758 >/dev/null
    }
fi

started=$(date +%s)
while [ ! -f "$talk/done" ]; do
    if [ -f "$talk/request" ]; then
        name="$(cat "$talk/request")"
        mkdir -p "$(dirname "$out/$name")"
        take "$out/$name.png"
        echo "$out/$name.png"
        rm -f "$talk/request"
    fi
    if [ $(($(date +%s) - started)) -gt 180 ]; then
        echo "The app didn't finish its steps in three minutes. Its output:" >&2
        cat "$talk/log.txt" >&2
        exit 1
    fi
    sleep 0.1
done
# Lines the app skipped or couldn't carry out.
grep "TSE_SCRIPT" "$talk/log.txt" >&2 || true
echo "Done in $(($(date +%s) - started)) s."
