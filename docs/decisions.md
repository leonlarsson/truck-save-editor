# Decisions

Why things are the way they are, newest last. For anything that changes structure, dependencies, file formats or conventions, add a dated entry: what was decided, why, and what else was considered. Don't rewrite old entries; add a new one that replaces them and mark the old one **Replaced by** a link.

---

## 2026-11-21: A decisions log, not ADR files

One file of short entries instead of a folder of Architecture Decision Records. A small project needs the *why* written down, not the ceremony. If this file grows past easy reading, split it into ADRs then.

## 2026-11-21: Rust and GPUI for the desktop app

**Decided:** the app is written in Rust, with its UI in GPUI (`gpui` + `gpui-component`), pinned to exact versions.

**Why:** the goal is the best product, built on Rust. GPUI renders on the GPU and can look and feel as polished as Zed. Zed has reached 1.0, and Discord announced (November 2026) that its new Rust desktop client uses GPUI, so it has serious backing and its Windows support will keep improving. Upstream GPUI also has an early web target, which may give a web version from the same code later.

**Considered:**
- *Tauri with a web UI:* the most mature UI toolkit, and the same UI runs on the web. Not chosen because the owner wants the app in Rust, and the web part would be TypeScript. This is the fallback if GPUI fails the test below.
- *egui:* quick to build, but hard to make look outstanding.
- *iced, Slint:* smaller ecosystems for tables and forms, and less momentum than GPUI.

**Risks, checked first:** building for Windows from WSL with `cargo-xwin`, and whether `gpui-component` can reach the polish we want (inputs, a 2,000-row virtual table, theming). A short test app settles both before real UI work (`TODO.md`).

## 2026-11-21: Three crates; the core has no UI and builds for wasm

**Decided:** a Cargo workspace with `sii` (file formats, bytes in and bytes out), `save` (the ETS2 save: model, edits, disk) and `app` (GPUI). `sii` and `save` have no UI dependencies and build for `wasm32-unknown-unknown`; disk access in `save` sits behind a `native` feature.

**Why:** the format code is the heart of the app and must be testable on its own. Keeping it UI-free leaves a web version possible (GPUI's web target, or a small web page around the core). `sii` knows nothing about ETS2, so American Truck Simulator can reuse it.

## 2026-11-21: Write saves as plain-text SII

**Decided (needs an in-game check):** saves are written back as plain-text SII, without re-encrypting or re-encoding them as binary.

**Why:** the game reads all three forms, so text is simplest and can be checked by eye. Writing binary would mean reproducing the game's structure ids and lookup tables exactly, for no gain.

**Open:** confirm that game 1.62 loads it, before any editing UI is built on it (`TODO.md`). If it doesn't, write binary SII and encrypt it.

## 2026-11-21: Safe saving is part of the product

**Decided:** every write backs up the slot first (`game.sii.bak-<timestamp>` next to it, plus the old `info.sii`), refuses to write while the game is running, shows the list of changes first, and offers to restore any backup.

**Why:** the game overwrites saves when it exits, and Steam Cloud uploads broken saves as readily as good ones. One lost save and nobody trusts the tool again.

## 2026-11-21: mise manages the tools

**Decided:** Rust (with Clippy, rustfmt and the `x86_64-pc-windows-msvc` target) and `cargo-xwin` are pinned in `mise.toml`, and the common commands are mise tasks.

**Why:** one file says what the project needs, on any machine, with no ad hoc `rustup` or `cargo install`.

## 2026-11-21: Written for ETS2 and ATS, ETS2 first

**Decided:** nothing in the code assumes ETS2 where ATS would differ. What differs between the games (Documents folder name, Steam app id 227300 vs 270880, currency, kilometres vs miles, map and company names, features like buses) lives in one `Game` value in `save`. ETS2 is built, tested and shipped first; ATS follows once someone checks it on real ATS saves.

**Why:** both games run on the same SCS engine with the same save formats and encryption key, so supporting both costs little if it's designed in now, and a lot if it's bolted on later. Twice the audience for an open-source tool.

## 2026-11-21: GPUI through GPUI Kit

**Decided:** the app depends on `gpui-kit` alone (pinned exactly, `=0.10.0`), which pins the matching GPUI snapshot (`gpui-pre`) and brings the styled components (`gpui-component`), unstyled behaviour (`gpui-base`) and Lucide icons. Its two agent skills (API and Coding Guides; Design Guides) are copied into `.claude/skills/` from the same release.

**Why:** `gpui` 0.2.2 on crates.io is older than the GPUI that `gpui-component` builds on, so the two can't be mixed; `gpui-kit` exists to keep them in step. It also brings data tables with virtual scrolling, inputs, forms, theming, AccessKit accessibility and WebAssembly support, which a save editor needs and plain GPUI lacks. It's used in a shipped commercial app (Longbridge Pro).

## 2026-11-21: Windows builds run on Windows

**Decided:** the Windows `.exe` is built by Windows' own Rust toolchain. From WSL, `mise run win` copies the source to the Windows drive and runs `cargo` there (`scripts/windows.sh`). `rust-toolchain.toml` pins the same Rust version as `mise.toml`. Release builds will come from GitHub Actions on a Windows runner.

**Why:** GPUI's Windows renderer compiles its DirectX shaders with `fxc.exe` from the Windows SDK at build time. Its build script only does that when the build itself runs on Windows, so cross-compiling from Linux with `cargo-xwin` fails (`shaders_bytes.rs` missing), and debug builds read the shader source from the build machine's disk at runtime. GPUI Fast has the same build script. Zed builds its Windows releases on Windows too.

**Considered:** patching GPUI's build script to call `fxc.exe` through WSL interop. Rejected: a fork of a dependency that changes weekly.

**Replaces:** the `cargo-xwin` plan in "mise manages the tools" (it's removed from `mise.toml`).

## 2026-11-21: GPUI passes its test

**Decided:** GPUI (through GPUI Kit) stays. The test app (sidebar shell, Overview with amount fields and level meters, Fleet with a 2,000-row sortable table, light and dark themes) builds and runs on Windows through `scripts/windows.sh`, and under WSLg. Tauri is no longer the fallback.

## 2026-11-21: Text through Fluent, English first

**Decided:** every word the app shows lives in `crates/app/locales/en.ftl` (Mozilla's Fluent format), looked up with `t!`. English is the only language for now; adding one is adding a file. The game's own names (cities, cargo, DLC) will come from the game's language files.

**Why:** localizing later means hunting down hundreds of strings and sentences glued from pieces. Fluent handles plural forms and word order per language (Polish and Czech have several plural forms), which simpler key-value systems (like `rust-i18n`, which GPUI Kit uses) get wrong.

## 2026-11-21: Never rebuild units, stop on the unknown

**Decided:** recorded in `docs/compatibility.md`: saves are edited in place (unknown units, fields and values pass through untouched); unknown binary types stop reading instead of being guessed at; a fixture corpus per game version and a weekly game-update check keep it honest.

**Why:** the two known ways to damage a save: rebuilding units from fixed field lists silently drops data the game has added, and a crash mid-write can empty the file.

## 2026-11-21: Read the game's own data from its archives

**Decided:** level tables, rank names, skill limits and the game's text (city names, with accents) are read at runtime from the installed game's `.scs` archives (`hashfs` and `gamedata` crates), found through Steam's library list. Built-in fallbacks (game 1.62's level table, skill limits) cover a missing install.

**Why:** the save holds raw XP and city tokens; showing levels, ranks and proper names needs the game's data, and reading it from the player's own install keeps it right when SCS changes it, works in every language the game has, and keeps SCS's text and artwork out of this open-source repo. The HashFS reader follows `scs_tools`' published format description (MIT) and uses the same CityHash64 variant as the game.

**Considered:** copying tables and names into the repo (goes stale, and redistributes SCS's text); asking players to extract files themselves (friction).

## 2026-11-21: The game's icons, drawn from its textures

**Decided:** `hashfs` decompresses GDeflate (compression `0x30`, ported from `scs_tools`, MIT; see `THIRD_PARTY_NOTICES.md`) and cuts a texture's first image out of its GPU upload layout. The pixel format is checked against the data's size, since some format codes aren't in the known table. `gamedata` decodes BC formats with `bcdec_rs` (a safe pure-Rust port of bcdec), reads the icon materials (`ui.sdf.rfx`: four channels, one colour each from `aux[1..4]`) and draws an icon at a given pixel size. The app draws each icon at the exact device-pixel size it covers, cached, and gives skill icons the theme's colours. ADR placards keep the game's colours over the dark panel the game draws them on.

**Why:** the game's icons make the screens speak the game's language at a glance, and drawing them from the player's install keeps SCS's artwork out of the repo. Drawing at the exact size keeps them crisp at any display scale; letting GPUI scale a 260-pixel texture down blurs or aliases it.

**Considered:** extracting the icons once into the repo (SCS's artwork; not ours to redistribute); Lucide stand-ins (fine as the fallback, but generic); a full DDS export (not needed: only the first image is shown).

## 2026-11-21: Undo and redo as whole copies of the pending changes

**Decided:** everything not saved yet lives in one value in the session (`Pending`: the career, repairs, garages, drivers, cities, All data edits). Every change goes through `Session::change`, which keeps the value from before; Undo and Redo swap whole copies. Discard is a change like any other, so it can be undone. Saving starts a new history. Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y work in the workspace's key context, so a focused text field keeps its own undo.

**Why:** the pending changes are small (a career and a few lists of ids), so copies cost nothing, and a copy can't get out of step with what it undoes the way hand-written inverse operations can. Undoing a Discard turns an easy misclick into nothing.

**Considered:** a log of operations with inverses (more code, and every new kind of change needs its inverse written and tested); undo across saves (the history would describe changes against a file that's no longer on disk).

## 2026-11-21: Where dealers and recruitment agencies come from

**Decided:** dealer cities are read at runtime from the installed game's city definitions (`vehicle_brands[]`), across the base game and every map DLC archive. Recruitment-agency cities ship as a list read off the 1.62 map, filtered at runtime to the cities the install defines. Unlocking only adds tokens of cities the game says have one.

**Why:** the city definitions are a stable, documented-by-use format, so reading them keeps dealers right as maps change. Agencies exist only in the binary map sectors, whose format is versioned and was decoded by searching for known tokens: too fragile to run on players' machines. A list that's missing a new city leaves that agency locked, which is harmless; a guess that adds tokens for cities without one might not be.

**Considered:** unlocking every city (unknown what the game does with a dealer token for a city without a dealer); scanning the map at startup (slow, and breaks when the map format changes).

## 2026-11-21: Every page reads one preview of the save

**Decided:** the session builds the save as it would be written (the loaded save with every pending change applied, the same `prepared()` saving uses) when a page first asks after a change, and keeps it until the next change. Fleet, Garages, Drivers, Map and All data read from it. An All data edit that changes the career (money, experience, skills, HQ) becomes a career change instead of a raw edit, found by applying it to a copy and reading the career back.

**Why:** pages used to overlay their own pending changes on the save as loaded, so a repair didn't show in All data and an All data edit of money didn't show on the Overview: two pictures of one save. One preview makes them agree by construction, and every new kind of change shows everywhere without page code. Building it costs one document copy (about 30 ms on a big save, release build), at most once per change.

**Considered:** overlays per page (the old way; every page must know every change); applying changes to the loaded save directly (loses the "as on disk" side that Undo, Discard and the changes list need).

## 2026-11-21: Read every save back before calling it saved

**Decided:** after writing a slot (or a new slot), the editor reads it back from disk and checks it writes the same text as what was meant to be written. If not, the slot is put back from the backup just made (a new slot is removed) and the save is reported as failed. The comparison is of text, not documents: in the text format an empty array (`loans: 0`) reads back as a single value, which only the game's schema tells apart, and both write the same text. A fixture test runs the check on every real save.

**Why:** "never lose a save" needs more than a backup: a write that didn't land (a full disk, an antivirus, a bug) should be caught before the game, or Steam Cloud, ever sees it.

**Considered:** comparing bytes only (doesn't prove the file parses); comparing documents (fails on every real save because of the empty-array ambiguity, as the fixture test showed).

## 2026-11-21: Moving to another garage moves the whole slot

**Decided:** a garage's `vehicles[i]` and `drivers[i]` are one slot. Moving a truck or a driver to another of the company's garages moves its slot (truck and driver together) into the first slot there with neither, and leaves the old one empty. The slot holding the player (`driver_player`) doesn't move. Nothing else changes: the driver's `current_city` stays where they are, and the game sends them on from there.

**Why:** in current saves every driver's `assigned_truck` and `adopted_truck` is `null`; the pairing is the slot index (checked on every filled slot of a real 1.62 save). The driver also caches values about the truck in their slot (`slot_truck_mass` and others), which stay right only if the pair stays together.

**Considered:** moving a truck or driver alone into a half-filled slot (pairs them with someone new and leaves the cached values stale); asking which slot (the game itself doesn't number them).

## 2026-11-21: Cancelling a job leaves its units in the file

**Decided:** cancelling the current job sets `player.current_job: null` and unhitches the company trailer (`player.assigned_trailer` in older saves, the `player_vehicles` unit's `trailer` in newer ones). The `player_job` unit and the company trailer stay in the file with nothing pointing at them. Only jobs in the player's own truck with a company trailer (freight market, external contracts) can be cancelled, which is every job in the real saves looked at. Finishing a job isn't offered; removing its deadline is.

**Why:** the editor never drops units (writing an unedited save gives the same file back, and edits change values only). When the game delivers a job, the job and trailer units disappear from its next save, so the game keeps only what's reachable; unreferenced units should go the same way. This is to be confirmed in game. Finishing would mean inventing the pay (it isn't stored; the game works it out on delivery), the delivery log entry, XP and statistics.

**Considered:** removing the two units (the first edit that drops units, for no known gain); quick jobs, own-trailer jobs and special transports (no save to learn their shape from yet; shown with Cancel off and the reason).

## 2026-11-22: How releases are built

**Decided:** a version tag builds a draft release on GitHub Actions (`docs/releasing.md`): a portable zip (no installer) with the .exe, license and notices; SHA-256 checksums; a build provenance attestation for the zip and the .exe; notes drafted from `feat`, `fix` and `polish` commits by git-cliff. The tag must match the version in `Cargo.toml`, the build uses `--locked`, and the .exe links the C runtime statically (`.cargo/config.toml`) and carries its version and copyright in its file details (`build.rs`, which now also holds the product name). The owner tries the draft and publishes it. Releases aren't code-signed for now.

**Why:** a save editor is a single program with its settings in the user's folder, so an installer adds nothing but a step. The CI build needed `VCRUNTIME140.dll`, which not every PC has. Attestations and checksums are free and let anyone check a download came from this repository, which matters while the .exe is unsigned. Signing isn't free for an individual in Sweden (Microsoft's service takes individuals only in the USA and Canada); SignPath Foundation's free signing for open source is the next step once there's a release to show them.

**Considered:** an MSI or MSIX installer (Start menu entry, winget; possible later, winget also takes portable zips); the bare .exe as the download (the license and notices should travel with it); GitHub's generated notes (they list pull requests, and work here lands on `main` directly); buying a certificate (a few hundred euros a year, and since 2024 even EV certificates build SmartScreen reputation over time like the rest).

## 2026-11-22: Steam Cloud profiles are saved over existing slots only

**Decided:** for a profile in Steam Cloud, the save dialog turns Save as new slot off and says why; saving over an existing slot (backed up first) is the way. To keep a save as it is, the player makes a new save in the game and edits that one.

**Why:** the first in-game check showed the game lists only the save files Steam knows (Steam's `remotecache.vdf`), and Steam only learns of files the game writes. A slot folder the editor made was written correctly but never appeared in the game. Files Steam already knows (an existing slot, `profile.sii`) are picked up when changed and uploaded.

**Considered:** registering new files with Steam through its API (would mean running as the game); telling the player to turn Steam Cloud off for the profile (works, but moves their saves; a choice for them, not a requirement of the editor).

## 2026-11-22: A save is one tree; units an edit cuts off are removed

**Decided:** replaces "Cancelling a job leaves its units in the file" (2026-11-21). After the changes are applied, every unit no longer reachable from the `economy` unit is removed (`save::drop_unreachable`, in `Session::prepared`), and cancelling a job removes the job and its company trailer with their parts. Nothing else is ever removed, and the order of the rest is kept.

**Why:** the in-game check refused the save with the cancelled job: "There are multiple unit trees in the file … Unable to create economy unit!". The game reads a save as one tree from the economy and treats unreferenced units as a second tree. A fixture test confirms every save the game wrote is exactly one tree (all units reachable), so removing only what's cut off makes the file look like the game's own after a finished job.

**Considered:** keeping the units and pointing something at them (there's nothing in the game that would); refusing edits that cut units off (cancelling a job has to).

## 2026-11-22: The editor checks GitHub for a newer version

**Decided:** when it starts, the editor asks GitHub's API for the repository's latest release (`updates.rs`, with `ureq`) and, if it's newer, says so on the start screen, in the sidebar and in Settings, with a link to the release. It's on by default and can be turned off in Settings. Updating stays a download and a swap of the .exe.

**Why:** a game update can change the save format, and then players need the fixed editor quickly; a portable .exe can't tell them otherwise, and a version without the check can never learn of the next one, so it ships in the first release. One request to GitHub is the only network use; it sends the editor's name and version as its agent and nothing about the player or their saves.

**Considered:** updating in place with one click (download, check the release's checksums, swap the .exe and restart: a likely next step); an installer with automatic updates (Velopack; would replace the portable zip); no check (players wouldn't know).

## 2026-11-22: Removing from the company

**Decided:** a hired driver, a truck without a driver, a trailer not in use and an empty garage (not the headquarters) can be removed, and the roads driven forgotten (`save::remove`, `save::forget_roads`). Each removes its entry from the player's list and the lists that run alongside it (named explicitly per kind; an unknown list of the same length stops the removal instead of guessing), clears it from garages, removes a driver's scheduled events, and leaves what nothing points at any more to `drop_unreachable`. A removed garage takes the shape of the unowned ones. Nothing pays: they're called Remove, not Sell. "Discover every road" isn't offered.

**Why:** players asked to tidy fleets and maps. The lists alongside differ by game version (`driver_flags` and `driver_undrivable_truck_timers` in 1.62, `driver_quit_warned` in older saves, sometimes kept empty), so they're named, and checked on every real save by a fixture test. Every discovered road is a map item id; listing all of them means reading the map's binary sector files, whose format changes with game versions.

**Considered:** paying like the game's sale (its price rules aren't in the save); removing a truck with its driver in one go (two clear steps are easier to undo and to explain); discovering roads from the map sectors (fragile).

## 2026-11-22: Profile tools, and the game's own settings

**Decided:** from the start screen, a profile can be backed up whole (copied into the backups folder), copied under a new name, and have its settings (`config.cfg`) copied over another profile's; the profile's name can be changed with the company's. Settings → In the game turns the developer console and convoys of up to 128 trucks on and off in the game's `config.cfg`. Every write backs up what it replaces and is refused while the game runs.

**Why:** a copy is made as a local profile, because the game lists local profiles from the disk while Steam Cloud only shows files the game wrote (found in the in-game check). The copy's World of Trucks login is emptied, so two profiles never share one, and nothing reads it. Renaming changes `profile_name` only: the folder keeps its name, since Steam Cloud knows the files under it. The game writes `config.cfg` and profiles when it exits, so changes made while it runs would be lost.

**Considered:** zipping backups (a plain folder can be opened and restored by hand, like slot backups); renaming the profile's folder (breaks Steam Cloud); keeping the login in a copy (two profiles linked to one account).

## 2026-11-22: The player's truck and where it stands

**Decided:** a truck in a garage can be made the player's (the two slots swap drivers, the player's vehicles point at it, and its garage becomes the headquarters, where the player's slot is). The player can be moved in three ways, none of which guesses coordinates: ask the game to take them to a city they've been to (`schedule_quick_travel`, with the truck's city set) or to the headquarters (`schedule_transfer_to_hq`) when the save loads; or take the exact spot from another save of the same profile. None of it works during a job; moving to another save's spot also needs the trailer unhitched.

**Why:** a position is an exact placement on a road (`(x, y, z) (w; x, y, z)`), which only the game knows how to choose; the map's road data is in its binary sector files. The game's own travel picks the spot itself, and another save's spot is one the game made. Both are untested in game as of this entry: the quick-travel fields are understood from their names and where they sit.

**Considered:** a map to click on (needs the road network from the binary map files); coordinates typed by hand (no way to know a valid one).

## 2026-11-22: German and Polish, drafted by machine and marked for review

**Decided:** the app speaks German and Polish as well as English and Swedish. Both files were drafted by machine translation, with the terms checked against the game's own German and Polish text (its `locale.scs`: Auflieger, Frachtaufträge, Rynek przesyłek, the skill names), and say at the top that they need a native speaker's review. German writes numbers `2.480.350`; an amount typed with points reads them as thousands when they group by three, otherwise as a decimal point (`2.5m`). In Polish, a name that would follow a preposition goes after a colon instead (`Garaż: Kraków`), because Polish would decline it and a template can't.

**Why:** they're two of the game's largest player languages, and a draft that uses the game's words is more useful than English while a native review is pending.

**Considered:** waiting for native translators (no one to ask yet); leaving the game's terms to the translation (the first draft guessed several wrong, such as Anhänger for Auflieger).

## 2026-11-22: Keeping an edited copy by saving over another slot

**Decided:** the save dialog has Save over another…, next to Save as new slot: it lists the profile's other saves (newest first), asks to confirm, backs the chosen one up, writes the edited save into it under that save's own name (with the original's preview pictures), checks it, and carries on editing it. The open save stays as it was. It works for Steam Cloud profiles, where Save as new slot is off.

**Why:** researching how to make a new save the game loads: a local profile lists any slot folder on disk, but a Steam Cloud profile lists only files Steam knows (`remotecache.vdf`), and Steam learns of files only when the game writes them. So in the cloud the editor can't create a save, but it can fill one the game made: the player saves to a new slot in the game (or uses one they don't need), then saves over it here. A local copy of the whole profile (Profile tools) is the other way.

**Considered:** adding entries to `remotecache.vdf` (Steam's own bookkeeping, undocumented, and a wrong entry could make Steam delete or overwrite saves); building a save from nothing (a new career needs the game's own starting state, which only the game writes).

## 2026-11-22: The start screen says where saves come from; folders can be added

**Decided:** the start screen says which profile's saves it shows, how many, and where they're kept (Steam Cloud or this PC), with Show the folder. Below the saves, it lists every folder it looked in (Steam's cloud folder for each Steam account, the game's folders in Documents, folders added) and what each held; with saves found, folders that aren't there fold into one line. Profiles without saves are listed and say how to make one. A folder can be added by choosing it or dropping it on the window: a profiles folder, a profile, one save or the game's folder in Documents all work out to the profiles folder around them. Added folders are kept in `settings.txt` (one `profile_dir =` line each) and searched for ETS2 unless their path names ATS. The game's own saves show the newest three, with Show more.

**Why:** a list alone doesn't help when it's empty or missing a save: the player can't tell whether the editor looked in the wrong place, the game keeps the profile somewhere else, or there's nothing yet. Saying where it looked turns "No saves found" into something to act on, and adding a folder covers backups, other drives and unusual setups without a settings page. Dozens of autosaves pushed everything else far down.

**Considered:** a settings section for folders (the start screen is where the problem shows); asking for a single save file to open (the editor works on profiles: backups, Save as and Profile tools need the folders around a save).

## 2026-11-22: Reporting a problem opens a filled-in GitHub issue

**Decided:** Report a problem (Settings → About, the palette, the no-saves screen) and Report this problem (on error messages the player can't fix) open a new GitHub issue in the browser, with a short template, the editor's version, the system, the language and, from an error message, the error. Nothing is sent from the editor. The issue text is English and lives in `report.rs`, not the locale files, since it's written for the people fixing it.

**Why:** the editor already uses no account and sends nothing; a prefilled link keeps that, and puts what's needed to reproduce a problem in front of the player to check (an error can name a file) before they post it.

**Considered:** sending reports from the editor (needs a server and consent, and would send data); an issue form template (its fields can't be filled from a link the same way).

## 2026-11-22: A save on its own opens where it is

**Decided:** a save folder outside any profile (copied to the desktop, downloaded), dropped on the start screen or chosen with Add a folder…, opens straight away and saves back where it is, backed up first like any save. It's a profile of its own (`Location::Loose`, "A save on its own"): no profile file, so no company name; no other slots, so Save as new slot is off with the reason and Save over another… has nothing to offer. A save inside a profile's `save` folder still adds that profile's folder instead.

**Why:** the first version refused such saves because the editor was built around profiles, but nothing about editing a save needs one: the profile only adds the company name and the slots around it. Refusing sent people to move files around by hand.

**Considered:** refusing with a message (the first version); copying the save into a profile first (writes where the player didn't ask).

## 2026-11-22: Quick travel when the save loads, instead of trips to a city or the headquarters

**Decided:** the Map page has one button, Quick travel when the save loads, in place of Take me to a city… and Take me to headquarters. It sets the player's `schedule_quick_travel` (and turns `schedule_transfer_to_hq` off), and writes no city. It's off during a job, and for saves without the fields. This replaces the trip part of "The player's truck and where it stands" (2026-11-22).

**Why:** tried in game on a Steam Cloud profile with a truck and a coach. With `schedule_quick_travel`, the game says "Game change detected" (unfinished deliveries cancelled without penalty, the vehicle moved to a safe place) and shows its quick travel map once for each of the player's vehicles, with every visited city to pick, at no cost. The city the editor wrote into the vehicle's `stored_vehicle_city` wasn't the destination: the player picks. `schedule_transfer_to_hq` did nothing at all (the player stayed where they were). So the honest feature is the game's own free quick travel, with the choice made in the game, and the button says what the player will see.

**Considered:** keeping a city picker (the game ignores it); keeping Take me to headquarters (it does nothing).

## 2026-11-22: Discovering every road from the game's map

**Decided:** Map → Discover every road adds the id of every road and junction on the map to the save's discovered roads (`economy.discovered_items[]`), keeping those driven. The ids are read from the installed game, in the background after the rest of its data: each map sector's `.base` file (in `base_map.scs` and every DLC archive), where items start with their type, id and bounding box. Rather than reading every kind of map item, roads (type 3) and prefabs (type 4) are recognised where they start: the type, a non-zero id, then a box whose low corner is below its high one and of a plausible size. The whole map takes about 1.5 s.

**Why:** discovered roads are ids of map items, generated by SCS's map editor, not numbers that can be counted out, and only the map files hold them. Reading every item kind would mean following a binary format with dozens of layouts that changes between versions; recognising the two kinds wanted needs only the item's start.

**Considered:** parsing the sector format fully (far more code, and more to break); copying another save's discovered roads (only as good as that save). Checked in game the same day: the map showed 100.00 % explored in every country. The scan finds more items than the game counts (about 179,000), and the game ignores the rest.

## 2026-11-22: The road map, from the game's own map files

**Decided:** Map → Road map draws every road and junction as a dot, the ones driven in the accent colour, with the player's truck, their garages (the headquarters marked) and city names. Everything comes from the same scan of the installed game's map sectors as Discover every road: roads (type 3) and prefabs (4) by their box; city areas (12) and garages (22) the same way, each naming its city with a token 57 bytes into the item. A city's name goes at the middle of its biggest area; only the save's own cities are named (other areas in the files decode to other words). It's drawn in square tiles at fixed zoom levels, each drawn once in the background and kept, so moving and zooming reuse what's drawn; a missing tile is stood in for by a coarser one, cut to its square.

**Why:** the save only holds which roads were driven, by id; the map files are the only source of where anything is. Tiles because drawing a picture of the whole view on every move flickered (edges went blank, dots changed size).

**Considered:** drawing each dot as a shape every frame (hundreds of thousands: too slow); roads as lines (needs each road's end points, deeper in its item than the scan reads); city positions from the save (it has none).

## 2026-11-22: A crash is written down and offered for reporting

**Decided:** a panic hook (`crash.rs`, installed first thing) writes `crash.txt` next to the settings: the version, the system, the error, where it happened and a backtrace, with paths under the home folder written from `~` so the user's name isn't in it. On the next start, the start screen says the editor closed unexpectedly, with Report this problem (a GitHub issue filled in with the report, for the user to check and post) and Dismiss; either removes the file.

**Why:** a crash on someone else's PC otherwise ends with the window gone and nothing learned. The report is sent only by the user, through GitHub, like any other report.

**Considered:** sending crash reports automatically (needs a server and consent, and sends data without asking).

## 2026-11-22: The release is the .exe alone, with every licence inside it

**Decided:** a release ships `truck-save-editor-<version>-windows-x64.exe` on its own (with its checksum and attestation), not a zip. The licences of everything built into it go inside it: cargo-about (from Embark Studios, pinned in `mise.toml`) lists every crate's licence for the Windows build into `crates/app/assets/licenses.txt` (`mise run licenses`, from `about.toml` and `about.hbs`), the app embeds it with `THIRD_PARTY_NOTICES.md`, and Settings → About → Open-source licences shows them. CI regenerates the list on every push and fails if the committed one is out of date. Accepted licences are the permissive ones in `about.toml` and MPL-2.0 (only `option-ext`, unmodified).

**Why:** one file to download and run is simplest for players, and licences inside the .exe go wherever it's copied; the zip held only the editor's own and the adapted code's notices, not the crates' (MIT and Apache-2.0 both ask for their notices with binary copies).

**Considered:** keeping the zip with a generated licences file next to the .exe (the licences only travel with the zip); writing our own licence collector over `cargo metadata` (more to maintain, and easy to get subtly wrong).

## 2026-11-23: The map's things open their panels; "Road map" becomes the Map view

**Decided:** on Map, the switch between the table and the picture reads **List | Map** (it was Cities | Road map), and the code calls the picture the map view (`pages/map_view.rs`, `MapView`, `map-view-*` messages). On the map, a click (let go within 4 px of where it was pressed, so a drag isn't a click) opens what's under the pointer, in the order things are drawn: a city's name opens a new city panel (`details/city.rs`), the truck its truck panel, a garage its garage panel. The city panel lists visits, the truck dealer, the recruitment agency and the garage, each with its action beside it (Mark as visited, Unlock, Open); the list of cities opens it too, by double-click or Enter. Single-city visits are a pending set of their own (`visited_cities`, applied by `save::visit_cities`), shown with Visit every city as one line, "N more cities visited".

**Why:** "Road map" read as a product roadmap and named the roads, not the map; List | Map says what each half is. A map that shows cities and garages but can't open them is a dead end, and the panels already exist for garages and trucks. The list opening the same panel keeps every action reachable by keyboard.

**Considered:** Cities | Map and Table | Map (the owner picked List | Map); a city card drawn on the map itself (a second kind of popup next to the panels everything else uses).

## 2026-11-23: Cities can be unvisited, and dealers and agencies locked again

**Decided:** the city panel turns each fact both ways: Mark as visited or Mark as not visited, Unlock or Lock. Un-visiting takes the city out of `economy.visited_cities` with its count (`save::unvisit_cities`); locking takes it out of `unlocked_dealers` or `unlocked_recruitments` (`save::lock`). Pending, they're sets of their own, applied after the visits and unlocks, and each direction first takes back the other (visiting a city asked to be unvisited brings its count back), so going back and forth ends with no change. Visit every city and Unlock every dealer or agency clear any such asks for their cities. The save dialog shows the cities as "N of M cities visited" before and after, whichever way they went.

**Why:** the owner asked why only one direction was possible; the save holds both as plain lists, so there's no reason not to. Showing both counts reads the same for more and for fewer.

**Considered:** a per-city map of wanted states in place of four sets (simpler to apply, but the existing all-at-once changes are sets, and the change list would need rewriting).

## 2026-11-23: The sidebar: the save's menu at the top, the editor's settings apart from the game's

**Decided:** the save's card at the top of the sidebar opens a menu: Switch save and Backups (they were buttons at the foot). Settings splits in two: **Game settings**, a page under Advanced (`pages/game_settings.rs`) with the game's folder and the game's own `config.cfg` settings; and **Settings**, the editor's own (language, appearance, backups folder, updates, reset, about), at the sidebar's foot beside light or dark, with Ctrl+, (Ctrl+1…9 stay the nine pages in the groups, Game settings the ninth). The start screen offers both, as side panels. A folder's path, shown on both pages, is `ui::path_text`.

**Why:** Switch save at the foot was hard to find, and it's about the open save, which is what the card at the top names: the usual place for a workspace's own menu. The editor's settings and the game's are different things (one changes the editor, the other the installed game), and the game folder is about the game. Settings at the foot, apart from the save's pages, is where most desktop apps put it.

**Considered:** a Switch save button under the card (visible, but one more row above the pages); both settings pages under Advanced (Settings isn't about the save); the game folder with the editor's settings (the game never sees it, but it's about where the game is). The owner picked the save menu and the game folder in Game settings.

## 2026-11-23: Coach services are edited through the game's coach job log

**Decided:** the coach career's numbers (services, passengers, average and best satisfaction) are read the way the game's statistics screen works them out: from `economy.bus_job_log`, one `bus_job_log_entry` per service. The game keeps no totals for them, so editing changes the logged services: Perfect satisfaction sets every service's `satisfaction` to 1, and a new passengers total is spread over the services in proportion to what each carried (whole passengers, the remainder to the first). The coach distance is a stored total, the second item of `economy.total_distances_by_mode[]`, and is set directly. Discover every bus stop sets `discovered: true` on every `bus_stop` in `economy.bus_stops[]`. It's all on Overview, beside the coach experience and skills; Statistics shows the numbers.

**Why:** there's nothing else to edit: the statistics are computed from the log. Changing logged services keeps the number of services real; adding made-up services would write log entries the game never made.

**Considered:** editing each logged service in a table (more control, more to get wrong); adding services to raise the count (the owner picked the simple actions).

## 2026-11-23: The profile picture is the profile folder's avatar.png, written with the profile

**Decided:** the game reads a profile's own picture from `avatar.png` in the profile folder (it has its own "change avatar" too). The editor makes one from any PNG, JPEG or BMP (the largest square from the middle, 256 × 256, `avatar.rs`) and keeps it as a pending change like the profile's name: listed before saving, undone with Undo, written by `save::save_profile` together with `profile.sii`, after the profile folder is backed up (the old picture with it), checked after writing, and put back if anything fails. Removing it deletes the file, so the game shows the profile's face again. The `image` crate gets its PNG, JPEG and BMP decoders.

**Why:** the profile folder is where the game looks; writing it with the profile file keeps one backup and one way to restore. 256 is a guess at the size the game writes (it isn't in the game's data files); the in-game check settles it.

**Considered:** writing the picture straight away (outside the save, Undo and backups); keeping the picture's own size (a huge photo in the profile folder).

## 2026-11-23: Paint jobs and colours come from the game's own paint job definitions

**Decided:** a vehicle's paint is its `vehicle_paint_job_accessory`: `data_path` names the paint job, and `base_color` and `mask_r/g/b_color` are its colours, linear light from 0 to 1 (shown and picked as sRGB, converted both ways in `save::paint`). The paint jobs offered are the model's `accessory_paint_job_data` definitions in every installed archive (`gamedata::model_paint_jobs`), one per name, in the version whose `suitable_for` names one of the vehicle's parts (`<file>.<model>.<folder>`, worked out from its accessories) or names none. Choosing one sets `data_path`, `refund` (its price, as the game keeps it) and the colours it comes in; a colour can then be changed where the definition doesn't lock it (a missing lock is a lock). The saved colours are `economy.user_colors[]`, 32 slots of `0xAABBGGRR` in sRGB (0 is empty), worked out from a save whose saved colours equal colours on its vehicles exactly once converted; they're shared as `#RRGGBB` text (`-` for an empty slot).

**Why:** the definitions say what the game allows: which paint jobs a model has, which fit its cabin, and which colours can change. Writing only what they allow keeps vehicles the game can draw.

**Considered:** listing every definition (the same paint job three times, one per cabin height, two of them wrong for the vehicle); letting every colour change (the game ignores or overrides locked ones).

## 2026-11-23: Making a job copies what the game chose for the cargo

**Decided:** a made job fills a free offer slot of the source company (`company.volatile.<company>.<city>`'s `job_offer[]`, a slot with `cargo: null`), else the offer that expires soonest. What's offered is what the game allows: the companies that ship the cargo and those that take it come from the game's company definitions (`def/company/<company>/{out,in}/*.sii`, `gamedata::company_cargo`), and the trailer (`trailer_variant`, `trailer_definition`), its `units_count`, `fill_ratio` and `company_truck` are copied from an offer in the save that carries the same cargo, so only cargo the save has an offer for can be made. The route is an offer's between the same cities (with its ferry); otherwise the straight line between the cities on the map, scaled by the middle ratio of the save's own offers' distances to their straight lines. A made job lasts a week of game time and is a pending change like any other.

**Why:** a job the game didn't make must still be one it could have made; copying its own choices (trailer, load, truck) and its own company lists keeps it so. Self-scaling the distance avoids guessing how the map's metres relate to the market's kilometres.

**Considered:** building trailers from the cargo's body types in the game's data (more cargo, but a trailer the game might never pair with it); a fixed map scale (unknown, and different per game).

## 2026-11-23: Saved colours are 8 sets of four colours

**Decided:** `economy.user_colors[]` is read and written as 8 saved colours of 4 slots each (slots 0–3, 4–7 …), each slot `0xAABBGGRR` in sRGB as before. A saved colour is a set of up to four colours (the game saves a paint job's colours together); a single colour uses the first slot of its set. The Saved colours panel shows 8 rows of four pickers; the text form joins a set's colours with `/` (`#FF0000/#00FF00/#0000FF #E0FF00`), and the paint pickers offer every colour of every set as quick picks. Replaces the 32 single colours of the paint entry above.

**Why:** seen in game: three colours written to slots 0–2 showed as one striped swatch, and a save whose slots 0 and 4 hold one colour each shows two plain swatches.

## 2026-11-23: Paint jobs and parts only from DLCs the save was made with

**Decided:** paint jobs, engines and transmissions are offered only from the base game and the DLCs the save lists in `info.sii` (`dlc|…` and `rdlc|…` dependencies: the DLCs the game had active when it saved). Each definition carries its DLC's id, read from its archive's manifest (`<archive>.manifest.sii`, a `dlc_package` with `id`, `gamedata::archive_dlc`); the base game's have none. A vehicle's current paint job or part stays in its list whatever it comes from, so the list shows what it has.

**Why:** SCS ships every DLC's archive with the game, owned or not, and Steam checks ownership when the game runs; seen in game: a paint job from a DLC the owner doesn't have was drawn, while the game's own shop didn't offer it. Offering paid DLC content to players who haven't bought it would make the editor a way around paying for DLCs, which it mustn't be (and the game may drop removable DLC content anyway).

**Considered:** offering everything installed (hands out paid content); asking Steam who owns what (needs Steam, and the save's list already says it).

## 2026-11-23: No profile picture

**Decided:** the profile picture is taken out: no `avatar.png` is written, `save::save_profile` (profile file and picture together) is gone again for `save_profile_file`, and the `image` crate is back to no decoders. Replaces "The profile picture is the profile folder's avatar.png" above.

**Why:** checked in game: with the editor's `avatar.png` in the profile folder, Career Selection still showed the profile's face, and the game's own screen for it (My Drivers → Driver Details) only offers the game's faces. The game has no picture of the player's own for a profile, so the feature could never work.

**Considered:** a face picker writing `profile.sii`'s `face` and `male` (the game already does it; the owner left it out).

## 2026-11-23: The city list is the game's, not only the save's garages

**Decided:** the editor's cities are the save's (a garage unit for every city that has one, owned or not, and the visited list) together with the game's own city definitions (`city_data` in `def/city.sii` and each map DLC's `city.*.sii`), kept to the base game's and those of the map DLCs the save was made with, and, once the map is read, to those with a city area on it. The workspace gives the session that list (`Session::set_game_cities`); `save::cities_including` merges it with the save's, and Visit every city covers it.

**Why:** small towns have no garage, so a list made from garages missed about 160 of the game's cities: on the map, in the list, the finder and Visit every city. Every map DLC's files ship with the game, owned or not, hence the filter by the save's DLCs; a few definitions are ports and border posts with no area on the map.

**Considered:** the map's city areas alone (they also name places that aren't cities); the save's companies (a town without companies would still be missing).

## 2026-11-23: Cities are counted as the game counts them

**Decided:** of the game's cities (see the entry above), only those with a company or a garage in the save count (`save::cities_with_business`); the save's own city tokens that aren't game cities (multiplayer's `truckersmp`, event places `x_…`) are left out once the game's list is known. Visit every city visits exactly the counted cities. Adds to "The city list is the game's" above.

**Why:** checked against a save's Career Progress: the defined cities of the save's map DLCs, on the map, with a company or a garage, came to exactly the game's count, and its real visited cities to exactly the game's discovered count. The cities left out are ferry ports and a village with no business at all, and the tokens are places the game visited but doesn't count.

## 2026-11-23: Viewpoints and photo trophies: the game's photo album, read only for photo trophies

**Decided:** the Map page gets a third view, Gallery: every viewpoint and photo trophy from the game's own photo album (`def/photo_album/photo_album.sii`, `viewpoints.sui`, `landmarks.sui` in `def.scs`; `gamedata::PhotoAlbum`), kept to the base game's and the save's map DLCs (each item names its `dlc_id`). Viewpoints come from the save: `economy.discovered_cutscene_items[]` (the viewpoint's cutscene map item, the album item's `objects_uid`) with `discovered_cutscene_items_states[]`, 1 found but not watched, 2 watched (what Career Progress counts). They can be marked visited (state 2) or not found (removed from both lists), one at a time or all (Visit every viewpoint); other cutscenes in the lists are kept as they are (`save::set_viewpoints`). Photo trophies come from the profile's `album/landmarks.sii` (`album_landmarks_data.landmark_id`), else its `landmarks.<id>.png` pictures, and are only shown. On the map, viewpoints are cutscene items (type 46) whose flags' type is 0, and photo trophies are map overlays (type 18) of type 4 named by the trophy's id (`gamedata::MapMarker`).

**Why:** the save and profile hold exactly what the game's Career Progress shows (checked: the same counts). A photo trophy is a photo the player took, kept for the whole profile, not one save; marking one captured would mean writing a capture without a photo, outside the save the player opened. The state meanings and the map item layout aren't documented by SCS; they come from the community's map format notes and fit the game's own lists exactly (every viewpoint's item and every photo trophy's overlay found).

**Considered:** a page of its own (the gallery is about places, so it sits with the map); marking photo trophies captured (left out, as above); finding viewpoints by scanning the map's cutscenes alone (they include other cutscenes, so the album's list decides).

## 2026-11-23: The map is a sidebar group: Cities, World map, Gallery

**Decided:** the Map page is split into three pages under a Map group in the sidebar: Cities (the list, visits, dealers and agencies), World map (the game's name for its map: roads, the truck's position, Find a city) and Gallery (viewpoints and photo trophies). A panel's Show on map opens World map from any page (`workspace::show_on_world_map`). Replaces the Gallery's place as a third view on the Map page (entry above). Ctrl+1…9 now reach Overview to Gallery; All data and Game settings are reached from the sidebar and the palette.

**Why:** one sidebar item named Map led to cities, roads, the truck and the gallery behind a List | Map | Gallery switch, which said little; the owner suggested Map as the group. Each page now holds one thing, named as the game names it.

**Considered:** an Exploration page with Cities | Map | Gallery tabs (the game's Career Progress heading); naming the switch Cities | Map | Gallery on one page.

## 2026-11-23: Coach career is a page of its own; pages have no Ctrl+number shortcuts

**Decided:** everything about the coach career moves to a Coach career page under Career, shown in the sidebar and the palette only for a save with a coach career: coach experience and skills, the coach services (passengers and distance to edit, Perfect satisfaction, Discover every bus stop) and every service in the coach job log (`save::coach_services`). Overview and Statistics are the truck career's; Fleet keeps its Trucks, Coaches and Trailers. Palette commands about coaches open Coach career. Pages lose their Ctrl+1…9 shortcuts (replaces that part of "The map is a sidebar group" above); the palette (Ctrl+K) and the sidebar reach them, and Settings keeps Ctrl+,.

**Why:** the two careers were mixed on Overview (both experience cards side by side, truck skills, ADR, coach skills and coach services one after another). A Truck | Coach switch in the sidebar was tried and dropped: most of the app (Jobs, Garages, Drivers, the map) doesn't change with it, so a global switch promised more than it did. Number shortcuts shifted whenever a page was added, and stopped at nine.

**Considered:** the global switch (above); tabs on each page with both careers (the coach career spread over three pages); splitting Career into Trucking and Coaching with the company on Overview (a bigger reshuffle).

## 2026-11-23: Screenshots come from a script and a made-up demo profile

**Decided:** `scripts/screenshots.sh` takes every README picture (light and dark) and a release's pictures in one run of the dev build. `scripts/demo-profile.py` turns a fixture copy into a demo profile ("Leon") with invented money, experience, HQ city, truck position, plates, save, company and profile names, and photo trophies. The app drives itself through a script (`TSE_SCRIPT`: pages, themes, palette commands by their labels, waits), and asks for each picture through a request file the shell script answers by capturing the window (the app can't capture itself). Development builds also build the crates that read the game's files (`sii`, `hashfs`, `gamedata`, `save`) optimised, like the dependencies.

**Why:** pictures of a real save would put the player's own values in a public repository, and taking them by hand (or by restarting the app and typing per picture) took about ten minutes and broke when layouts moved. A run now takes about half a minute; the optimised crates bring the game's data and map from about 18 seconds to a few in a development build.

**Considered:** keystrokes and clicks at coordinates (slow, and coordinates break with layouts); restarting per picture (each start reloads the game's data); rendering pictures headless in tests (GPUI's test platform draws nothing).

## 2026-11-23: The release workflow uses the hand-written notes and names the release

**Decided:** the release workflow takes a release's notes from `docs/release-notes/<version>.md` when it exists (without its opening comment), else drafts them from the commits with git-cliff as before, and adds the download and checksum sections either way. It titles the release "<product name> <version>", reading the name from `PRODUCT_NAME` in `crates/app/build.rs`. `docs/releasing.md` lists the whole release in order, with what went wrong before.

**Why:** publishing 0.3.0, the notes had to be pasted over the drafted ones by hand, and the release came out titled "v0.3.0" where the earlier ones read "Truck Save Editor 0.2.0", fixed only after publishing. Steps that have to be remembered get forgotten.

**Considered:** a checklist alone (it was there, and the title still slipped); writing the product name into the workflow (the name is written in one place only).

## 2026-11-24: Tooltips wrap: `.tip(text)` instead of `.tooltip(text)`

**Decided:** every tooltip is set with `.tip(text)` (`crates/app/src/ui/tooltip.rs`), which breaks the text into lines of about 60 characters at spaces and then sets the component's own tooltip. Implemented for Button and Checkbox, the components the app gives tooltips to.

**Why:** the kit draws a tooltip as wide as its text, so a long explanation (why a button is off, what an action does) ran off the screen as one line. The kit's Tooltip can take a maximum width, but its components build their tooltip themselves and, in the pinned version, offer no way to pass a styled one.

**Considered:** setting a width per tooltip (not possible through the components); shortening every tooltip (the explanations are the point); patching the kit (it's pinned and upgraded as a change of its own).

## 2026-11-24: The start screen picks the game first, with its logo

**Decided:** the start screen has a game picker above the profile picker: a card for Euro Truck Simulator 2 and one for American Truck Simulator, each with how many profiles and saves were found for it, and the game's logo read from its own install (`material/ui/logo/ets2_logo` in `base.scs`; ATS keeps its logo under the same name). A game with nothing found is shown, off, saying so. The profile picker below shows only the chosen game's profiles.

**Why:** the owner asked for a picker of its own for the game, then the profile, and for the games' logos. Mixing both games' profiles in one row (ATS ones marked "· ATS") read as one list. The logos come from the player's install, like the game's other icons, so none of SCS's artwork is in the repository (as the README says); a game that isn't installed shows its name without a logo.

**Considered:** keeping the logos in the repository (the owner allowed it; it would also show a logo for a game that isn't installed, but the README promises no SCS artwork is included, and the logos are SCS's trademarks).

## 2026-11-25: Recruitment agencies can't be unlocked, only locked

**Decided:** the editor no longer unlocks recruitment agencies, in either game: Unlock every agency and the city panel's agency Unlock are disabled with the reason (the game has to find an agency itself: drive past it), and the palette command and Quick start's choice are gone. Locking an agency stays, as the repair: lock it, then drive past it in the game. `Session::can_unlock` is the one rule. Dealers unlock as before.

**Why:** tested in ATS with the owner (2026-11-25): an agency unlocked in the save (`economy.unlocked_recruitments`) before the game discovered it shows on the game's map, but hiring online asks to discover an agency first, and entering it gives a black screen that Esc doesn't leave. The same save with only the editor's other changes (garage upgrade, experience, money, dealer) works; locking the agency and driving past it fixes it. Players report the same two symptoms in ETS2 with saves whose agencies were unlocked. Every field the game saves on discovery (the agency, one driver moved from `driver_pool` to `drivers_offer`, `screen_access_list`, `discovered_items`) was compared between an unlocked and a discovered agency and matched, so what the game does on discovery isn't in anything the editor can write.

**Considered:** writing the driver offer as the game does (it makes one itself when it loads the save, and that doesn't help); keeping the unlock with a warning (it damages the save until the player repairs it by hand).

## 2026-11-25: Copying a truck or trailer

**Decided:** a truck's or trailer's panel has Copy to a garage, a menu of the company's garages with room (an empty truck slot; for a trailer, fewer trailers than truck slots). `save::copy_vehicle` copies the vehicle and every unit that's part of it (accessories of every kind, a road train's other trailers) under new anonymous ids, appended at the end of the save, and links the copy as the game links one it sells: `player.trucks` with an empty profit log in `player.truck_profit_logs`, or `player.trailers` with an empty usage log in `player.trailer_utilization_logs`, and the garage's slot or trailer list. A trailer's `trailer_def` stays shared. New ids come from `Document::unused_nameless_ids`: after the highest anonymous id in the save, 8 apart, as the game's addresses are. The copy keeps plate, odometer, wear and fuel. It's a pending change like the others (Undo, the save dialog), applied after moves and before vehicle edits, so an edit made to a copy finds it.

**Why:** the first step towards adding trucks and trailers from the editor; a copy needs no knowledge of the game's dealer configurations, and works for both games. The shape was read off saves where the game had just sold a truck and a trailer (ATS) and off ETS2 fleets (204 trucks, 204 profit logs; `driver_undrivable_truck_timers` runs with drivers, not trucks, so a truck doesn't touch it). A part of a kind the code doesn't know stops the copy rather than guessing.

**Considered:** inserting the copies next to the original (units' order doesn't matter to the game's references, and appending keeps every other unit where it was); a fresh plate for the copy (the game allows duplicates, and the plate can be edited right after).

## 2026-11-25: Buying a truck from a dealer's stock

**Decided:** Fleet has Buy a truck…, also in the palette: a side panel listing the trucks the game's dealers sell ready-made (`gamedata::dealer_trucks`: every `/def/vehicle/truck_dealer/<brand>/*.sii` in the base game's definitions and every DLC's, ETS2's right-hand-drive copies left out), those of DLCs the save was made with, by model, chassis, engine and price, and the garages with a free truck slot. `save::buy_truck` gives the truck the dealer file's accessories under new ids, each with `refund` (the part's `price` from its definition, as the game writes it), and takes the truck's own fields from a truck already in the save (the company's, else a dealer's used truck; every save has those), started as new: wear 0 with the per-axle lists empty, a full tank, odometer and trip counters 0, no passengers, bought at the save's game time. Its empty profit log is made like one of the company's trucks' or a garage's. It's linked in as a copy is, and nothing is paid. A pending change like copies, applied right after them.

**Why:** a dealer file is a truck as the game sells it, written almost as a save keeps one, so buying needs no knowledge of which parts fit which model. Checked against the game: the VNL 2018 860 stock offer comes to $194,200, the price the game's dealer showed; refunds matched the parts' prices on a truck the game had just sold; 200 of an ETS2 fleet's trucks carry empty `wheels_wear` lists, so a truck without per-axle wear is one the game writes itself. Taking the fields from another truck rather than a fixed list keeps whatever a later game version adds (`docs/compatibility.md`).

**Considered:** the truck configurator's choices (`truck_desktop`), to build any combination of parts (later, with the dealer's offers as the start); charging the price (the editor already sets money directly; a checkbox could come later); a fresh plate (the other truck's is kept, and can be edited right after).

## 2026-11-25: Buying a trailer from the dealer's stock

**Decided:** Fleet's button follows the list shown (Buy a truck… on Trucks, Buy a trailer… on Trailers; both in the palette), one side panel for both (`pages/buy.rs`). `gamedata::dealer_trailers` reads every `/def/vehicle/trailer_dealer/<brand>/*.sii`: a trailer, or a road train's chain (each trailer pointing at the next as `slave_trailer`), with their accessories priced as trucks' are, and the front trailer's type from `/def/vehicle/trailer_defs/`. `save::buy_trailer` copies the whole chain under new ids; only the front trailer carries the type, the trailers behind it get `trailer_definition: null` (as the game writes a road train it sold); the type is the save's own `trailer_def` of that name (`source_name`) or a new one made from the game's definition plus the fields saves add (as another type in the save has them, else `trailer: ""` and `country_validity: 0`, as the game wrote them), listed in `player.trailer_defs`. Each trailer takes its fields from a trailer in the save started as new (no wear, cargo or damage, not oversize, offsets 0, not private); in a save with no trailer at all, the dealer file's fields alone. The front trailer goes in `player.trailers` with an empty usage log, and in the garage's trailers (fewer than its truck slots, as for copies).

**Why:** completes buying from the dealers for both kinds; the shape was read off a road train the game had just sold (ATS). The no-template case (a new career that never owned a trailer) leans on the game filling in missing fields as it does for its own dealer files, which needs checking in the game.

**Considered:** refusing to buy a trailer into a save without one (safe, but the first trailer is exactly when buying one matters).

## 2026-11-25: Added trucks and trailers get plates of their own

**Decided:** a bought or copied truck or trailer gets a new plate in the format of the one its fields came from: the region after `|` and any formatting tags kept, each letter and digit replaced (letters without I, O and Q), picked from the vehicle's new id so the preview and the save agree (`save/src/plates.rs`). Replaces "the copy keeps its plate" and "the other truck's plate is kept" in the two entries above. The Buy lists show each vehicle on two lines (`ui::DetailChoice`: the name, then chassis, engine and price), and a road train's count of trailers (a dolly, with no body, doesn't count).

**Why:** checked in the app: every bought or copied vehicle came out with the same plate as the company's own truck or trailer, which reads as a mistake in every list. A plate in the right format for its region is what the game's dealers hand out too. The one-line list cut off the price on a panel this wide.

**Considered:** a used dealer truck's plate (unique, but trailers have no used stock); no plate (unknown what the game does with a truck without one).

## 2026-11-25: "Add a truck", not "Buy a truck"

**Decided:** the dealer panels and their buttons say Add (Add a truck…, Add a trailer…, Add), and the description says nothing is paid and the money stays as it is. The code keeps "buy" for what it does with the game's data (`buy_truck`, `dealer_trucks`: the dealer's stock, bought as the game would, without paying).

**Why:** the owner asked whether Buy takes money; it doesn't, so the word promised something the editor doesn't do. Money is set on Overview.

**Considered:** keeping Buy with a Pay for it checkbox that takes the dealer's price (closer to the game's rules; can come later if asked).

## 2026-11-25: Earned screens open when a save is written; agencies can be unlocked again

**Decided:** `economy.screen_access_list` is the list of game screens a career hasn't unlocked yet; the game takes one off when the career first earns it. When a save is prepared for writing, `save::unlock_earned_screens` takes off the ones the career has earned by what it holds: Truck Manager, truck upgrades and diagnostics and the freight market (`screen.truckman`, `truck.upgrades`, `truck.diag`, `jobs.company`) with a truck of its own; Trailer Manager and trailer upgrades (`screen.trailerman`, `trailer.upgrades`) with a trailer of its own; the agency screen (`screen.recruit`) with an unlocked agency. Nothing else is touched. Recruitment agencies can be unlocked again (reverts "Recruitment agencies can't be unlocked, only locked", above): the palette command, Quick start's choice and the city panel's Unlock are back.

**Why:** a trailer added to a save that never had one showed in the garage, but the game said "To access the Trailer Manager you need to buy your first trailer"; `screen.trailerman` was still on the list. Comparing the owner's saves before and after the game sold a truck and a trailer showed which screens it takes off for them, and the agency repaired by a drive past differed from the broken one only by `screen.recruit` coming off: the black screen and the refused online hiring were that one locked screen, not something the game keeps out of the save, as the earlier entry concluded.

**Considered:** taking the screens off only for vehicles the editor adds in this session (the game's saves the editor wrote earlier would stay broken until edited again with that change).

## 2026-11-25: Plates made the game's way

**Decided:** a truck or trailer the editor adds or copies gets a plate the way the game makes one: from the `license_plate_data` of its garage's country or state (`/def/country/<country>/license_plates.sii`: per kind of vehicle, `templates[]` whose digits pick characters from `def0[]`…`def9[]`, everything else, tags included, kept), read with the game's data (`gamedata::make_plate`, `GameData::new_plate`). The app makes the plates when the player presses Add or Copy (seeded by the clock) and keeps them with the change, so the preview and the save agree; a road train gets one per trailer, dollies included, as the game gives them. Without the game's data, the earlier plate of the same format with new characters stays as the fallback (`save/src/plates.rs`). Replaces "Added trucks and trailers get plates of their own", above, where the game's data is there.

**Why:** in a save with nothing to take a plate from (a new career: the dealers' used trucks carry empty plates, and dealer files none), the added truck and trailer came out with blank plates in the game. The game's own formats give the right plate for the region in every case, with ETS2's layout tags and badges.

**Considered:** the region of the company's headquarters (the garage's is where the vehicle lives, and what a dealer there would register it in).

## 2026-11-25: Adding and copying coaches

**Decided:** Fleet's Coaches list (shown for any save with a coach career, even without a coach) has Add a coach…, also in the palette for coach careers: the same panel lists the coach dealer's ready-made coaches (`/def/vehicle/bus_dealer/<brand>/*.sii`, Coaches DLC, read with the truck dealers', `DealerTruck::is_coach`), with no garage to pick. A coach's panel has Copy coach. `save::buy_coach` and `save::copy_coach` put the coach only into `player.buses`: no garage, no profit log, `license_plate_type: bus`, its fields from the player's coach (else a truck) started as new, and a coach plate made the game's way for the headquarters' country.

**Why:** the owner bought a coach at the game's coach dealer and saved: the game had added it to `player.buses` and nothing else, its plate a Swedish coach plate (the headquarters are in Sweden).

**Considered:** a garage for coaches (the game keeps none); the coach's current city for its plate (a new coach has none until it's used).

## 2026-11-25: American Truck Simulator is supported in full

**Decided:** the notice that ATS support is new (on the start screen and on every page of an ATS save) is gone, for 0.4.0; the README names both games.

**Why:** every part of the editor reads ATS's own data, and the owner checked the edits in ATS (money and experience, dealers and agencies, garages, adding and copying trucks and trailers, a career without a truck or trailer of its own).

## 2026-11-25: The games' icons are in the repository; the window title names the game

**Decided:** each game's own icon (the 256-pixel one in `eurotrucks2.exe` and `amtrucks.exe`, as Steam shows it) is stored in `crates/app/assets/games/` and shown beside the open save's name at the top of the sidebar, in place of the yellow truck. The window title names the game after the save (`AMERICA SAVE · American Truck Simulator — Truck Save Editor (0.4.0)`). The README says the icons are the only SCS artwork included.

**Why:** the owner asked for it ("just store the icons in the repo"); with both games supported, which game a save belongs to should show at a glance, also on the taskbar.

**Considered:** reading the icons from the installed game's program at runtime (no artwork in the repository, but none without the game installed, and work for nothing the owner wants); the games' wide logos (`material/ui/logo`, still read at runtime for the start screen), which don't fit a square.

## 2026-11-25: World map leaves out the roads of map DLCs that aren't installed

**Decided:** `gamedata::keep_installed_roads` drops the map's roads whose nearest city area belongs to a city the installed game doesn't have, when the map is read; World map and Discover every road use what's left.

**Why:** ATS's `base_map.scs` holds the roads of states whose DLC isn't installed (Utah, Colorado, Wyoming, New Mexico …); the game's own map shows those states empty (checked with the owner, 2026-11-25), while World map drew their roads, and Discover every road would have marked them.

**Considered:** the map items' DLC markers (not worked out, and the nearest city answers the same question from data already read); a distance limit from installed cities (cuts roads off at arbitrary lines).

## 2026-11-25: A release's title can carry a headline

**Decided:** a `Headline:` line in the opening comment of `docs/release-notes/<version>.md` is added to the release's title by the release workflow ("Truck Save Editor 0.4.0: American Truck Simulator support"). Without one, the title is the name and version as before.

**Why:** a release with one big change should say so where the release list shows it; the title is still made by the workflow, so it can't slip.

**Considered:** editing the title by hand when publishing (the step that slipped before).

## 2026-11-25: Live: a plugin in the game tells the editor what's happening (prototype)

**Decided:** the editor can show the running game: the truck on the map, speed, fuel, the job, wear, and deliveries, fines and tolls as they happen (the Live page, and a live marker on every map). The game's own telemetry SDK gives this to plugins it loads from `bin\win_x64\plugins`, so there is a plugin: `crates/live-plugin` (`tse_live.dll`), which the Live page copies into the game's folder when asked, and removes again. The plugin sends a snapshot as one line of JSON ten times a second to whoever connects on `127.0.0.1:47227`; the editor keeps looking for it. Everything but the SDK's C interface lives in `crates/live` (the snapshot, the line format, both ends of the connection), tested without the game.

**Why:** the owner asked for it (a live dashboard first, live editing after). The SDK is the game's supported way in: it survives game updates, where reading the game's memory would break on each one. It is read-only by nature, which keeps "never lose a save" out of the question for this part.

**`unsafe`, in one crate:** the SDK is C (pointers, C strings, callbacks), so `live-plugin` alone leaves the workspace's `unsafe_code = "forbid"`, with every block explained, the structures' sizes checked at compile time as the SDK's headers check them, and no panics (one would end the game). The app and every other crate stay without.

**The connection:** loopback TCP from Rust's own library needs no `unsafe` and no new dependency on either side, and Windows doesn't ask about the firewall for `127.0.0.1`. The plugin reads nothing the editor sends. This is not "using the network" in the sense of `updates.rs`: nothing leaves the computer.

**Open (this is a prototype):** not yet run in the game. Releases are a single .exe, and the plugin is a second file the app looks for beside itself: how it ships (inside the .exe, or a zip) is undecided, so until then a downloaded release says the plugin file is missing. Money, XP and level aren't in the telemetry (they could be kept current from the last save plus the delivery, fine and toll events). Live needs a save open, since it's a page of the workspace. Both games running at once share one port: the second isn't heard.

**Considered:** shared memory between plugin and editor (`unsafe` in the app too); a named pipe (not in Rust's own library); reading the game's memory (breaks on every game update); watching the save folder for autosaves alone (nothing to install, but minutes old: still worth having as the fallback).

## 2026-11-25: The map draws roads as lines, from the map's nodes

**Decided:** `gamedata` reads the nodes of the game's map (`.base` sector files: a position, a rotation, the item behind and the item ahead) and makes a line for each road, from the node it's ahead of to the node it's behind, curved the way the nodes point (a Hermite curve, as the game lays roads). The map view draws those lines in its tiles; a road or junction without one keeps its dot. Roads as dots in the map's legend (kept in the settings) draws every road as a dot again, as before. A junction's own lanes are in its prefab's file, which isn't read: one with two ends is the curve between them, one with more a line from each end to their middle.

**Why:** the owner put the game's map beside ours: dots at each road's middle don't read as roads. On the 1.62 map 97 % of roads and junctions get a line; reading the map takes 2.8 s instead of 2.0 s (in the background, as before).

**Considered:** reading every item's full layout to find its nodes (dozens of item kinds, each changing between map formats: the reason items are recognised where they start instead); the prefabs' own files for junctions' real lanes (the next step if junctions look too rough); joining dots by nearness (wrong at every interchange).

## 2026-11-25: Live's plugin ships inside the .exe, and can be removed at any time

**Decided:** the app's build puts `tse_live.dll` inside the .exe (`build.rs`, when the plugin was built first, as `scripts/windows.sh` and CI do); Add the plugin writes it into the game's folder. This replaces "beside the .exe" from the entry above. Removing (and updating) works while the game runs: Windows won't delete a library in use but lets it be renamed, so the file is renamed to `tse_live.dll.removed` (the game only loads `.dll` files) and deleted the next time the editor looks once the game has let go. The plugin sends a version with every snapshot, so the editor can offer to update an older one.

**Why:** one file to download, nothing fetched from the network, and the plugin always matches the editor. Removing at any time was the owner's ask: the page only offered it before the game was heard, and a delete fails mid-game.

**Considered:** a separate download the editor fetches and checks against a fingerprint (more to build and to go wrong: offline, blocked, half-finished); a zip with both files (changes what a release is); a link for the player to download the plugin themselves (steps to follow, for something the editor can do in one click).

**Tried in game (owner, 2026-11-25):** removed while driving in ATS: the page says the running game keeps using it, and Live keeps working until the game closes.

## 2026-11-25: Live is map-first, at the top of the sidebar

**Decided:** Live is the sidebar's first entry (under a short heading of its own, since the kit's sidebar takes groups only), with what the game is doing beside its name. The page is the map, edge to edge (`MapView::bare`), following the truck, with cards over it (`ui::MapCard`): the speed against the limit as a road sign, fuel, rest and the clock; the truck's wear as bars; this session (driven, earned, XP, fines and tolls, counted by the plugin since the game started) with the newest events; the job along the foot as a bar from origin to destination. The road driven this session is drawn as a trail, and the job's destination is flagged. A Plugin menu and an Experimental tag are always on the page.

**Why:** the owner found it hidden under Map ("it's a lot more than a map"), and picked this layout from four designs (map first, a dashboard, the setup steps, the Plugin menu).

**Considered:** a dashboard of panels with the map as one of them (the map is the best part, and it was squeezed); the plugin's controls on Game settings (out of reach from where the player is when they want it gone).

## 2026-11-26: Regions without boxes

**Decided:** a page's regions are no longer bordered cards. `Section` has no border or background: regions are told apart by their titles, by space, and by a hairline between neighbours (`Divided::sections()`; `Divided::rows()` does the same for the rows of a list). Two other looks exist for a reason each: `.panel()`, a surface a shade off the page with a hairline around it (the theme's `group_box` colour; a fill with no line was tried first and read as a bright slab), for the one or two things a page leads with (Overview's money and level, the job in progress); and `.aside()`, the title beside the content, for settings. The change list, the empty state and Live's setup steps lost their frames the same way.

**Why:** every region being a box with the same thin border made pages read as wireframes, with nothing leading. The Design Guides ask for size, weight, spacing and separators before containers, and for emphasis to be scarce: with boxes gone, the filled panels are the emphasis.

**Panels too:** a side panel's groups are `Divided::groups()`. `Stat`'s numerals grew a size.

**Kept:** cards over a map (`MapCard`) keep their border and shadow, since they sit above other content; tables keep the kit's frame and stripes (frameless tables were tried the same day and the owner preferred the frame).

## 2026-11-28: Wrapped: a career as a story of pictures, drawn without a window (prototype)

**Decided:** a new crate, `crates/wrapped`, turns a save into a story: a run of 9:16 slides (distance, trucks, time, cargo, borders, the longest haul, fines, money, a driver class, a closing card), each a flat poster. It reads the numbers (`summary`), makes the map small enough to draw and routes each delivery along the driven roads as a trip (`Roads`), and draws a slide at a moment of its time to a pixel buffer (`Renderer`). Pictures leave as PNGs; a whole story leaves as a film (MP4, WebM or GIF) by handing the frames to ffmpeg, which the player has to have installed. `examples/wrapped.rs` builds the story in English for either game and writes it out, to try it on a copy of a save. Nothing in the app uses it yet.

**No wording in the crate:** a story is data (`Slide`, `Block`), and whoever builds it fills in every string. The example holds the English while the slides are tried out; in the app they become messages in `locales/`, in every language, as for any other text.

**Drawn on the CPU, with two new dependencies:** `tiny-skia` (paths, fills and strokes on a pixel buffer, PNG out; BSD-3-Clause) and `rustybuzz` (text shaping with the font's own kerning, and each glyph's outline; MIT). A slide at 1080 by 1920 draws in tens of milliseconds, the same code serves a preview, an export and a test, and it needs no GPU and no window, so it runs anywhere the tests do.

**A typeface of its own:** Schibsted Grotesk (SIL Open Font License 1.1), one variable font file in `crates/wrapped/assets/` with its licence beside it and in `THIRD_PARTY_NOTICES.md`. The slides are posters and set type far larger and heavier than the app's interface does.

**Trips are a guess, and say so:** a save records where a delivery started and ended, not the way it went. A trip is the shortest way between the two along roads the save says were driven; the pieces of driven road a ferry or a junction leaves unconnected are joined by their nearest points with links that cost more than a road and are never drawn. The cover replays the trips in the order they were made, and the driven roads no trip explains (free roaming, detours) arrive at the end.

**No dates:** a save counts game minutes and keeps career totals, so the story is of the whole career, not of a year. A year's story would need the totals kept from the year's start to compare with.

**Open (this is a prototype):** the page in the app (a preview, and Export as pictures or as a film), with its text in every language; whether ffmpeg is looked for only, or offered for download; the kinds of offence are named in the order the game's telemetry SDK lists them, which matched one real save's fines but isn't confirmed in the game; the film has not been made end to end yet (the machine it was written on had no full ffmpeg); the driver classes and their rules are a first draft; the licences list (`mise run licenses`) changes once the app depends on the crate.

**Considered:** the story as a web page the editor writes out and opens in the browser (it was prototyped that way first, and looks the same; but pictures and a film would then need a browser driven from the app, and the app couldn't show the story itself); drawing with GPUI and capturing the window (no way to draw off-screen at an exact size, and nothing for a film); the browser's own recording from a canvas (real time only, and no GIF or MP4 everywhere).

## 2026-11-28: Wrapped is a page, and its script and words are apart

**Decided:** Wrapped is a page in the sidebar's Career group, marked Experimental as Live is. It shows the story playing (the frame at the left, as tall as the page), with Previous, Play or Pause and Next beside it, and Export: pictures (a folder gets a PNG per slide, 1080 by 1920) and film (MP4, WebM or GIF, from a menu). The story is made from the session's preview of the save. The roads are joined into trips in the background, and so is every frame: the page keeps one renderer, lends it to the background for a frame and shows the newest one that came back. The story waits while the page isn't on screen.

**The script moved into the crate, behind two traits:** `wrapped::slides` decides which slides a career gets and what goes on each; every name comes from a `Names` (the game's own) and every sentence and formatted number from a `Words`. The app's `Words` reads `locales/` (English, Swedish, German and Polish, the last two machine-drafted like the rest of theirs), so the story follows the app's language and number style; the example's is plain English. One method per sentence, so each language orders its words and picks its plurals. This replaces "the example holds the English" in the entry above.

**Film needs ffmpeg, and says so:** ffmpeg is looked for once, when the page is made (on the PATH, or named by `TSE_FFMPEG`). Without it, Export film is disabled and the line under it says why and what to do.

**Why a page:** the owner asked for it in the app, reachable without a command line. A page is found, has a palette command and a `TSE_PAGE` name like every other, and the story needs the room.

**Open:** no UI integration test drives the page yet; a film has still not been made end to end; arrow keys for Previous and Next; where an export's pictures go is asked every time; the page's Polish and German text awaits the same native review as the rest.

**Considered:** a button on Statistics that opens the story in a dialog (a dialog is for a short decision, and the story wants the height); drawing each frame on the main thread (tens of milliseconds a frame: the window would stutter while it plays).

## 2026-11-28: Wrapped installs ffmpeg through winget when asked

**Decided:** when ffmpeg isn't found, the Wrapped page says what it is and offers Install ffmpeg (on Windows). The button runs `winget install --id Gyan.FFmpeg.Essentials --exact` in the background, without a console window, and looks for ffmpeg again when winget is done. ffmpeg is looked for on the PATH and, since a running program doesn't see a PATH that changed after it started, in the two places winget puts a portable program (`%LOCALAPPDATA%\Microsoft\WinGet\Links` and the package's folder under `Packages`), so Export film works straight after, without restarting the editor. Whether the install worked is whether ffmpeg is there afterwards. When it isn't, the page says what winget said and that ffmpeg.org has it too.

**Why:** the owner's players aren't developers: "install ffmpeg, then start the editor again" asks for a download page, an archive and the PATH. winget is Windows' own (part of Windows 11 and current Windows 10), checks what it downloads against the hash in its catalogue, installs this package for the current user without administrator rights, and can remove it again. The editor ships nothing of ffmpeg's and has no version or address of it to keep up to date.

**This uses the network, on a click:** until now only the update check did (`updates.rs`). Here it's winget that downloads, about 100 MB, only when the player presses Install ffmpeg, and the line under the button says so.

**Not run yet:** the install itself has not been tried (it changes the owner's PC, so it's theirs to press); the package was found in winget's catalogue, and the folder it's looked for in follows winget's documented layout, with a test on a made-up folder.

**Also (the same day):** Previous on the first slide plays it again from its start, and a click on the picture's left third goes back and anywhere else goes on, as stories work in the apps people know them from. The story isn't made before the game's data and its map are read: made earlier, it started playing without roads and was replaced mid-play when they arrived.

**Considered:** downloading an ffmpeg build ourselves into the editor's folder (an address, a version and a checksum to maintain, and an unpacker to add); shipping ffmpeg inside the .exe (about 100 MB more for a feature few use, and its GPL build's terms to meet); encoding in Rust without ffmpeg (a GIF is within reach and worth doing later, but MP4 is what people post, and an H.264 encoder is a large dependency with patents attached); opening the download page in the browser (still leaves the archive and the PATH to the player).

## 2026-11-28: Wrapped's text always fits, and a check proves it

**Decided:** every text on a slide has a rule for when it's too long. A name that can't wrap where it stands (a city, a truck, a cargo, a save's name, a driver class) gets smaller, down to 70 % of its size, and is then cut with an ellipsis; a number is never cut, it shrinks as far as it must; a paragraph keeps to a number of lines (a sentence five, a headline three, a caption two) and gets smaller if one word is wider than a line; a title takes two lines at most. The two labels at a slide's top share the line. A place's name on the map is cut to under half the width and moved in from the edge it would cross. Blocks that take the room that's left (a stack, the globe, the lights) keep a least height. `wrapped::check` draws every slide and reports blocks taller than the slide, text past an edge, text over text, and text that was cut.

**Tested where the words are:** the app has the story's words, so the app has the test: the story is written in every language, for both games, for seven invented careers (one per driver class, a career of one delivery, an empty one) with the largest numbers a career gets. With ordinary names nothing may be reported at all, so every sentence fits as written; with the longest names only cuts may be. A new language, or a reworded sentence, that doesn't fit fails the test by name.

**Why:** the owner found a save's name drawn over the game's, and a city pair off the edge of a slide. A slide is a picture people post: it can't be checked by hand for every save, language and game.

**Considered:** shrinking a whole slide's text until it fits (text sizes would differ from slide to slide, and the posters' rhythm goes); wrapping names onto more lines everywhere (rows of uneven height, and the ranking's type scale stops meaning anything).

## 2026-11-28: A Wrapped story's colour and slides can be chosen

**Decided:** the Wrapped page has two choices for the story, both kept in the settings (`wrapped_accent`, and a `wrapped_hide` line per slide left out): its accent colour, from seven swatches, and which slides it has, from a checklist of the slides this save's story can have. Choosing either writes the story again at once (the roads stay joined), and exports follow what's shown. A story keeps at least one slide: the last one shown can't be left out.

**Colours are four, and the rest is mixed:** a story is drawn in a dark, a light, an accent and an alert colour (`wrapped::Colours`). Quieter text, hairlines and the map's roads not driven are mixed from those, and a slide that is all one colour takes whichever ink reads on it, so a story stays of a piece and readable whatever the accent. Only the accent is offered for now.

**Swatches, not a colour picker:** the seven are all bright enough to point on the dark slides and to carry dark ink on the slides that are all accent. Any colour at all would let a story be made that can't be read (a dark accent on the dark slides).

**Also (the same day):** the line round the globe on the distance slide runs as the slide plays, a lap for every lap driven; even-width digits are made by the renderer (every digit gets the widest digit's room) and no longer asked of the font, whose own feature also widened the comma or full stop between a number's thousands.

**Considered:** choosing every colour (see above); themes of several colours picked together (more to design before it's worth it); the choices kept per save (a player's taste is the player's, not the save's).

## 2026-11-28: More of a Wrapped story to choose, on a page that fits the window

**Decided:** beside its accent and its slides, a story now has: Light (the dark and the light changed over; dark stays the usual), a title in place of the save's name, a language of its own (Same as the app, or any the app has), Hide bank balance (the business slide without what's in the bank; leaving the whole slide out is still the checklist's), and the "Made with" line at the closing card's foot, on unless turned off. All kept in the settings, like the first two.

**A light story is the same four colours:** dark and light change places, and everything mixed from them follows. An accent picked to stand out on dark is too pale to draw with on light (amber on white), so where the accent points on the story's ground (a figure, a driven road) it's moved towards the ink until it stands out; on the slides that are all accent it's used as it is.

**The story's language is the story's:** its words come through one place (`AppWords::text`), which reads the chosen language's messages or the app's, and its numbers are written in that language's style. The game's own names (cities, cargo, trucks) stay in the app's language: that's the one the game's data was read in.

**The page, at the window's smallest:** the controls are rows with their names in one column (Colour, Title, Language, Options, Slides), three regions with a hairline between, and no running text: what an export gives, what ffmpeg is and what the cover's trips are moved into tooltips. At 880 by 560 the story keeps its height and the controls scroll beside it; at the size the app opens in, everything shows at once.

**Considered:** Light as a second set of swatches (it's a choice of its own, not a colour); the story's language changing the game's names too (the game's data would have to be read a second time, in another language, for a story); the bank balance hidden by leaving the business slide out (it also drops what was earned and the best job, which people do want to show).

## 2026-11-28: Every Wrapped slide says whose it is and what made it

**Decided:** every slide carries two small lines in its foot's margin: the story's name at the left (the title the player gave it, or the save's name) and "Made with Truck Save Editor" at the right, in the slide's quiet colour. The cover leaves the name out of its foot: the name is its title. The line can't be turned off, and the closing card no longer repeats the name beside the game's at its top. This replaces the "Made with" option of the entry above.

**Why:** the owner's call: a slide is posted on its own, away from the rest, and each one that travels should say where it came from. In the margin, small and quiet, it's there to be found without competing with the slide.

**The page's rows:** a setting's name stands level with the middle of its control, and the Slides row's with its first line (it stood a few pixels low against every control).

## 2026-11-28: A Wrapped slide's foot names the editor and where to find it

**Decided:** the line at every slide's foot is the editor's name and an address: "Truck Save Editor · tse.leonlarsson.com". The address is a redirect on the owner's domain (a Cloudflare rule, 302) to the project's page on GitHub. This replaces "Made with Truck Save Editor".

**Why:** a picture can't carry a link that can be clicked, so what's on it has to be read and typed: short, and plainly the owner's. A redirect can be pointed elsewhere later (a page of its own, another domain) and every picture already posted follows.

**Considered:** the GitHub address itself (too long for a slide's foot); the owner's link shortener (short, but says nothing and reads as a tracking link); a domain of the product's own name (the better address, when the owner buys one: the redirect then points there, or the line changes).

## 2026-11-28: Wrapped isn't marked Experimental

**Decided:** the Wrapped page carries no Experimental tag beside its title, and the README doesn't call it experimental. It keeps the New tag in the sidebar. This replaces "marked Experimental as Live is" in the entry that made it a page.

**Why:** the owner's call. Live is marked because it was built without the game at hand and few have tried it; Wrapped only reads the save, was tried on real saves of both games while it was built, and can't harm one.

## 2026-11-28: The start screen opens on the game of the save opened last

**Decided:** the first time, the start screen opens on the game saved in most recently, as before. Once a save has been opened, it opens on that save's game from then on (`last_game` in the settings), on that game's most recently saved profile. A game picked on the start screen without opening a save isn't remembered.

**Why:** the owner saved once in the other game and the editor opened on it ever after, though they only ever edit the first. What someone did last in the editor says more about what they want from it than what they did last in the games.

**Considered:** always opening on Euro Truck Simulator 2 (wrong for whoever plays only the other); remembering the game picked on the start screen as well (a look at the other game's saves would then stick).

## 2026-11-28: Drivers are added from the save's own drivers for hire

**Decided:** the editor adds drivers to the company (`save::hire_driver`, `hiring.rs`): Add a driver… on Drivers and in the palette (a garage with a free driver slot and a driver, the most skilled chosen to begin with), Add a driver in a garage's panel (the most skilled, in one click) and Fill the garages (a driver for every free slot, the most skilled to the slots whose truck has none). A driver is one the save already holds for hire: it moves from `economy.drivers_offer` or `driver_pool` to `player.drivers` with an entry in each list alongside, takes a garage slot (one with a truck and no driver first), gets the garage's city as hometown and `training_policy: 1`, and one event due now (`param: 3`), as a hired driver with nothing to do has. Driver Manager (`screen.driverman`) comes off the locked screens when the company has a hired driver. Nothing is paid. In the session it's `Pending::hired`, applied after the added trucks; removing a driver added since the save was loaded takes the addition back instead of removing the driver. The wording is "add", as for trucks: "hire" and "buy" sound like money leaves.

**Why:** hiring in the game means driving to agencies and paying for each; players filling many garages asked for it in one step. Every save looked at (both games) holds the full set of drivers from the start and nothing but the list, the slot and those few fields differs between one for hire and a hired one, so the edit is small and uses only what the game wrote itself. A driver's number is what gives it a face and a name in the game, so none are invented: when the save's drivers are all hired, the editor says so (a company with many large garages has more free slots than the save has drivers).

**Considered:** making new `driver_ai` units beyond the save's (no face or name for them, and nothing says the game accepts more); also adding a truck for each new driver in Fill the garages (the owner's call: kept separate, Add a truck… and Copy do that); maxing their skills on the way in (Max all drivers is there already); drivers for hire that were hired once before (`state` with bit 31 set: left to the game, since what the bit asks of it isn't known); leaving the event out (untested either way; with it, an added driver has the same shape as one the game left idle). Not yet tried in game.

## 2026-11-28: One garage, or the picked ones, filled with drivers and trucks

**Decided:** a garage's panel and the bar over picked garages have Fill with drivers (the same fill as Fill the garages, kept to those garages: `save::fill_plan` takes them) and Fill with trucks… (the Add a truck panel without the garage list: the truck chosen from the dealers' stock goes into every free truck slot of those garages, each with a plate for its garage's country, as one change). Trucks first, then drivers, gives each new truck a driver, since a driver takes a slot with a truck first. A document now keeps its highest anonymous id (`Document::unused_nameless_ids` read every unit's id on each call), and a bought truck's parts are shared between the trucks of one fill.

**Why:** the owner's ask: filling garages one truck and one driver at a time is the slow part of building a company. Several hundred trucks in one change made the preview, which is rebuilt after every change, take seconds; with the id kept, a thousand trucks apply in a fraction of a second.

**Considered:** a copy of a truck the player owns as the one to fill with (the owner's call: later; Copy to a garage does one at a time); a fill of every garage with trucks from the palette (the list's Pick every row does that); drivers and trucks in one button (two steps say what each adds, and each can be undone on its own).

## 2026-11-28: French and Spanish, and no language is marked as a draft

**Decided:** the app speaks French (`fr.ftl`) and European Spanish (`es.ftl`) too, translated from `en.ftl` with the terms checked against the game's own French and Spanish text (its `locale.scs`: Offres de traction, Agence de recrutement, Siège social, Point d’intérêt; Mercado de transportes, Agencia de empleo, Oficina central, Mirador, the skill names). Both address the player informally (tu, tú). French writes numbers `2 480 350`, Spanish `2.480.350`. In French, Cancel and Undo are both Annuler, as in Windows, so a sentence that names Undo writes « Annuler (Ctrl+Z) ». A save slot and a garage slot have a word each (emplacement and place; ranura and espacio), where English has one.

No language is called a draft any more: the notes saying German, Polish, French and Spanish await a native speaker's review are gone from the files, the README and `TODO.md`. This replaces "marked for review" in the German and Polish entry (2026-11-22).

**Why:** the owner's call: two more of the game's large player languages. No review is planned, so a notice promising one says nothing true: the languages are there, and corrections come as any other fix does.

**Considered:** the game's Spanish where it is itself untranslated (Hazardous Cargo in American Truck Simulator, Ecodriving as a skill's title): Mercancías peligrosas and the game's other word for the skill, Conducción económica, are used instead; Latin American Spanish as a second file (the game has `es_la`; one file until someone asks); the game's French word for a garage slot (emplacement, which the save slot already has here).

## 2026-11-28: Live's map can tilt like a sat nav, and every part of Live can be hidden

**Decided:** Live has a settings menu (the gear beside Plugin, or Live settings in the palette), kept between sessions. Its Tilted map turns the map with the truck and shows the ground from behind and above it while the map follows the truck: a pinhole camera 40° below the horizon, far enough back that at the truck a pixel is as many metres as the zoom says, the truck low on the screen. Roads only: the same lines as the flat map, drawn as shapes on every frame (sorted by distance into a few bands of width, fading out far ahead), since tiles are flat pictures. Names, markers, the trail and the flag go through the same projection. It zooms from closer in (2.5 m a pixel) and not as far out (12 m a pixel), and goes flat again when the map is dragged or shows the whole map. Each of Live's panels (speed, fuel and rest, this session, truck wear, the job) and each thing on its map (roads driven and not, the road driven this session, the job's destination, city names, garages, viewpoints, photo trophies, the truck where the save left it) has a box in the same menu.

The running game's truck now glides between the positions the game sends (ten a second) over a tenth of a second, on every map, so the truck and a map following it move smoothly instead of in steps; a jump farther than a trail's gap (a ferry, quick travel) isn't glided.

**Why:** the owner's ask, from a player's feedback: a sat-nav view of the road ahead, and a page each player can strip down to what they use. Drawing the roads near the truck as shapes takes a few milliseconds a frame (the debug build, in a city), which a tilted view needs anyway: it changes with every move and turn.

**Considered:** buildings or terrain (GPUI draws in two dimensions; a renderer of our own isn't worth it); tilting the flat map's tiles (a picture can't be drawn in perspective); a tilt for World map too (it doesn't follow a truck, so there's no "ahead"); lane guidance (the game's telemetry has no route and no lanes, so it would mean planning routes ourselves from the map's files: left for later).

## 2026-11-28: Tilted map follows the truck when turned on, and moves into place

**Decided:** turning on Tilted map also makes the map follow the truck, close in: it only tilts while following, so with Follow player off the switch seemed to do nothing (the owner's first try). Between flat and tilted, the map turns, tilts and zooms into place over twice the theme's slow duration with its move easing (one camera that goes from straight down and north up, which draws exactly as the flat map does, to the tilted view); it snaps while dragging, on Whole map, and when the system asks for less motion. The editor looks for a new snapshot every 15 ms instead of every 100 ms (looking only as often as the plugin sends showed some late and skipped others), and the truck's glide to each position lasts as long as the wait for it did, so it never stops between positions. The theme's unchecked switch track was the accent colour, so an off switch looked on; it's grey now, as the kit has it.

**Why:** the owner tried it in the game: the tilt didn't show, the movement felt laggy, and the switch read as on when off.

## 2026-11-28: Live's map settings are independent, and say "you", not "truck"

**Decided:** Live's settings menu has three switches for its map while it follows the player, each on its own: Tilted map (seen from behind and above), North up (off: the map turns as the player drives, tilted or flat), and Centred on you (off: the player sits low on the map with more of the road ahead), shown only when the map is tilted or turning, where there's an ahead. A setting that doesn't apply is hidden, not greyed out. Defaults: not tilted, north up (the map as it was), centred. Vehicle wear and Where you last saved start hidden; once the player changes what's shown, the settings file keeps the whole list (`live_hidden_chosen`). The labels say "you" and "vehicle", since buses and other vehicles drive too. A map that's tilted or turning draws its roads as shapes through one camera, with the tilt and the turn each moving into place on their own. This replaces North up when zoomed out, and the tilted map's own sub-settings, from the entries above.

**Why:** the owner's call, after trying it: north up and a flat map that turns are both wanted without a tilt, and greyed-out switches under an off one only added clutter.

## 2026-11-28: Tilt is a slider

**Decided:** Live's Tilted map switch is a Tilt slider, from flat (looking straight down) to 80° back (10° below the horizon: steeply tilted, the horizon shows inside the map; the owner's call, a matter of taste), shown as "Flat" or the angle. Names and markers end where the roads fade out, or far-off cities would line up along the horizon. The map follows the slider while it's dragged, and the setting (`live_map_tilt`, 0 to 1) is kept when it's let go. At zero it's the flat map, and Centred on you hides as it did with the switch off. This replaces the switch in the entry above.

**Why:** the owner's ask: how far the map leans is a matter of taste, and the camera already draws every angle in between (its tilt moves through them).

## 2026-11-29: Live's map back to its first shape, with only what earned its place

**Decided:** the map view went back to how it was before 2026-11-28, and only these came back on top, each in its simplest form: the Tilt slider and North up (one camera, which at no lean and no turn draws exactly as the flat map does), closer zoom while leaning or turning, the glide between the game's positions, the panel and layer switches, names and markers ending where roads fade, and the softer gold for driven roads in the dark theme. Roads through the camera are lines as thin as the flat map's, only thinning with distance, so a leaning map reads as the map seen at an angle. The vehicle is always in the middle. The trail draws only the part in view, and only as many of its points as the zoom can show, so a long session doesn't slow every frame. Tests keep the number style per thread, so a test going through every language no longer changes the numbers another test reads. This replaces Centred on you, the wide rounded roads, and the clipping of lines, from the entries above.

**Why:** the owner's call after trying it: the map had strayed from what already looked good (the roads read as tubes), and the code had grown by a second way of drawing roads. What stays is what was liked.

**Considered:** keeping the wide roads for close zoom (they are what read as tubes); Centred on you as a setting (the owner prefers the middle, so it's one setting fewer).

## 2026-11-29: Live's map reverted; only its settings menu stays

**Decided:** the map view, the Live page, the settings and the wording went back exactly to how they were before 2026-11-28, and two things came back on top: Live's settings menu (the gear beside Plugin, and Live settings in the palette) with a box for each panel and each thing on the map (Vehicle wear and Where you last saved hidden at first), and North up (off: while following, the map turns as the vehicle drives, and it zooms no farther out than 12 m a pixel). Every map now draws its roads as smooth lines whenever it's zoomed in to 12 m a pixel or closer (and always while turned, since tiles are laid north up), as wide on screen at every zoom; tiles stay for farther out, where lines would mean most of the map's roads on every frame, and for Roads as dots. Tiles are drawn for fixed zoom levels and scaled between them, so close in their roads showed jagged and thinner or thicker than the lines of the turned map beside them. Lines are drawn in shapes of at most 8,000 points each: GPUI numbers a shape's corners in 16 bits, and a shape over that limit fails to build and draws nothing (a full-screen window's undriven roads did). This replaces every entry about the tilt, the slider, Centred on you, closer zoom, the glide and the softer gold from 2026-11-28 and 2026-11-29. Kept from that work as well: grey off-switches in the theme, the number style kept per thread in tests, the fake drive along real roads for development (`TSE_LIVE_FAKE=drive`), the `zoom` script step, and new positions picked up within 15 ms.

**Why:** the owner's call: none of the tilted looks tried (thin lines, wide bands, bands with an edge) was good enough, and a known-good map with a small diff is worth more than a nearly right tilt. A tilt can come back later as its own piece of work, starting from the variants tried here.

## 2026-11-29: The app is driven on an unseen screen

**Decided:** `scripts/drive.sh` (and so `scripts/screenshots.sh`) runs the dev build on Xvfb, a virtual X screen nobody sees, when it's installed: the app connects to it over X11 (GPUI's Linux build has both X11 and Wayland; it uses X11 when `WAYLAND_DISPLAY` is unset), draws with the software Vulkan driver it already used under WSLg, and Xvfb keeps its screen in a file (`-fbdir`, XWD) that `scripts/xwd-to-png.py` turns into the picture (plain Python, no modules). Pictures are the same 1238 × 758 as before. Without Xvfb it falls back to WSLg, as before, and says so.

**Why:** the owner's ask: under WSLg the app's window opened on their desktop and moved their windows about while they worked.

**Considered:** having the app capture itself (GPUI can't read its window back, and it would need code in the app); a headless Wayland compositor (weston, also an install, with more parts); keeping WSLg with the window moved off-screen (WSLg doesn't draw what's off every screen, so there's nothing to capture).

## 2026-11-29: Releases build from CI's cache and wait for CI instead of testing

**Decided:** the release workflow no longer runs the tests. A `ci` job beside the build waits for CI's run on the tagged commit (pushed to `main`) and fails when there is none or it failed; the draft (and its attestation) needs it. CI's Windows job and the release build share one rust-cache (`shared-key: windows`): CI writes it, and only from pushes to `main`; the release only reads it. CI's Linux job now tests and lints `hashfs`, `gamedata` and `wrapped` too, which only the release run had tested.

**Why:** the owner's ask: the 0.7.0 run took well over ten minutes. The app pulls in 575 crates (nearly all through GPUI), and the release compiled them all twice (the test build and the release build), from a cache of its own that had gone stale, on a Windows runner; CI had already tested the same commit minutes before.

**Security:** what a release is built from is only ever compiled by this repository's own workflows on `main`, which only the owner pushes to: a pull request's runs can't write a cache that `main` or a tag reads (GitHub keeps them to the pull request), and the release never writes one. The attestation still names the workflow and commit.

**Considered:** no cache for releases (the safest, but every release compiles 575 crates); keeping the tests in the release (they repeat CI's on the same commit, and the `ci` job keeps the guarantee).


## 2026-11-30: A theme of the player's own

**Decided:** every colour of the editor can be changed, for light and dark apart (Settings: Theme, Edit theme…, and Edit theme in the palette). A side panel lists all of them (about 140), grouped, with a search and a Changed filter; each has a colour picker, its colour as `#RRGGBB`, and Reset once changed. A change shows at once, in the mode shown now; the panel's Light and Dark switch the app's appearance, so what's changed is always what's seen. Copy theme puts the theme, light and dark, on the clipboard as one line of JSON (`{"version":1,"light":{…},"dark":{…}}`); Paste theme takes it back (words around it are fine, unknown names and unreadable colours are left out), asking first when it would replace colours already changed. Reset theme… (asks first) and Reset settings put every colour back.

**Only what was changed is kept** (`theme_light` and `theme_dark` lines in `settings.txt`), by the kit's names for its colours (`sidebar.background`, `button.primary.hover.background`): the names of a GPUI Kit theme file. The player's colours are put into our `truck.json` theme as if the file said them, and that theme applied, so a colour the kit takes from another (buttons from Primary) follows it as in any theme file, and the colours left alone follow the app's own when it changes.

**The list comes from the kit's types** (`ThemeConfigColors` for the names, `ThemeColor` for what each is now), so a kit upgrade brings its new colours, under Other until a group claims them. A name that changes nothing (`group_box.title.foreground` in 0.10.0) isn't offered; a test checks each of the kit's colours has exactly one name.

**Names, not translated labels:** a colour is shown by its name in the theme file, the same name the shared text holds (one idea, one name), and the groups have words in every language. 140 labels in six languages would be words nobody reads twice.

**Considered:** a few colours only (background, text, accent: the owner asked for every one); a theme file to save and open (a line of text is easier to share in a chat or a forum post); themes kept per save (a player's taste is the player's).

**Also (the same day):** `truck.json` had colour names the kit never read, copied from the kit's own example theme (`link.foreground`, `progress_bar.background`, `slider.bar.background`, `drag_border`, `description_list_label.*`). The two that meant what the kit already did are renamed to its names (`progress.bar.background`, `slider.background`: the same amber Primary gave them); the rest are removed, since renaming them would have changed links and description lists from how 0.7.0 showed them. A test checks every colour in `truck.json` is one the kit reads, and another that Light and Dark, shown through the themes, are exactly `truck.json` applied as it is: every colour and its background, the corners, the shadows and the size, as in 0.7.0.

**Also (the same day): presets.** Three themes come with the app (`themes/presets/`, in the shared text's form, so one can be copied, changed and shared like any other): Old Steam (olive and gold, as game launchers looked in the early 2000s), Acid (lime on black, bone white for light) and Retro (mustard and burnt orange on slate, sun-faded cream for light). Presets, a menu beside Copy theme, puts one in place of the theme; it asks first only when that would lose colours the player changed (a preset left as it is can be picked again, so it doesn't ask). Settings names the preset in use. Acid and Retro have names of their own, being loose takes on the looks of current games, not likenesses. Old Steam and XP are named after what they recall, as theme names commonly are (renamed from Classic green and Classic blue the same day), and the theme panel says each is an unofficial look, not made or endorsed by its makers. A test checks every preset reads whole.

## 2026-11-30: A theme is one set of colours, light or dark

**Decided:** this replaces the two entries above about a theme of the player's own and its presets. A theme is no longer a light half and a dark half: it's one set of colours, light or dark. The built-in themes are Light and Dark (the app's own, `truck.json`), Old Steam, Acid, Acid light, Retro and Retro light (`themes/presets/`, one file each). Appearance on Settings is one menu: Same as the system, or any theme always. Same as the system shows a theme for when the system is light and one for when it's dark, each chosen from the themes of that mode. The sidebar's light and dark switch shows the other of those two, from then on always.

**Your own themes:** a built-in theme isn't changed. The first change to one of its colours makes a copy, "Acid (custom)", which is shown where Acid was chosen and takes the change; it's named on the theme panel, and deleted there (asked first; where it was chosen, the theme it was made from is). It keeps only what it changes from the theme it was made from, so a colour's Reset goes back to Acid's colour, not the app's. Paste theme adds the pasted theme as another of your own and shows it, so it never replaces anything and needs no asking. Reset settings leaves your themes alone: they're things made, not choices. Reset settings and themes…, beside it, deletes them as well (asked first, saying how many; off, saying why, when there are none).

**Shared text, version 2:** `{"version":2,"name":"…","mode":"dark","colours":{…}}`, every colour the theme changes from the app's own theme of its mode. A first version's text (light and dark halves) still pastes, as its dark half.

**Wrapped keeps its own colours:** its seven accents and Light, not the app's theme. A story is a picture people post, and some themes would make a poor one. Each swatch now says its colour's name on hover (and to a screen reader), in the app's language: the colour alone doesn't tell everyone which it is.

**The sidebar's button** opens the same theme menu as Settings (Same as the system, then every theme), where it was a light and dark switch: with presets and themes of the player's own, a switch could only guess which theme it led to (Retro led to plain Light). The palette's Switch light or dark mode stays, and switches within a theme's family: Retro to Retro light, a theme of the player's own to the other mode of the one it was made from, Old Steam (dark only) to the system's choice for light.

**Shape and size:** a theme also has its corners (controls', and dialogs' and notifications'), whether buttons and fields cast shadows, and its size (the kit's base text size, 14 to 18 pixels, which spacing follows, so it scales the whole window). Named as a GPUI Kit theme file names them (`radius`, `radius.lg`, `shadow`, `font.size`), shared in the theme's text under `shape`, kept as `own_shape` lines. Every theme sets all four when it's shown, the app's own values where it says nothing: the kit keeps what a theme doesn't set from the theme before, so square corners would have outlived their theme. Old Steam and Acid are square and flat, Retro rounder.

**XP** joins the presets (light, no dark version): beige windows, a light blue sidebar with white selected rows, blue buttons, light blue row selection, a green progress bar, slightly rounded corners, as desktops looked in the early 2000s. 

**Controls that stay put:** in the theme panel, every Reset is always there, off until its colour or part of the shape is changed (appearing moved the step buttons beside it out from under the pointer, and misclicks followed); a shape's value is as wide for "0 px" as for "24 px"; and a step that would pass a limit is off (`StepButtons::can_step`; the buttons go into the kit's group through `children`, since its `child` sets every button's disabled state to the group's). The panel keeps a gutter on its right for the kit's scrollbar, which is drawn over the content, and is that much wider; a test keeps every preset's scrollbar track see-through, as Old Steam's wasn't.

**Gradients:** a colour the kit draws as a background (`apply_background_color!` in its `theme/schema.rs`: buttons, selected rows, the sidebar's selected row, table and list headers, tabs, the progress bar, the scrollbar's handle …) can be a gradient, `linear-gradient(180deg, #A, #B)`, checked by the kit's own reader; any other colour takes a colour only (the kit would drop a gradient there for its default). In the theme panel, each colour that can be one has a Gradient checkbox: on, the row's picker is the first colour, and a line under it holds the colour it fades to and its direction (Top to bottom, Left to right); off, it's its first colour again. Turned on, it starts as a fade to a shade a little darker (lighter, near black), so the change shows at once. Picking a gradient's first colour keeps it a gradient. The contrast test checks both ends of a gradient. The outline buttons most of the app uses take their background from the input colour, so they stay plain. XP uses them: a white-to-blue selected sidebar row, glossy blue buttons, white-to-beige table headers, a green progress bar.

**Bevels:** a theme's shape can raise buttons, a light edge top and left and a dark one bottom and right (`bevel`, the app's own key: the kit ignores it). The kit can't draw this (its shadow under a button is fixed, and a theme only turns it on or off), so every button in the app is made by `ui::button`, which adds two inner shadows, see-through white and black so they light and shade any colour, when the theme shown has bevels. Text fields, dropdowns and buttons that open a menu of choices (the theme, a language: `ui::dropdown_button`, with the kit's caret) are sunken the same way, the other way round (`ui::input`, `ui::select`). A bevelled control's border is see-through, so the bevel is its edge, a pixel wide on every control alike (drawn over the bevel, an outlined button's border hid it, and a borderless one showed it twice as wide). Its colours are the theme's: `bevel.light` and `bevel.dark`, colours of the app's own beside the kit's (`themes::APP_COLOURS`), listed in the theme panel with them and again under Bevels (Light edge, Dark edge), see-through white and black unless a theme says otherwise. A dialog's buttons come from the kit too: every dialog's foot is `ui::confirm_footer` (Cancel, and one action that sends the dialog's own Confirm, as Enter does) or `ui::dialog_footer` with `ui::dialog_cancel`, never the GPUI Kit's default footer, which builds its buttons itself. A test fails on a GPUI Kit button, field, dropdown or default footer built outside `ui/`. What the GPUI Kit draws with no way in stays flat: a side panel's close button, a notification's, the palette's search field. Old Steam has bevels in the old launchers' own grey-green and dark olive. Considered: patching the kit's button (a fork to keep up with weekly releases).

**Contrast:** a test checks every preset's text against what it's drawn on (4.5 to 1 for text, 3 to 1 for the accent drawn as marks), as WCAG counts it. The first presets failed it in places the owner found (Old Steam's gold sidebar row) and others: Old Steam's selected rows are now a sunken olive with gold text and its buttons gold with dark text; Acid light's buttons and marks are black with lime text, since lime can't be read on bone white, and its sidebar is light, since one quiet grey can't read on both bone white and black; Retro light's orange is deeper.

**Considered:** pairs of light and dark (the first try: Light and Dark were presets in all but name, a theme of one look carried a copy of itself, and Edit theme had to say which half it changed); one slot for the player's own theme (pasting one would have replaced it); Wrapped's colours from the theme (tried the same day as an eighth choice beside the swatches, and taken out: the swatches are enough for now).

**Also (the same day): Acid taken out.** Acid and Acid light weren't interesting enough to keep; the built-in themes are Light, Dark, Old Steam, XP, Retro and Retro light. A theme of the player's own made from Acid (or Acid light) is read as made from Dark (or Light), keeping its own colours.

**Also (the same day): Night cab.** A preset to show what themes can do, third in the list after Light and Dark: a navy dashboard with amber instruments, amber gradient buttons and level pickers, a progress bar fading amber to orange, a warm-to-navy selected sidebar row and gradient table headers. Tried beside it the same day and left out: High contrast, Motorway and Terminal. The built-in themes are Light, Dark, Night cab, Old Steam, XP, Retro and Retro light.

## 2026-11-30: Maps leave out the roads a truck can't drive

**Decided:** World map and Live leave out the roads and junctions the game's own map hides, which are the ones a truck can't drive (side streets that end at a town's edge, roads beyond the yellow crosses). One setting, kept and on by default: "Hide roads you can't drive" in Live's settings (under North up, noted as somewhat experimental), and the "Roads you can't drive" filter in World map's legend (off by default); both change the same setting. Shown, those roads are drawn faintly under the rest.

**How they're known:** a road item's head flags (four bytes, 52 bytes into the item) mark it hidden from the game's map with bit 1 of their fourth byte; a junction's or other prefab's, with bit 1 of their third byte (`gamedata::hidden_roads`). On the 1.62 map that's 162,191 of 335,623 roads and junctions, read a few seconds after the map. Checked against roads already driven, which are drivable by definition: in two saves, fewer than 2 in 10,000 of the driven roads and of the driven junctions carry the marks. In game (the owner, around Malmö, Copenhagen and Rotterdam), roads with them had the yellow crosses, and the maps matched the game's.

**Considered:** a road's "no AI traffic" flag (bit 6 of the head flags' third byte) was on one blocked road the owner found, but also on several per cent of driven roads (yards, car parks); its "GPS avoid" flag (bit 4 of its own fourth flag byte), and roads cut off from the rest of the network (found through the nodes), also on driven roads; gates that are always closed (item type 49, type in the low two bits of its flags) are 23 on the whole map and block next to nothing. None of them is reliable enough alone. Discover every road still adds every road, these too: changing it is a decision of its own.

## 2026-12-01: Simplified Chinese, with its own line breaks and a system font for the slides

**Decided:** the app speaks Simplified Chinese (`zh-CN.ftl`, code `zh-CN`, the game's `zh_cn`), translated from `en.ftl` with the terms taken from the game's own Chinese text (货运市场, 司机介绍所, 观光点, 纪念照, the skill names). It addresses the player as 你, writes numbers as English does (`2,480,350`), and puts a space between Chinese and a number or a Latin word, none around a name the game gives in Chinese. Rank is 头衔, since the game's 等级 is already Level. A player who asked for it on GitHub reviews it on the pull request.

Chinese has no spaces to break lines at, so where a line may break is worked out in one place, `wrapped::line_break` (at spaces, and between Chinese, Japanese and Korean characters, never before a closing ，。） or after an opening （“): Wrapped's slides and the app's tooltips both use it, and a tooltip counts a Chinese character as two letters' room. GPUI breaks and finds fonts for Chinese itself. Wrapped's typeface has no Chinese, so a slide sets what it lacks in a font the system has, read once when first needed: Microsoft YaHei on Windows (every copy has it), Noto Sans CJK on Linux. That also draws a Chinese city or company name on a slide in any language, which showed as boxes before. Game data now follows the language the app speaks, so `TSE_LANGUAGE` shows the game's names in that language too.

**Considered:** `zh` as the code (the game also has Traditional Chinese, `zh_tw`, which would want its own); a Chinese font built into the program (Noto Sans SC is some 10 MB, more than the rest of the program's fonts and pictures together, for what every Windows already has); leaving Chinese out of Wrapped's languages (it works, so there's no reason to).

## 2026-12-01: A chosen segment is semibold, without a bar

**Decided:** `ui::segment` marks the chosen option with semibold type over the kit's shade (pressed in, in a theme with bevels), and nothing more. The bar in the primary colour along its foot, added the same day, is gone: the owner found it looked off, and the semibold already keeps the choice from resting on colour alone.

**Considered:** a short bar under the words only (it read as an underlined link and crossed the descenders on small buttons); a filled, raised pill for the chosen one. In dark themes the shade is faint, so the weight carries most of it there.

## 2026-12-01: The save as text, edited through the change list

**Decided:** All data has a Text view beside Values (`pages/save_text.rs`): the slot's `game.sii` and `info.sii`, and the profile's `profile.sii`, as they would be written (with the changes not saved yet), in the GPUI Kit's code editor (line numbers, Ctrl+F search, virtualized: a 500,000-line save shows in well under a second). Asked for in issue #1.

**Editing goes through the change list.** The text can be typed into; Apply compares it with the file, value by value (`save::compare_text`, no UI and no disk), and each difference becomes a change like any other: `game.sii`'s values are All data edits (Values shows them, Revert puts them back), and a list made longer or shorter, and `info.sii`'s and `profile.sii`'s values, are kept apart (`Pending::file_edits`). They're counted, listed in the save dialog, undone in one step, and written only by Save, with its backup. Each value keeps its shape, as in Values (`save::check_shape`, moved there from the page). Units and fields stay as they are, in their order: a unit added by hand points nowhere the game looks, and one removed leaves ids pointing at nothing. Anything Apply can't take is refused with its line, and the cursor goes there. A value typed that another change also sets (Max all, a panel) is said to be overridden after Apply, since those are applied after All data's edits and win. While the text is edited, the save's own changes don't replace it, and the file switch is off.

**Import…** reads a file (text, or the game's binary or encrypted form), tells by its units which of the three it is, puts its text in as an edit and applies it: so a copy edited elsewhere comes back as changes to review, and a file of another save (or of this one before the game saved again) is refused, since its units differ. Not "replace the save with this file": that would skip every check, and nobody could see what changed.

**Save a copy…** writes the text shown as `game.txt`, `info.txt` or `profile.txt` (in Documents or the folder used last): `.txt`, so it opens in a text editor and can't take a save's place by mistake.

**profile.sii never shows its World of Trucks login** (`save::without_login`, shared with the profile copy): the user name and encrypted password are emptied in the text and in a copy, since copies are what people post when asking for help, and Apply refuses a change to them, so the login is written as it was. Considered: a confirmation each time the profile is shown (it gets clicked through, and then the login is on screen and in copies anyway).

**Considered:** the text read-only (the first version, the same day); the game's own `g_save_format "2"` setting (it makes the game write text saves itself), which could be a switch on Game settings later.

## 2026-12-02: Experience or a skill opens the Skills screen

**Decided:** `save::unlock_earned_screens` also takes the Skills screen off `economy.screen_access_list` (`screen.skills`) once the truck career has any experience or any skill, and the coach career's (`screen.bus.skills`) once it has any coach experience or coach skill. It adds to the 2026-11-25 entry, "Earned screens open when a save is written".

**Why:** issue #3: Skills couldn't be clicked in the game. The game opens the screen when a career first levels up while driving; a new career given experience or skills in the editor never does, so the screen stayed locked with points to spend.

**Considered:** opening it only from the first level (needs the game's level table, which the save crate doesn't have; a career with some experience but below level 1 just sees the screen with nothing to spend); emptying the two entries (`""`), as the issue suggests (leaves blank names in the list; removing them is what the game does).

## 2026-12-02: The backups folder can be chosen

**Decided:** Settings' Backups section has Choose folder… beside Open folder (issue #5), and Use the usual folder once one is chosen. The folder picked is a setting (`backups_dir`; none means `%AppData%\Truck Save Editor\backups`, as before), but backups never go straight into it: they go in a folder of the editor's own inside it, `Truck Save Editor backups` (`workspace::backups_in`; the same name in every language, as it's a path, and picking that folder itself means it). `workspace::backups_root` gives that folder wherever a backup is made, listed or restored, and Settings shows it, so the player sees where backups really go. A folder whose backups folder would be inside any place the game or Steam keeps saves (each Steam account's cloud folder `…\remote`, the game's folder in Documents, folders of profiles the player added; `save::save_folders`) is refused, saying why, as is one that can't be written. The checks apply to the folder backups would really go in. When the backups folder used until now holds any, a dialog asks whether to move them or leave them; moving (`save::move_backups`) copies every file first and deletes the originals only once all are copied, and a move that fails takes back its copies and changes nothing. Reset settings keeps the folder.

**Why:** some players keep their saves' backups on another drive, or want them out of a small system drive. A picked folder may be a drive or Documents, full of the player's own files: with a folder of the editor's own, moving and listing backups only ever touch backups, and backups aren't mixed in among the player's files; one already there (a reinstall, switching back) is simply used again. Steam Cloud uploads whatever is in a profile's cloud folder and the game reads every folder in `profiles` as a profile, so backups must stay out of both. Backups left behind are found again by choosing that folder.

**Considered:** keeping backups straight in the folder picked (moving them would move everything in it, the player's files too); always moving the backups (a slow drive or a full one turns a setting into a long wait); never moving them (the list empties with no word why); listing backups from every folder used before (more to explain than it helps); resetting the folder with the other settings (its backups would disappear from Backups).

## 2026-12-02: Saving still waits for the game to close (tried, and why)

**Decided:** the editor keeps refusing to write while the game runs, as "2026-11-21: Safe saving is part of the product" says. Issue #4 asked to drop that for the player's own saves; it was built (PR #8) and tried in the game (owner, game 1.62.3.3), and closed unmerged.

**What the game does:**
- **Steam Cloud profile:** a save the game had just made, written by the editor while the game ran, was missing from the game's load list until the game restarted (then it was there, with the change). The running game reads saves through Steam, and Steam's record of the files (`remotecache.vdf`: size and checksum) still described them as the game wrote them.
- **Profile on this PC:** the first load of the edited save showed the change; after a second edit of the same save, loading it again (from the pause menu, from the main menu, and after picking the profile again) kept giving the first version, while the file on disk had the new one. `game.log.txt` shows every load as `<MEMFILE><UFS>/home/profiles/…/save/<slot>/game.sii`: the game keeps a copy of each save file it has read, by its path, until it restarts. The one load that worked was the first read of that path in the session (the profile had just moved out of Steam Cloud, so the path had changed).

So an edit made while the game runs reaches it only by chance, and a save the game makes from its old copy throws the edit away without a word. That's exactly what "never lose a save" is there to prevent.

**Considered:** allowing it for profiles on this PC with "load it from the game's menu" (works only for a save the game hasn't read yet in the session); telling the player to pick the profile again first (tried: doesn't clear the copy); writing into a new save folder the game hasn't read (untried, and the game's list may not show it until it rescans).

## 2026-12-02: Saving while the game runs, when the game will read it

**Decided:** replaces "Saving still waits for the game to close (tried, and why)" above, and the running-game part of "2026-11-21: Safe saving is part of the product". While the game runs, a save the player made, in a profile on this PC, can be saved (and saved over, and restored from a backup) **when the game hasn't loaded it since it last saved it**. Each case is refused with its reason, and Save is off, saying why:
- **The game has the save loaded** (`save::game_has_loaded`): "Save over this save in the game, then open it here again". In Save over another…'s list the save shows, but off, with the reason.
- **Slots the game writes itself** (autosaves, the quicksave, the save before a convoy: `save::game_writes_slot`): the game would write over them.
- **Profile changes** (company or profile name, its text edits, Profile tools), and the game's settings: the game writes those when it exits. When the changes include the profile, nothing is saved, since a slot written without them would be half the save.
- **Anything in Steam Cloud**: the game's list follows Steam's record of the files until it restarts.
- **Save as new slot**: whether a running game lists a new folder is untried.

After saving, the dialog says to load the save from the game's menu, and that changing it again means saving over it in the game first.

New, and true with the game closed too: a save that changed on disk since it was opened (the game saved over it) isn't written over (`save::changed_on_disk`, from `game.sii`'s time as read, or as the editor last wrote it). Every way of saving is off with the reason, "Open it again".

**How the game behaves:**
- Since 1.50 it keeps every file it reads in a cache by path, until it restarts. SCS staff said so on their forum, adding that changes made with the game running weren't considered, "aside of saving".
- A save the game makes clears its copy, so the next load reads the file. That's the workflow issue #10 describes: save in the game, edit, load, and save in the game again before the next edit.
- The editor can tell whether that order held, from two things:
  - `game.log.txt` (beside `profiles`, new every start) logs every load with the slot's path and the time since start (`Loading save. Type: 5, slot: 2, path: <MEMFILE><UFS>/home/profiles/<profile>/save/2/game.sii`).
  - The slot's `preview.tga` is written by the game with every save and never by the editor.
- The game has the save loaded when the log shows a load of it later than its last save (`crates/save/src/running.rs`).
- The game's start time comes from its process, so the log's times are known to a few seconds. A save must come at least 10 seconds after a load to count as after it. Anything that can't be told (no log, or an older one) counts as loaded.

**Why:** issue #10 (and #4 before it). Restarting the game for every edit is the biggest annoyance in the editor, and the reason for it holds only in the cases still refused. PR #8 allowed it without knowing about the cache, and its in-game test found the second edit lost. Knowing when the game re-reads a save turns "by chance" into a rule the editor checks before writing.

**Considered:**
- A tip ("save in the game before each edit") with no check: it relies on players reading it, and gets it wrong without a word.
- A plugin that clears the game's cache by patching it in memory: fragile across game versions, and not ours to do to the game.
- Making every write change the file's size: the cache is by path, so size doesn't matter.

**Tried in the game (owner, 2026-12-03, game 1.62.3.3, a profile on this PC):**
1. The game saved a slot; the editor changed its money and saved; loading it in the game showed the change.
2. A second change without saving in the game: Save was off, with the reason.
3. After the game saved over the slot, the editor refused the old changes ("changed since you opened it"). The game had rewritten `preview.tga` with that save.
4. Opened again, changed and saved; loading it in the game showed the new change.

## 2026-12-07: Live's map in a window of its own

Live's map can open in a second window (`pages/live_map_window.rs`): its button beside Follow player, or the palette. It's the first window besides the editor's own.

- **It's the same map, with settings of its own.** A second `MapView` on the open save, following the truck. North up, what the map shows and which of Live's panels sit over it are its own (`map_window_*` in the settings file), chosen in the same menu as Live's: a stream may want only the speed over the map while Live shows everything. It starts as the map alone. The panels are Live's, drawn by the Live page (`LivePage::render_panels`), so they look and behave the same.
- **Its controls show only while it's in use** (the active window, or the pointer over it). Issue #13 asked for the map as an OBS source: a window capture while you drive should show only what was chosen.
- **Clicks don't open panels there.** No room for them, and nothing should light up under the pointer in a capture. Dragging and the wheel still move and zoom.
- **It closes with the save** (Live's page goes, and takes the window with it). Closing the editor's own window quits the editor even while it's open: GPUI would otherwise keep the app running on the map window alone.

**Considered:**
- NDI output (what #13 first asked for), and a local web page for a browser source. Both need the map drawn without a window, since GPUI can't read back what it drew: a second renderer. The reporter said a window works for OBS.
- Hiding the controls behind a setting: one more setting. Showing them only while the window is in use does the same without one.

## 2026-12-07: GPUI's profiler is on, for the Live log's hangs

The app builds GPUI Kit with its `profiler` feature. It records the work done on the main thread (task polls with where they were spawned, input, each window's draw and each view's part in it, handing frames to the system), and `App::start_hang_monitor` reports any piece of it that held the thread too long. The Live log (`TSE_LIVE_LOG`, `live_log.rs`) starts the monitor and writes each hang of 150 ms or more, with what did it. Without the log, nothing reads the record.

**Why:** issue #13's map "only updating a couple of times a minute". The owner's logs showed the editor's main thread stalling for up to a second while it sat behind the game, with the plugin sending on time. The code that runs there is quick, so only a record of everything on the thread can say what held it. A test on Windows with a stand-in for the game (`crates/live/examples/fake_game.rs`) and media keys pressed showed no stall: the game has to be running.

**Considered:**
- Timing our own code only: done first (the per-second lines), and it showed the stalls are elsewhere.
- Sampling the main thread's stack from another thread: needs `unsafe` and platform calls, which the app doesn't allow.
- A separate diagnostic build with the feature: players who see the problem would need a special build. The record's cost is small next to drawing a frame; if that turns out otherwise, it moves behind a build option.

## 2026-12-07: Live's log is a switch in Settings, and GPUI's profiler is off again

Live's log (`live_log.rs`) is turned on in Settings (Live log), not by `TSE_LIVE_LOG`: a player reporting a problem with Live can make one and attach it. It's off unless turned on, starts and stops as the switch changes, and goes to `live-log.txt` next to the settings, the run before's kept as `live-log.old.txt`, so it never holds more than two runs (about 1 MB an hour each). Nothing from a save goes in it.

GPUI Kit's `profiler` feature is off again, and with it the log's hang lines (this replaces the entry before). The hang monitor did its job in testing: it showed that a stall while driving was Windows taking a frame while the game kept the graphics card busy, not the editor's own work. In a release, a record of every piece of work kept all the time for a log that's nearly always off didn't belong. The log still shows a stall: a map's gap between frames, beside how long the editor's own laying out and drawing took. Considered: keeping it (a few clock readings a task; the hang lines name the cause), and asking Windows for a higher graphics priority for the editor (what streaming tools do; a save editor shouldn't take the graphics card from the game).

## 2026-12-07: Live's logs are a folder, a file for each run

Live's log (`live_log.rs`) goes in a folder of its own next to the settings, `Live logs`, a file for each run of the editor named by when it started, in local time as backups are (`2026-12-07 20-41-05.txt`). This replaces `live-log.txt` and `live-log.old.txt` from the entry before. A player finds the drive a report is about by its date and attaches that one file. A file stops at 10 MB (about eight hours of driving) and the log goes on in a new one, and the newest ten files are kept, so the folder never grows past about 100 MB however long the log is left on. Considered: two files with a size limit (simpler, but older runs are lost after one restart and the files don't say when they're from).

## 2026-12-09: Quick start can unlock buying trucks online

Quick start has a choice, Unlock buying trucks online (`save::open_online_dealer`), as issue #11 asked: it takes `truck.eshop` (buying online), `truck.eshop.used_trucks` and `truck.dealer_map` (the map of truck dealers, where Buy online is; shut in a career with no truck yet) off `economy.screen_access_list`, for any career. The game opens buying online by itself once a career owns enough trucks (its `truck_count_for_online`: 5 in ETS2, 3 in ATS), even with `truck.eshop` still on the list (tried in ATS with five trucks, 2026-12-09), so this is for a career with fewer, and it isn't one of the screens a save earns (`save::unlock_earned_screens`). Tried in ATS on a career with no truck (a dealer found): it bought one truck online and one used; and in ETS2 on a career with no truck and no dealer found, with Unlock every dealer: every dealer showed on the map, and a truck was bought. Each time the game carried on unlocking the rest as for a first truck. It's the one thing the editor opens that the career hasn't earned, kept to Quick start, which already unlocks every dealer and agency for a fresh career; the rule against chasing the game's locks (2026-12-02, Coach Mode after the first job) is about locks that open after a little driving, which buying enough trucks isn't. The map only lists dealers found, so the choice needs one, or Unlock every dealer ticked with it, and says so otherwise. Considered: opening buying online with enough trucks on every save (the first version of this PR; the game already does it); a fixed five (ATS asks three).

## 2027-01-01: A truck in 3D, drawn by the editor from the game's own models (`model3d`)

The panel of a truck or coach shows it in 3D, with its paint and parts as they'll be after saving. A new crate, `model3d`, reads the game's model files (`.pmg`, `.pmd`, `.mat`) from the installed game through `hashfs` and draws them to pixels on the processor, as `wrapped` does its slides. Nothing from the game is in this repo, and a vehicle whose files aren't there (a mod's) says so.

**Why not the graphics card:** GPUI has no way for an app to draw its own 3D. A second renderer beside it would be a large dependency. One vehicle on the processor takes tens of milliseconds, in the background, which is enough to turn it with the mouse.

**Considered:** pictures of each truck (can't show paint or parts), and the game's own dealer pictures (the same).

## 2027-01-01: Changing parts goes by the game's own rules for what fits

Change parts… offers what the game's definitions say fits the vehicle as it is:

- A part is known by its definition's unit name, which its file name needn't match. `suitable_for` and `conflict_with` list unit names.
- `suitable_for` is read as one of each kind named being there. Read as any one of them, it also holds for nearly every part on real vehicles, so the stricter reading is the safe one.
- A part's `overrides` go on with it, in the same change, and `defaults` go where a part the swap took away is needed.
- A slot the chassis or cabin names in its `defaults`, or the model in `require`, can be changed but not emptied.
- Parts with no name are never sold by the game. They aren't offered, and only follow others.
- Only parts from the game and the DLCs the save was made with are offered. The one a vehicle has stays listed wherever it's from.
- What's mounted on a part (lights on a bar) stays where the new part has the same place for it.

The game has no names for its slots, so each shows its part's picture and name, grouped by area. Not offered yet: another chassis or cabin, name plates, and the lights on a bar themselves. Parts of other truck models aren't offered: nothing shows the game accepts them.

Copied parts and paint (`save::Outfit`) go on trucks of the same model only, from any save written by the same version of the game's format, as units of their own. Plates, wear, mileage and driver stay.

## 2027-01-01: A job in progress can be sent somewhere else

Issue #15 asked for a new career's first job to end where it starts. Change destination… changes the job's `target_company` and nothing else: the distance and pay agreed stay as they were. Considered: working out a new distance and pay (the game settles both when a job is taken, and changing them would make it another job).

## 2027-01-01: Trailers in 3D too, a larger view, and our own names for the part slots

- Trailers are drawn like trucks: the game describes them the same way, with the body on the chassis's `body` place. A container trailer shows its chassis only, since the game has no model for the container until there's a load.
- A part made for the one that's swapped out (the grille a chrome bumper brought) is swapped too, for one that fits, the same name first: the new part often doesn't say which goes with it, and without this it couldn't be chosen at all. `BACK=1` with `draw_truck` checks that every swap can be swapped back.
- A trailer that pulls others (a double, a B-double, one with a dolly) is drawn with the whole row, each in its own paint: the game's models say where they join (`s_hook` at the back of one, `hook` at the front of the next).
- In a side panel the wheel scrolls the panel until the picture is clicked, and again once the pointer leaves it. In the larger view and Change parts… it always zooms.
- The part slots have names of our own now (this replaces "each shows its part's picture and name" above). In the first test, two lists that both said "Plastic" couldn't be told apart. Each name was checked against the game's pictures of that slot's parts or where they sit on the truck. A slot we have no name for (a later update's, say) is called Other part.

## 2027-01-01: One thank-you, after the third save

The support button says Support the creator, not Buy me a coffee: someone who doesn't know that site couldn't tell what the button was for. Its tooltip names the site.

After the third save, a small window says the editor is free and offers the same button. It's shown once, ever, and resetting the settings doesn't bring it back. It waits for a moment with nothing else open. Only its X and its two buttons close it, not Escape, Enter or a click beside it: shown once, it could be gone before it's seen. The page behind it fades nearly away (GPUI can't blur). Considered: on the first start (the editor has done nothing for the player yet), a notification (gone before it's read), and asking again every so often (nagging). The README, GitHub's Sponsor button and the foot of every release's notes have the link too.
