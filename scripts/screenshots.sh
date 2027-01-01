#!/usr/bin/env bash
# Takes the README's screenshots (light and dark) and a release's pictures (dark) of a made-up demo
# profile, so they show nothing of the player's own. Runs the dev build under WSLg.
#
#   scripts/screenshots.sh [release version]
#   scripts/screenshots.sh <slot folder> [release version] [ATS slot folder]
#
# The first form is the usual one: it uses the save copies every picture so far came from
# (fixtures/ets2/coach2 and fixtures/ats/2), so a retake shows the same career as before.
#
# <slot folder> is a copy of a save under fixtures/ (never a live save): one with a coach career
# and a map's worth of driving shows the most. scripts/demo-profile.py turns it into a profile
# "Leon" with invented money, experience, plates and names, in a temporary folder. The README's
# pictures go to docs/screenshots/<page>-<theme>.png; with a version, that release's go to
# docs/release-notes/<version>/. Look at every picture before committing it.
#
# With an ATS slot copy too, the release gets ATS pictures (Overview, Jobs), from a demo ATS
# profile made the same way. The start screen's pictures list only the demo profiles (each with an
# autosave too), as on a PC with just them: both games' with an ATS copy, else ETS2's.
#
# One launch per game: the app drives itself through steps (scripts/drive.sh, crates/app/src/dev_script.rs):
# pages, themes, palette commands, and a picture where asked.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
# The save copies the pictures are made from, when none are named: the ones every picture so far
# came from. Another copy (an older save, one with little driven) gives emptier pictures: no money
# on the start screen, deliveries from years ago, a map with few roads driven.
default_slot="$repo/fixtures/ets2/coach2"
default_ats_slot="$repo/fixtures/ats/2"
if [ $# -eq 0 ] || [ ! -d "$1" ]; then
    # No folder first: `scripts/screenshots.sh [release version]`, from the usual copies.
    source_slot="$default_slot"
    version="${1:-}"
    ats_slot="$default_ats_slot"
else
    source_slot="$1"
    version="${2:-}"
    ats_slot="${3:-}"
fi
for dir in "$source_slot" ${ats_slot:+"$ats_slot"}; do
    if [ ! -f "$dir/game.sii" ]; then
        echo "No save in $dir" >&2
        exit 1
    fi
done
if [ -z "$ats_slot" ]; then
    echo "No ATS copy named: the start screen's pictures will show ATS as not found." >&2
fi

# The editor's own settings say English while the pictures are taken, and go back afterwards.
settings="$HOME/.config/Truck Save Editor/settings.txt"
work="$(mktemp -d)"
# The demo profiles, in folders named as the games name theirs: the start screen shows the
# folder's path, and an added folder's game is told by its name. Made for the run, removed after.
ets2_profiles="/tmp/Euro Truck Simulator 2/profiles"
ats_profiles="/tmp/American Truck Simulator/profiles"
for dir in "$ets2_profiles" "$ats_profiles"; do
    if [ -e "$(dirname "$dir")" ]; then
        echo "$(dirname "$dir") is in the way: move it first" >&2
        exit 1
    fi
done
cleanup() {
    rm -rf "$(dirname "$ets2_profiles")" "$(dirname "$ats_profiles")"
    if [ -f "$work/settings.txt" ]; then cp "$work/settings.txt" "$settings"; fi
    rm -rf "$work"
}
trap cleanup EXIT
if [ -f "$settings" ]; then
    cp "$settings" "$work/settings.txt"
    sed -i 's/^language = .*/language = en/' "$settings"
fi

# The demo profile.
(cd "$repo" && cargo build -q -p sii --example decode && cargo build -q -p app)
"$repo/target/debug/examples/decode" "$source_slot/game.sii" "$work/game.txt" >/dev/null
"$repo/target/debug/examples/decode" "$source_slot/info.sii" "$work/info.txt" >/dev/null
# ATS's demo first, in a folder named after the game (that's how the start screen tells an added
# folder's game), so ETS2's, made after it, is the newest and the one the start screen picks.
ats=""
if [ -n "$ats_slot" ]; then
    mkdir -p "$work/ats"
    "$repo/target/debug/examples/decode" "$ats_slot/game.sii" "$work/ats/game.txt" >/dev/null
    "$repo/target/debug/examples/decode" "$ats_slot/info.sii" "$work/ats/info.txt" >/dev/null
    ats="$(python3 -I "$repo/scripts/demo-profile.py" "$work/ats/game.txt" "$work/ats/info.txt" \
        "$ats_profiles" ats)"
fi
slot="$(python3 -I "$repo/scripts/demo-profile.py" "$work/game.txt" "$work/info.txt" "$ets2_profiles")"
# An autosave beside each demo save (the same save, without a name), for the start screen.
for demo in "$slot" ${ats:+"$ats"}; do
    cp -r "$demo" "$(dirname "$demo")/autosave"
    sed -i 's/^ name: .*/ name: ""/' "$(dirname "$demo")/autosave/info.sii"
done
touch "$slot/game.sii" "$slot/info.sii"

# Three of Wrapped's slides, as the app exports them: drawn by the crate's example from the same
# demo profile (they're pictures already, so no window is needed). It reads the game's map from
# the game's folder ($ETS2_INSTALL, else the usual place here); without it, they're left as they are.
install="${ETS2_INSTALL:-/mnt/d/SteamLibrary/steamapps/common/Euro Truck Simulator 2}"
if [ -d "$install" ]; then
    (cd "$repo" && cargo build -q --release -p wrapped --example wrapped)
    "$repo/target/release/examples/wrapped" "$slot/game.sii" "$install" "$work/slides" \
        --name "My career" --credit "Truck Save Editor · tse.leonlarsson.com" --width 540 >/dev/null
    cp "$work/slides/02.png" "$repo/docs/screenshots/wrapped-slide-distance.png"
    cp "$work/slides/08.png" "$repo/docs/screenshots/wrapped-slide-fines.png"
    cp "$work/slides/12.png" "$repo/docs/screenshots/wrapped-slide-card.png"
else
    echo "No game folder at $install: Wrapped's slides aren't retaken." >&2
fi

# What the app does. A picture's name is its path under docs/, without .png.
pages="overview statistics wrapped coach-career fleet world-map gallery"
{
    for theme in light dark; do
        echo "theme $theme"
        for page in $pages; do
            echo "page $page"
            # World map draws its tiles in the background.
            if [ "$page" = world-map ]; then echo "wait 2500"; fi
            # Statistics loads its cargo icons as rows show.
            if [ "$page" = statistics ]; then echo "wait 1500"; fi
            # Wrapped works out its trips and draws its cover in the background.
            if [ "$page" = wrapped ]; then echo "wait 4000"; fi
            echo "shot screenshots/$page-$theme"
        done
        # A truck in 3D with its parts: the Parts window of its Volvo FH4.
        echo "page fleet"
        echo "open parts volvo.fh16_2012"
        echo "wait 5000"
        echo "shot screenshots/parts-$theme"
        echo "close"
    done
    if [ -n "$version" ]; then
        notes="release-notes/$version"
        for vehicle in truck trailer; do
            echo "page fleet"
            echo "open 3d $vehicle"
            echo "wait 4000"
            echo "shot $notes/3d-$vehicle"
            echo "close"
        done
        for page in coach-career gallery; do
            echo "page $page"
            echo "shot $notes/$page"
        done
        echo "page world-map"
        echo "wait 1500"
        echo "shot $notes/world-map"
        # Several cities picked, with the bar of what can be done to them (five reach cities with
        # a truck dealer, so the bar shows every action).
        echo "page cities"
        echo "pick 5"
        echo "shot $notes/cities-picked"
        echo "page overview"
        echo "shot $notes/overview"
        echo "page fleet"
        echo "run Saved colours"
        echo "shot $notes/saved-colours"
        echo "close"
        # Make a job reads the game's companies when it first opens: thousands of small files,
        # several seconds from a Windows drive in WSL.
        echo "page jobs"
        echo "run Make a job"
        echo "wait 10000"
        echo "shot $notes/make-a-job"
        echo "close"
        # Roads you can't drive: World map close in on a busy city, left out (the default) and
        # shown faintly, joined into one picture afterwards (scripts/split-picture.py).
        echo "find istanbul"
        echo "zoom in 5"
        echo "wait 3000"
        echo "shot $notes/undrivable-hidden"
        echo "undrivable shown"
        echo "wait 3000"
        echo "shot $notes/undrivable-shown"
        echo "undrivable hidden"
        # Adding drivers: the panel to pick one, and a garage's panel with its Add and Fill.
        echo "page drivers"
        echo "run Add a driver…"
        echo "wait 500"
        echo "shot $notes/add-driver"
        echo "close"
        echo "page garages"
        echo "open garage"
        echo "wait 800"
        echo "shot $notes/garage"
        echo "close"
    fi
    # The themes: the README's one picture (Fleet in Old Steam), and with a version, a page in
    # each of a few built-in themes. Shown for the picture only: nothing is kept.
    echo "theme old-steam"
    echo "page fleet"
    echo "wait 500"
    echo "shot screenshots/themes"
    if [ -n "$version" ]; then
        echo "shot $notes/theme-old-steam"
        echo "theme night-cab"
        echo "page overview"
        echo "wait 500"
        echo "shot $notes/theme-night-cab"
        echo "theme xp"
        echo "page overview"
        echo "wait 500"
        echo "shot $notes/theme-xp"
        echo "theme retro-light"
        echo "page statistics"
        echo "wait 1500"
        echo "shot $notes/theme-retro-light"
    fi
    echo "theme dark"
    # The save dialog last, with a few changes to show (nothing is written: it's only opened).
    echo "page overview"
    echo "run Visit every city"
    echo "run Visit every viewpoint"
    echo "run Max all drivers"
    echo "run Save…"
    echo "shot screenshots/save-dark"
    echo "close"
    echo "theme light"
    echo "run Save…"
    echo "shot screenshots/save-light"
    echo "close"
} >"$work/script.txt"
# The app drives itself through the steps; drive.sh saves each picture under docs/.
"$repo/scripts/drive.sh" "$slot" "$work/script.txt" "$repo/docs" \
    TSE_PAGE=overview TSE_THEME=light TSE_FIND_CITY=hamburg TSE_WRAPPED_PAUSED=1

# The two pictures of the roads you can't drive, as one: the map's area, left out on the left and
# shown on the right, the line a little right of the middle so the city's name isn't cut.
if [ -n "$version" ] && [ -f "$repo/docs/release-notes/$version/undrivable-hidden.png" ]; then
    notes_dir="$repo/docs/release-notes/$version"
    python3 -I "$repo/scripts/split-picture.py" "$notes_dir/undrivable-hidden.png" \
        "$notes_dir/undrivable-shown.png" "$notes_dir/undrivable.png" 265 280 1205 733 0.56
    rm "$notes_dir/undrivable-hidden.png" "$notes_dir/undrivable-shown.png"
fi

# The start screen, with only the demo profiles to list (TSE_PROFILE_DIRS_ONLY).
profile_dirs="$ets2_profiles"
if [ -n "$ats" ]; then profile_dirs="$profile_dirs:$ats_profiles"; fi
{
    echo "run Switch save"
    echo "wait 1500"
    echo "theme light"
    echo "shot screenshots/start-light"
    echo "theme dark"
    echo "shot screenshots/start-dark"
    if [ -n "$version" ]; then echo "shot release-notes/$version/start"; fi
} >"$work/start-script.txt"
"$repo/scripts/drive.sh" "$slot" "$work/start-script.txt" "$repo/docs" \
    TSE_PAGE=overview TSE_THEME=light TSE_PROFILE_DIRS="$profile_dirs" TSE_PROFILE_DIRS_ONLY=1

# Live's settings menu, over an invented drive (no game), with settings of its own (a scratch
# config folder: the default ones, not the developer's).
if [ -n "$version" ]; then
    {
        echo "page live"
        echo "wait 3000"
        echo "run Live settings"
        echo "wait 500"
        echo "shot release-notes/$version/live-settings"
    } >"$work/live-script.txt"
    mkdir -p "$work/config"
    "$repo/scripts/drive.sh" "$slot" "$work/live-script.txt" "$repo/docs" \
        TSE_PAGE=live TSE_THEME=dark TSE_LIVE_FAKE=drive XDG_CONFIG_HOME="$work/config"
fi

# Live's map in a window of its own, over the same invented drive, with two of Live's panels
# (speed and the job; settings of its own, in another scratch folder). It opens over the main
# window (TSE_MAP_WINDOW_COVERS), so the picture is of it.
if [ -n "$version" ]; then
    {
        echo "page live"
        echo "wait 3000"
        echo "run Open the Live map in its own window"
        echo "wait 3000"
        echo "shot release-notes/$version/map-window"
    } >"$work/map-window-script.txt"
    mkdir -p "$work/map-window-config/Truck Save Editor"
    printf 'map_window_hidden_chosen = true\nmap_window_hide = drive\nmap_window_hide = truck\nmap_window_hide = session\nmap_window_hide = saved_truck\n' \
        >"$work/map-window-config/Truck Save Editor/settings.txt"
    "$repo/scripts/drive.sh" "$slot" "$work/map-window-script.txt" "$repo/docs" \
        TSE_PAGE=live TSE_THEME=dark TSE_LIVE_FAKE=drive TSE_MAP_WINDOW_COVERS=1 \
        XDG_CONFIG_HOME="$work/map-window-config"
fi

# ATS: a few release pictures of a demo ATS profile.
if [ -n "$ats" ] && [ -n "$version" ]; then
    notes="release-notes/$version"
    {
        echo "page overview"
        echo "shot $notes/ats-overview"
        # Jobs draws the companies' logos as they load.
        echo "page jobs"
        echo "wait 1500"
        echo "shot $notes/ats-jobs"
    } >"$work/ats-script.txt"
    "$repo/scripts/drive.sh" "$ats" "$work/ats-script.txt" "$repo/docs" \
        TSE_GAME=ats TSE_PAGE=overview TSE_THEME=dark
fi
