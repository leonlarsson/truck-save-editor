# German.
#
# Deutscher Text für Truck Save Editor.
#
# Fluent-Format: https://projectfluent.org/fluent/guide/
# Ein Begriff, ein Wort: Wird hier ein Wort für etwas verwendet, dann überall dasselbe.
# Zahlen in $count wählen die Pluralform; Beträge kommen fertig formatiert.
# Jede Nachricht aus en.ftl steht auch hier, mit denselben Variablen (ein Test prüft das).

## Start screen

start-choose = Wähle einen Spielstand zum Bearbeiten
start-looking = Suche nach deinen Spielständen…
start-none-title = Keine Spielstände gefunden
start-none-body = An keinem der Orte unten gibt es ein Profil des Spiels. Wenn du auf diesem PC spielst, starte das Spiel und speichere einmal: Die Liste wird aktualisiert, wenn du zu diesem Fenster zurückkehrst. Liegen deine Spielstände woanders, etwa in einer Sicherung oder auf einem anderen Laufwerk, füge diesen Ordner hinzu.
start-look-again = Erneut suchen
start-your-saves = Deine Spielstände
start-game-saves = Vom Spiel gespeichert
start-game-saves-hint = Automatische und Schnellspeicherungen. Das Spiel ersetzt sie beim Spielen.
start-game-saves-more = { $count ->
    [one] Einen weiteren anzeigen
   *[other] { $count } weitere anzeigen
}
start-game-saves-fewer = Weniger anzeigen
start-showing-cloud = { $count ->
    [one] Ein Spielstand in „{ $name }“, in Steam Cloud gespeichert und damit auf jedem PC gleich, auf dem du spielst.
   *[other] { $count } Spielstände in „{ $name }“, in Steam Cloud gespeichert und damit auf jedem PC gleich, auf dem du spielst.
}
start-showing-local = { $count ->
    [one] Ein Spielstand in „{ $name }“, nur auf diesem PC.
   *[other] { $count } Spielstände in „{ $name }“, nur auf diesem PC.
}
start-profile-empty-title = Noch keine Spielstände in „{ $name }“
start-profile-empty-body = Speichere einmal im Spiel, dann erscheint der Spielstand hier. Die Liste wird aktualisiert, wenn du zu diesem Fenster zurückkehrst.
start-folders = Wo nach Spielständen gesucht wird
start-folders-description = Das Spiel speichert jedes Profil in Steam Cloud oder auf diesem PC, je nach den Profileinstellungen im Spiel.
start-folders-missing = { $count ->
    [one] Auch in einem Ordner gesucht, den es auf diesem PC nicht gibt
   *[other] Auch in { $count } Ordnern gesucht, die es auf diesem PC nicht gibt
}
start-folders-missing-hide = Nicht vorhandene Ordner ausblenden
start-folder-added = Von dir hinzugefügt
start-folder-profiles = { $count ->
    [one] Ein Profil
   *[other] { $count } Profile
}
start-folder-empty = Keine Profile
start-folder-missing = Nicht vorhanden
start-folder-no-steam = Steam wurde auf diesem PC nicht gefunden
start-folder-show = Ordner anzeigen
start-folder-remove = Hier nicht mehr suchen
start-folder-add = Ordner hinzufügen…
start-folder-drop = Oder zieh einen Spielstand- oder Profilordner auf dieses Fenster.
start-folder-choose = Wähle einen Ordner mit Spielständen
start-folder-not-saves = Keine Spielstände oder Profile in { $path }. Wähle den Ordner „profiles“ des Spiels, den Ordner eines Profils oder eines Spielstands.
start-slot-missing = { $count ->
    [one] Braucht einen DLC oder Mod, der nicht installiert ist
   *[other] Braucht { $count } DLCs oder Mods, die nicht installiert sind
}
start-slot-number = Speicherplatz { $number }
start-slot-search = Nach Name oder Speicherplatz suchen
start-profile = Profil
start-profile-search = Profile suchen…
profile-place = { $name } · { $place }
profile-game-place = { $name } · { $game } · { $place }
start-game-detail = { $profiles ->
    [one] Ein Profil
   *[other] { $profiles } Profile
} · { $saves ->
    [one] ein Spielstand
   *[other] { $saves } Spielstände
}
start-game-none = Auf diesem PC nicht gefunden
location-steam-cloud = Steam Cloud
location-this-pc = Dieser PC
location-loose = Ein einzelner Spielstand

## Lists

list-separator = { ", " }

## Save slot names (for saves without a name of their own)

slot-unnamed = Unbenannter Spielstand
slot-autosave = Automatische Speicherung
slot-autosave-drive = Automatische Speicherung während der Fahrt
slot-autosave-job = Automatische Speicherung bei einem Auftrag
slot-quicksave = Schnellspeicherung
slot-multiplayer-backup = Vor dem Konvoi

## How long ago

time-just-now = gerade eben
time-minutes-ago = { $count ->
    [one] vor 1 Minute
   *[other] vor { $count } Minuten
}
time-hours-ago = { $count ->
    [one] vor 1 Stunde
   *[other] vor { $count } Stunden
}
time-days-ago = { $count ->
    [one] vor 1 Tag
   *[other] vor { $count } Tagen
}
time-weeks-ago = { $count ->
    [one] vor 1 Woche
   *[other] vor { $count } Wochen
}
time-months-ago = { $count ->
    [one] vor 1 Monat
   *[other] vor { $count } Monaten
}
time-years-ago = { $count ->
    [one] vor 1 Jahr
   *[other] vor { $count } Jahren
}

## Sidebar and pages

sidebar-new = Neu
sidebar-career = Karriere
sidebar-company = Unternehmen
sidebar-map = Karte
sidebar-advanced = Erweitert
page-overview = Übersicht
page-fleet = Flotte
page-garages = Garagen
headquarters = Hauptquartier
headquarters-pick = Wähle eine Stadt
page-drivers = Fahrer
page-map = Karte
page-cities = Städte
page-world-map = Weltkarte
page-gallery = Galerie
page-all-data = Alle Daten
switch-save = Spielstand wechseln

## Header

header-subtitle = { $game } · { $place }
changes-count = { $count ->
    [0] Keine Änderungen
    [one] 1 Änderung
   *[other] { $count } Änderungen
}
discard = Verwerfen
save = Speichern
save-open = Speichern…
details-open = Details…
settings-open = Einstellungen…
game-settings-open = Spieleinstellungen…
saving = Wird gespeichert…

## Opening, closing and saving

opening = „{ $name }“ wird geöffnet…
open-failed = „{ $name }“ konnte nicht geöffnet werden
close-unsaved-title = „{ $name }“ ohne Speichern schließen?
close-unsaved-body = { $count ->
    [one] Deine Änderung geht verloren.
   *[other] Deine { $count } Änderungen gehen verloren.
}
close-unsaved-confirm = Ohne Speichern schließen
quit-unsaved-title = Beenden, ohne „{ $name }“ zu speichern?
quit-unsaved-confirm = Ohne Speichern beenden
save-confirm-title = Änderungen an „{ $name }“ speichern?
cancel = Abbrechen
save-as-new-slot = Als neuen Speicherplatz speichern
save-as-new-slot-tooltip = Schreibt die Änderungen in einen neuen Speicherplatz und lässt diesen unverändert.
save-as-new-slot-loose = Dieser Spielstand liegt einzeln außerhalb eines Profils, daher gibt es kein Profil für einen neuen Speicherplatz.
save-as-new-slot-running = Schließe zuerst das Spiel: Ein neuer Spielstand erscheint in der Liste des laufenden Spiels vielleicht nicht.
new-slot-name = { $name } (bearbeitet)
saved-as-new-title = Als „{ $name }“ gespeichert und geprüft
saved-as-new-body = „{ $original }“ ist unverändert. Du bearbeitest jetzt den neuen Speicherplatz.
save-confirm-note = Zuerst wird eine Sicherung des Speicherplatzes angelegt, und nach dem Schreiben wird der Spielstand erneut gelesen und geprüft.
save-confirm-running = Das Spiel läuft. Lade diesen Spielstand nach dem Speichern über das Menü des Spiels (überschreibst du ihn vorher im Spiel, sind die Änderungen weg). Um ihn nach dem Laden erneut zu ändern, überschreibe ihn im Spiel und öffne ihn dann hier noch einmal.
save-running-game-slot = Das Spiel läuft und schreibt diesen Spielstand beim Spielen selbst. Schließe das Spiel, um hier zu speichern, oder behalte die Änderungen mit Anderen überschreiben… in einem deiner eigenen Spielstände.
save-running-profile = Das Spiel läuft, und einige dieser Änderungen betreffen das Profil (etwa den Unternehmensnamen), das das Spiel beim Beenden schreibt. Schließe das Spiel, um sie zu speichern.
save-running-cloud = Das Spiel läuft, und dieses Profil liegt in Steam Cloud: Das Spiel liest seine Spielstände über Steam und sieht eine Änderung erst nach einem Neustart. Schließe das Spiel, um zu speichern.
save-running-loaded = Das Spiel hat diesen Spielstand geladen, seit es ihn zuletzt gespeichert hat, und behält diese Kopie, bis es ihn überschreibt oder neu startet. Es würde diese Änderungen also nicht sehen. Überschreibe den Spielstand im Spiel, öffne ihn dann hier noch einmal und nimm die Änderungen vor.
save-changed-on-disk = Dieser Spielstand hat sich geändert, seit du ihn geöffnet hast: Das Spiel hat ihn überschrieben. Wenn du diese Änderungen speicherst, geht dieser Spielstand verloren. Öffne ihn noch einmal und nimm die Änderungen dort vor.
save-over-slot-games-own = Das Spiel schreibt diesen selbst
save-over-slot-loaded = Im Spiel geladen: zuerst dort überschreiben
save-confirm-cloud = Dieses Profil liegt in Steam Cloud: Fragt Steam, welche Kopie behalten werden soll, wähle die auf diesem PC. „Als neuen Speicherplatz speichern“ ist aus, weil das Spiel nur Spielstände anzeigt, die es selbst angelegt hat. Um diesen Spielstand zu behalten, überschreibe stattdessen einen anderen.
save-prepare-failed = Der Spielstand konnte nicht vorbereitet werden
save-no-backup-folder-title = Speichern nicht möglich
save-no-backup-folder = Es gibt keinen Ordner für Sicherungen, daher wurde nichts geschrieben.
save-over-other = Anderen überschreiben…
save-over-other-tooltip = Schreibt die Änderungen über einen anderen Spielstand dieses Profils und lässt diesen unverändert. Funktioniert mit Steam Cloud.
save-over-pick-title = Welchen Spielstand überschreiben?
save-over-pick-body = Der gewählte wird gesichert und dann durch „{ $original }“ mit deinen Änderungen ersetzt. Er behält seinen Namen. „{ $original }“ bleibt unverändert.
save-over-confirm-title = „{ $name }“ ersetzen?
save-over-confirm-body = „{ $name }“ wird zuerst gesichert und dann durch „{ $original }“ mit deinen Änderungen ersetzt, unter seinem eigenen Namen. „{ $original }“ bleibt unverändert, und du bearbeitest danach „{ $name }“.
save-over-confirm = Ersetzen
save-over-no-backups = Es gibt keinen Ort für die Sicherung, daher wurde nichts geschrieben.
saved-over-title = „{ $name }“ überschrieben und geprüft
saved-over-body = „{ $original }“ ist unverändert. Du bearbeitest jetzt den anderen Spielstand.
duplicate-tooltip = Duplizieren…
duplicate-cloud = Bei Steam Cloud zeigt das Spiel nur Spielstände, die es selbst geschrieben hat, daher wäre eine hier erstellte Kopie im Spiel nicht zu sehen. Speichere im Spiel auf einen neuen Speicherplatz oder kopiere das ganze Profil als lokales Profil (Profilwerkzeuge).
duplicate-loose = Ein einzelner Spielstand hat kein Profil, in das eine Kopie könnte.
duplicate-title = „{ $name }“ duplizieren?
duplicate-body = Eine Kopie, „{ $copy }“, kommt auf einen neuen Speicherplatz des Profils. „{ $name }“ bleibt unverändert.
duplicate-confirm = Duplizieren
duplicate-name = { $name } (Kopie)
duplicated-title = Als „{ $name }“ dupliziert
duplicated-body = „{ $original }“ ist unverändert.
duplicate-failed = „{ $name }“ konnte nicht dupliziert werden
saved-title = „{ $name }“ gespeichert und geprüft
saved-backup = Die vorherige Version liegt unter Sicherungen.
save-failed = „{ $name }“ konnte nicht gespeichert werden
save-profile-failed = Der Spielstand wurde geschrieben, der Unternehmensname aber nicht: Er wartet noch darauf, gespeichert zu werden

## Warnings

newer-game-warning = Dieser Spielstand stammt aus einer neueren Spielversion, als mit diesem Editor getestet wurde. Alles, was der Editor nicht versteht, bleibt unverändert, aber prüfe deine Änderungen im Spiel und behalte die Sicherung.

## Undo and redo

undo = Rückgängig
redo = Wiederholen
save-tooltip = Änderungen prüfen und speichern (Ctrl+S)
undo-tooltip = Rückgängig (Ctrl+Z)
redo-tooltip = Wiederholen (Ctrl+Shift+Z)

## Jobs

page-jobs = Aufträge
jobs-summary = { $count ->
    [one] 1 Auftragsangebot
   *[other] { $amount } Auftragsangebote
}
jobs-offers = Auftragsangebote
jobs-keep = Jedes Angebot eine Woche behalten
jobs-keep-tooltip = Jedes Auftragsangebot bleibt mindestens eine Woche Spielzeit bestehen, damit das gewünschte noch da ist.
jobs-kept-week = Mindestens eine Woche behalten
jobs-table = Auftragsangebote
jobs-search = Nach Stadt, Unternehmen oder Fracht suchen
jobs-filter-my-garages = Von meinen Garagen
jobs-filter-urgent = Dringend
jobs-filter-no-ferry = Ohne Fähre
column-from = Von
column-to = Nach
column-cargo = Fracht
column-distance = Entfernung
column-expires = Läuft ab
column-urgency = Dringlichkeit
job-place = { $company }, { $city }
job-urgency-standard = Standard
job-urgency-important = Wichtig
job-urgency-urgent = Dringend
new-job-open = Auftrag erstellen…
new-job-title = Auftrag erstellen
new-job-description = Stellt beim Speichern einen Auftrag auf den Frachtmarkt: von einer Firma, die die Fracht versendet, zu einer, die sie annimmt, auf einem Auflieger, auf dem das Spiel diese Fracht schon fährt.
new-job-from = Von
new-job-cargo = Fracht
new-job-to = Nach
new-job-trailer-label = Auflieger
new-job-pick = Wählen…
new-job-company = { $company }, { $city }
new-job-cargo-on = { $cargo } · { $body }
new-job-trailer = { $body }, { $chassis } · { $count ->
    [one] 1 Einheit
   *[other] { $count } Einheiten
}
new-job-add = Auftrag hinzufügen
new-job-added = Der Auftrag kommt beim Speichern auf den Markt
new-job-incomplete = Wähle Start, Fracht, Ziel und Auflieger.
new-job-no-route = Kein Angebot zwischen diesen Städten liefert die Strecke, und die Karte ist noch nicht gelesen.
new-job = Neuer Auftrag
new-job-before = Keiner
new-job-after = { $cargo }, { $from } → { $to }
job-expires-in = { $minutes ->
    [one] in 1 Minute
   *[other] in { $minutes } Minuten
}
job-expires-in-hours = { $hours ->
    [one] in 1 Stunde
   *[other] in { $hours } Stunden
}
job-expires-in-days = { $days ->
    [one] in 1 Tag
   *[other] in { $days } Tagen
}
job-expired = Abgelaufen
job-ferry = { $distance } · Fähre

## Detail panels

detail-truck = Lkw
detail-coach = Reisebus
detail-trailer = Auflieger
detail-driver = Fahrer
detail-garage-in = Garage in { $city }
detail-about = Info
detail-gone = Das ist nicht mehr im Spielstand.
part-engine = Motor
part-transmission = Getriebe
part-cabin = Kabine
part-chassis = Fahrgestell
part-body = Aufbau
part-wheels = Räder
repair-all-parts = Alles reparieren
fill-tank = Volltanken
driver-from = Aus { $city }
driver-now-in = Jetzt in { $city }
driver-max = Diesen Fahrer maximieren
garage-empty = Keine
garage-make-large = Groß ausbauen
garage-buy-large = Kaufen, groß

## Filters

filter-count = { $shown } von { $total }
filter-no-matches = Keine Treffer
filter-no-matches-body = Versuche eine andere Suche oder setze die Filter zurück.
drivers-none = Noch keine Fahrer eingestellt
drivers-none-body = Füge hier einen Fahrer hinzu, oder stelle im Spiel einen bei einer Arbeitsagentur ein.
jobs-none = Keine Auftragsangebote
jobs-none-body = Das Spiel füllt die Auftragsangebote, während du fährst; dieser Spielstand hat noch keine.
filter-clear = Filter zurücksetzen
fleet-search = Nach Modell, Kennzeichen oder Garage suchen
fleet-filter-worn = Reparaturbedürftig
fleet-filter-no-garage = Ohne Garage
fleet-filter-yours = Deine
fleet-yours = Deiner
garages-search = Nach Stadt suchen
garages-filter-owned = Im Besitz
garages-filter-not-large = Nicht groß
drivers-search = Nach Stadt suchen
drivers-filter-not-maxed = Nicht maximiert
map-search = Nach Stadt suchen
map-filter-not-visited = Nicht besucht
map-filter-dealer-locked = Händler noch nicht gefunden
map-filter-recruitment-locked = Agentur noch nicht gefunden

## Quick start

quick-start = Schnellstart
quick-start-open = Schnellstart…
quick-start-description = Die üblichen Änderungen für eine neue Karriere, auf einmal. Lege im Spiel ein neues Profil an, öffne hier seinen Spielstand und wähle, was du willst. Ein Rückgängig nimmt alles zurück, und nichts wird geschrieben, bevor du speicherst.
quick-start-rich = Reicher Start
quick-start-everything = Alles freigeschaltet
quick-start-money = Kontostand festlegen
quick-start-hq-garage = Eine große Garage in { $city }
quick-start-apply = Anwenden
quick-start-no-coaches = Dieser Spielstand hat keine Reisebus-Karriere (Coaches-DLC).
quick-start-no-hq = Dieser Spielstand hat noch keine Hauptquartier-Stadt.
quick-start-hq-large = Deine Hauptquartier-Garage ist bereits groß.
quick-start-needs-game = Dafür muss das Spiel auf diesem PC installiert sein: Seine Daten sagen, welche Städte sie haben.
quick-start-online-dealer = Lkw online kaufen freischalten
quick-start-online-dealer-open = Du kannst bereits Lkw online kaufen.
quick-start-online-dealer-needs-dealer = Dafür muss ein Lkw-Händler entdeckt sein: Wähle auch Alle Händler freischalten.

## Settings

page-settings = Einstellungen
page-game-settings = Spieleinstellungen
settings-language = Sprache
settings-language-description = Die Sprache der App. Die Namen aus dem Spiel (Städte, Fracht, Ränge) folgen ihr, wenn das Spiel sie in dieser Sprache hat.
settings-appearance = Darstellung
settings-appearance-system = Wie das System
theme = Design
theme-edit = Design bearbeiten…
theme-edit-palette = Design bearbeiten
settings-appearance-description = Das Design des Editors: immer eines, oder eines, wenn das System hell ist, und eines, wenn es dunkel ist. Änderst du die Farben eines Designs, wird es dein eigenes, und ein Design lässt sich als Text teilen.
settings-theme-for-light = Wenn das System hell ist
settings-theme-for-dark = Wenn das System dunkel ist
theme-builtin-light = Hell
theme-builtin-dark = Dunkel
theme-old-steam = Altes Steam
theme-xp = XP
theme-retro = Retro
theme-retro-light = Retro hell
theme-night-cab = Nachtkabine
theme-copy-name = { $theme } (eigenes)
theme-pasted-name = Eingefügtes Design
theme-description = Jede Farbe des gezeigten Designs. Eine Änderung zeigt sich sofort.
theme-built-in = Ein eingebautes Design. Änderst du eine Farbe, entsteht eine Kopie davon, deine eigene.
theme-unofficial = Ein inoffizielles Aussehen im Stil einer älteren App, nicht von ihren Machern erstellt oder unterstützt.
theme-name = Name
theme-copy-tooltip = Kopiert das gezeigte Design als eine Zeile Text zum Teilen.
theme-paste-tooltip = Fügt ein als Text geteiltes Design aus der Zwischenablage zu deinen Designs hinzu.
theme-added = Design hinzugefügt: { $theme }
theme-delete = Design löschen…
theme-delete-built-in = Eingebaute Designs lassen sich nicht löschen.
theme-delete-confirm-title = „{ $theme }“ löschen?
theme-delete-confirm-description = Seine Farben sind dann endgültig weg: Kopiere es vorher, um sie zu behalten. Wo es gewählt war, wird stattdessen { $based_on } gezeigt.
theme-delete-confirm = Löschen
theme-search = Farben suchen
theme-changed = Geändert
theme-colour-changed = { $colour } · geändert
theme-reset-colour = Zurücksetzen
theme-copy = Design kopieren
theme-copied = Design kopiert
theme-paste = Design einfügen
theme-not-a-theme = Die Zwischenablage enthält kein Design. Kopiere eins mit Design kopieren und füge es dann hier ein.
theme-group-shape = Form und Größe
theme-shape-radius = Ecken
theme-shape-radius-large = Ecken von Dialogen und Benachrichtigungen
theme-shape-size = Größe von Text und Abständen
theme-shape-shadows = Schatten unter Schaltflächen und Feldern
theme-shape-bevels = Abgeschrägte Schaltflächen und Felder
theme-colour-gradient = Verlauf { $from } → { $to }
theme-gradient = Verlauf
theme-gradient-to = Geht über in
theme-gradient-to-colour = Die Farbe, in die { $colour } übergeht
theme-gradient-down = Von oben nach unten
theme-gradient-across = Von links nach rechts
theme-bevel-light = Helle Kante
theme-bevel-dark = Dunkle Kante
theme-shape-pixels = { $value } px
theme-group-general = Allgemein
theme-group-accents = Akzente
theme-group-status = Status
theme-group-buttons = Schaltflächen
theme-group-lists = Listen und Tabellen
theme-group-navigation = Seitenleiste und Tabs
theme-group-controls = Steuerelemente und Diagramme
theme-group-palette = Palette
theme-group-other = Sonstiges
settings-game = Spielordner
settings-game-description = Wo { $game } installiert ist. Der Editor liest daraus Level-Tabellen, Namen und Symbole und ändert dort nie etwas.
settings-game-found = Automatisch gefunden
settings-game-picked = Von dir gewählt
settings-game-not-found = Nicht gefunden. Wähle den Ordner, in dem das Spiel installiert ist.
settings-game-not-game = Dieser Ordner enthält das Spiel nicht: Es gibt keine def.scs.
settings-game-choose = Ordner wählen…
settings-game-automatic = Automatisch finden
settings-backups = Sicherungen
settings-backups-description = Bei jedem Speichern wird eine Sicherung des Speicherplatzes angelegt und hier aufbewahrt, außerhalb der Ordner des Spiels.
settings-backups-open = Ordner öffnen
settings-backups-change = Ordner wählen…
settings-backups-change-tooltip = Sicherungen in einem anderen Ordner aufbewahren, etwa auf einem anderen Laufwerk.
settings-backups-choose = Ordner für Sicherungen wählen
settings-backups-default = Üblichen Ordner verwenden
settings-backups-default-tooltip = Bewahrt Sicherungen wieder in { $folder } auf.
settings-backups-inside-saves = Dieser Ordner liegt in { $folder }, wo das Spiel seine Spielstände aufbewahrt. Sicherungen dort könnten von Steam Cloud hochgeladen oder vom Spiel für ein Profil gehalten werden: Wähle einen Ordner außerhalb.
settings-backups-not-writable = Der Editor kann in diesem Ordner nicht schreiben. Wähle einen anderen.
settings-backups-moving = Sicherungen werden verschoben…
backups-move-title = Sicherungen in den neuen Ordner verschieben?
backups-move-body = Die bisherigen Sicherungen liegen in { $folder }. Verschiebe sie mit, oder lass sie dort: Zurückgelassene Sicherungen erscheinen erst wieder unter Sicherungen, wenn dieser Ordner erneut gewählt wird.
backups-move = Sicherungen verschieben
backups-leave = Dort lassen
backups-moved = Sicherungen nach { $folder } verschoben
backups-move-failed = Die Sicherungen konnten nicht verschoben werden: Alle liegen noch in { $folder }, und neue kommen weiterhin dorthin
game-settings = Im Spiel
game-settings-description = Einstellungen des Spiels selbst, in seiner config.cfg. Die Datei wird vor jeder Änderung gesichert.
game-settings-console = Entwicklerkonsole (im Spiel mit ~ öffnen)
game-settings-convoy = Konvois mit bis zu { $count } Lkw
game-settings-running = Schließe das Spiel, um das zu ändern: Es schreibt seine Einstellungen beim Beenden.
game-settings-none = Die Einstellungsdatei des Spiels wurde nicht gefunden. Starte das Spiel einmal und komm dann zurück.
game-settings-failed = Die Einstellungen des Spiels konnten nicht geändert werden: { $error }
settings-updates = Updates
settings-updates-description = Der Editor kann bei GitHub nachfragen, ob eine neuere Version erschienen ist. Nur dann nutzt er das Internet, und nichts über dich oder deine Spielstände wird gesendet. Zum Aktualisieren lädst du die neue Version herunter und ersetzt die .exe; deine Einstellungen und Sicherungen bleiben.
updates-not-checked = Noch nicht geprüft.
updates-checking = Wird geprüft…
updates-up-to-date = Du hast die neueste Version ({ $version }).
updates-available = Version { $version } ist verfügbar.
updates-download = Herunterladen…
updates-failed = GitHub nicht erreichbar. Prüfe die Verbindung und versuche es erneut.
updates-check-now = Jetzt prüfen
updates-check-on-start = Beim Start des Editors prüfen
updates-banner = Version { $version } ist verfügbar
updates-sidebar = Auf { $version } aktualisieren…
update-dialog-body = Du hast Version { $current }. Herunterladen bringt dich zu GitHub, wo du die neue Version bekommst.
update-skip = Diese Version überspringen
update-later = Später erinnern
settings-live-log = Live-Protokoll
settings-live-log-description = Um ein Problem mit Live zu melden. Es enthält nur Zeiten, nichts aus deinen Spielständen.
settings-live-log-on = Live-Protokoll schreiben
settings-live-log-open = Ordner öffnen
settings-reset = Editor zurücksetzen
settings-reset-description = Setzt die Einstellungen des Editors auf den ersten Start zurück: Sprache, Design, Spielordner, auf dem Startbildschirm hinzugefügte Ordner und die Suche nach Updates. Deine Designs, Spielstände und Sicherungen bleiben, wie sie sind.
settings-reset-button = Einstellungen zurücksetzen…
settings-reset-confirm-title = Einstellungen des Editors zurücksetzen?
settings-reset-confirm = Zurücksetzen
settings-reset-themes-button = Einstellungen und Designs zurücksetzen…
settings-reset-themes-none = Du hast keine eigenen Designs zum Löschen.
settings-reset-themes-confirm-title = { $count ->
    [one] Einstellungen des Editors zurücksetzen und dein Design löschen?
   *[other] Einstellungen des Editors zurücksetzen und deine { $count } Designs löschen?
}
settings-reset-themes-description = { $count ->
    [one] Setzt die Einstellungen des Editors auf den ersten Start zurück und löscht das Design, das du erstellt oder eingefügt hast, endgültig: Kopiere es vorher, um es zu behalten. Deine Spielstände und Sicherungen bleiben, wie sie sind.
   *[other] Setzt die Einstellungen des Editors auf den ersten Start zurück und löscht die { $count } Designs, die du erstellt oder eingefügt hast, endgültig: Kopiere vorher die, die du behalten willst. Deine Spielstände und Sicherungen bleiben, wie sie sind.
}
settings-reset-themes-confirm = Zurücksetzen und löschen
settings-about = Info
settings-version = Version { $version }
settings-source = Quellcode auf GitHub
licences-open = Open-Source-Lizenzen
licences-title = Open-Source-Lizenzen
licences-description = Der Editor ist mit Code aus anderen Projekten gebaut, unter deren Lizenzen. Zuerst der für ihn angepasste Code, dann jede Bibliothek im Editor mit ihrer Lizenz (zum Lesen eine öffnen).
settings-not-affiliated = Nicht mit SCS Software verbunden oder von SCS Software unterstützt.

## Command palette

palette-open = Befehle…
palette-shortcut = Ctrl+K
settings-shortcut = Ctrl+,
palette-placeholder = Befehl oder Seite eingeben…
palette-group-pages = Gehe zu
palette-group-actions = Aktionen
palette-group-app = Spielstand und App
palette-go = { $page }
palette-max-truck-skills = Alle Lkw-Fähigkeiten maximieren
palette-max-coach-skills = Alle Reisebus-Fähigkeiten maximieren
palette-all-adr = { $game ->
    [ats] Alle Gefahrgutklassen
   *[other] Alle ADR-Klassen
}
palette-repair-trucks = Alle Lkw reparieren
palette-repair-coaches = Alle Reisebusse reparieren
palette-repair-trailers = Alle Auflieger reparieren
palette-refuel-all = Alle volltanken
palette-save = Speichern…
palette-buy-all-garages = Alle Garagen kaufen, alle groß
palette-upgrade-owned-garages = Eigene Garagen groß ausbauen
palette-discard = Änderungen verwerfen
palette-theme = Hellen oder dunklen Modus wechseln
report-problem = Problem melden…
support = Entwicklung unterstützen
support-tip = Gefällt dir der Editor? Gib ein Trinkgeld auf Buy Me a Coffee. Öffnet sich im Browser.
thanks-title = Gefällt dir der Editor?
thanks-body = { $app } ist kostenlos. Wenn er dir geholfen hat, kannst du die Entwicklung mit einem Trinkgeld unterstützen. Er fragt nur dieses eine Mal.
thanks-close = Nein danke
report-this = Dieses Problem melden
report-description = Öffnet ein neues Issue auf GitHub in deinem Browser, mit der Version des Editors schon ausgefüllt. Gesendet wird erst, wenn du es veröffentlichst.
crash-title = Der Editor wurde beim letzten Mal unerwartet beendet
crash-body = Etwas ist schiefgelaufen und er musste anhalten. Deine Spielstände wurden nicht angerührt: Nichts wird ohne Sicherung geschrieben. Eine Meldung öffnet ein GitHub-Issue mit dem, was passiert ist, zum Prüfen und Veröffentlichen.
crash-dismiss = Ausblenden
palette-live-settings = Live-Einstellungen
palette-save-as-text = Spielstand als Text zeigen
palette-report = Problem auf GitHub melden

## Backups

backups = Sicherungen
backups-intro = Bei jedem Speichern wird eine Sicherung des Speicherplatzes angelegt, außerhalb der Ordner des Spiels. Beim Wiederherstellen wird zuerst gesichert, was jetzt da ist, sodass auch das rückgängig gemacht werden kann.
backups-none = Noch keine Sicherungen
backups-none-body = Eine wird angelegt, wenn du diesen Speicherplatz zum ersten Mal speicherst.
backup-made-at = Angelegt { $time } (UTC)
backup-show = Im Ordner zeigen
backup-restore = Wiederherstellen
restore-title = „{ $name }“ aus dieser Sicherung wiederherstellen?
restore-body = { $changes ->
    [0] Was jetzt im Speicherplatz ist, wird zuerst gesichert.
    [one] Was jetzt im Speicherplatz ist, wird zuerst gesichert. Deine ungespeicherte Änderung geht verloren.
   *[other] Was jetzt im Speicherplatz ist, wird zuerst gesichert. Deine { $changes } ungespeicherten Änderungen gehen verloren.
}
restored-title = „{ $name }“ wiederhergestellt
restored-body = Der Speicherplatz ist wieder so geöffnet, wie er in der Sicherung war.
restore-failed = „{ $name }“ konnte nicht wiederhergestellt werden

## Overview

amount-hint = Versuche 2.5m, 10k, +1m oder -500k.
company-section = Dein Unternehmen
profile-name = Profilname
company-name = Unternehmensname
company-name-description = Der Name deines Unternehmens und deines Profils, für das ganze Profil: jeden Spielstand darin. Sie stehen in der Profildatei, die vor dem Schreiben gesichert wird.
money = Kontostand
money-description = Der Kontostand deines Unternehmens.
money-label = Kontostand
experience = Lkw-Erfahrung
experience-description = Dein Level als Lkw-Fahrer.
experience-label = Lkw-Erfahrungspunkte
coach-experience = Reisebus-Erfahrung
coach-experience-description = Reisebusfahren ist eine eigene Karriere.
coach-experience-label = Reisebus-Erfahrungspunkte
experience-unit = XP
experience-amount = { $amount } XP
skills = Lkw-Fähigkeiten
level-number = Level { $level }
level-progress = { $percent }% bis Level { $next }
level-progress-label = Fortschritt bis zum nächsten Level
level-step = { $count ->
    [one] 1 Level
   *[other] { $count } Level
}
coach-skills = Reisebus-Fähigkeiten
coach-skills-description = Jede Reisebus-Fähigkeit geht bis Level 3.
coach-services = Busdienste
coach-services-description = Deine Buskarriere, wie die Statistik des Spiels sie zeigt. Das Spiel berechnet sie aus den protokollierten Diensten, daher werden Fahrgäste auf sie verteilt.
coach-service-count = Dienste
coach-passengers = Beförderte Fahrgäste
coach-average-satisfaction = Durchschnittliche Zufriedenheit
coach-best-satisfaction = Beste Zufriedenheit
coach-distance = Busstrecke
coach-stops = Gefundene Haltestellen
coach-stops-found = { $found } von { $count }
coach-perfect-satisfaction = Perfekte Zufriedenheit
coach-perfect-satisfaction-tooltip = Die Fahrgäste jedes protokollierten Dienstes steigen voll zufrieden aus, Durchschnitt und Bestwert werden 100 %.
coach-discover-stops = Alle Haltestellen entdecken
coach-discover-stops-tooltip = Markiert jede Bushaltestelle auf der Karte als gefunden, als wärst du an jeder gewesen.
coach-skill-longer-duties = Längere Dienste
coach-skill-longer-duties-description = Mehr Haltestellen pro Dienst
coach-skill-demanding-timetables = Anspruchsvolle Fahrpläne
coach-skill-demanding-timetables-description = Strengere Fahrpläne, die mehr XP bringen
coach-skill-premium-service = Premium-Service
coach-skill-premium-service-description = Fahrgäste, die mehr zahlen und weniger verzeihen
coach-skill-cushioned-journey = Sanftes Fahren
coach-skill-cushioned-journey-description = Ruhiges Fahren bringt mehr Geld und mehr XP
coach-skill-passenger-favourite = Fahrgastliebling
coach-skill-passenger-favourite-description = Fehlerfreies Fahren steigert die Zufriedenheit
coach-skill-ecodriving = Sparsame Fahrweise
coach-skill-ecodriving-description = Verbraucht weniger Kraftstoff
skills-description = Klicke auf ein Level, um es festzulegen. Klicke erneut auf das höchste gefüllte Level, um es zu senken.
skills-max = Alle Fähigkeiten maximieren
skill-level = Level { $level }
skill-level-of = { $skill }: Level { $level } von { $max }
skill-long-distance = Fernfahrten
skill-long-distance-description = Schaltet Aufträge über längere Strecken frei
skill-high-value-cargo = Hochwertige Fracht
skill-high-value-cargo-description = Hochwertige Ladungen, die mehr einbringen
skill-fragile-cargo = Zerbrechliche Fracht
skill-fragile-cargo-description = Ladungen, die leicht zerbrechen
skill-just-in-time = Just-In-Time-Lieferung
skill-just-in-time-description = Dringende Aufträge mit knappen Fristen
skill-ecodriving = Sparsame Fahrweise
skill-ecodriving-description = Verbraucht weniger Kraftstoff
adr = { $game ->
    [ats] Gefahrgut
   *[other] ADR
}
adr-description = Gefahrgut, das dein Fahrer transportieren darf.
adr-all = Alle Klassen
adr-none = Keine
adr-some = { $count } von { $total } Klassen
adr-explosives = Explosivstoffe
adr-gases = Gase
adr-flammable-liquids = Entzündbare Flüssigkeiten
adr-flammable-solids = Entzündbare Feststoffe
adr-toxic = Giftige Stoffe
adr-corrosive = Ätzende Stoffe
hq = HQ

## All data

all-data-intro = Jede Einheit im Spielstand und jeder Wert darin. Wähle einen Typ, dann eine Einheit, dann einen Wert zum Ändern.
all-data-search = Alle Werte, Felder und Einheiten durchsuchen
all-data-search-count = { $count ->
    [0] Keine Treffer
    [one] 1 Treffer
   *[other] { $amount } Treffer
}
all-data-search-more = Die ersten { $count } Treffer
all-data-results = Suchergebnisse
all-data-kinds = Typen
all-data-units = Einheiten
all-data-values = Werte
all-data-filter = Typen filtern
all-data-kind = Typ
all-data-count = Einheiten
all-data-unit = Einheit
all-data-field = Feld
all-data-value = Wert
all-data-items = { $count ->
    [one] 1 Eintrag
   *[other] { $count } Einträge
}
all-data-pick-value = Wähle einen Wert
all-data-apply = Anwenden
all-data-revert = Zurücksetzen
all-data-wrong-shape = Dieser Wert enthält { $expected }; gib so etwas ein (Text behält seine Anführungszeichen).
all-data-view-values = Werte
all-data-view-text = Text
all-data-text-intro = Die Datei, wie das Spiel sie liest, mit deinen noch nicht gespeicherten Änderungen. Bearbeite sie und übernimm sie, oder durchsuche sie mit Strg+F.
all-data-text-game = Der Spielstand selbst
all-data-text-info = Die Zusammenfassung, die die Liste der Spielstände im Spiel zeigt: Geld, Stufe, DLCs
all-data-text-label = { $file } als Text
all-data-save-copy = Kopie speichern…
all-data-save-copy-tooltip = Speichert { $file } als Textdatei, zum Öffnen in einem Texteditor oder zum Aufbewahren. Der Spielstand selbst bleibt unverändert.
all-data-copied = Kopie von { $file } gespeichert
all-data-copy-failed = Kopie von { $file } konnte nicht gespeichert werden
all-data-import-not-a-save = { $file } ist keine game.sii, info.sii oder profile.sii.
all-data-import-tooltip = Übernimmt die Änderungen aus einer Kopie von game.sii, info.sii oder profile.sii dieses Spielstands (als Text oder so, wie das Spiel sie schreibt), zum Prüfen und Speichern.
all-data-import = Importieren…
all-data-text-problem-login = Das World-of-Trucks-Login lässt sich hier nicht ändern.
all-data-text-problem-empty = { $line ->
    [0] Ein Eintrag von { $field } hat keinen Wert: Vielleicht fehlt eine Zeile.
   *[other] Zeile { $line }: Ein Eintrag von { $field } hat keinen Wert: Vielleicht fehlt eine Zeile.
}
all-data-text-problem-shape = { $line ->
    [0] { $field } enthält { $expected }; gib so etwas ein (Text behält seine Anführungszeichen).
   *[other] Zeile { $line }: { $field } enthält { $expected }; gib so etwas ein (Text behält seine Anführungszeichen).
}
all-data-text-problem-list = { $line ->
    [0] { $field } kann nicht zwischen einem Wert und einer Liste wechseln.
   *[other] Zeile { $line }: { $field } kann nicht zwischen einem Wert und einer Liste wechseln.
}
all-data-text-problem-fields = { $line ->
    [0] Die Felder von { $unit } passen nicht zum Spielstand: Felder lassen sich nicht hinzufügen, entfernen, umbenennen oder verschieben.
   *[other] Zeile { $line }: Die Felder von { $unit } passen nicht zum Spielstand: Felder lassen sich nicht hinzufügen, entfernen, umbenennen oder verschieben.
}
all-data-text-problem-units = { $line ->
    [0] Die Einheiten passen nicht zu diesem Spielstand. Einheiten lassen sich hier nicht hinzufügen, entfernen oder verschieben, und eine Kopie kann von einem anderen Spielstand sein oder von vor dem letzten Speichern des Spiels.
   *[other] Zeile { $line }: Die Einheiten passen nicht zu diesem Spielstand. Einheiten lassen sich hier nicht hinzufügen, entfernen oder verschieben, und eine Kopie kann von einem anderen Spielstand sein oder von vor dem letzten Speichern des Spiels.
}
all-data-text-problem-unreadable = { $line ->
    [0] Der Text lässt sich nicht als Spielstand lesen: Vielleicht fehlt eine Klammer, ein Doppelpunkt oder ein Anführungszeichen.
   *[other] Zeile { $line } lässt sich nicht als Teil eines Spielstands lesen: Vielleicht fehlt eine Klammer, ein Doppelpunkt oder ein Anführungszeichen.
}
all-data-text-overridden = { $count ->
    [one] Ein Wert, den du eingegeben hast, wird auch von einer anderen Änderung gesetzt (etwa Alle maximieren), und die gewinnt. Mach diese Änderung rückgängig, um deinen zu behalten.
   *[other] { $count } Werte, die du eingegeben hast, werden auch von anderen Änderungen gesetzt (etwa Alle maximieren), und die gewinnen. Mach diese Änderungen rückgängig, um deine zu behalten.
}
all-data-text-applied = { $count ->
    [one] Eine Änderung aus dem Text, in der Liste der Änderungen zum Speichern.
   *[other] { $count } Änderungen aus dem Text, in der Liste der Änderungen zum Speichern.
}
all-data-text-same = Keine Unterschiede zum Spielstand.
all-data-text-busy = Übernimm oder verwirf zuerst deine Bearbeitung.
all-data-text-apply-tooltip = Macht aus dem, was du geändert hast, Änderungen zum Speichern, geprüft wie Änderungen unter Werte. Nichts wird geschrieben, bis du speicherst.
all-data-text-discard = Bearbeitung verwerfen
all-data-text-edited = Noch nicht übernommen
all-data-text-profile = Das Profil: Firmen- und Profilname, Gesicht, Mods. Für jeden Spielstand darin
all-data-text-intro-profile = Gilt für jeden Spielstand im Profil und wird ohne dein World-of-Trucks-Login gezeigt. Bearbeite sie und übernimm sie, oder durchsuche sie mit Strg+F.
shape-bool = true oder false
shape-number = eine Zahl
shape-text = Text in Anführungszeichen
shape-id = eine ID oder einen Namen
shape-vector = Zahlen in Klammern
shape-value = einen Wert

## Map

map-summary = { $visited } von { $count } Städten besucht
map-visit-all = Alle Städte besuchen
map-visit-all-tooltip = Markiert jede Stadt als besucht, als wärst du durch jede gefahren.
map-visits = { $count ->
    [0] Nicht besucht
    [one] Einmal
   *[other] { $count }-mal
}
column-visits = Besucht
map-table = Städte
map-dealers = Lkw-Händler
map-recruitments = Arbeitsagenturen
map-dealers-summary = { $unlocked } von { $count ->
    [one] 1 Lkw-Händler
   *[other] { $count } Lkw-Händlern
}
map-recruitments-summary = { $unlocked } von { $count ->
    [one] 1 Arbeitsagentur
   *[other] { $count } Arbeitsagenturen
}
map-unlocked-count = { $count } freigeschaltet
map-unlocked-of = { $unlocked } von { $count } freigeschaltet
map-unlock-dealers = Alle Händler freischalten
buy-online = Lkw online kaufen
buy-online-locked = Gesperrt
buy-online-unlocked = Freigeschaltet
map-unlock-dealers-tooltip = Schaltet den Lkw-Händler in jeder Stadt frei, die einen hat, als wärst du an jedem vorbeigefahren.
map-unlock-recruitments = Alle Agenturen freischalten
map-unlock-recruitments-tooltip = Schaltet die Arbeitsagentur in jeder Stadt frei, die eine hat, als wärst du an jeder vorbeigefahren.
map-needs-game = Zum Freischalten von Händlern und Agenturen muss das Spiel auf diesem PC installiert sein: Seine Daten sagen, welche Städte sie haben.
map-agencies-reading = Welche Städte eine Arbeitsagentur haben, wird aus der Karte des Spiels gelesen, kurz nach seinen übrigen Daten.
column-dealer = Lkw-Händler
column-recruitment = Arbeitsagentur
map-place-unlocked = Freigeschaltet
map-place-locked = Noch nicht gefunden
city-place-missing = Gibt es hier nicht
city-place-unknown = Unbekannt
city-visit = Als besucht markieren
city-visit-tooltip = Markiert die Stadt als besucht, als wärst du durchgefahren.
city-unlock = Freischalten
city-unlock-tooltip = Schaltet frei, als wärst du vorbeigefahren.
city-unvisit = Als nicht besucht markieren
city-unvisit-tooltip = Markiert die Stadt als nie besucht, wie bei einem neuen Profil. Das Spiel zählt sie wieder, wenn du das nächste Mal durchfährst.
city-lock = Sperren
city-lock-tooltip = Sperrt wieder, als wärst du nie vorbeigefahren.
city-open-garage = Öffnen
city-show-on-map = Auf der Karte zeigen

## Garages

garages = Garagen
garages-before = Wie sie waren
garages-after = { $bought ->
    [0] { $upgraded ->
        [one] 1 groß ausgebaut
       *[other] { $upgraded } groß ausgebaut
    }
   *[other] { $upgraded ->
        [0] { $bought } gekauft, alle groß
       *[other] { $bought } gekauft und { $upgraded } ausgebaut, alle groß
    }
}
garages-summary = { $count ->
    [one] 1 Stadt
   *[other] { $count } Städte
} · { $owned } im Besitz · { $large } groß
garages-upgrade-owned = Eigene ausbauen
garages-upgrade-owned-tooltip = Baut jede Garage in deinem Besitz groß aus: 5 Lkw und 5 Fahrer.
garages-buy-all = Alle kaufen
garages-buy-all-tooltip = Kauft die Garage jeder Stadt, alle groß.
garage-not-owned = Nicht im Besitz
garage-large = Groß
garage-slots = { $count ->
    [one] 1 Stellplatz
   *[other] { $count } Stellplätze
}
garage-filled = { $filled } von { $slots }
column-city = Stadt
column-garage-size = Garage
column-trucks = Lkw
column-drivers = Fahrer
garages-table = Garagen

## Drivers

drivers-summary = { $count ->
    [0] Noch keine Fahrer eingestellt
    [one] 1 Fahrer
   *[other] { $count } Fahrer
} · { $maxed ->
    [0] keiner voll ausgebildet
   *[other] { $maxed } voll ausgebildet
}
drivers-max-all = Alle Fahrer maximieren
drivers-max-all-tooltip = { $game ->
    [ats] Jede Fähigkeit auf dem höchsten Level und alle Gefahrgutklassen, für jeden eingestellten Fahrer.
   *[other] Jede Fähigkeit auf dem höchsten Level und alle ADR-Klassen, für jeden eingestellten Fahrer.
}
drivers-maxed = { $count ->
    [one] 1 Fahrer maximiert
   *[other] { $count } Fahrer maximiert
}
column-hometown = Heimatstadt
column-location = Jetzt in
column-experience = Erfahrung
column-skills = Fähigkeiten
column-adr = { $game ->
    [ats] Gefahrgut
   *[other] ADR
}
drivers-table = Fahrer
skills-short = { $long } · { $value } · { $fragile } · { $urgent } · { $eco }
adr-count = { $count } von { $total }

## Fleet

fleet-trucks = { $count ->
    [one] 1 Lkw
   *[other] { $amount } Lkw
}
fleet-worn = { $count ->
    [0] alle in gutem Zustand
    [one] 1 braucht Reparaturen
   *[other] { $amount } brauchen Reparaturen
}
fleet-coaches = { $count ->
    [one] 1 Reisebus
   *[other] { $amount } Reisebusse
}
fleet-tab-trucks = Lkw · { $count }
fleet-tab-coaches = Reisebusse · { $count }
fleet-summary = { $vehicles } · { $worn }
fleet-none = Noch keine eigenen Lkw
fleet-none-body = Füge hier einen hinzu, oder kaufe im Spiel einen bei einem Händler.
fleet-none-trailers = Noch keine eigenen Anhänger
fleet-none-trailers-body = Füge hier einen hinzu, oder kaufe im Spiel einen bei einem Anhängerhändler.
repair-all = Alle reparieren
repairs = Reparaturen
repairs-before = Verschlissen
repairs-after = { $count ->
    [one] 1 Fahrzeug repariert
   *[other] { $count } Fahrzeuge repariert
}
column-truck = Modell
column-plate = Kennzeichen
column-garage = Garage
column-odometer = Kilometerstand
column-wear = Verschleiß
repair = Reparieren
refuel-all = Alle volltanken
refuel-all-tooltip = Tankt jeden Lkw oder Reisebus in dieser Liste voll.
column-fuel = Kraftstoff
vehicle-in-use = Wird gerade gefahren
vehicle-parked = Geparkt in { $city }
fuel = Kraftstoff
fuel-before = Wie es war
fuel-after = { $count ->
    [one] 1 Tank gefüllt
   *[other] { $count } Tanks gefüllt
}
fleet-trailers = { $count ->
    [one] 1 Auflieger
   *[other] { $amount } Auflieger
}
fleet-tab-trailers = Auflieger · { $count }
no-garage = Keine Garage
percent = { $amount }%
amount-with-unit = { $amount } { $unit }
unit-km = km
unit-mi = mi
unit-kg = kg
unit-lb = lb
unit-t = t
trucks-table = Fahrzeuge
unknown-truck = Unbekanntes Modell

# Moving trucks and drivers; the current job
move-garage-full = { $city } · voll
move-what-truck = { $model } · { $plate }
move-what-driver = Fahrer aus { $city }
driver-truck = Lkw
driver-truck-none = Kein Lkw
driver-truck-open = Lkw öffnen
garage-driver-open = Fahrer öffnen
move-hint = Wähle eine andere Garage, um dorthin zu verlegen.
move-with-driver = Sein Fahrer wird mitverlegt.
move-with-truck = Sein Lkw wird mitverlegt.
move-no-room = Keine andere Garage hat einen freien Stellplatz. Kaufe oder baue eine unter Garagen aus.
move-is-players = Diesen fährst du selbst: Er ist dort, wo du ihn hinfährst.
current-job = Aktueller Auftrag
current-job-summary = { $cargo } nach { $city }
current-job-no-deadline = Keine Frist
current-job-cancelled = Abgebrochen
current-job-deadline = Frist
current-job-late = Verspätet
current-job-remove-deadline = Frist entfernen
current-job-cancel = Auftrag abbrechen
current-job-redirect = Ziel ändern…
current-job-redirect-tip = An ein anderes Unternehmen schicken oder zurück zum Startort.
current-job-redirect-unavailable = Solche Aufträge lassen sich nur im Spiel ändern.
current-job-destination = Ziel
job-destination-title = Ziel ändern
job-destination-description = Wähle ein Unternehmen als Ziel. Fracht, Auflieger und Bezahlung bleiben gleich. Wähle den Startort, um den Auftrag abzuschließen, ohne das Gelände zu verlassen.
job-destination-start = Startort: { $company }, { $city }
current-job-cancelled-note = Wird beim Speichern abgebrochen, ohne Abbruchgebühr. Mit Rückgängig kommt er zurück.
current-job-freight-market = Aus den Frachtaufträgen, in deinem Lkw mit dem Auflieger des Unternehmens. Hier abzubrechen kostet keine Gebühr.
current-job-external = Aus den Externen Aufträgen, in deinem Lkw mit dem Auflieger des Unternehmens. Hier abzubrechen kostet keine Gebühr.
current-job-quick-job = Ein Schnellauftrag im Lkw des Unternehmens. Solche kann der Editor noch nicht abbrechen: Brich ihn im Spiel ab.
current-job-own-trailer = Ein Auftrag vom Frachtmarkt mit deinem eigenen Auflieger. Solche kann der Editor noch nicht abbrechen: Brich ihn im Spiel ab.
current-job-special = Ein Spezialtransport. Solche kann der Editor nicht abbrechen: Brich ihn im Spiel ab.

# Removing from the company; roads
remove-truck = Lkw entfernen
remove-trailer = Auflieger entfernen
remove-driver = Fahrer entfernen
remove-garage = Garage entfernen
remove-tooltip = Wird beim Speichern aus deinem Unternehmen entfernt. Anders als beim Verkaufen im Spiel bekommst du kein Geld dafür. Mit Rückgängig kommt es zurück.
remove-why-yours = Diesen fährst du selbst: Er bleibt.
remove-why-your-trailer = Diesen Auflieger ziehst du gerade: Er bleibt.
remove-why-has-driver = Ein Fahrer fährt diesen Lkw. Entferne oder verlege zuerst den Fahrer.
remove-why-in-use = Dieser Auflieger gehört zum laufenden Auftrag.
remove-why-headquarters = Das ist dein Hauptquartier. Mache zuerst eine andere Garage zum Hauptquartier.
remove-why-not-empty = Verlege oder entferne zuerst ihre Lkw, Fahrer und Auflieger.
remove-why-unknown = Die Listen dieses Spielstands haben eine Form, die der Editor nicht kennt (eine neuere Spielversion?), daher rät er nicht.
removal-before = In deinem Unternehmen
removal-after = Entfernt
copy-to-garage = In eine Garage kopieren
copy-tooltip = Fügt deinem Unternehmen beim Speichern eine Kopie hinzu, in der gewählten Garage: gleiche Teile, Lackierung und Verschleiß, mit eigenem Kennzeichen. Rückgängig nimmt es zurück.
copy-no-room = Keine deiner Garagen hat Platz für ein weiteres: Kaufe oder erweitere eine unter Garagen, oder mach einen Platz frei.
copy-change = Neue Kopie
copy-change-before = Keine
buy-truck = Lkw hinzufügen…
buy-truck-title = Lkw hinzufügen
buy-truck-description = Fügt deinem Unternehmen beim Speichern einen neuen Lkw hinzu, wie ihn die Händler des Spiels fertig verkaufen, in einer Garage mit freiem Platz. Es wird nichts bezahlt: Dein Geld bleibt, wie es ist. Rückgängig nimmt es zurück.
buy-truck-model = Lkw
buy-truck-option = { $chassis } · { $engine } · { $price }
buy-button = Hinzufügen
buy-truck-added = Lkw hinzugefügt: Er gehört beim Speichern zu deinem Unternehmen.
buy-truck-choose = Wähle einen Lkw und eine Garage.
buy-reading = Die Händler des Spiels werden gelesen…
buy-needs-game = Die Lkw und Anhänger stammen von den Händlern des Spiels, dafür muss das Spiel auf diesem PC installiert sein (siehe Spieleinstellungen).
buy-truck-no-room = Keine deiner Garagen hat einen freien Lkw-Platz: Kaufe oder erweitere eine unter Garagen, oder mach einen Platz frei.
buy-change = Neuer Lkw
buy-change-many = { $count } in { $place }
buy-trailer = Anhänger hinzufügen…
buy-trailer-title = Anhänger hinzufügen
buy-trailer-description = Fügt deinem Unternehmen beim Speichern einen neuen Anhänger hinzu, wie ihn der Händler des Spiels fertig verkauft, in einer Garage mit Platz dafür. Es wird nichts bezahlt: Dein Geld bleibt, wie es ist. Rückgängig nimmt es zurück.
buy-trailer-model = Anhänger
buy-trailer-option = { $chassis } · { $price }
buy-trailer-option-train = { $chassis } · Zug aus { $count } Anhängern · { $price }
buy-trailer-added = Anhänger hinzugefügt: Er gehört beim Speichern zu deinem Unternehmen.
buy-trailer-choose = Wähle einen Anhänger und eine Garage.
buy-trailer-no-room = Keine deiner Garagen hat Platz für einen weiteren Anhänger (eine Garage fasst so viele, wie sie Lkw-Plätze hat): Kaufe oder erweitere eine unter Garagen.
buy-trailer-change = Neuer Anhänger
buy-coach = Reisebus hinzufügen…
buy-coach-title = Reisebus hinzufügen
buy-coach-description = Fügt deinen Reisebussen beim Speichern einen neuen hinzu, wie ihn der Busverkäufer des Spiels fertig verkauft. Es wird nichts bezahlt: Dein Geld bleibt, wie es ist. Rückgängig nimmt es zurück.
buy-coach-model = Reisebus
buy-coach-added = Reisebus hinzugefügt: Er gehört beim Speichern zu deinen Reisebussen.
buy-coach-choose = Wähle einen Reisebus.
buy-coach-change = Neuer Reisebus
hire-driver = Fahrer hinzufügen…
hire-driver-title = Fahrer hinzufügen
hire-driver-description = Fügt deinem Unternehmen beim Speichern einen der Fahrer hinzu, die dieser Spielstand noch zum Einstellen hat, in einer Garage mit freiem Fahrerplatz. Es wird nichts bezahlt: Dein Geld bleibt, wie es ist. Rückgängig nimmt es zurück.
hire-driver-option = { $levels ->
    [0] Keine Fähigkeitsstufen
    [one] 1 Fähigkeitsstufe
   *[other] { $levels } Fähigkeitsstufen
} · { $experience } XP
hire-driver-skill = { $skill } { $level }
hire-driver-hazard = { $game ->
    [ats] Gefahrgut: { $classes }
   *[other] ADR: { $classes }
}
hire-driver-no-skills = Noch keine Fähigkeiten
hire-driver-added = Fahrer hinzugefügt: Er gehört beim Speichern zu deinem Unternehmen.
hire-driver-choose = Wähle eine Garage und einen Fahrer.
hire-driver-no-room = Keine deiner Garagen hat einen freien Fahrerplatz: Kaufe oder erweitere eine unter Garagen, oder mach einen Platz frei.
hire-driver-none-left = Keine Fahrer mehr zum Hinzufügen: Alle Fahrer, die dieser Spielstand zum Einstellen hat, sind schon in deinem Unternehmen.
hire-driver-garage-full = Diese Garage hat keinen freien Fahrerplatz.
hire-driver-quick = Fahrer hinzufügen
hire-driver-quick-tooltip = Fügt dieser Garage beim Speichern den fähigsten Fahrer hinzu, der noch einzustellen ist. Es wird nichts bezahlt. Rückgängig nimmt es zurück. Um den Fahrer selbst zu wählen, nutze Fahrer hinzufügen… unter Fahrer.
truck-driver = Fahrer
truck-driver-none = Kein Fahrer
truck-driver-you = Du
hire-driver-for-truck-tooltip = Der fähigste Fahrer, der noch einzustellen ist, fährt diesen Lkw, wenn du speicherst. Es wird nichts bezahlt. Rückgängig nimmt es zurück.
hire-fill = Garagen füllen
hire-fill-tooltip = Fügt beim Speichern jedem freien Fahrerplatz einen Fahrer hinzu, die fähigsten zu den Lkw ohne Fahrer ({ $count } hinzuzufügen). Es wird nichts bezahlt. Rückgängig nimmt es zurück.
hire-fill-done = { $count ->
    [one] 1 Fahrer hinzugefügt: Er gehört beim Speichern zu deinem Unternehmen.
   *[other] { $count } Fahrer hinzugefügt: Sie gehören beim Speichern zu deinem Unternehmen.
}
hire-fill-ran-out = Einige Plätze bleiben frei: Dieser Spielstand hat keine weiteren Fahrer zum Einstellen.
hire-fill-these = Mit Fahrern füllen
hire-fill-these-tooltip = Fügt hier beim Speichern jedem freien Fahrerplatz einen Fahrer hinzu, die fähigsten zu den Lkw ohne Fahrer. Es wird nichts bezahlt. Rückgängig nimmt es zurück.
hire-fill-these-no-room = Hier gibt es keinen freien Fahrerplatz zu füllen.
buy-fill = Mit Lkw füllen…
buy-fill-title = Mit Lkw füllen
buy-fill-description = Fügt hier beim Speichern jedem freien Lkw-Platz den gewählten Lkw hinzu, wie ihn die Händler des Spiels fertig verkaufen, jeden mit eigenem Kennzeichen. Es wird nichts bezahlt: Dein Geld bleibt, wie es ist. Rückgängig nimmt sie zurück.
buy-fill-count = { $trucks ->
    [one] 1 Lkw
   *[other] { $trucks } Lkw
} in { $garages ->
    [one] 1 Garage
   *[other] { $garages } Garagen
}
buy-fill-added = { $count ->
    [one] 1 Lkw hinzugefügt: Er gehört beim Speichern zu deinem Unternehmen.
   *[other] { $count } Lkw hinzugefügt: Sie gehören beim Speichern zu deinem Unternehmen.
}
buy-fill-no-room = Hier gibt es keinen freien Lkw-Platz zu füllen.
buy-fill-choose = Wähle einen Lkw.
hire-change = Neue Fahrer
hire-change-after = { $count ->
    [one] 1 Fahrer
   *[other] { $count } Fahrer
}
coach-change-after = Deine Reisebusse
fleet-none-coaches = Noch keine eigenen Reisebusse
fleet-none-coaches-body = Füge hier einen hinzu, oder kaufe im Spiel einen beim Busverkäufer.
copy-coach = Reisebus kopieren
copy-coach-tooltip = Fügt deinen Reisebussen beim Speichern eine Kopie hinzu: gleiche Teile, Lackierung und Verschleiß, mit eigenem Kennzeichen. Rückgängig nimmt es zurück.
change-career = Karriere
change-you = Du
change-cities = Städte
change-wear = Verschleiß: { $part }
change-on = An
changes-none = Nichts unterscheidet sich vom Spielstand auf der Festplatte.
roads-what = Befahrene Straßen
roads-count = { $count ->
    [one] Ein Straßenstück
   *[other] { $amount } Straßenstücke
}
roads-none = Keine
map-forget-roads = Befahrene Straßen vergessen
map-forget-roads-tooltip = Die entdeckten Straßen der Karte beginnen von vorn, wie bei einem neuen Profil. Besuchte Städte bleiben besucht.
map-discover-roads = Alle Straßen entdecken
map-discover-roads-tooltip = Markiert jede Straße und Kreuzung der Karte als befahren, auch in deinen Karten-DLCs, gelesen aus der Karte des Spiels. Städte, in denen du nicht warst, bleiben unbesucht.
map-discover-roads-needs-game = Braucht das auf diesem PC installierte Spiel: Seine Karte sagt, wo die Straßen sind.
map-discover-roads-confirm-title = Alle Straßen entdecken?
map-discover-roads-confirm-body = Jede Straße und Kreuzung der Karte, auch in deinen Karten-DLCs, wird als befahren markiert. Das Spiel rechnet diese Straßen vielleicht auf seine Erfolge an{ $game ->
    [ats] {""}
   *[other] , etwa Pathfinder (40.000 km entdeckte Straßen)
}, aber ob und wann, ist nicht bekannt. Rückgängig nimmt es bis zum Speichern zurück, und der Spielstand wird vorher gesichert.
map-view-driven = Befahren
map-view-not-driven = Noch nicht befahren
map-view-undrivable = Nicht befahrbare Straßen
map-view-hide-undrivable = Nicht befahrbare Straßen ausblenden
map-view-truck = Dein Lkw
map-view-as-dots = Straßen als Punkte
map-view-garages = Deine Garagen
map-view-names = Städtenamen
map-view-hide = Zum Ausblenden klicken
map-view-show = Zum Einblenden klicken
map-view-drawing = Karte wird gezeichnet…
map-view-needs-game = Braucht das auf diesem PC installierte Spiel: Die Karte kommt aus seinen Dateien.
map-view-hint = Scrollen zum Zoomen, Ziehen zum Verschieben, Klicken zum Öffnen
map-view-zoom-in = Hineinzoomen
map-view-zoom-out = Herauszoomen
map-view-fit = Ganze Karte
map-view-find = Stadt finden…

# Truck and trailer details
plate-colours = Kennzeichenfarben
plate-colours-pick = Wählen…
plate-world-of-trucks = Dein Lkw trägt immer dein World-of-Trucks-Kennzeichen: Das Spiel bringt es bei jedem Laden an dem Lkw an, der deiner ist. Ändere es auf World of Trucks: My page → Profile customization (Game default überlässt das Kennzeichen wieder dem Spiel).
plate-plain = Das Kennzeichen des Spiels
plate-black-on-yellow = Schwarz auf Gelb
plate-black-on-white = Schwarz auf Weiß
plate-white-on-black = Weiß auf Schwarz
plate-white-on-blue = Weiß auf Blau
plate-white-on-red = Weiß auf Rot
plate-white-on-green = Weiß auf Grün
plate-gold-on-black = Gold auf Schwarz
plate-custom = Andere Farben
truck-engine = Motor
truck-transmission = Getriebe
truck-part-pick = Wählen…
truck-part-loading = Spiel wird gelesen…
preview-needs-game = Für die 3D-Ansicht muss das Spiel auf diesem PC installiert sein.
preview-unknown = Dieses Fahrzeug kann nicht in 3D gezeigt werden. Es stammt aus einer Mod oder einem DLC, das du nicht installiert hast.
preview-label = 3D-Ansicht. Die Pfeiltasten drehen, + und − zoomen.
preview-hint = Zum Drehen ziehen. Anklicken, dann mit dem Mausrad zoomen.
preview-hint-large = Zum Drehen ziehen, mit dem Mausrad zoomen
preview-title = 3D-Ansicht
preview-large = Größere Ansicht
preview-missing = { $count ->
    [one] Ein Teil wird nicht gezeigt. Es stammt aus einer Mod oder einem DLC, das du nicht installiert hast.
   *[other] { $count } Teile werden nicht gezeigt. Sie stammen aus einer Mod oder einem DLC, das du nicht installiert hast.
}
parts-title = Teile
parts-title-of = Teile: { $name }
parts-area = Bereich
parts-none = Keins
parts-other-dlcs = Weitere Teile gibt es in DLCs, die dieser Spielstand nicht hat: { $dlcs }
parts-change = Teile ändern…
parts-change-tip = Stoßstangen, Lichter, Räder und mehr ändern.
parts-needs-game = Dafür muss das Spiel auf diesem PC installiert sein.
parts-area-bumpers = Stoßstangen und Bügel
parts-area-front = Front und Grill
parts-area-lights = Lichter
parts-area-roof = Dach
parts-area-mirrors = Spiegel
parts-area-cab = Türen und Kabinenseiten
parts-area-fenders = Kotflügel und Schmutzfänger
parts-area-sides = Seitenverkleidung und Tanks
parts-area-exhausts = Auspuff
parts-area-rear = Heck
parts-area-front-wheels = Vorderräder
parts-area-rear-wheels = Hinterräder
parts-area-interior = In der Kabine
parts-area-decorations = Dekoration
parts-area-other = Sonstiges
parts-slot-front-bumper = Vordere Stoßstange
parts-slot-rear-bumper = Hintere Stoßstange
parts-slot-bumper-bar = Stoßstangenbügel
parts-slot-front-bar = Frontbügel
parts-slot-bull-bar = Frontschutzbügel
parts-slot-air-dam = Frontspoiler
parts-slot-headlight-guards = Scheinwerferschutz
parts-slot-side-sensor = Seitensensor
parts-slot-grille = Kühlergrill
parts-slot-lower-grille = Unterer Kühlergrill
parts-slot-grille-insert = Kühlergrilleinsatz
parts-slot-lower-grille-insert = Unterer Kühlergrilleinsatz
parts-slot-grille-trim = Kühlergrillleiste
parts-slot-lower-grille-trim = Untere Kühlergrillleiste
parts-slot-windscreen-bar = Bügel unter der Windschutzscheibe
parts-slot-windscreen-trim = Windschutzscheibenleiste
parts-slot-front-logo = Logo vorn
parts-slot-lower-front-logo = Unteres Logo vorn
parts-slot-front-badge = Emblem vorn
parts-slot-front-banner = Banner vorn
parts-slot-front-trim = Frontblende
parts-slot-front-equipment = Ausrüstung vorn
parts-slot-hood = Motorhaube
parts-slot-hood-ornament = Kühlerfigur
parts-slot-stone-guard = Steinschlagschutz
parts-slot-bug-deflector = Insektenabweiser
parts-slot-fender-guards = Kotflügelschutz
parts-slot-headlights = Scheinwerfer
parts-slot-bumper-lights = Lichter in der Stoßstange
parts-slot-grille-lights = Lichter am Kühlergrill
parts-slot-upper-lights = Obere Frontlichter
parts-slot-turn-signals = Blinker
parts-slot-rear-lights = Rückleuchten
parts-slot-beacon = Rundumleuchte
parts-slot-chassis-beacon = Rundumleuchte am Fahrgestell
parts-slot-roof-marker-lights = Markierungsleuchten am Dach
parts-slot-side-marker-lights = Seitenmarkierungsleuchten
parts-slot-side-reflectors = Seitenreflektoren
parts-slot-sun-visor = Sonnenblende
parts-slot-roof-bar = Dachbügel
parts-slot-roof-fairing = Dachverkleidung
parts-slot-roof-deflector = Dachspoiler
parts-slot-roof-window = Dachfenster
parts-slot-left-horn = Linkes Horn
parts-slot-right-horn = Rechtes Horn
parts-slot-horns = Hörner
parts-slot-side-mirrors = Außenspiegel
parts-slot-front-mirror = Frontspiegel
parts-slot-kerb-mirror = Rampenspiegel
parts-slot-left-front-mirror = Linker Frontspiegel
parts-slot-right-front-mirror = Rechter Frontspiegel
parts-slot-mirror-guards = Spiegelschutz
parts-slot-inside-mirror = Innenspiegel
parts-slot-door-handles = Türgriffe
parts-slot-steps = Trittstufen
parts-slot-cab-steps = Trittstufen an der Kabine
parts-slot-doors = Türen
parts-slot-side-panels = Seitenverkleidung
parts-slot-side-badge = Emblem an der Seite
parts-slot-side-logo = Logo an der Seite
parts-slot-power-badge = Leistungsemblem
parts-slot-side-deflectors = Seitenspoiler
parts-slot-corner-deflectors = Eckspoiler
parts-slot-side-trim = Seitenleisten
parts-slot-decals = Aufkleber
parts-slot-warning-sticker = Warnaufkleber
parts-slot-handrails = Haltegriffe
parts-slot-windscreen = Windschutzscheibe
parts-slot-air-filters = Luftfilter
parts-slot-air-intake = Lufteinlass
parts-slot-air-filter-cover = Luftfilterabdeckung
parts-slot-front-fenders-cab = Vordere Kotflügel, Kabine
parts-slot-front-fenders-chassis = Vordere Kotflügel, Fahrgestell
parts-slot-rear-fenders = Hintere Kotflügel
parts-slot-rear-fender-tops = Hintere Kotflügel, oben
parts-slot-front-mudflaps = Vordere Schmutzfänger
parts-slot-rear-mudflaps = Hintere Schmutzfänger
parts-slot-mudflaps = Schmutzfänger
parts-slot-mudguards = Spritzschutz
parts-slot-side-skirts = Seitenschürzen
parts-slot-side-skirt-bars = Bügel an den Seitenschürzen
parts-slot-side-skirt-holders = Halter der Seitenschürzen
parts-slot-fuel-tank = Kraftstofftank
parts-slot-air-tank = Drucklufttank
parts-slot-exhaust = Auspuff
parts-slot-left-exhaust = Linker Auspuff
parts-slot-middle-exhaust = Mittlerer Auspuff
parts-slot-right-exhaust = Rechter Auspuff
parts-slot-chassis-cover = Fahrgestellabdeckung
parts-slot-trailer-cables = Aufliegerkabel
parts-slot-headache-rack = Kabinenschutzwand
parts-slot-back-of-cab = Kabinenrückseite
parts-slot-rear-window = Heckfenster
parts-slot-rear-panel = Heckverkleidung
parts-slot-rear-badge = Emblem hinten
parts-slot-rear-logo = Logo hinten
parts-slot-destination-sign = Zielanzeige
parts-slot-tyres = Reifen
parts-slot-rims = Felgen
parts-slot-hubs = Naben
parts-slot-wheel-nuts = Radmuttern
parts-slot-wheel-covers = Radkappen
parts-slot-steering-wheel = Lenkrad
parts-slot-driver-seat = Fahrersitz
parts-slot-passenger-seat = Beifahrersitz
parts-slot-passenger-seats = Fahrgastsitze
parts-slot-carpet = Teppich
parts-slot-curtains = Vorhänge
parts-slot-windscreen-curtain = Vorhang an der Windschutzscheibe
parts-slot-door-trim = Türverkleidung
parts-slot-window-trim = Fensterleiste
parts-slot-interior-trim = Innenverkleidung
parts-slot-display = Display
parts-slot-lit-sign = Leuchtschild
parts-slot-interior-lights = Innenbeleuchtung
parts-slot-dashboard-space = Platz für Dinge am Armaturenbrett
parts-slot-cup-holders = Becherhalter
parts-slot-windscreen-space = Platz für Dinge an der Windschutzscheibe
parts-slot-phone = Handy oder Navi
parts-slot-cabinet = Schrank
parts-slot-in-cup-holder = Im Becherhalter
parts-slot-pillow = Kissen
parts-slot-windscreen-sign = Schild an der Windschutzscheibe
parts-slot-on-air-vent = An der Lüftung
parts-slot-on-bed = Auf dem Bett
parts-slot-large-item = Größerer Gegenstand
parts-slot-small-item = Kleiner Gegenstand
parts-slot-on-seat = Auf dem Sitz
parts-slot-on-dashboard = Auf dem Armaturenbrett
parts-slot-hanging = Hängende Dekoration
parts-slot-left-flag = Linke Flagge
parts-slot-right-flag = Rechte Flagge
parts-slot-front-left-flag = Flagge vorn links
parts-slot-front-right-flag = Flagge vorn rechts
parts-slot-other = Anderes Teil
outfit-change = Teile und Lackierung
outfit-before = Eigene
outfit-after = Kopiert
outfit-copy = Teile und Lackierung kopieren
outfit-copy-tooltip = Füge sie dann bei einem anderen Fahrzeug desselben Modells ein, in diesem oder einem anderen Spielstand.
outfit-wear = Teile und Lackierung einfügen
outfit-paste = Einfügen
outfit-wear-tooltip = Ersetzt Teile und Lackierung durch die kopierten.
outfit-why-none = Kopiere zuerst Teile und Lackierung eines anderen Fahrzeugs desselben Modells.
outfit-why-model = Das Kopierte stammt von einem anderen Modell.
outfit-why-format = Das Kopierte stammt aus einem Spielstand einer anderen Spielversion.
outfit-why-dlc = Das Kopierte braucht ein DLC, das dieser Spielstand nicht hat.
outfit-copied = Teile und Lackierung kopiert
paint = Lackierung
paint-job = Lackierung
paint-job-pick = Eine Lackierung wählen
paint-base = Grundfarbe
paint-colour-1 = Erste Farbe
paint-colour-2 = Zweite Farbe
paint-colour-3 = Dritte Farbe
paint-locked = Die Farben dieser Lackierung legt das Spiel fest.
saved-colours = Gespeicherte Farben
saved-colours-count = { $count ->
    [0] Keine
    [one] 1 Farbe
   *[other] { $count } Farben
}
saved-colours-open = Gespeicherte Farben…
saved-colours-description = Die im Lackierbildschirm des Spiels gespeicherten Farben, für die ganze Firma: 8, jede mit bis zu vier Farben (das Spiel speichert die Farben einer Lackierung zusammen; eine einzelne Farbe nutzt die erste). Sie erscheinen als Schnellauswahl bei jeder Lackierung.
saved-colours-slot = Gespeicherte Farbe { $slot }
saved-colours-colour = Gespeicherte Farbe { $slot }, Farbe { $colour }
saved-colours-copy = Als Text kopieren
saved-colours-copy-tooltip = Kopiert die Farben als Text zum Teilen: #RRGGBB je gespeicherter Farbe, die Farben eines Satzes mit / verbunden.
saved-colours-copied = Farben kopiert
saved-colours-paste = Text einfügen
saved-colours-paste-tooltip = Übernimmt als Text geteilte Farben (#RRGGBB, ein Satz mit / verbunden, - für eine leere) aus der Zwischenablage, ab der ersten gespeicherten Farbe.
saved-colours-not-colours = Die Zwischenablage enthält keine Farben als Text: #RRGGBB je gespeicherter Farbe, durch Leerzeichen getrennt.
truck-badge = Seitenemblem
truck-remove-badge = Entfernen
truck-remove-badge-tooltip = Entfernt das Motoremblem an den Seiten des Fahrerhauses (das Emblem vorn bleibt).
trailer-load = Ladung
trailer-cargo = Fracht
trailer-empty-weight = Leergewicht
trailer-countries = { $game ->
    [ats] Staaten
   *[other] Länder
}
trailer-everywhere = Überall
trailer-allow-everywhere = Überall erlauben
edit-restricted = { $game ->
    [ats] Nur einige Staaten
   *[other] Nur einige Länder
}
edit-unrestricted = Überall
edit-fuel = { $percent } % Kraftstoff
edit-badge = Mit Seitenemblem
edit-no-badge = Ohne Seitenemblem
edit-plate = { $plate } · { $colours }
edit-wear = { $part } { $percent } % verschlissen

# Profile tools
profile-tools-open = Profilwerkzeuge…
profile-tools-title = Profil „{ $name }“
profile-tools-backup = Profil sichern
profile-tools-backup-description = Eine Kopie des ganzen Profils (jeder Spielstand, seine Fotos und Einstellungen), bei den anderen Sicherungen aufbewahrt.
profile-tools-backup-now = Jetzt sichern
profile-tools-backed-up = Gesichert ({ $size } MB).
profile-tools-copy = Kopie anlegen
profile-tools-copy-description = Ein zweites Profil mit allem aus diesem, unter neuem Namen. Es wird auf diesem PC angelegt (Steam Cloud zeigt nur Profile, die das Spiel angelegt hat), und ohne deine World-of-Trucks-Anmeldung: Verknüpfe es im Spiel, wenn du willst.
profile-tools-copy-suggestion = { $name } Kopie
profile-tools-copy-now = Kopie anlegen
profile-tools-copied = „{ $name }“ angelegt. Es ist in der Profilliste des Spiels.
profile-tools-copy-name-empty = Gib der Kopie einen Namen.
profile-tools-copy-name-taken = Es gibt bereits ein Profil mit diesem Namen.
profile-tools-copy-no-documents = Der Ordner des Spiels in Dokumente wurde nicht gefunden. Starte das Spiel einmal und versuche es dann erneut.
profile-tools-settings = Einstellungen kopieren
profile-tools-settings-description = Grafik, Steuerung und Spieloptionen dieses Profils, über die eines anderen Profils. Die eigenen Einstellungen des anderen Profils werden zuerst gesichert.
profile-tools-settings-pick = Profil wählen…
profile-tools-settings-now = Einstellungen kopieren
profile-tools-settings-copied = Nach „{ $name }“ kopiert.
profile-tools-settings-none = Es gibt kein anderes Profil, in das die Einstellungen kopiert werden können.
profile-tools-running = Schließe zuerst das Spiel: Es schreibt Profile beim Beenden.
profile-tools-failed = Das hat nicht geklappt: { $error }

# The player's truck and position
player-truck = Dein Lkw
player-truck-row = Dein Lkw
player-truck-yours = Diesen fährst du selbst
player-drive = Selbst fahren
player-drive-tooltip = Macht ihn zu deinem Lkw: Wer ihn gefahren hat, bekommt deinen, und seine Garage wird dein Hauptquartier. Er steht an deiner Position, wenn du den Spielstand lädst.
player-why-on-job = Beende oder brich zuerst den laufenden Auftrag ab.
player-why-not-in-garage = Nur ein Lkw in einer Garage kann dein Lkw werden.
player-position = Deine Position
player-position-somewhere = Irgendwo auf der Karte
player-position-from = { $place }, wie in „{ $save }“
player-position-now = Dein Lkw ist in { $place }.
player-position-away = Dein Lkw ist unterwegs, außerhalb der Städte.
player-position-no-truck = Du hast noch keinen eigenen Lkw.
player-position-unknown = Der Spielstand sagt nicht, wo dein Lkw ist.
player-quick-travel = Schnellreise beim Laden
player-quick-travel-tooltip = Beim Laden meldet das Spiel „Game change detected“ und lässt dich für deinen Lkw (und Bus) kostenlos eine beliebige besuchte Stadt wählen. Während eines Auftrags geht das nicht, also wird nichts abgebrochen.
player-quick-travel-asked = Beim Laden meldet das Spiel „Game change detected“ und lässt dich kostenlos eine Stadt für deinen Lkw (und Bus) wählen. Mit Rückgängig lässt es sich zurücknehmen.
player-quick-travel-after = Schnellreise beim Laden
player-quick-travel-unavailable = Dieser Spielstand kann das Spiel nicht um eine Schnellreise bitten (eine ältere Spielversion).
player-why-no-truck = Die Schnellreise bewegt deine eigenen Fahrzeuge, daher braucht sie einen eigenen Lkw.
player-move = Wo ein anderer Spielstand ist…
player-move-pick = Spielstand wählen…
player-move-description = Dein Lkw wird dorthin versetzt, wo er in einem anderen Spielstand dieses Profils steht.
player-move-reading = „{ $save }“ wird gelesen…
player-move-no-position = „{ $save }“ sagt nicht, wo dein Lkw ist.
player-move-hitched = Kupple zuerst deinen Auflieger im Spiel ab: Er bräuchte auch einen Platz.

# Your day
day-section = Dein Tag
day-description = Wie lange du gefahren bist, dein Polizeiregister und die Uhr. Änderungen hier werden beim Speichern geschrieben, wie der Rest.
day-since-break = Seit deiner letzten Pause
day-rest = Ausruhen
day-rest-tooltip = Als hättest du geschlafen: keine Müdigkeit und keine fällige Pause.
day-rest-what = Müdigkeit
day-rested = Ausgeruht
day-record = Polizeiregister
day-record-summary = { $count ->
    [0] Sauber
    [one] Ein Verstoß, { $amount } Bußgeld
   *[other] { $count } Verstöße, { $amount } Bußgeld
}
day-record-clear-button = Register löschen
day-record-tooltip = Entfernt jeden Verstoß aus dem Register. Bereits bezahlte Bußgelder bleiben bezahlt.
day-record-clear = Sauber
day-cargo-damage = Frachtbeschädigung
day-repair-cargo = Fracht reparieren
day-time = Uhrzeit
day-time-on-job = Die Uhr vorzustellen würde deinen Auftrag verspäten.
day-skip-morning = Morgen (08:00)
day-skip-noon = Mittag (12:00)
day-skip-evening = Abend (18:00)
day-skip-night = Nacht (22:00)
day-and-time = { $day } { $time }
day-monday = Montag
day-tuesday = Dienstag
day-wednesday = Mittwoch
day-thursday = Donnerstag
day-friday = Freitag
day-saturday = Samstag
day-sunday = Sonntag
duration-minutes = { $minutes } min
duration-hours = { $hours } h { $minutes } min
player-trailer = Dein Auflieger
player-trailer-row = Dein Auflieger
player-trailer-none = Keiner
player-trailer-yours = Diesen ziehst du selbst
player-pull = Selbst ziehen
player-pull-tooltip = Macht ihn zu deinem Auflieger. Er ist nicht angekuppelt: Kupple ihn im Spiel an.

# Picking rows
picks-count = { $count ->
    [one] Einer ausgewählt
   *[other] { $count } ausgewählt
}
picks-max = Ihre Fähigkeiten maximieren
picks-large = Groß ausbauen
picks-move = In Garage verlegen…
picks-refuel = Volltanken
picks-remove = Entfernen
picks-moved = { $moved } von { $count } verlegt: Die anderen passten dort nicht hin.
picks-removed = { $removed } von { $count } entfernt: Die übrigen gehen nicht (öffne einen, um zu sehen, warum).
picks-moved-all = { $count ->
    [one] Verlegt.
   *[other] Alle { $count } verlegt.
}
picks-removed-all = { $count ->
    [one] Entfernt.
   *[other] Alle { $count } entfernt.
}
picks-clear = Auswahl aufheben
picks-done-repair = { $count ->
    [one] 1 Fahrzeug repariert
   *[other] { $count } Fahrzeuge repariert
}
picks-done-refuel = { $count ->
    [one] 1 Tank gefüllt
   *[other] { $count } Tanks gefüllt
}
picks-done-max = { $count ->
    [one] Fähigkeiten von 1 Fahrer maximiert
   *[other] Fähigkeiten von { $count } Fahrern maximiert
}
picks-done-large = { $count ->
    [one] 1 Garage vergrößert
   *[other] { $count } Garagen vergrößert
}
picks-done-body = Mit Rückgängig lässt es sich zurücknehmen. Geschrieben wird erst beim Speichern.
picks-all = Jede angezeigte Zeile auswählen
picks-row = { $name } auswählen
picks-unlock-dealers = Händler freischalten
picks-lock-dealers = Händler sperren
picks-unlock-agencies = Agenturen freischalten
picks-lock-agencies = Agenturen sperren
picks-done-changed = { $count ->
    [one] 1 Zeile geändert
   *[other] { $count } Zeilen geändert
}
picks-done-nothing = Nichts zu ändern: Die ausgewählten Zeilen sind bereits so.

## Statistics
page-statistics = Statistiken
page-coach-career = Reisebus-Karriere
stats-deliveries = Abgeschlossene Aufträge
stats-income = Vergütung aus Aufträgen
stats-xp = XP aus Aufträgen
stats-driven = Insgesamt gefahren
stats-days = Tage unterwegs
stats-average = Durchschnitt pro Auftrag
stats-favourite = Am häufigsten transportiert
stats-favourite-value = { $cargo } ({ $count })
stats-cancelled = Abgebrochene Aufträge
stats-note = Aus dem Auftragsbuch des Spiels. Nur lesbar: Das Spiel führt diese Zahlen selbst.
stats-search = Nach Fracht oder Stadt suchen
stats-filter-damaged = Beschädigte Fracht
stats-table = Abgeschlossene Aufträge
stats-none = Noch keine abgeschlossenen Aufträge
stats-none-body = Jede Fracht, die du lieferst, erscheint hier, die neueste zuerst.
stats-when = { $days ->
    [0] Heute
    [1] Gestern
   *[other] Vor { $days } Tagen
}
column-when = Wann
column-income = Vergütung
column-xp = XP
column-damage = Beschädigung
column-passengers = Fahrgäste
column-satisfaction = Zufriedenheit
coach-earned = Mit Fahrten verdient
coach-log-note = Aus dem Reisebus-Fahrtenbuch des Spiels. Nur lesen: Das Spiel führt diese Zahlen selbst.
coach-log-search = Nach Stadt suchen
coach-log-table = Reisebusfahrten
coach-log-none = Noch keine Reisebusfahrten
coach-log-none-body = Jede Reisebusfahrt, die du fährst, erscheint hier, die neueste zuerst.

## What the save needs
needs = DLCs und Mods
needs-description = { $mods ->
    [0] Dieser Spielstand wurde mit { $dlcs } DLCs angelegt. Das Spiel lädt ihn nur, wenn die nötigen davon installiert sind.
   *[other] Dieser Spielstand wurde mit { $dlcs } DLCs und { $mods } Mods angelegt. Das Spiel lädt ihn nur, wenn die nötigen davon installiert sind.
}
needs-unknown = Ohne das Spiel nicht prüfbar. Wähle seinen Ordner in den Einstellungen.
needs-all-here = Alles, womit er angelegt wurde, ist installiert.
needs-missing = { $count ->
    [one] Eines fehlt, das der Spielstand braucht. Installiere es, sonst lädt das Spiel diesen Spielstand nicht:
   *[other] { $count } fehlen, die der Spielstand braucht. Installiere sie, sonst lädt das Spiel diesen Spielstand nicht:
}
needs-missing-extras = { $count ->
    [one] Ein Extra fehlt (der Spielstand lädt auch ohne):
   *[other] { $count } Extras fehlen (der Spielstand lädt auch ohne sie):
}
needs-mods = Mods
needs-installed = Installiert
needs-not-installed = Nicht installiert

## Galerie: Aussichtspunkte und Foto-Trophäen (die Begriffe des Spiels)

gallery-viewpoint = Aussichtspunkt
gallery-viewpoints = Aussichtspunkte
gallery-photo-trophy = Fototrophäe
gallery-photo-trophies = Foto-Trophäen
gallery-visited = Besucht
gallery-found = Gefunden, nicht angesehen
gallery-not-found = Noch nicht gefunden
gallery-captured = Fotografiert
gallery-not-captured = Noch nicht fotografiert
gallery-visited-of = { $visited } von { $count } besucht
gallery-viewpoints-summary = { $visited } von { $count } Aussichtspunkten besucht
gallery-photo-trophies-summary = { $captured } von { $count } Foto-Trophäen fotografiert
gallery-where-kept = Aussichtspunkte werden in diesem Spielstand gespeichert, jeder Spielstand hat also seine eigenen. Foto-Trophäen gehören zum Profil und gelten für alle seine Spielstände.
gallery-column-name = Name
gallery-column-kind = Art
gallery-column-country = { $game ->
    [ats] Staat
   *[other] Land
}
gallery-column-progress = Fortschritt
gallery-filter-viewpoints = Aussichtspunkte
gallery-filter-photo-trophies = Foto-Trophäen
gallery-filter-to-do = Noch offen
gallery-search = { $game ->
    [ats] Nach Name oder Staat suchen
   *[other] Nach Name oder Land suchen
}
gallery-table = Aussichtspunkte und Foto-Trophäen
gallery-visit-all = Jeden Aussichtspunkt besuchen
gallery-visit-all-tooltip = Jeden Aussichtspunkt als besucht markieren, als hättest du jeden angesehen. Die Galerie kann dann alle abspielen.
gallery-visit = Als besucht markieren
gallery-visit-tooltip = Als hättest du ihn angesehen: Er zählt als besucht, und die Galerie kann ihn abspielen.
gallery-forget = Als nicht gefunden markieren
gallery-forget-tooltip = Als wärst du nie dort gewesen: Das Spiel findet ihn wieder, wenn du vorbeifährst.
gallery-needs-game = Die Galerie braucht das auf diesem PC installierte Spiel: Seine Daten listen die Aussichtspunkte und Foto-Trophäen auf.
gallery-photo-trophy-note = Foto-Trophäen sind deine eigenen Fotos und gehören zum Profil, daher zeigt der Editor sie nur an: Im Spiel bekommst du eine, indem du sie fotografierst.
gallery-map-not-read = Die Karte des Spiels wird noch gelesen oder wurde nicht gefunden.
gallery-map-hover = { $name }: { $progress }

## Live: the running game (the truck on the map, the drive in numbers)
page-live = Live
map-view-live = Aktuelle Position
unit-kmh = km/h
unit-mph = mph
unit-l = l
unit-gal = gal
live-setup = Sieh deine Fahrt, während sie passiert
live-setup-description = Wo du auf der Karte bist, dein Tempo, Kraftstoff und Auftrag, und was gerade passiert ist. Das Spiel teilt es dem Editor über ein kleines Plugin in seinem Ordner mit.
live-plugin-not-added = Das Plugin ist noch nicht im Ordner des Spiels.
live-plugin-added = Das Plugin ist im Ordner des Spiels. Starte das Spiel (neu, falls es schon lief) und fahr los.
live-plugin-add = Plugin zum Spiel hinzufügen
live-plugin-add-tooltip = Legt das Plugin in den Ordner des Spiels (bin\win_x64\plugins). Das Spiel lädt es beim nächsten Start.
live-plugin-remove = Plugin entfernen
live-plugin-failed = Das hat nicht geklappt: { $error }
live-needs-game-folder = Der Ordner des Spiels wurde nicht gefunden. Wähle ihn zuerst in den Spieleinstellungen.
live-needs-plugin-file = Dieser Build des Editors enthält das Plugin nicht. Der veröffentlichte Editor enthält es.
live-follow = Spieler folgen
live-map-window-title = Live-Karte — { $app }
live-map-window-open = Live-Karte in einem eigenen Fenster öffnen
live-map-window-waiting = Warte auf das Spiel. Live im Editor zeigt, wie du das Plugin hinzufügst.
live-map-window-settings = Einstellungen des Kartenfensters
live-settings = Live-Einstellungen
live-north-up = Norden oben
live-north-up-note = Solange die Karte dir folgt, bleibt Norden oben. Aus, dreht sich die Karte beim Fahren mit.
live-hide-undrivable-note = Wie die Karte des Spiels: lässt Straßen weg, die ein Lkw nicht erreicht. Noch etwas experimentell.
live-settings-panels = Anzeigen
live-settings-map = Auf der Karte
live-part-speed = Tempo und Limit
live-part-drive = Kraftstoff, Pause und Zeit
live-part-truck = Fahrzeugverschleiß
live-part-job = Auftrag
live-part-driven = Befahrene Straßen
live-part-not-driven = Noch nicht befahrene Straßen
live-part-trail = In dieser Sitzung gefahren
live-part-destination = Ziel des Auftrags
live-part-saved-truck = Wo du zuletzt gespeichert hast
live-gear = Gang
live-gear-neutral = N
live-gear-reverse = R{ $gear }
live-fuel = Kraftstoff
live-rest = Pause in
live-job-pays = Bringt
live-job-distance-left = Reststrecke
live-job-time-left = Restzeit
live-job-late = Verspätet
live-percent = { $percent } %
live-events-none = Lieferungen, Strafen, Maut und Fähren erscheinen hier, sobald sie passieren.
live-event-delivered = Geliefert: { $amount }, { $xp } XP
live-event-cancelled = Auftrag abgebrochen: { $amount } Strafe
live-event-fined = Strafe: { $amount }
live-event-toll = Maut: { $amount }
live-event-ferry = Fähre: { $from } → { $to }, { $amount }
live-event-train = Zug: { $from } → { $to }, { $amount }
live-coach = Busdienst
live-coach-note = Aus deinem neuesten Spielstand: Das Spiel meldet live nur Frachtaufträge, daher aktualisiert sich das, wenn das Spiel speichert.
live-coach-stage-value = { $stage } von { $stages }
live-state-driving = Fährt
live-state-paused = Pausiert
live-state-off = Läuft nicht
live-experimental = Experimentell
live-over-limit = Über dem Limit
live-cruise = Tempomat
live-fuel-value = { $amount } · { $range }
live-job-cargo = { $cargo } · { $weight }
live-session = Diese Sitzung
live-session-driven = Gefahren
live-session-earned = Verdient
live-session-xp = XP
live-session-costs = Strafen und Gebühren
live-session-needs-update = Das Plugin im Spiel ist ein älteres, das diese Werte nicht zählt. Aktualisiere es über das Plugin-Menü; das Spiel lädt das neue beim nächsten Start.
live-plugin = Plugin
live-plugin-title = Live-Plugin
live-plugin-state-in-use = Im Ordner des Spiels und vom laufenden Spiel in Benutzung.
live-plugin-state-removed-in-use = Entfernt. Das laufende Spiel nutzt es weiter, bis du das Spiel schließt.
live-plugin-older = Dieser Editor bringt ein neueres Plugin mit.
live-plugin-update = Plugin aktualisieren
live-plugin-open-folder = Ordner öffnen
live-plugin-in-use-note = Du kannst das Plugin jederzeit entfernen. Ein laufendes Spiel nutzt es weiter, bis es geschlossen wird, und lädt es danach nicht mehr.
live-step-start = Starte das Spiel
live-step-start-note = Es bittet dich jedes Mal zu bestätigen, dass es SDK-Funktionen nutzt: Wähle OK.
live-step-drive = Fahr los
live-step-drive-note = Diese Seite füllt sich von selbst.
live-facts = Was das Plugin macht
live-fact-reads = Es liest nur.
live-fact-reads-note = Es nutzt das SDK des Spiels, das weder das Spiel noch deine Spielstände ändern kann.
live-fact-local = Nichts verlässt diesen PC.
live-fact-local-note = Es spricht nur mit dem Editor auf diesem Computer.
live-fact-remove = Du kannst es jederzeit entfernen.
live-fact-remove-note = Über das Plugin-Menü auf dieser Seite, auch während das Spiel läuft.
sidebar-live = Spiel
live-vehicle = Dein Fahrzeug
live-other-game = { $running } läuft, aber der geöffnete Spielstand ist aus { $open }, daher ist das die falsche Karte und deine Position wird nicht gezeigt. Öffne einen Spielstand aus { $running }, um zu sehen, wo du bist.

## Wrapped: die Karriere als Geschichte in Bildern. Die Meldungen von `wrapped-label-…` bis
## `wrapped-fines-thousands` stehen groß auf den Bildern selbst: kurz halten.
## Maschinell entworfen, wartet auf die Durchsicht durch Muttersprachler.

page-wrapped = Wrapped
wrapped-reading = Routen werden berechnet…
wrapped-previous = Vorheriges Bild
wrapped-next = Nächstes Bild
wrapped-play = Abspielen
wrapped-pause = Pause
wrapped-position = Bild { $slide } von { $count }
wrapped-colour = Farbe
wrapped-accent-amber = Bernstein
wrapped-accent-orange = Orange
wrapped-accent-pink = Pink
wrapped-accent-violet = Violett
wrapped-accent-sky = Himmelblau
wrapped-accent-mint = Mint
wrapped-accent-lime = Limette
wrapped-slides = Bilder
wrapped-slide-cover = Titelbild
wrapped-slide-card = Zusammenfassung
wrapped-title = Titel
wrapped-language = Sprache
wrapped-language-app = Wie die App
wrapped-options = Optionen
wrapped-light = Hell
wrapped-hide-bank = Kontostand verbergen
wrapped-credit = { $app } · { $link }
wrapped-about-trips = Über die Fahrten
wrapped-reset = Zurücksetzen
wrapped-reset-hint = Zurück zum Standard für Farbe, Titel, Sprache, Optionen und Bilder.
wrapped-export-picture = Dieses Bild exportieren…
wrapped-export-picture-hint = Dieses Bild als PNG, 1080 × 1920.
wrapped-exported-picture = Gespeichert als { $file }
wrapped-export-pictures = Alle Bilder exportieren…
wrapped-export-pictures-hint = Alle Bilder als PNG, 1080 × 1920.
wrapped-export-film = Video exportieren…
wrapped-export-film-hint = Die ganze Geschichte als Video oder GIF.
wrapped-export-film-needs-ffmpeg = Der Videoexport braucht ffmpeg, das nicht installiert ist. Installieren und den Editor neu starten.
wrapped-ffmpeg-about = Der Videoexport braucht ffmpeg, ein kostenloses Werkzeug.
wrapped-ffmpeg-install = ffmpeg installieren
wrapped-ffmpeg-install-hint = Ein Download von 100 MB über winget, den Paketmanager von Windows.
wrapped-ffmpeg-installing = ffmpeg wird installiert… Das kann ein paar Minuten dauern.
wrapped-ffmpeg-failed = ffmpeg konnte nicht installiert werden. { $error } Oder von ffmpeg.org herunterladen und den Editor neu starten.
wrapped-film-mp4 = MP4
wrapped-film-webm = WebM
wrapped-film-gif = GIF
wrapped-export-folder = Hierhin exportieren
wrapped-exporting = Export läuft… { $percent } %
wrapped-exported-pictures = { $count ->
        [one] { $count } Bild gespeichert in { $folder }
       *[other] { $count } Bilder gespeichert in { $folder }
    }
wrapped-exported-film = Video gespeichert als { $file }
wrapped-export-failed = Export fehlgeschlagen: { $error }
wrapped-note = Die Fahrten auf dem Titelbild sind geschätzt: der kürzeste Weg über Straßen, die du gefahren bist. Spielstände merken sich Start und Ziel einer Lieferung, nicht die Route.
wrapped-money = { $amount } { $currency }
wrapped-times = { $count }×
wrapped-label-distance = Strecke
wrapped-label-trucks = Deine Lkw
wrapped-label-time = Zeit
wrapped-label-cargo = Fracht
wrapped-label-borders = Grenzen
wrapped-label-haul = Längste Tour
wrapped-label-fines = Bußgelder
wrapped-label-road = Unterwegs
wrapped-label-business = Das Unternehmen
wrapped-label-class = Fahrerklasse
wrapped-cover-lead = Jede Straße bis heute.
wrapped-cover-home = Standort: { $city }
wrapped-distance-before = Du bist
wrapped-distance-after = { $unit ->
        [mi] Meilen mit dem Lkw gefahren.
       *[km] Kilometer mit dem Lkw gefahren.
    }
wrapped-laps = Das sind { $laps } Erdumrundungen.
wrapped-coach = Dazu { $distance } mit dem Bus, mit { $passengers ->
        [one] { $shown } Fahrgast
       *[other] { $shown } Fahrgästen
    }.
wrapped-trucks-headline = { $deliveries ->
        [one] Deine { $in_brand } Lieferung fuhr ein { $brand }.
       *[other] { $in_brand } von { $deliveries } Lieferungen mit einem { $brand }.
    }
wrapped-trucks-owned = { $owned ->
       *[other] Du besitzt { $shown } Lkw. Gefahren hast du { $used }.
    }
wrapped-hours-lead = echte Stunden am Steuer.
wrapped-game-days = Tage im Spiel, etwa { $years ->
        [one] { $years } Jahr
       *[other] { $years } Jahre
    }
wrapped-workshops = Werkstattbesuche
wrapped-fuel-stops = Tankstopps
wrapped-cargo-headline = { $cargo }, { $count }-mal.
wrapped-cargo-never-twice = Nie zweimal dieselbe Fracht.
wrapped-cargo-kinds = { $kinds ->
        [one] Bisher { $kinds } Art von Fracht.
       *[other] { $kinds } verschiedene Frachten.
    }
wrapped-borders-headline = { $cities ->
        [one] { $cities } Stadt
       *[other] { $cities } Städte
    }, { $game ->
        [ats] { $regions ->
            [one] { $regions } Bundesstaat
           *[other] { $regions } Bundesstaaten
        }
       *[ets2] { $regions ->
            [one] { $regions } Land
           *[other] { $regions } Länder
        }
    }.
wrapped-borders-lead = Die meisten Lieferungen gingen nach:
wrapped-haul-headline = { $from } nach { $to }
wrapped-haul-about = { $cargo }, { $distance }, in einem einzigen Auftrag.
wrapped-haul-damaged = Die Fracht kam zu { $damage } % beschädigt an.
wrapped-haul-unpaid = Bezahlt wurdest du nicht.
wrapped-fines-lead = { $offences ->
        [one] { $shown } Verstoß, auf { $distance }.
       *[other] { $shown } Verstöße. Einer alle { $distance }.
    }
wrapped-offence-collision = Unfälle
wrapped-offence-no-sleep = Fahren ohne Schlaf
wrapped-offence-wrong-way = Geisterfahrt
wrapped-offence-speed-camera = Blitzer
wrapped-offence-no-lights = Ohne Licht
wrapped-offence-red-light = Rote Ampeln
wrapped-offence-speeding = Zu schnell, gestoppt
wrapped-offence-weighing = Waage umfahren
wrapped-offence-trailer = Unzulässiger Auflieger
wrapped-offence-inspection = Kontrolle umfahren
wrapped-offence-border = Grenze illegal
wrapped-offence-hard-shoulder = Standstreifen
wrapped-offence-damaged-vehicle = Beschädigtes Fahrzeug
wrapped-offence-other = Sonstige Verstöße
wrapped-road-headline = { $ferries ->
        [none] Sprit und Unfälle.
       *[some] Sprit, Unfälle und Fähren.
    }
wrapped-fuel-litres = { $amount } L
wrapped-fuel-gallons = { $amount } gal
wrapped-fuel-per-100 = Diesel, etwa { $amount } L auf 100 km
wrapped-fuel-mpg = Diesel, etwa { $amount } Meilen pro Gallone
wrapped-collisions = Unfälle
wrapped-ferries = Fähren und Züge, auf { $routes ->
        [one] { $routes } Route
       *[other] { $routes } Routen
    }
wrapped-earned = selbst verdient.
wrapped-earned-with-drivers = selbst verdient. { $drivers ->
        [one] Dein { $shown } Fahrer brachte
       *[other] Deine { $shown } Fahrer brachten
    } { $revenue } ein.
wrapped-best-job = Bestbezahlter Auftrag
wrapped-best-job-line = { $cargo }, { $distance }, { $income }
wrapped-bank = Auf der Bank
wrapped-bank-beyond = Wir fragen nicht.
wrapped-bank-earned = Nach den Rechnungen.
wrapped-class-lead = { $class ->
       *[other] Das macht dich zum
    }
wrapped-class-fresh-start = Neuling
wrapped-class-amber-gambler = Dunkelgelb-Fahrer
wrapped-class-lead-foot = Bleifuß
wrapped-class-model-citizen = Musterfahrer
wrapped-class-long-hauler = Fernfahrer
wrapped-class-road-regular = Stammfahrer
wrapped-why-fresh-start = { $deliveries ->
        [0] Noch keine Lieferungen.
        [one] Bisher { $deliveries } Lieferung. Noch früh.
       *[other] Bisher { $deliveries } Lieferungen. Noch früh.
    }
wrapped-why-amber-gambler = { $red_lights } rote Ampeln bei { $deliveries } Lieferungen. { $speeding ->
        [one] { $speeding } Bußgeld
       *[other] { $speeding } Bußgelder
    } für zu schnelles Fahren. { $wrong_way }-mal in falscher Richtung.
wrapped-why-lead-foot = { $speeding } Bußgelder für zu schnelles Fahren bei { $deliveries } Lieferungen.
wrapped-why-model-citizen = { $deliveries ->
        [one] { $deliveries } Lieferung und kein einziges Bußgeld.
       *[other] { $deliveries } Lieferungen und kein einziges Bußgeld.
    }
wrapped-why-long-hauler = Du nimmst die Aufträge, die über die ganze Karte führen.
wrapped-why-road-regular = { $deliveries } Lieferungen, { $offences ->
        [one] { $offences } Bußgeld
       *[other] { $offences } Bußgelder
    }, und immer noch unterwegs.
wrapped-caption-distance = { $unit ->
        [mi] { $count ->
            [one] Meile
           *[other] Meilen
        }
       *[km] { $count ->
           *[other] Kilometer
        }
    }
wrapped-caption-deliveries = { $count ->
        [one] Lieferung
       *[other] Lieferungen
    }
wrapped-caption-cities = { $count ->
        [one] Stadt
       *[other] Städte
    }
wrapped-caption-regions = { $game ->
        [ats] { $count ->
            [one] Bundesstaat
           *[other] Bundesstaaten
        }
       *[ets2] { $count ->
            [one] Land
           *[other] Länder
        }
    }
wrapped-caption-fines = an Bußgeldern
wrapped-caption-class = Fahrerklasse
wrapped-fines-thousands = { $amount } Tsd. { $currency }
