# English text for Truck Save Editor.
#
# Fluent format: https://projectfluent.org/fluent/guide/
# One idea, one name: if a word is used for something here, use the same word everywhere.
# Numbers passed as $count pick the plural form; amounts arrive already formatted.

## Start screen

start-choose = Choose a save to edit
start-looking = Looking for your saves…
start-none-title = No saves found
start-none-body = None of the places below has a profile of the game. If you play on this PC, start the game and save once: the list updates when you come back to this window. If your saves are somewhere else, such as a backup or another drive, add that folder.
start-look-again = Look again
start-your-saves = Your saves
start-game-saves = Saved by the game
start-game-saves-hint = Autosaves and quicksaves. The game replaces them as you play.
start-game-saves-more = { $count ->
    [one] Show one more
   *[other] Show { $count } more
}
start-game-saves-fewer = Show fewer
start-showing-cloud = { $count ->
    [one] One save in “{ $name }”, kept in Steam Cloud, so it's the same on every PC you play on.
   *[other] { $count } saves in “{ $name }”, kept in Steam Cloud, so they're the same on every PC you play on.
}
start-showing-local = { $count ->
    [one] One save in “{ $name }”, kept on this PC only.
   *[other] { $count } saves in “{ $name }”, kept on this PC only.
}
start-profile-empty-title = No saves in “{ $name }” yet
start-profile-empty-body = Save once in the game and it shows here. The list updates when you come back to this window.
start-folders = Where saves are looked for
start-folders-description = The game keeps each profile in Steam Cloud or on this PC, whichever its profile settings in the game say.
start-folders-missing = { $count ->
    [one] Also looked in one folder that isn't on this PC
   *[other] Also looked in { $count } folders that aren't on this PC
}
start-folders-missing-hide = Hide the folders that aren't there
start-folder-added = Added by you
start-folder-profiles = { $count ->
    [one] One profile
   *[other] { $count } profiles
}
start-folder-empty = No profiles
start-folder-missing = Not there
start-folder-no-steam = Steam wasn't found on this PC
start-folder-show = Show the folder
start-folder-remove = Stop looking here
start-folder-add = Add a folder…
start-folder-drop = Or drop a save or profile folder on this window.
start-folder-choose = Choose a folder with saves
start-folder-not-saves = No saves or profiles in { $path }. Choose the game's profiles folder, one profile's folder, or one save's.
start-slot-missing = { $count ->
    [one] Needs a DLC or mod that isn't installed
   *[other] Needs { $count } DLCs or mods that aren't installed
}
start-slot-number = Slot { $number }
start-slot-search = Search by name or slot
start-profile = Profile
start-profile-search = Search profiles…
profile-place = { $name } · { $place }
profile-game-place = { $name } · { $game } · { $place }
start-game-detail = { $profiles ->
    [one] One profile
   *[other] { $profiles } profiles
} · { $saves ->
    [one] one save
   *[other] { $saves } saves
}
start-game-none = Not found on this PC
location-steam-cloud = Steam Cloud
location-this-pc = This PC
location-loose = A save on its own

## Lists

list-separator = { ", " }

## Save slot names (for saves without a name of their own)

slot-unnamed = Unnamed save
slot-autosave = Autosave
slot-autosave-drive = Autosave while driving
slot-autosave-job = Autosave at a job
slot-quicksave = Quicksave
slot-multiplayer-backup = Before convoy

## How long ago

time-just-now = just now
time-minutes-ago = { $count ->
    [one] 1 minute ago
   *[other] { $count } minutes ago
}
time-hours-ago = { $count ->
    [one] 1 hour ago
   *[other] { $count } hours ago
}
time-days-ago = { $count ->
    [one] 1 day ago
   *[other] { $count } days ago
}
time-weeks-ago = { $count ->
    [one] 1 week ago
   *[other] { $count } weeks ago
}
time-months-ago = { $count ->
    [one] 1 month ago
   *[other] { $count } months ago
}
time-years-ago = { $count ->
    [one] 1 year ago
   *[other] { $count } years ago
}

## Sidebar and pages

sidebar-new = New
sidebar-career = Career
sidebar-company = Company
sidebar-map = Map
sidebar-advanced = Advanced
page-overview = Overview
page-fleet = Fleet
page-garages = Garages
headquarters = Headquarters
headquarters-pick = Pick a city
page-drivers = Drivers
page-map = Map
page-cities = Cities
page-world-map = World map
page-gallery = Gallery
page-all-data = All data
switch-save = Switch save

## Header

header-subtitle = { $game } · { $place }
changes-count = { $count ->
    [0] No changes
    [one] 1 change
   *[other] { $count } changes
}
discard = Discard
save = Save
save-open = Save…
details-open = Details…
settings-open = Settings…
game-settings-open = Game settings…
saving = Saving…

## Opening, closing and saving

opening = Opening “{ $name }”…
open-failed = Couldn't open “{ $name }”
close-unsaved-title = Close “{ $name }” without saving?
close-unsaved-body = { $count ->
    [one] Your change will be lost.
   *[other] Your { $count } changes will be lost.
}
close-unsaved-confirm = Close without saving
quit-unsaved-title = Quit without saving “{ $name }”?
quit-unsaved-confirm = Quit without saving
save-confirm-title = Save changes to “{ $name }”?
cancel = Cancel
save-as-new-slot = Save as new slot
save-as-new-slot-tooltip = Write the changes into a new slot and keep this one as it is.
save-as-new-slot-loose = This save is on its own, outside a profile, so there's no profile to add a slot to.
save-as-new-slot-running = Close the game first: a new save may not show in the running game's list.
new-slot-name = { $name } (edited)
saved-as-new-title = Saved and checked as “{ $name }”
saved-as-new-body = “{ $original }” is unchanged. You're now editing the new slot.
save-confirm-note = A backup of the slot is made first, and the save is read back and checked after writing.
save-confirm-running = The game is running. After saving, load this save from the game's menu (saving over it in the game first would throw the changes away). To change it again after loading it, save over it in the game, then open it here again.
save-running-game-slot = The game is running, and it writes this save itself as you play. Close the game to save it here, or use Save over another… to keep the changes in one of your own saves.
save-running-profile = The game is running, and some of these changes are to the profile (such as the company name), which the game writes when it exits. Close the game to save them.
save-running-cloud = The game is running, and this profile is in Steam Cloud: the game reads its saves through Steam, so it only sees a change after it restarts. Close the game to save.
save-running-loaded = The game has loaded this save since it last saved it, and keeps that copy until it saves over it or restarts, so it wouldn't see these changes. Save over this save in the game, then open it here again and make the changes.
save-changed-on-disk = This save has changed since you opened it: the game saved over it. Saving these changes would throw that save away. Open it again and make the changes there.
save-over-slot-games-own = The game writes this one itself
save-over-slot-loaded = Loaded in the game: save over it there first
save-confirm-cloud = This profile is in Steam Cloud: if Steam asks which copy to keep, choose the one on this PC. Save as new slot is off, because the game only lists saves it made itself; to keep this save as it is, save over another one instead.
save-prepare-failed = Couldn't prepare the save
save-no-backup-folder-title = Couldn't save
save-no-backup-folder = There's no folder to keep backups in, so nothing was written.
save-over-other = Save over another…
save-over-other-tooltip = Write the changes over another save of this profile and keep this one as it is. Works with Steam Cloud.
save-over-pick-title = Save over which save?
save-over-pick-body = The one you pick is backed up, then replaced by “{ $original }” with your changes. It keeps its name. “{ $original }” stays as it is.
save-over-confirm-title = Replace “{ $name }”?
save-over-confirm-body = “{ $name }” is backed up first, then replaced by “{ $original }” with your changes, under its own name. “{ $original }” stays as it is, and you carry on editing “{ $name }”.
save-over-confirm = Replace it
save-over-no-backups = There's nowhere to keep the backup, so nothing was written.
saved-over-title = Saved over “{ $name }” and checked
saved-over-body = “{ $original }” is unchanged. You're now editing the other save.
duplicate-tooltip = Duplicate…
duplicate-cloud = On Steam Cloud the game only lists saves it wrote itself, so a copy made here wouldn't show in the game. Save to a new slot in the game, or copy the whole profile as a local one (Profile tools).
duplicate-loose = A save on its own has no profile to put a copy in.
duplicate-title = Duplicate “{ $name }”?
duplicate-body = A copy, “{ $copy }”, goes in a new slot of the profile. “{ $name }” stays as it is.
duplicate-confirm = Duplicate
duplicate-name = { $name } (copy)
duplicated-title = Duplicated as “{ $name }”
duplicated-body = “{ $original }” is unchanged.
duplicate-failed = Couldn't duplicate “{ $name }”
saved-title = Saved and checked “{ $name }”
saved-backup = The previous version is in Backups.
save-failed = Couldn't save “{ $name }”
save-profile-failed = The save was written, but the company name couldn't be: it's still waiting to be saved

## Warnings

newer-game-warning = This save is from a newer version of the game than this editor has been tested with. Everything the editor doesn't understand is kept as it is, but check your changes in the game, and keep the backup.

## Undo and redo

undo = Undo
redo = Redo
save-tooltip = Review the changes and save (Ctrl+S)
undo-tooltip = Undo (Ctrl+Z)
redo-tooltip = Redo (Ctrl+Shift+Z)

## Jobs

page-jobs = Jobs
jobs-summary = { $count ->
    [one] 1 job offer
   *[other] { $amount } job offers
}
jobs-offers = Job offers
jobs-keep = Keep every offer a week
jobs-keep-tooltip = Make every job offer last at least a week of game time, so the one you want is still there.
jobs-kept-week = Kept for at least a week
jobs-table = Job offers
jobs-search = Search by city, company or cargo
jobs-filter-my-garages = From my garages
jobs-filter-urgent = Urgent
jobs-filter-no-ferry = No ferry
column-from = From
column-to = To
column-cargo = Cargo
column-distance = Distance
column-expires = Expires
column-urgency = Urgency
job-place = { $company }, { $city }
job-urgency-standard = Standard
job-urgency-important = Important
job-urgency-urgent = Urgent
new-job-open = Make a job…
new-job-title = Make a job
new-job-description = Puts a job on the freight market when you save: from a company that ships the cargo to one that takes it, on a trailer the game already carries that cargo on.
new-job-from = From
new-job-cargo = Cargo
new-job-to = To
new-job-trailer-label = Trailer
new-job-pick = Choose…
new-job-company = { $company }, { $city }
new-job-cargo-on = { $cargo } · { $body }
new-job-trailer = { $body }, { $chassis } · { $count ->
    [one] 1 unit
   *[other] { $count } units
}
new-job-add = Add the job
new-job-added = The job goes on the market when you save
new-job-incomplete = Choose where from, the cargo, where to and the trailer.
new-job-no-route = There's no offer between these cities to take the distance from, and the map isn't read yet.
new-job = New job
new-job-before = None
new-job-after = { $cargo }, { $from } → { $to }
job-expires-in = { $minutes ->
    [one] in 1 minute
   *[other] in { $minutes } minutes
}
job-expires-in-hours = { $hours ->
    [one] in 1 hour
   *[other] in { $hours } hours
}
job-expires-in-days = { $days ->
    [one] in 1 day
   *[other] in { $days } days
}
job-expired = Expired
job-ferry = { $distance } · ferry

## Detail panels

detail-truck = Truck
detail-coach = Coach
detail-trailer = Trailer
detail-driver = Driver
detail-garage-in = Garage in { $city }
detail-about = About
detail-gone = This is no longer in the save.
part-engine = Engine
part-transmission = Transmission
part-cabin = Cabin
part-chassis = Chassis
part-body = Body
part-wheels = Wheels
repair-all-parts = Repair everything
fill-tank = Fill the tank
driver-from = From { $city }
driver-now-in = Now in { $city }
driver-max = Max this driver
garage-empty = None
garage-make-large = Make it large
garage-buy-large = Buy it, large

## Filters

filter-count = { $shown } of { $total }
filter-no-matches = Nothing matches
filter-no-matches-body = Try a different search, or clear the filters.
drivers-none = No drivers hired yet
drivers-none-body = Add a driver here, or hire one at a recruitment agency in the game.
jobs-none = No job offers
jobs-none-body = The game fills the job market as you drive; this save has none yet.
filter-clear = Clear filters
fleet-search = Search by model, plate or garage
fleet-filter-worn = Needs repair
fleet-filter-no-garage = No garage
fleet-filter-yours = Yours
fleet-yours = Yours
garages-search = Search by city
garages-filter-owned = Owned
garages-filter-not-large = Not large
drivers-search = Search by city
drivers-filter-not-maxed = Not maxed
map-search = Search by city
map-filter-not-visited = Not visited
map-filter-dealer-locked = Dealer not found yet
map-filter-recruitment-locked = Agency not found yet

## Quick start

quick-start = Quick start
quick-start-open = Quick start…
quick-start-description = The usual changes for a fresh career, in one go. Start a new profile in the game, open its save here, and pick what you want. One Undo takes it all back, and nothing is written until you save.
quick-start-rich = Rich start
quick-start-everything = Everything unlocked
quick-start-money = Set money
quick-start-hq-garage = A large garage in { $city }
quick-start-apply = Apply
quick-start-no-coaches = This save has no coach career (Coaches DLC).
quick-start-no-hq = This save has no headquarters city yet.
quick-start-hq-large = Your headquarters garage is already large.
quick-start-needs-game = Needs the game installed on this PC: its data says which cities have them.
quick-start-online-dealer = Unlock buying trucks online
quick-start-online-dealer-open = You can already buy trucks online.
quick-start-online-dealer-needs-dealer = Needs a truck dealer found first: tick Unlock every dealer too.

## Settings

page-settings = Settings
page-game-settings = Game settings
settings-language = Language
settings-language-description = The app's language. The game's own names (cities, cargo, ranks) follow it when the game has them in that language.
settings-appearance = Appearance
settings-appearance-system = Same as the system
theme = Theme
theme-edit = Edit theme…
theme-edit-palette = Edit theme
settings-appearance-description = The editor's theme: one always, or one for when the system is light and one for when it's dark. Changing a theme's colours makes it your own, and a theme can be shared as text.
settings-theme-for-light = When the system is light
settings-theme-for-dark = When the system is dark
theme-builtin-light = Light
theme-builtin-dark = Dark
theme-old-steam = Old Steam
theme-xp = XP
theme-retro = Retro
theme-retro-light = Retro light
theme-night-cab = Night cab
theme-copy-name = { $theme } (custom)
theme-pasted-name = Pasted theme
theme-description = Every colour of the theme shown. A change shows at once.
theme-built-in = A built-in theme. Changing a colour makes a copy of it, your own.
theme-unofficial = An unofficial look in the style of an older app, not made or endorsed by its makers.
theme-name = Name
theme-copy-tooltip = Copies the theme shown as one line of text to share.
theme-paste-tooltip = Adds a theme shared as text, from the clipboard, to your themes.
theme-added = Theme added: { $theme }
theme-delete = Delete theme…
theme-delete-built-in = Built-in themes can't be deleted.
theme-delete-confirm-title = Delete "{ $theme }"?
theme-delete-confirm-description = Its colours are gone for good: copy it first to keep them. Where it was chosen, { $based_on } is shown instead.
theme-delete-confirm = Delete
theme-search = Search colours
theme-changed = Changed
theme-colour-changed = { $colour } · changed
theme-reset-colour = Reset
theme-copy = Copy theme
theme-copied = Theme copied
theme-paste = Paste theme
theme-not-a-theme = The clipboard doesn't hold a theme. Copy one with Copy theme, then paste it here.
theme-group-shape = Shape and size
theme-shape-radius = Corners
theme-shape-radius-large = Corners of dialogs and notifications
theme-shape-size = Size of text and spacing
theme-shape-shadows = Shadows under buttons and fields
theme-shape-bevels = Bevels on buttons and fields
theme-colour-gradient = Gradient { $from } → { $to }
theme-gradient = Gradient
theme-gradient-to = Fades to
theme-gradient-to-colour = The colour { $colour } fades to
theme-gradient-down = Top to bottom
theme-gradient-across = Left to right
theme-bevel-light = Light edge
theme-bevel-dark = Dark edge
theme-shape-pixels = { $value } px
theme-group-general = General
theme-group-accents = Accents
theme-group-status = Status
theme-group-buttons = Buttons
theme-group-lists = Lists and tables
theme-group-navigation = Sidebar and tabs
theme-group-controls = Controls and charts
theme-group-palette = Palette
theme-group-other = Other
settings-game = Game folder
settings-game-description = Where { $game } is installed. The editor reads level tables, names and icons from it, and never changes anything there.
settings-game-found = Found automatically
settings-game-picked = Chosen by you
settings-game-not-found = Not found. Choose the folder the game is installed in.
settings-game-not-game = That folder doesn't hold the game: it has no def.scs.
settings-game-choose = Choose folder…
settings-game-automatic = Find it automatically
settings-backups = Backups
settings-backups-description = A backup of a slot is made every time you save it, kept here, outside the game's folders.
settings-backups-open = Open folder
settings-backups-change = Choose folder…
settings-backups-change-tooltip = Keep backups in another folder, such as one on another drive.
settings-backups-choose = Choose a folder for backups
settings-backups-default = Use the usual folder
settings-backups-default-tooltip = Keeps backups in { $folder } again.
settings-backups-inside-saves = That folder is inside { $folder }, where the game keeps saves. Backups there could be uploaded by Steam Cloud or taken for a profile by the game: choose one outside it.
settings-backups-not-writable = The editor can't write in that folder. Choose another one.
settings-backups-moving = Moving backups…
backups-move-title = Move the backups to the new folder?
backups-move-body = The backups made so far are in { $folder }. Move them along, or leave them there: backups left behind don't show in Backups until that folder is chosen again.
backups-move = Move backups
backups-leave = Leave them there
backups-moved = Backups moved to { $folder }
backups-move-failed = Couldn't move the backups: they're all still in { $folder }, and new ones still go there
game-settings = In the game
game-settings-description = Settings of the game itself, in its config.cfg. The file is backed up before each change.
game-settings-console = Developer console (open it in the game with ~)
game-settings-convoy = Convoys of up to { $count } trucks
game-settings-running = Close the game to change these: it writes its settings when it exits.
game-settings-none = The game's settings file wasn't found. Start the game once, then come back.
game-settings-failed = Couldn't change the game's settings: { $error }
settings-updates = Updates
settings-updates-description = The editor can ask GitHub whether a newer version is out. That's the only time it uses the internet, and nothing about you or your saves is sent. Updating is downloading the new version and replacing the .exe; your settings and backups stay.
updates-not-checked = Not checked yet.
updates-checking = Checking…
updates-up-to-date = You have the latest version ({ $version }).
updates-available = Version { $version } is available.
updates-download = Download…
updates-failed = Couldn't reach GitHub. Check the connection and try again.
updates-check-now = Check now
updates-check-on-start = Check when the editor starts
updates-banner = Version { $version } is available
updates-sidebar = Update to { $version }…
update-dialog-body = You have version { $current }. Download takes you to GitHub, where you can get the new version.
update-skip = Skip this version
update-later = Remind me later
settings-live-log = Live log
settings-live-log-description = For reporting a problem with Live. It holds timings only, nothing from your saves.
settings-live-log-on = Write Live's log
settings-live-log-open = Open folder
settings-reset = Reset the editor
settings-reset-description = Puts the editor's settings back as they were the first time: language, theme, the game folder, folders added on the start screen, and checking for updates. Your themes, saves and backups stay as they are.
settings-reset-button = Reset settings…
settings-reset-confirm-title = Reset the editor's settings?
settings-reset-confirm = Reset
settings-reset-themes-button = Reset settings and themes…
settings-reset-themes-none = You have no themes of your own to delete.
settings-reset-themes-confirm-title = { $count ->
    [one] Reset the editor's settings and delete your theme?
   *[other] Reset the editor's settings and delete your { $count } themes?
}
settings-reset-themes-description = { $count ->
    [one] Puts the editor's settings back as they were the first time, and deletes the theme you made or pasted, for good: copy it first to keep it. Your saves and backups stay as they are.
   *[other] Puts the editor's settings back as they were the first time, and deletes the { $count } themes you made or pasted, for good: copy any you want to keep first. Your saves and backups stay as they are.
}
settings-reset-themes-confirm = Reset and delete
settings-about = About
settings-version = Version { $version }
settings-source = Source code on GitHub
licences-open = Open-source licences
licences-title = Open-source licences
licences-description = The editor is built with code from other projects, under their licences. First the code adapted for it, then every library inside the editor, with its licence (open one to read it).
settings-not-affiliated = Not affiliated with or endorsed by SCS Software.

## Command palette

palette-open = Commands…
palette-shortcut = Ctrl+K
settings-shortcut = Ctrl+,
palette-placeholder = Type a command or a page…
palette-group-pages = Go to
palette-group-actions = Actions
palette-group-app = Save and app
palette-go = { $page }
palette-max-truck-skills = Max all truck skills
palette-max-coach-skills = Max all coach skills
palette-all-adr = { $game ->
    [ats] All hazard classes
   *[other] All ADR classes
}
palette-repair-trucks = Repair all trucks
palette-repair-coaches = Repair all coaches
palette-repair-trailers = Repair all trailers
palette-refuel-all = Fill every tank
palette-save = Save…
palette-buy-all-garages = Buy every garage, all large
palette-upgrade-owned-garages = Upgrade owned garages to large
palette-discard = Discard changes
palette-theme = Switch light or dark mode
report-problem = Report a problem…
support = Support the creator
support-tip = Like the editor? Leave a tip on Buy Me a Coffee. Opens in your browser.
thanks-title = Enjoying the editor?
thanks-body = { $app } is free. If it's been useful, you can leave its creator a tip. This is the only time it will ask.
thanks-close = No thanks
report-this = Report this problem
report-description = Opens a new issue on GitHub in your browser, with the editor's version filled in. Nothing is sent until you post it.
crash-title = The editor closed unexpectedly last time
crash-body = Something went wrong and it had to stop. Your saves weren't touched: nothing is written without a backup. Reporting it opens a GitHub issue with what happened, for you to check and post.
crash-dismiss = Dismiss
palette-live-settings = Live settings
palette-save-as-text = Show the save as text
palette-report = Report a problem on GitHub

## Backups

backups = Backups
backups-intro = A backup of the slot is made every time you save, kept outside the game's folders. Restoring one backs up what's there now first, so it can be undone too.
backups-none = No backups yet
backups-none-body = One is made the first time you save this slot.
backup-made-at = Made { $time } (UTC)
backup-show = Show in folder
backup-restore = Restore
restore-title = Restore “{ $name }” from this backup?
restore-body = { $changes ->
    [0] What's in the slot now is backed up first.
    [one] What's in the slot now is backed up first. Your unsaved change will be lost.
   *[other] What's in the slot now is backed up first. Your { $changes } unsaved changes will be lost.
}
restored-title = Restored “{ $name }”
restored-body = The slot is open again as it was in the backup.
restore-failed = Couldn't restore “{ $name }”

## Overview

amount-hint = Try 2.5m, 10k, +1m or -500k.
company-section = Your company
profile-name = Profile name
company-name = Company name
company-name-description = Your company's name and your profile's, for the whole profile: every save in it. They're kept in the profile file, which is backed up before it's written.
money = Money
money-description = Your company's bank balance.
money-label = Bank balance
experience = Truck experience
experience-description = Your level as a truck driver.
experience-label = Truck experience points
coach-experience = Coach experience
coach-experience-description = Coaching is a career of its own.
coach-experience-label = Coach experience points
experience-unit = XP
experience-amount = { $amount } XP
skills = Truck skills
level-number = Level { $level }
level-progress = { $percent }% to level { $next }
level-progress-label = Progress to the next level
level-step = { $count ->
    [one] 1 level
   *[other] { $count } levels
}
coach-skills = Coach skills
coach-skills-description = Each coach skill goes up to level 3.
coach-services = Coach services
coach-services-description = Your coach career as the game's statistics show it. The game works these out from the services it logged, so passengers are spread over them.
coach-service-count = Services
coach-passengers = Passengers transported
coach-average-satisfaction = Average satisfaction
coach-best-satisfaction = Best satisfaction
coach-distance = Coach distance
coach-stops = Bus stops found
coach-stops-found = { $found } of { $count }
coach-perfect-satisfaction = Perfect satisfaction
coach-perfect-satisfaction-tooltip = Every logged service's passengers leave fully satisfied, so the average and best become 100 %.
coach-discover-stops = Discover every bus stop
coach-discover-stops-tooltip = Marks every bus stop on the map as found, as if you'd been to each.
coach-skill-longer-duties = Longer duties
coach-skill-longer-duties-description = More stops per duty
coach-skill-demanding-timetables = Demanding timetables
coach-skill-demanding-timetables-description = Stricter schedules that pay more XP
coach-skill-premium-service = Premium service
coach-skill-premium-service-description = Passengers who pay more, and forgive less
coach-skill-cushioned-journey = Cushioned journey
coach-skill-cushioned-journey-description = Smooth driving pays and earns more
coach-skill-passenger-favourite = Passenger favourite
coach-skill-passenger-favourite-description = Flawless driving lifts satisfaction
coach-skill-ecodriving = Ecodriving
coach-skill-ecodriving-description = Uses less fuel
skills-description = Click a level to set it. Click the highest filled level again to lower it.
skills-max = Max all skills
skill-level = Level { $level }
skill-level-of = { $skill }: level { $level } of { $max }
skill-long-distance = Long distance
skill-long-distance-description = Unlocks jobs over longer routes
skill-high-value-cargo = High value cargo
skill-high-value-cargo-description = Valuable loads that pay more
skill-fragile-cargo = Fragile cargo
skill-fragile-cargo-description = Loads that break easily
skill-just-in-time = Just-in-time delivery
skill-just-in-time-description = Urgent jobs with tight deadlines
skill-ecodriving = Ecodriving
skill-ecodriving-description = Uses less fuel
adr = { $game ->
    [ats] Hazardous cargo
   *[other] ADR
}
adr-description = Dangerous goods your driver may haul.
adr-all = All classes
adr-none = None
adr-some = { $count } of { $total } classes
adr-explosives = Explosives
adr-gases = Gases
adr-flammable-liquids = Flammable liquids
adr-flammable-solids = Flammable solids
adr-toxic = Toxic
adr-corrosive = Corrosive
hq = HQ

## All data

all-data-intro = Every unit in the save, and every value in it. Pick a kind, then a unit, then a value to change.
all-data-search = Search every value, field and unit
all-data-search-count = { $count ->
    [0] Nothing matches
    [one] 1 match
   *[other] { $amount } matches
}
all-data-search-more = The first { $count } matches
all-data-results = Search results
all-data-kinds = Kinds
all-data-units = Units
all-data-values = Values
all-data-filter = Filter kinds
all-data-kind = Kind
all-data-count = Units
all-data-unit = Unit
all-data-field = Field
all-data-value = Value
all-data-items = { $count ->
    [one] 1 item
   *[other] { $count } items
}
all-data-pick-value = Pick a value
all-data-apply = Apply
all-data-revert = Revert
all-data-wrong-shape = This value holds { $expected }; type one of those (text keeps its quotes).
all-data-view-values = Values
all-data-view-text = Text
all-data-text-intro = The file as the game reads it, with the changes you haven't saved. Edit it and Apply, or search it with Ctrl+F.
all-data-text-game = The save itself
all-data-text-info = The summary the game's list of saves shows: money, level, DLCs
all-data-text-label = { $file } as text
all-data-save-copy = Save a copy…
all-data-save-copy-tooltip = Saves { $file } as a text file, to open in a text editor or keep. The save itself isn't changed.
all-data-copied = Saved a copy of { $file }
all-data-copy-failed = Couldn't save a copy of { $file }
all-data-import-not-a-save = { $file } isn't a game.sii, info.sii or profile.sii.
all-data-import-tooltip = Takes the changes from a copy of this save's game.sii, info.sii or profile.sii (as text, or as the game writes it), to review and save.
all-data-import = Import…
all-data-text-problem-login = The World of Trucks login can't be changed here.
all-data-text-problem-empty = { $line ->
    [0] An item of { $field } has no value: a line may be missing.
   *[other] Line { $line }: an item of { $field } has no value: a line may be missing.
}
all-data-text-problem-shape = { $line ->
    [0] { $field } holds { $expected }; type one of those (text keeps its quotes).
   *[other] Line { $line }: { $field } holds { $expected }; type one of those (text keeps its quotes).
}
all-data-text-problem-list = { $line ->
    [0] { $field } can't change between one value and a list.
   *[other] Line { $line }: { $field } can't change between one value and a list.
}
all-data-text-problem-fields = { $line ->
    [0] The fields of { $unit } don't match the save's: fields can't be added, removed, renamed or moved.
   *[other] Line { $line }: the fields of { $unit } don't match the save's: fields can't be added, removed, renamed or moved.
}
all-data-text-problem-units = { $line ->
    [0] The units don't match this save's. Units can't be added, removed or moved here, and a copy may be of another save, or from before the game saved again.
   *[other] Line { $line }: the units don't match this save's. Units can't be added, removed or moved here, and a copy may be of another save, or from before the game saved again.
}
all-data-text-problem-unreadable = { $line ->
    [0] The text can't be read as a save: a brace, colon or quote may be missing.
   *[other] Line { $line } can't be read as part of a save: a brace, colon or quote may be missing.
}
all-data-text-overridden = { $count ->
    [one] One value you typed is also set by another change (such as Max all), which wins. Undo that change to keep yours.
   *[other] { $count } values you typed are also set by other changes (such as Max all), which win. Undo those changes to keep yours.
}
all-data-text-applied = { $count ->
    [one] One change from the text, in the list of changes to save.
   *[other] { $count } changes from the text, in the list of changes to save.
}
all-data-text-same = No differences from the save.
all-data-text-busy = Apply or discard your edits first.
all-data-text-apply-tooltip = Turns what you changed into changes to save, checked like edits in Values. Nothing is written until you save.
all-data-text-discard = Discard edits
all-data-text-edited = Not applied yet
all-data-text-profile = The profile: company and profile name, face, mods. For every save in it
all-data-text-intro-profile = Shared by every save in the profile, and shown without your World of Trucks login. Edit it and Apply, or search it with Ctrl+F.
shape-bool = true or false
shape-number = a number
shape-text = text in quotes
shape-id = an id or name
shape-vector = numbers in brackets
shape-value = a value

## Map

map-summary = { $visited } of { $count } cities visited
map-visit-all = Visit every city
map-visit-all-tooltip = Mark every city as visited, as if you'd driven through each.
map-visits = { $count ->
    [0] Not visited
    [one] Once
   *[other] { $count } times
}
column-visits = Visited
map-table = Cities
map-dealers = Truck dealers
map-recruitments = Recruitment agencies
map-dealers-summary = { $unlocked } of { $count ->
    [one] 1 truck dealer
   *[other] { $count } truck dealers
}
map-recruitments-summary = { $unlocked } of { $count ->
    [one] 1 recruitment agency
   *[other] { $count } recruitment agencies
}
map-unlocked-count = { $count } unlocked
map-unlocked-of = { $unlocked } of { $count } unlocked
map-unlock-dealers = Unlock every dealer
buy-online = Buying trucks online
buy-online-locked = Locked
buy-online-unlocked = Unlocked
map-unlock-dealers-tooltip = Unlock the truck dealer in every city that has one, as if you'd driven past each.
map-unlock-recruitments = Unlock every agency
map-unlock-recruitments-tooltip = Unlock the recruitment agency in every city that has one, as if you'd driven past each.
map-needs-game = Unlocking dealers and agencies needs the game installed on this PC: its data says which cities have them.
map-agencies-reading = Which cities have a recruitment agency is read from the game's map, a moment after the rest of its data.
column-dealer = Truck dealer
column-recruitment = Recruitment agency
map-place-unlocked = Unlocked
map-place-locked = Not found yet
city-place-missing = None in this city
city-place-unknown = Not known
city-visit = Mark as visited
city-visit-tooltip = Mark the city as visited, as if you'd driven through it.
city-unlock = Unlock
city-unlock-tooltip = Unlock it, as if you'd driven past it.
city-unvisit = Mark as not visited
city-unvisit-tooltip = Mark the city as never visited, as on a new profile. The game counts it again the next time you drive through.
city-lock = Lock
city-lock-tooltip = Lock it again, as if you'd never driven past it.
city-open-garage = Open
city-show-on-map = Show on map

## Garages

garages = Garages
garages-before = As they were
garages-after = { $bought ->
    [0] { $upgraded ->
        [one] 1 upgraded to large
       *[other] { $upgraded } upgraded to large
    }
   *[other] { $upgraded ->
        [0] { $bought } bought, all large
       *[other] { $bought } bought and { $upgraded } upgraded, all large
    }
}
garages-summary = { $count ->
    [one] 1 city
   *[other] { $count } cities
} · { $owned } owned · { $large } large
garages-upgrade-owned = Upgrade owned
garages-upgrade-owned-tooltip = Make every garage you own large: 5 trucks and 5 drivers.
garages-buy-all = Buy all
garages-buy-all-tooltip = Buy every city's garage, all large.
garage-not-owned = Not owned
garage-large = Large
garage-slots = { $count ->
    [one] 1 slot
   *[other] { $count } slots
}
garage-filled = { $filled } of { $slots }
column-city = City
column-garage-size = Garage
column-trucks = Trucks
column-drivers = Drivers
garages-table = Garages

## Drivers

drivers-summary = { $count ->
    [0] No drivers hired yet
    [one] 1 driver
   *[other] { $count } drivers
} · { $maxed ->
    [0] none fully skilled
   *[other] { $maxed } fully skilled
}
drivers-max-all = Max all drivers
drivers-max-all-tooltip = { $game ->
    [ats] Every skill at its highest level and all hazard classes, for every hired driver.
   *[other] Every skill at its highest level and all ADR classes, for every hired driver.
}
drivers-maxed = { $count ->
    [one] 1 driver maxed out
   *[other] { $count } drivers maxed out
}
column-hometown = Hometown
column-location = Now in
column-experience = Experience
column-skills = Skills
column-adr = { $game ->
    [ats] Hazardous cargo
   *[other] ADR
}
drivers-table = Drivers
skills-short = { $long } · { $value } · { $fragile } · { $urgent } · { $eco }
adr-count = { $count } of { $total }

## Fleet

fleet-trucks = { $count ->
    [one] 1 truck
   *[other] { $amount } trucks
}
fleet-worn = { $count ->
    [0] all in good shape
    [one] 1 needs repairs
   *[other] { $amount } need repairs
}
fleet-coaches = { $count ->
    [one] 1 coach
   *[other] { $amount } coaches
}
fleet-tab-trucks = Trucks · { $count }
fleet-tab-coaches = Coaches · { $count }
fleet-summary = { $vehicles } · { $worn }
fleet-none = No trucks of your own yet
fleet-none-body = Add one here, or buy one at a dealer in the game.
fleet-none-trailers = No trailers of your own yet
fleet-none-trailers-body = Add one here, or buy one at a trailer dealer in the game.
repair-all = Repair all
repairs = Repairs
repairs-before = Worn
repairs-after = { $count ->
    [one] 1 vehicle repaired
   *[other] { $count } vehicles repaired
}
column-truck = Model
column-plate = Plate
column-garage = Garage
column-odometer = Odometer
column-wear = Wear
repair = Repair
refuel-all = Fill every tank
refuel-all-tooltip = Fill the fuel tank of every truck or coach in this list.
column-fuel = Fuel
vehicle-in-use = Driving now
vehicle-parked = Parked in { $city }
fuel = Fuel
fuel-before = As it was
fuel-after = { $count ->
    [one] 1 tank filled
   *[other] { $count } tanks filled
}
fleet-trailers = { $count ->
    [one] 1 trailer
   *[other] { $amount } trailers
}
fleet-tab-trailers = Trailers · { $count }
no-garage = No garage
percent = { $amount }%
amount-with-unit = { $amount } { $unit }
unit-km = km
unit-mi = mi
unit-kg = kg
unit-lb = lb
unit-t = t
trucks-table = Vehicles
unknown-truck = Unknown model

# Moving trucks and drivers; the current job
move-garage-full = { $city } · full
move-what-truck = { $model } · { $plate }
move-what-driver = Driver from { $city }
driver-truck = Truck
driver-truck-none = No truck
driver-truck-open = Open the truck
garage-driver-open = Open the driver
move-hint = Pick another garage to move it there.
move-with-driver = Its driver moves with it.
move-with-truck = Their truck moves with them.
move-no-room = No other garage has a free slot. Buy or upgrade one under Garages.
move-is-players = You drive this one: it goes where you take it.
current-job = Current job
current-job-summary = { $cargo } to { $city }
current-job-no-deadline = No deadline
current-job-cancelled = Cancelled
current-job-deadline = Deadline
current-job-late = Late
current-job-remove-deadline = Remove the deadline
current-job-cancel = Cancel job
current-job-redirect = Change destination…
current-job-redirect-tip = Send it to another company, or back to where it started.
current-job-redirect-unavailable = This kind of job can only be changed in the game.
current-job-destination = Destination
job-destination-title = Change the destination
job-destination-description = Pick a company to deliver to. The cargo, trailer and pay stay the same. Pick the one it started from to finish without leaving the yard.
job-destination-start = Where it started: { $company }, { $city }
current-job-cancelled-note = Cancelled when you save, with no cancellation fee. Undo brings it back.
current-job-freight-market = From the freight market, in your truck with the company's trailer. Cancelling here costs no fee.
current-job-external = An external contract, in your truck with the company's trailer. Cancelling here costs no fee.
current-job-quick-job = A quick job in the company's truck. The editor can't cancel those yet: cancel it in the game.
current-job-own-trailer = A cargo market job in your own trailer. The editor can't cancel those yet: cancel it in the game.
current-job-special = A special transport. The editor can't cancel those: cancel it in the game.

# Removing from the company; roads
remove-truck = Remove truck
remove-trailer = Remove trailer
remove-driver = Remove driver
remove-garage = Remove garage
remove-tooltip = Takes it out of your company when you save. Unlike selling in the game, you get no money for it. Undo brings it back.
remove-why-yours = You drive this one: it stays.
remove-why-your-trailer = You're pulling this trailer: it stays.
remove-why-has-driver = A driver drives this truck. Remove the driver, or move them, first.
remove-why-in-use = This trailer is on the job in progress.
remove-why-headquarters = This is your headquarters. Make another garage the headquarters first.
remove-why-not-empty = Move or remove its trucks, drivers and trailers first.
remove-why-unknown = This save's lists aren't in a shape the editor knows (a newer game version?), so it won't guess.
removal-before = In your company
removal-after = Removed
copy-to-garage = Copy to a garage
copy-tooltip = Adds a copy of it to your company when you save, in the garage you pick: same parts, paint and wear, and a plate of its own. Undo takes it back.
copy-no-room = None of your garages has room for another: buy or upgrade one on Garages, or free a slot.
copy-change = New copy
copy-change-before = None
buy-truck = Add a truck…
buy-truck-title = Add a truck
buy-truck-description = Adds a new truck to your company when you save, as the game's dealers sell it ready-made, in a garage with a free slot. Nothing is paid: your money stays as it is. Undo takes it back.
buy-truck-model = Truck
buy-truck-option = { $chassis } · { $engine } · { $price }
buy-button = Add
buy-truck-added = Truck added: it joins your company when you save.
buy-truck-choose = Choose a truck and a garage.
buy-reading = Reading the game's dealers…
buy-needs-game = The trucks and trailers come from the game's own dealers, which needs the game installed on this PC (see Game settings).
buy-truck-no-room = None of your garages has a free truck slot: buy or upgrade one on Garages, or free a slot.
buy-change = New truck
buy-change-many = { $count } in { $place }
buy-trailer = Add a trailer…
buy-trailer-title = Add a trailer
buy-trailer-description = Adds a new trailer to your company when you save, as the game's dealer sells it ready-made, in a garage with room for one. Nothing is paid: your money stays as it is. Undo takes it back.
buy-trailer-model = Trailer
buy-trailer-option = { $chassis } · { $price }
buy-trailer-option-train = { $chassis } · road train of { $count } · { $price }
buy-trailer-added = Trailer added: it joins your company when you save.
buy-trailer-choose = Choose a trailer and a garage.
buy-trailer-no-room = None of your garages has room for another trailer (a garage holds as many as its truck slots): buy or upgrade one on Garages.
buy-trailer-change = New trailer
buy-coach = Add a coach…
buy-coach-title = Add a coach
buy-coach-description = Adds a new coach to your coaches when you save, as the game's coach dealer sells it ready-made. Nothing is paid: your money stays as it is. Undo takes it back.
buy-coach-model = Coach
buy-coach-added = Coach added: it joins your coaches when you save.
buy-coach-choose = Choose a coach.
buy-coach-change = New coach
hire-driver = Add a driver…
hire-driver-title = Add a driver
hire-driver-description = Adds one of the drivers this save still has for hire to your company when you save, in a garage with a free driver slot. Nothing is paid: your money stays as it is. Undo takes it back.
hire-driver-option = { $levels ->
    [0] No skill levels
    [one] 1 skill level
   *[other] { $levels } skill levels
} · { $experience } XP
hire-driver-skill = { $skill } { $level }
hire-driver-hazard = { $game ->
    [ats] Hazardous cargo: { $classes }
   *[other] ADR: { $classes }
}
hire-driver-no-skills = No skills yet
hire-driver-added = Driver added: they join your company when you save.
hire-driver-choose = Choose a garage and a driver.
hire-driver-no-room = None of your garages has a free driver slot: buy or upgrade one on Garages, or free a slot.
hire-driver-none-left = No drivers left to add: every driver this save has for hire is in your company already.
hire-driver-garage-full = This garage has no free driver slot.
hire-driver-quick = Add a driver
hire-driver-quick-tooltip = Adds the most skilled driver still for hire to this garage when you save. Nothing is paid. Undo takes it back. To choose the driver yourself, use Add a driver… on Drivers.
truck-driver = Driver
truck-driver-none = No driver
truck-driver-you = You
hire-driver-for-truck-tooltip = Adds the most skilled driver still for hire to drive this truck when you save. Nothing is paid. Undo takes it back.
hire-fill = Fill the garages
hire-fill-tooltip = Adds a driver to every free driver slot when you save, the most skilled to the trucks that have none ({ $count } to add). Nothing is paid. Undo takes it back.
hire-fill-done = { $count ->
    [one] 1 driver added: they join your company when you save.
   *[other] { $count } drivers added: they join your company when you save.
}
hire-fill-ran-out = Some slots stay free: this save has no more drivers for hire.
hire-fill-these = Fill with drivers
hire-fill-these-tooltip = Adds a driver to every free driver slot here when you save, the most skilled to the trucks that have none. Nothing is paid. Undo takes it back.
hire-fill-these-no-room = There's no free driver slot to fill here.
buy-fill = Fill with trucks…
buy-fill-title = Fill with trucks
buy-fill-description = Adds the truck you choose to every free truck slot here when you save, as the game's dealers sell it ready-made, each with a plate of its own. Nothing is paid: your money stays as it is. Undo takes them back.
buy-fill-count = { $trucks ->
    [one] 1 truck
   *[other] { $trucks } trucks
} in { $garages ->
    [one] 1 garage
   *[other] { $garages } garages
}
buy-fill-added = { $count ->
    [one] 1 truck added: it joins your company when you save.
   *[other] { $count } trucks added: they join your company when you save.
}
buy-fill-no-room = There's no free truck slot to fill here.
buy-fill-choose = Choose a truck.
hire-change = New drivers
hire-change-after = { $count ->
    [one] 1 driver
   *[other] { $count } drivers
}
coach-change-after = Your coaches
fleet-none-coaches = No coaches of your own yet
fleet-none-coaches-body = Add one here, or buy one at the coach dealer in the game.
copy-coach = Copy coach
copy-coach-tooltip = Adds a copy of it to your coaches when you save: same parts, paint and wear, and a plate of its own. Undo takes it back.
change-career = Career
change-you = You
change-cities = Cities
change-wear = { $part } wear
change-on = On
changes-none = Nothing differs from the save on disk.
roads-what = Visited roads
roads-count = { $count ->
    [one] One road piece
   *[other] { $amount } road pieces
}
roads-none = None
map-forget-roads = Forget visited roads
map-forget-roads-tooltip = The map's discovered roads start over, as on a new profile. Cities you've visited stay visited.
map-discover-roads = Discover every road
map-discover-roads-tooltip = Marks every road and junction on the map as driven, yours and your map DLCs', read from the game's own map. Cities you haven't been to stay unvisited.
map-discover-roads-needs-game = Needs the game installed on this PC: its map says where the roads are.
map-discover-roads-confirm-title = Discover every road?
map-discover-roads-confirm-body = Every road and junction on the map, yours and your map DLCs', is marked as driven. The game may count these roads toward its achievements{ $game ->
    [ats] {""}
   *[other] , such as Pathfinder (40,000 km of discovered roads)
}, but whether it does, or when, isn't known. Undo takes it back until you save, and the save is backed up first.
map-view-driven = Driven
map-view-not-driven = Not driven yet
map-view-undrivable = Roads you can't drive
map-view-hide-undrivable = Hide roads you can't drive
map-view-truck = Your truck
map-view-as-dots = Roads as dots
map-view-garages = Your garages
map-view-names = City names
map-view-hide = Click to hide
map-view-show = Click to show
map-view-drawing = Drawing the map…
map-view-needs-game = Needs the game installed on this PC: the map comes from its files.
map-view-hint = Scroll to zoom, drag to move, click to open
map-view-zoom-in = Zoom in
map-view-zoom-out = Zoom out
map-view-fit = Whole map
map-view-find = Find a city…

# Truck and trailer details
plate-colours = Plate colours
plate-colours-pick = Choose…
plate-world-of-trucks = Your truck always carries your World of Trucks plate: the game puts it on whichever truck is yours each time a save loads. Change it on World of Trucks: My page → Profile customization (Game default gives the plate back to the game).
plate-plain = The game's own plate
plate-black-on-yellow = Black on yellow
plate-black-on-white = Black on white
plate-white-on-black = White on black
plate-white-on-blue = White on blue
plate-white-on-red = White on red
plate-white-on-green = White on green
plate-gold-on-black = Gold on black
plate-custom = Other colours
truck-engine = Engine
truck-transmission = Transmission
truck-part-pick = Choose…
truck-part-loading = Reading the game…
preview-needs-game = The 3D view needs the game installed on this PC.
preview-unknown = Can't show this one in 3D. It's from a mod, or a DLC you don't have installed.
preview-label = 3D view. The arrow keys turn it, + and − zoom.
preview-hint = Drag to turn. Click it, then scroll to zoom.
preview-hint-large = Drag to turn, scroll to zoom
preview-title = 3D view
preview-large = Larger view
preview-missing = { $count ->
    [one] One part isn't shown. It's from a mod, or a DLC you don't have installed.
   *[other] { $count } parts aren't shown. They're from a mod, or a DLC you don't have installed.
}
parts-title = Parts
parts-title-of = Parts: { $name }
parts-area = Area
parts-none = None
parts-other-dlcs = There are more parts in DLCs this save doesn't have: { $dlcs }
parts-change = Change parts…
parts-change-tip = Change bumpers, lights, wheels and more.
parts-needs-game = Needs the game installed on this PC.
parts-area-bumpers = Bumpers and bars
parts-area-front = Front and grille
parts-area-lights = Lights
parts-area-roof = Roof
parts-area-mirrors = Mirrors
parts-area-cab = Doors and cab sides
parts-area-fenders = Fenders and mudflaps
parts-area-sides = Side skirts and tanks
parts-area-exhausts = Exhausts
parts-area-rear = Rear
parts-area-front-wheels = Front wheels
parts-area-rear-wheels = Rear wheels
parts-area-interior = Inside the cab
parts-area-decorations = Decorations
parts-area-other = Other
parts-slot-front-bumper = Front bumper
parts-slot-rear-bumper = Rear bumper
parts-slot-bumper-bar = Bumper bar
parts-slot-front-bar = Front bar
parts-slot-bull-bar = Bull bar
parts-slot-air-dam = Air dam
parts-slot-headlight-guards = Headlight guards
parts-slot-side-sensor = Side sensor
parts-slot-grille = Grille
parts-slot-lower-grille = Lower grille
parts-slot-grille-insert = Grille insert
parts-slot-lower-grille-insert = Lower grille insert
parts-slot-grille-trim = Grille trim
parts-slot-lower-grille-trim = Lower grille trim
parts-slot-windscreen-bar = Bar below the windscreen
parts-slot-windscreen-trim = Windscreen trim
parts-slot-front-logo = Front logo
parts-slot-lower-front-logo = Lower front logo
parts-slot-front-badge = Front badge
parts-slot-front-banner = Front banner
parts-slot-front-trim = Front trim
parts-slot-front-equipment = Front equipment
parts-slot-hood = Hood
parts-slot-hood-ornament = Hood ornament
parts-slot-stone-guard = Stone guard
parts-slot-bug-deflector = Bug deflector
parts-slot-fender-guards = Fender guards
parts-slot-headlights = Headlights
parts-slot-bumper-lights = Bumper lights
parts-slot-grille-lights = Grille lights
parts-slot-upper-lights = Upper front lights
parts-slot-turn-signals = Turn signals
parts-slot-rear-lights = Rear lights
parts-slot-beacon = Beacon
parts-slot-chassis-beacon = Chassis beacon
parts-slot-roof-marker-lights = Roof marker lights
parts-slot-side-marker-lights = Side marker lights
parts-slot-side-reflectors = Side reflectors
parts-slot-sun-visor = Sun visor
parts-slot-roof-bar = Roof bar
parts-slot-roof-fairing = Roof fairing
parts-slot-roof-deflector = Roof deflector
parts-slot-roof-window = Roof window
parts-slot-left-horn = Left horn
parts-slot-right-horn = Right horn
parts-slot-horns = Horns
parts-slot-side-mirrors = Side mirrors
parts-slot-front-mirror = Front mirror
parts-slot-kerb-mirror = Kerb mirror
parts-slot-left-front-mirror = Left front mirror
parts-slot-right-front-mirror = Right front mirror
parts-slot-mirror-guards = Mirror guards
parts-slot-inside-mirror = Inside mirror
parts-slot-door-handles = Door handles
parts-slot-steps = Steps
parts-slot-cab-steps = Cab steps
parts-slot-doors = Doors
parts-slot-side-panels = Side panels
parts-slot-side-badge = Side badge
parts-slot-side-logo = Side logo
parts-slot-power-badge = Power badge
parts-slot-side-deflectors = Side deflectors
parts-slot-corner-deflectors = Corner deflectors
parts-slot-side-trim = Side trim
parts-slot-decals = Decals
parts-slot-warning-sticker = Warning sticker
parts-slot-handrails = Handrails
parts-slot-windscreen = Windscreen
parts-slot-air-filters = Air filters
parts-slot-air-intake = Air intake
parts-slot-air-filter-cover = Air filter cover
parts-slot-front-fenders-cab = Front fenders, cab
parts-slot-front-fenders-chassis = Front fenders, chassis
parts-slot-rear-fenders = Rear fenders
parts-slot-rear-fender-tops = Rear fenders, top
parts-slot-front-mudflaps = Front mudflaps
parts-slot-rear-mudflaps = Rear mudflaps
parts-slot-mudflaps = Mudflaps
parts-slot-mudguards = Mudguards
parts-slot-side-skirts = Side skirts
parts-slot-side-skirt-bars = Side skirt bars
parts-slot-side-skirt-holders = Side skirt holders
parts-slot-fuel-tank = Fuel tank
parts-slot-air-tank = Air tank
parts-slot-exhaust = Exhaust
parts-slot-left-exhaust = Left exhaust
parts-slot-middle-exhaust = Middle exhaust
parts-slot-right-exhaust = Right exhaust
parts-slot-chassis-cover = Chassis cover
parts-slot-trailer-cables = Trailer cables
parts-slot-headache-rack = Headache rack
parts-slot-back-of-cab = Back of the cab
parts-slot-rear-window = Rear window
parts-slot-rear-panel = Rear panel
parts-slot-rear-badge = Rear badge
parts-slot-rear-logo = Rear logo
parts-slot-destination-sign = Destination sign
parts-slot-tyres = Tyres
parts-slot-rims = Rims
parts-slot-hubs = Hubs
parts-slot-wheel-nuts = Wheel nuts
parts-slot-wheel-covers = Wheel covers
parts-slot-steering-wheel = Steering wheel
parts-slot-driver-seat = Driver's seat
parts-slot-passenger-seat = Passenger seat
parts-slot-passenger-seats = Passenger seats
parts-slot-carpet = Carpet
parts-slot-curtains = Curtains
parts-slot-windscreen-curtain = Windscreen curtain
parts-slot-door-trim = Door trim
parts-slot-window-trim = Window trim
parts-slot-interior-trim = Interior trim
parts-slot-display = Display
parts-slot-lit-sign = Lit sign
parts-slot-interior-lights = Interior lighting
parts-slot-dashboard-space = Space for items on the dashboard
parts-slot-cup-holders = Cup holders
parts-slot-windscreen-space = Space for items on the windscreen
parts-slot-phone = Phone or navigator
parts-slot-cabinet = Cabinet
parts-slot-in-cup-holder = In the cup holder
parts-slot-pillow = Pillow
parts-slot-windscreen-sign = Windscreen sign
parts-slot-on-air-vent = On the air vent
parts-slot-on-bed = On the bed
parts-slot-large-item = Large item
parts-slot-small-item = Small item
parts-slot-on-seat = On the seat
parts-slot-on-dashboard = On the dashboard
parts-slot-hanging = Hanging decoration
parts-slot-left-flag = Left flag
parts-slot-right-flag = Right flag
parts-slot-front-left-flag = Front left flag
parts-slot-front-right-flag = Front right flag
parts-slot-other = Other part
outfit-change = Parts and paint
outfit-before = Its own
outfit-after = Copied
outfit-copy = Copy parts and paint
outfit-copy-tooltip = Then paste them on another one of the same model, in this save or another.
outfit-wear = Paste parts and paint
outfit-paste = Paste
outfit-wear-tooltip = Replaces its parts and paint with the ones you copied.
outfit-why-none = First copy the parts and paint of another one of the same model.
outfit-why-model = What you copied is from a different model.
outfit-why-format = What you copied is from a save made in a different version of the game.
outfit-why-dlc = What you copied uses a DLC this save doesn't have.
outfit-copied = Parts and paint copied
paint = Paint
paint-job = Paint job
paint-job-pick = Choose a paint job
paint-base = Base colour
paint-colour-1 = First colour
paint-colour-2 = Second colour
paint-colour-3 = Third colour
paint-locked = This paint job's colours are set by the game.
saved-colours = Saved colours
saved-colours-count = { $count ->
    [0] None
    [one] 1 colour
   *[other] { $count } colours
}
saved-colours-open = Saved colours…
saved-colours-description = The colours saved in the game's paint screen, for the whole company: 8, each up to four colours (the game saves a paint job's colours together; a single colour uses the first). They show as quick picks in every vehicle's paint.
saved-colours-slot = Saved colour { $slot }
saved-colours-colour = Saved colour { $slot }, colour { $colour }
saved-colours-copy = Copy as text
saved-colours-copy-tooltip = Copies the colours as text to share: #RRGGBB for each saved colour, a set's colours joined by /.
saved-colours-copied = Colours copied
saved-colours-paste = Paste text
saved-colours-paste-tooltip = Takes colours shared as text (#RRGGBB, a set joined by /, - for an empty one) from the clipboard, from the first saved colour on.
saved-colours-not-colours = The clipboard doesn't hold colours as text: #RRGGBB for each saved colour, separated by spaces.
truck-badge = Side badge
truck-remove-badge = Remove it
truck-remove-badge-tooltip = Takes the engine badge off the sides of the cab (the badge at the front stays).
trailer-load = Load
trailer-cargo = Cargo
trailer-empty-weight = Empty weight
trailer-countries = { $game ->
    [ats] States
   *[other] Countries
}
trailer-everywhere = Everywhere
trailer-allow-everywhere = Allow everywhere
edit-restricted = { $game ->
    [ats] Some states only
   *[other] Some countries only
}
edit-unrestricted = Everywhere
edit-fuel = { $percent } % fuel
edit-badge = With the side badge
edit-no-badge = No side badge
edit-plate = { $plate } · { $colours }
edit-wear = { $part } { $percent } % worn

# Profile tools
profile-tools-open = Profile tools…
profile-tools-title = Profile “{ $name }”
profile-tools-backup = Back up the profile
profile-tools-backup-description = A copy of the whole profile (every save, its photos and settings), kept with the other backups.
profile-tools-backup-now = Back up now
profile-tools-backed-up = Backed up ({ $size } MB).
profile-tools-copy = Make a copy
profile-tools-copy-description = A second profile with everything in this one, under a new name. It's made on this PC (Steam Cloud only shows profiles the game made), and without your World of Trucks login: link it in the game if you want to.
profile-tools-copy-suggestion = { $name } copy
profile-tools-copy-now = Make the copy
profile-tools-copied = Made “{ $name }”. It's in the game's profile list.
profile-tools-copy-name-empty = Give the copy a name.
profile-tools-copy-name-taken = There's a profile with that name already.
profile-tools-copy-no-documents = The game's folder in Documents wasn't found. Start the game once, then try again.
profile-tools-settings = Copy the settings
profile-tools-settings-description = This profile's graphics, controls and gameplay options, over another profile's. The other profile's own settings are backed up first.
profile-tools-settings-pick = Choose a profile…
profile-tools-settings-now = Copy the settings
profile-tools-settings-copied = Copied to “{ $name }”.
profile-tools-settings-none = There's no other profile with settings to copy to.
profile-tools-running = Close the game first: it writes profiles when it exits.
profile-tools-failed = That didn't work: { $error }

# The player's truck and position
# player-truck names the change in the list of changes; player-truck-row (and player-trailer-row) labels the row in the panel, which some languages word differently.
player-truck = Your truck
player-truck-row = Your truck
player-truck-yours = You drive this one
player-drive = Drive it yourself
player-drive-tooltip = Makes it your truck: whoever drove it gets yours, and its garage becomes your headquarters. It's at your position when you load the save.
player-why-on-job = Finish or cancel the job in progress first.
player-why-not-in-garage = Only trucks in a garage can be yours.
player-position = Your position
player-position-somewhere = Somewhere on the map
player-position-from = { $place }, as in “{ $save }”
player-position-now = Your truck is in { $place }.
player-position-away = Your truck is out on the road, away from the cities.
player-position-no-truck = You don't have a truck of your own yet.
player-position-unknown = The save doesn't say where your truck is.
player-quick-travel = Quick travel when the save loads
player-quick-travel-tooltip = When the save loads, the game says “Game change detected” and lets you pick any city you've visited for your truck (and coach), for free. It's off during a job, so nothing is cancelled.
player-quick-travel-asked = When the save loads, the game says “Game change detected” and lets you pick a city for your truck (and coach), for free. Undo takes it back.
player-quick-travel-after = Quick travel when the save loads
player-quick-travel-unavailable = This save can't ask the game for a quick travel (an older game version).
player-why-no-truck = Quick travel moves your own vehicles, so it needs a truck of your own.
player-move = Where another save is…
player-move-pick = Choose a save…
player-move-description = Your truck moves to where it stands in another save of this profile.
player-move-reading = Reading “{ $save }”…
player-move-no-position = “{ $save }” doesn't say where your truck is.
player-move-hitched = Unhitch your trailer in the game first: it would need a place too.

# Your day
day-section = Your day
day-description = How long you've driven, your record with the police, and the clock. Changes here are written when you save, like the rest.
day-since-break = Since your last break
day-rest = Rest
day-rest-tooltip = As if you'd slept: no tiredness and no break due.
day-rest-what = Tiredness
day-rested = Rested
day-record = Police record
day-record-summary = { $count ->
    [0] Clean
    [one] One offence, { $amount } in fines
   *[other] { $count } offences, { $amount } in fines
}
day-record-clear-button = Clear the record
day-record-tooltip = Removes every offence from the record. Fines already paid stay paid.
day-record-clear = Clean
day-cargo-damage = Cargo damage
day-repair-cargo = Repair the cargo
day-time = Time
day-time-on-job = Moving the clock would make your job late.
day-skip-morning = Morning (08:00)
day-skip-noon = Noon (12:00)
day-skip-evening = Evening (18:00)
day-skip-night = Night (22:00)
day-and-time = { $day } { $time }
day-monday = Monday
day-tuesday = Tuesday
day-wednesday = Wednesday
day-thursday = Thursday
day-friday = Friday
day-saturday = Saturday
day-sunday = Sunday
duration-minutes = { $minutes } min
duration-hours = { $hours } h { $minutes } min
player-trailer = Your trailer
player-trailer-row = Your trailer
player-trailer-none = None
player-trailer-yours = You pull this one
player-pull = Pull it yourself
player-pull-tooltip = Makes it the trailer you pull. It isn't hitched: hitch it in the game.

# Picking rows
picks-count = { $count ->
    [one] One picked
   *[other] { $count } picked
}
picks-max = Max their skills
picks-large = Make them large
picks-move = Move to garage…
picks-refuel = Fill the tanks
picks-remove = Remove
picks-moved = Moved { $moved } of { $count }: the others didn't fit there.
picks-removed = Removed { $removed } of { $count }: the rest can't be (open one to see why).
picks-moved-all = { $count ->
    [one] Moved.
   *[other] Moved all { $count }.
}
picks-removed-all = { $count ->
    [one] Removed.
   *[other] Removed all { $count }.
}
picks-clear = Clear
picks-done-repair = { $count ->
    [one] Repaired 1 vehicle
   *[other] Repaired { $count } vehicles
}
picks-done-refuel = { $count ->
    [one] Filled 1 tank
   *[other] Filled { $count } tanks
}
picks-done-max = { $count ->
    [one] Maxed 1 driver's skills
   *[other] Maxed { $count } drivers' skills
}
picks-done-large = { $count ->
    [one] Made 1 garage large
   *[other] Made { $count } garages large
}
picks-done-body = Undo takes it back. Nothing is written until you save.
picks-all = Pick every row shown
picks-row = Pick { $name }
picks-unlock-dealers = Unlock dealers
picks-lock-dealers = Lock dealers
picks-unlock-agencies = Unlock agencies
picks-lock-agencies = Lock agencies
picks-done-changed = { $count ->
    [one] Changed 1 row
   *[other] Changed { $count } rows
}
picks-done-nothing = Nothing to change: the rows you picked are like that already.

## Statistics
page-statistics = Statistics
page-coach-career = Coach career
stats-deliveries = Deliveries
stats-income = Earned from deliveries
stats-xp = XP from deliveries
stats-driven = Driven in all
stats-days = Days on the road
stats-average = Average per delivery
stats-favourite = Hauled most
stats-favourite-value = { $cargo } ({ $count })
stats-cancelled = Jobs cancelled
stats-note = From the game's delivery log. Read-only: the game keeps these numbers itself.
stats-search = Search by cargo or city
stats-filter-damaged = Damaged cargo
stats-table = Deliveries
stats-none = No deliveries yet
stats-none-body = Each cargo you deliver shows here, newest first.
stats-when = { $days ->
    [0] Today
    [1] Yesterday
   *[other] { $days } days ago
}
column-when = When
column-income = Income
column-xp = XP
column-damage = Damage
column-passengers = Passengers
column-satisfaction = Satisfaction
coach-earned = Earned from services
coach-log-note = From the game's coach job log. Read-only: the game keeps these numbers itself.
coach-log-search = Search by city
coach-log-table = Coach services
coach-log-none = No coach services yet
coach-log-none-body = Each coach service you drive shows here, newest first.

## What the save needs
needs = DLC and mods
needs-description = { $mods ->
    [0] This save was made with { $dlcs } DLCs. The game loads it only with the ones it needs installed.
   *[other] This save was made with { $dlcs } DLCs and { $mods } mods. The game loads it only with the ones it needs installed.
}
needs-unknown = Can't check without the game. Pick its folder in Settings.
needs-all-here = Everything it was made with is installed.
needs-missing = { $count ->
    [one] One missing that the save needs. Install it, or the game won't load this save:
   *[other] { $count } missing that the save needs. Install them, or the game won't load this save:
}
needs-missing-extras = { $count ->
    [one] One extra missing (the save loads without it):
   *[other] { $count } extras missing (the save loads without them):
}
needs-mods = Mods
needs-installed = Installed
needs-not-installed = Not installed

## Gallery: viewpoints and photo trophies (the game's words)

gallery-viewpoint = Viewpoint
gallery-viewpoints = Viewpoints
gallery-photo-trophy = Photo trophy
gallery-photo-trophies = Photo trophies
gallery-visited = Visited
gallery-found = Found, not watched
gallery-not-found = Not found yet
gallery-captured = Captured
gallery-not-captured = Not captured yet
gallery-visited-of = { $visited } of { $count } visited
gallery-viewpoints-summary = { $visited } of { $count } viewpoints visited
gallery-photo-trophies-summary = { $captured } of { $count } photo trophies captured
gallery-where-kept = Viewpoints are kept in this save, so each save has its own. Photo trophies are kept in the profile, shared by all its saves.
gallery-column-name = Name
gallery-column-kind = Kind
gallery-column-country = { $game ->
    [ats] State
   *[other] Country
}
gallery-column-progress = Progress
gallery-filter-viewpoints = Viewpoints
gallery-filter-photo-trophies = Photo trophies
gallery-filter-to-do = Not done yet
gallery-search = { $game ->
    [ats] Search by name or state
   *[other] Search by name or country
}
gallery-table = Viewpoints and photo trophies
gallery-visit-all = Visit every viewpoint
gallery-visit-all-tooltip = Mark every viewpoint as visited, as if you'd watched each. The Gallery can play them all then.
gallery-visit = Mark as visited
gallery-visit-tooltip = As if you'd watched it: it counts as visited, and the Gallery can play it.
gallery-forget = Mark as not found
gallery-forget-tooltip = As if you'd never been there: the game finds it again when you drive past.
gallery-needs-game = The Gallery needs the game installed on this PC: its data lists the viewpoints and photo trophies.
gallery-photo-trophy-note = Photo trophies are your own photos, kept with the profile, so the editor only shows them: capture one in game by taking a photo of it.
gallery-map-not-read = The game's map is still being read, or wasn't found.
gallery-map-hover = { $name }: { $progress }

## Live: the running game (the truck on the map, the drive in numbers)
page-live = Live
map-view-live = Live position
unit-kmh = km/h
unit-mph = mph
unit-l = l
unit-gal = gal
live-setup = See your drive as it happens
live-setup-description = Where you are on the map, your speed, fuel and job, and what just happened. The game tells the editor through a small plugin in its folder.
live-plugin-not-added = The plugin isn't in the game's folder yet.
live-plugin-added = The plugin is in the game's folder. Start the game (again, if it was already running) and drive.
live-plugin-add = Add the plugin to the game
live-plugin-add-tooltip = Puts the plugin into the game's folder (bin\win_x64\plugins). The game loads it the next time it starts.
live-plugin-remove = Remove the plugin
live-plugin-failed = That didn't work: { $error }
live-needs-game-folder = The game's folder wasn't found. Choose it in Game settings first.
live-needs-plugin-file = This build of the editor doesn't carry the plugin. The released editor does.
live-follow = Follow player
live-map-window-title = Live map — { $app }
live-map-window-open = Open the Live map in its own window
live-map-window-waiting = Waiting for the game. Live, in the editor, shows how to add the plugin.
live-map-window-settings = Map window settings
live-settings = Live settings
live-north-up = North up
live-north-up-note = While the map follows you, north stays at the top. Off, the map turns as you drive.
live-hide-undrivable-note = Like the game's own map: leaves out the streets and roads a truck can't reach. Somewhat experimental.
live-settings-panels = Panels
live-settings-map = On the map
live-part-speed = Speed and limit
live-part-drive = Fuel, rest and time
live-part-truck = Vehicle wear
live-part-job = Job
live-part-driven = Roads you've driven
live-part-not-driven = Roads not driven yet
live-part-trail = Road driven this session
live-part-destination = Job's destination
live-part-saved-truck = Where you last saved
live-gear = Gear
live-gear-neutral = N
live-gear-reverse = R{ $gear }
live-fuel = Fuel
live-rest = Rest in
live-job-pays = Pays
live-job-distance-left = Distance left
live-job-time-left = Time left
live-job-late = Late
live-percent = { $percent } %
live-events-none = Deliveries, fines, tolls and ferries show here as they happen.
live-event-delivered = Delivered: { $amount }, { $xp } XP
live-event-cancelled = Job cancelled: { $amount } penalty
live-event-fined = Fined: { $amount }
live-event-toll = Toll: { $amount }
live-event-ferry = Ferry: { $from } → { $to }, { $amount }
live-event-train = Train: { $from } → { $to }, { $amount }
live-coach = Coach service
live-coach-note = From your newest save: the game only reports cargo jobs live, so this updates when the game saves.
live-coach-stage-value = { $stage } of { $stages }
live-state-driving = Driving
live-state-paused = Paused
live-state-off = Not running
live-experimental = Experimental
live-over-limit = Over the limit
live-cruise = Cruise
live-fuel-value = { $amount } · { $range }
live-job-cargo = { $cargo } · { $weight }
live-session = This session
live-session-driven = Driven
live-session-earned = Earned
live-session-xp = XP
live-session-costs = Fines and tolls
live-session-needs-update = The plugin in the game is an older one that doesn't count these. Update it from the Plugin menu; the game loads the new one the next time it starts.
live-plugin = Plugin
live-plugin-title = Live plugin
live-plugin-state-in-use = In the game's folder, and in use by the running game.
live-plugin-state-removed-in-use = Removed. The running game keeps using it until you close the game.
live-plugin-older = A newer plugin comes with this editor.
live-plugin-update = Update the plugin
live-plugin-open-folder = Open the folder
live-plugin-in-use-note = You can remove the plugin at any time. A game that's running keeps using it until it closes, and won't load it again.
live-step-start = Start the game
live-step-start-note = It asks you to confirm that it uses SDK features each time: choose OK.
live-step-drive = Drive
live-step-drive-note = This page fills in by itself.
live-facts = What the plugin does
live-fact-reads = It only reads.
live-fact-reads-note = It uses the game's own SDK, which has no way to change the game or your saves.
live-fact-local = Nothing leaves this PC.
live-fact-local-note = It talks to the editor on this computer only.
live-fact-remove = You can remove it at any time.
live-fact-remove-note = From the Plugin menu on this page, also while the game is running.
sidebar-live = Game
live-vehicle = Your vehicle
live-other-game = { $running } is running, but the open save is from { $open }, so this is the wrong map and your position isn't shown. Open a { $running } save to see where you are.

## Wrapped: the career as a story of slides. The `wrapped-label-…` to `wrapped-fines-thousands`
## messages are drawn on the slides themselves, large: keep them short.

page-wrapped = Wrapped
wrapped-reading = Working out your routes…
wrapped-previous = Previous slide
wrapped-next = Next slide
wrapped-play = Play
wrapped-pause = Pause
wrapped-position = Slide { $slide } of { $count }
wrapped-colour = Colour
wrapped-accent-amber = Amber
wrapped-accent-orange = Orange
wrapped-accent-pink = Pink
wrapped-accent-violet = Violet
wrapped-accent-sky = Sky blue
wrapped-accent-mint = Mint
wrapped-accent-lime = Lime
wrapped-slides = Slides
wrapped-slide-cover = Cover
wrapped-slide-card = Summary card
wrapped-title = Title
wrapped-language = Language
wrapped-language-app = Same as the app
wrapped-options = Options
wrapped-light = Light
wrapped-hide-bank = Hide bank balance
wrapped-credit = { $app } · { $link }
wrapped-about-trips = About the trips
wrapped-reset = Reset
wrapped-reset-hint = Back to the default colour, title, language, options and slides.
wrapped-export-picture = Export this slide…
wrapped-export-picture-hint = This slide as a 1080 × 1920 PNG.
wrapped-exported-picture = Saved as { $file }
wrapped-export-pictures = Export all slides…
wrapped-export-pictures-hint = All slides as 1080 × 1920 PNGs.
wrapped-export-film = Export video…
wrapped-export-film-hint = The whole story as a video or GIF.
wrapped-export-film-needs-ffmpeg = Video export needs ffmpeg, which isn't installed. Install it and restart the editor.
wrapped-ffmpeg-about = Video export needs ffmpeg, a free tool.
wrapped-ffmpeg-install = Install ffmpeg
wrapped-ffmpeg-install-hint = A 100 MB download through winget, Windows' package manager.
wrapped-ffmpeg-installing = Installing ffmpeg… This can take a few minutes.
wrapped-ffmpeg-failed = Couldn't install ffmpeg. { $error } Or download it from ffmpeg.org and restart the editor.
wrapped-film-mp4 = MP4
wrapped-film-webm = WebM
wrapped-film-gif = GIF
wrapped-export-folder = Export here
wrapped-exporting = Exporting… { $percent } %
wrapped-exported-pictures = { $count ->
        [one] { $count } slide saved to { $folder }
       *[other] { $count } slides saved to { $folder }
    }
wrapped-exported-film = Video saved as { $file }
wrapped-export-failed = Couldn't export: { $error }
wrapped-note = The trips on the cover are a best guess: the shortest route along roads you've driven. Saves record where a delivery started and ended, not the route.
wrapped-money = { $currency }{ $amount }
wrapped-times = { $count }×
wrapped-label-distance = Distance
wrapped-label-trucks = Your trucks
wrapped-label-time = Time
wrapped-label-cargo = Cargo
wrapped-label-borders = Borders
wrapped-label-haul = Longest haul
wrapped-label-fines = Fines
wrapped-label-road = On the way
wrapped-label-business = The business
wrapped-label-class = Driver class
wrapped-cover-lead = Every road so far.
wrapped-cover-home = Based in { $city }
wrapped-distance-before = You drove
wrapped-distance-after = { $unit ->
        [mi] miles by truck.
       *[km] kilometres by truck.
    }
wrapped-laps = That's { $laps } times around the Earth.
wrapped-coach = Plus { $distance } by coach, carrying { $passengers ->
        [one] { $shown } passenger
       *[other] { $shown } passengers
    }.
wrapped-trucks-headline = { $deliveries ->
        [one] Your { $in_brand } delivery was in a { $brand }.
       *[other] { $in_brand } of { $deliveries } deliveries in a { $brand }.
    }
wrapped-trucks-owned = { $owned ->
        [one] You own { $shown } truck. You've driven { $used }.
       *[other] You own { $shown } trucks. You've driven { $used }.
    }
wrapped-hours-lead = real hours behind the wheel.
wrapped-game-days = in-game days, about { $years ->
        [one] { $years } year
       *[other] { $years } years
    }
wrapped-workshops = workshop visits
wrapped-fuel-stops = fuel stops
wrapped-cargo-headline = { $cargo }, { $count } times.
wrapped-cargo-never-twice = Never the same load twice.
wrapped-cargo-kinds = { $kinds ->
        [one] { $kinds } kind of cargo so far.
       *[other] { $kinds } different cargoes.
    }
wrapped-borders-headline = { $cities ->
        [one] { $cities } city
       *[other] { $cities } cities
    }, { $game ->
        [ats] { $regions ->
            [one] { $regions } state
           *[other] { $regions } states
        }
       *[ets2] { $regions ->
            [one] { $regions } country
           *[other] { $regions } countries
        }
    }.
wrapped-borders-lead = Most deliveries went to:
wrapped-haul-headline = { $from } to { $to }
wrapped-haul-about = { $cargo }, { $distance }, in one job.
wrapped-haul-damaged = It arrived { $damage } % damaged.
wrapped-haul-unpaid = You were paid nothing.
wrapped-fines-lead = { $offences ->
        [one] { $shown } offence, in { $distance }.
       *[other] { $shown } offences. One every { $distance }.
    }
wrapped-offence-collision = Collisions
wrapped-offence-no-sleep = Driving without sleep
wrapped-offence-wrong-way = Wrong way
wrapped-offence-speed-camera = Speed cameras
wrapped-offence-no-lights = No headlights
wrapped-offence-red-light = Red lights
wrapped-offence-speeding = Speeding, stopped
wrapped-offence-weighing = Skipped weighing
wrapped-offence-trailer = Illegal trailer
wrapped-offence-inspection = Skipped inspection
wrapped-offence-border = Illegal border crossing
wrapped-offence-hard-shoulder = Hard shoulder
wrapped-offence-damaged-vehicle = Damaged vehicle
wrapped-offence-other = Other offences
wrapped-road-headline = { $ferries ->
        [none] Fuel and crashes.
       *[some] Fuel, crashes and ferries.
    }
wrapped-fuel-litres = { $amount } L
wrapped-fuel-gallons = { $amount } gal
wrapped-fuel-per-100 = of diesel, about { $amount } L per 100 km
wrapped-fuel-mpg = of diesel, about { $amount } miles to the gallon
wrapped-collisions = crashes
wrapped-ferries = ferries and trains, on { $routes ->
        [one] { $routes } route
       *[other] { $routes } routes
    }
wrapped-earned = earned yourself.
wrapped-earned-with-drivers = earned yourself. Your { $drivers ->
        [one] { $shown } driver
       *[other] { $shown } drivers
    } made { $revenue }.
wrapped-best-job = Best paying job
wrapped-best-job-line = { $cargo }, { $distance }, { $income }
wrapped-bank = In the bank
wrapped-bank-beyond = We won't ask.
wrapped-bank-earned = After the bills.
wrapped-class-lead = { $class ->
        [amber-gambler] Which makes you an
       *[other] Which makes you a
    }
wrapped-class-fresh-start = Rookie
wrapped-class-amber-gambler = Amber Gambler
wrapped-class-lead-foot = Lead Foot
wrapped-class-model-citizen = Model Citizen
wrapped-class-long-hauler = Long Hauler
wrapped-class-road-regular = Road Regular
wrapped-why-fresh-start = { $deliveries ->
        [0] No deliveries yet.
        [one] { $deliveries } delivery so far. Early days.
       *[other] { $deliveries } deliveries so far. Early days.
    }
wrapped-why-amber-gambler = { $red_lights } red lights in { $deliveries } deliveries. { $speeding ->
        [one] { $speeding } speeding fine
       *[other] { $speeding } speeding fines
    }. { $wrong_way ->
        [one] { $wrong_way } time
       *[other] { $wrong_way } times
    } the wrong way.
wrapped-why-lead-foot = { $speeding } speeding fines in { $deliveries } deliveries.
wrapped-why-model-citizen = { $deliveries ->
        [one] { $deliveries } delivery and not one fine.
       *[other] { $deliveries } deliveries and not one fine.
    }
wrapped-why-long-hauler = You take the jobs that cross the whole map.
wrapped-why-road-regular = { $deliveries } deliveries, { $offences ->
        [one] { $offences } fine
       *[other] { $offences } fines
    }, and still on the road.
wrapped-caption-distance = { $unit ->
        [mi] { $count ->
            [one] mile
           *[other] miles
        }
       *[km] { $count ->
            [one] kilometre
           *[other] kilometres
        }
    }
wrapped-caption-deliveries = { $count ->
        [one] delivery
       *[other] deliveries
    }
wrapped-caption-cities = { $count ->
        [one] city
       *[other] cities
    }
wrapped-caption-regions = { $game ->
        [ats] { $count ->
            [one] state
           *[other] states
        }
       *[ets2] { $count ->
            [one] country
           *[other] countries
        }
    }
wrapped-caption-fines = in fines
wrapped-caption-class = driver class
wrapped-fines-thousands = { $currency }{ $amount }k
