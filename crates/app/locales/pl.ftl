# Polish.
#
# Polski tekst dla Truck Save Editor.
#
# Format Fluent: https://projectfluent.org/fluent/guide/
# Jedno pojęcie, jedna nazwa: to samo słowo dla tej samej rzeczy wszędzie.
# Liczby w $count wybierają formę liczby mnogiej; kwoty przychodzą już sformatowane.
# Każdy komunikat z en.ftl jest tutaj, z tymi samymi zmiennymi (sprawdza to test).

## Start screen

start-choose = Wybierz zapis gry do edycji
start-looking = Szukam twoich zapisów…
start-none-title = Nie znaleziono zapisów
start-none-body = W żadnym z miejsc poniżej nie ma profilu gry. Jeśli grasz na tym komputerze, uruchom grę i zapisz ją raz: lista odświeży się, gdy wrócisz do tego okna. Jeśli twoje zapisy są gdzie indziej, na przykład w kopii zapasowej lub na innym dysku, dodaj ten folder.
start-look-again = Szukaj ponownie
start-your-saves = Twoje zapisy
start-game-saves = Zapisane przez grę
start-game-saves-hint = Autozapisy i szybkie zapisy. Gra zastępuje je w trakcie gry.
start-game-saves-more = { $count ->
    [one] Pokaż jeszcze 1
    [few] Pokaż jeszcze { $count }
    [many] Pokaż jeszcze { $count }
   *[other] Pokaż jeszcze { $count }
}
start-game-saves-fewer = Pokaż mniej
start-showing-cloud = Profil: { $name } · zapisy: { $count }. Są w Steam Cloud, więc są takie same na każdym komputerze, na którym grasz.
start-showing-local = Profil: { $name } · zapisy: { $count }. Są tylko na tym komputerze.
start-profile-empty-title = Brak zapisów w profilu: { $name }
start-profile-empty-body = Zapisz raz grę, a zapis pojawi się tutaj. Lista odświeża się, gdy wracasz do tego okna.
start-folders = Gdzie szukane są zapisy
start-folders-description = Gra trzyma każdy profil w Steam Cloud albo na tym komputerze, zależnie od ustawień profilu w grze.
start-folders-missing = { $count ->
    [one] Sprawdzono też 1 folder, którego nie ma na tym komputerze
    [few] Sprawdzono też { $count } foldery, których nie ma na tym komputerze
    [many] Sprawdzono też { $count } folderów, których nie ma na tym komputerze
   *[other] Sprawdzono też { $count } folderu, których nie ma na tym komputerze
}
start-folders-missing-hide = Ukryj foldery, których nie ma
start-folder-added = Dodany przez ciebie
start-folder-profiles = { $count ->
    [one] 1 profil
    [few] { $count } profile
    [many] { $count } profili
   *[other] { $count } profilu
}
start-folder-empty = Brak profili
start-folder-missing = Nie istnieje
start-folder-no-steam = Nie znaleziono Steam na tym komputerze
start-folder-show = Pokaż folder
start-folder-remove = Przestań tu szukać
start-folder-add = Dodaj folder…
start-folder-drop = Albo upuść folder zapisu lub profilu na to okno.
start-folder-choose = Wybierz folder z zapisami
start-folder-not-saves = Brak zapisów lub profili w folderze: { $path }. Wybierz folder „profiles” gry, folder profilu albo zapisu.
start-slot-missing = { $count ->
    [one] Wymaga DLC lub modyfikacji, której nie zainstalowano
    [few] Wymaga DLC lub modyfikacji, których nie zainstalowano: { $count }
   *[many] Wymaga DLC lub modyfikacji, których nie zainstalowano: { $count }
}
start-slot-number = Slot { $number }
start-slot-search = Szukaj po nazwie lub slocie
start-profile = Profil
start-profile-search = Szukaj profili…
profile-place = { $name } · { $place }
profile-game-place = { $name } · { $game } · { $place }
start-game-detail = { $profiles ->
    [one] Jeden profil
    [few] { $profiles } profile
    [many] { $profiles } profili
   *[other] { $profiles } profilu
} · zapisy: { $saves }
start-game-none = Nie znaleziono na tym komputerze
location-steam-cloud = Steam Cloud
location-this-pc = Ten komputer
location-loose = Pojedynczy zapis

## Lists

list-separator = { ", " }

## Save slot names (for saves without a name of their own)

slot-unnamed = Zapis bez nazwy
slot-autosave = Autozapis
slot-autosave-drive = Autozapis podczas jazdy
slot-autosave-job = Autozapis przy zleceniu
slot-quicksave = Szybki zapis
slot-multiplayer-backup = Przed konwojem

## How long ago

time-just-now = przed chwilą
time-minutes-ago = { $count ->
    [one] 1 minutę temu
    [few] { $count } minuty temu
   *[many] { $count } minut temu
}
time-hours-ago = { $count ->
    [one] 1 godzinę temu
    [few] { $count } godziny temu
   *[many] { $count } godzin temu
}
time-days-ago = { $count ->
    [one] 1 dzień temu
    [few] { $count } dni temu
   *[many] { $count } dni temu
}
time-weeks-ago = { $count ->
    [one] 1 tydzień temu
    [few] { $count } tygodnie temu
   *[many] { $count } tygodni temu
}
time-months-ago = { $count ->
    [one] 1 miesiąc temu
    [few] { $count } miesiące temu
   *[many] { $count } miesięcy temu
}
time-years-ago = { $count ->
    [one] 1 rok temu
    [few] { $count } lata temu
   *[many] { $count } lat temu
}

## Sidebar and pages

sidebar-new = Nowe
sidebar-career = Kariera
sidebar-company = Firma
sidebar-map = Mapa
sidebar-advanced = Zaawansowane
page-overview = Przegląd
page-fleet = Flota
page-garages = Garaże
headquarters = Siedziba firmy
headquarters-pick = Wybierz miasto
page-drivers = Kierowcy
page-map = Mapa
page-cities = Miasta
page-world-map = Mapa świata
page-gallery = Galeria
page-all-data = Wszystkie dane
switch-save = Zmień zapis

## Header

header-subtitle = { $game } · { $place }
changes-count = { $count ->
    [0] Brak zmian
    [one] 1 zmiana
    [few] { $count } zmiany
   *[many] { $count } zmian
}
discard = Odrzuć
save = Zapisz
save-open = Zapisz…
details-open = Szczegóły…
settings-open = Ustawienia…
game-settings-open = Ustawienia gry…
saving = Zapisywanie…

## Opening, closing and saving

opening = Otwieranie zapisu „{ $name }”…
open-failed = Nie udało się otworzyć zapisu „{ $name }”
close-unsaved-title = Zamknąć zapis „{ $name }” bez zapisywania?
close-unsaved-body = { $count ->
    [one] Twoja zmiana przepadnie.
    [few] Twoje { $count } zmiany przepadną.
   *[many] Twoich { $count } zmian przepadnie.
}
close-unsaved-confirm = Zamknij bez zapisywania
quit-unsaved-title = Wyjść bez zapisywania zmian w zapisie „{ $name }”?
quit-unsaved-confirm = Wyjdź bez zapisywania
save-confirm-title = Zapisać zmiany w zapisie „{ $name }”?
cancel = Anuluj
save-as-new-slot = Zapisz jako nowy slot
save-as-new-slot-tooltip = Zapisz zmiany w nowym slocie, a ten zostaw bez zmian.
save-as-new-slot-loose = Ten zapis jest poza profilem, więc nie ma profilu, do którego można dodać slot.
save-as-new-slot-running = Najpierw zamknij grę: nowy zapis może nie pojawić się na liście uruchomionej gry.
new-slot-name = { $name } (edytowany)
saved-as-new-title = Zapisano i sprawdzono jako nowy zapis „{ $name }”
saved-as-new-body = Zapis „{ $original }” pozostał bez zmian. Teraz edytujesz nowy slot.
save-confirm-note = Najpierw powstaje kopia zapasowa slotu, a po zapisaniu zapis gry jest wczytywany ponownie i sprawdzany.
save-confirm-running = Gra jest uruchomiona. Po zapisaniu wczytaj ten zapis z menu gry (jeśli najpierw nadpiszesz go w grze, zmiany przepadną). Aby zmienić go ponownie po wczytaniu, nadpisz go w grze, a potem otwórz go tutaj jeszcze raz.
save-running-game-slot = Gra jest uruchomiona i sama zapisuje ten zapis podczas gry. Zamknij grę, aby zapisać tutaj, albo zachowaj zmiany w jednym z własnych zapisów przyciskiem: Zapisz na innym…
save-running-profile = Gra jest uruchomiona, a część tych zmian dotyczy profilu (na przykład nazwy firmy), który gra zapisuje przy wyjściu. Zamknij grę, aby je zapisać.
save-running-cloud = Gra jest uruchomiona, a ten profil jest w Steam Cloud: gra czyta zapisy przez Steam, więc zobaczy zmianę dopiero po ponownym uruchomieniu. Zamknij grę, aby zapisać.
save-running-loaded = Gra wczytała ten zapis, odkąd ostatnio go zapisała, i trzyma tę kopię, dopóki go nie nadpisze albo nie zostanie uruchomiona ponownie, więc nie zobaczy tych zmian. Nadpisz ten zapis w grze, a potem otwórz go tutaj jeszcze raz i wprowadź zmiany.
save-changed-on-disk = Ten zapis zmienił się od otwarcia: gra go nadpisała. Zapisanie tych zmian usunęłoby tamten zapis. Otwórz go jeszcze raz i wprowadź zmiany tam.
save-over-slot-games-own = Gra sama zapisuje ten zapis
save-over-slot-loaded = Wczytany w grze: najpierw nadpisz go tam
save-confirm-cloud = Ten profil jest w Steam Cloud: jeśli Steam zapyta, którą kopię zachować, wybierz tę z tego komputera. Zapisz jako nowy slot jest wyłączone, bo gra pokazuje tylko zapisy, które sama utworzyła. Aby zachować ten zapis bez zmian, zapisz na innym.
save-prepare-failed = Nie udało się przygotować zapisu
save-no-backup-folder-title = Nie udało się zapisać
save-no-backup-folder = Nie ma folderu na kopie zapasowe, więc nic nie zostało zapisane.
save-over-other = Zapisz na innym…
save-over-other-tooltip = Zapisz zmiany na innym zapisie tego profilu, a ten zostaw bez zmian. Działa ze Steam Cloud.
save-over-pick-title = Na którym zapisie zapisać?
save-over-pick-body = Wybrany zapis zostanie skopiowany jako kopia zapasowa, a potem zastąpiony zapisem „{ $original }” z twoimi zmianami. Zachowa swoją nazwę. Zapis „{ $original }” pozostanie bez zmian.
save-over-confirm-title = Zastąpić zapis „{ $name }”?
save-over-confirm-body = Najpierw powstanie kopia zapasowa zapisu „{ $name }”, a potem zostanie on zastąpiony zapisem „{ $original }” z twoimi zmianami, pod swoją nazwą. Zapis „{ $original }” pozostanie bez zmian, a dalej edytujesz „{ $name }”.
save-over-confirm = Zastąp
save-over-no-backups = Nie ma gdzie zapisać kopii zapasowej, więc nic nie zostało zapisane.
saved-over-title = Zapisano na „{ $name }” i sprawdzono
saved-over-body = Zapis „{ $original }” jest bez zmian. Teraz edytujesz drugi zapis.
duplicate-tooltip = Duplikuj…
duplicate-cloud = W Steam Cloud gra pokazuje tylko zapisy, które sama utworzyła, więc kopia zrobiona tutaj nie pojawiłaby się w grze. Zapisz grę w nowym slocie w grze albo skopiuj cały profil jako lokalny (Narzędzia profilu).
duplicate-loose = Pojedynczy zapis nie ma profilu, do którego można dodać kopię.
duplicate-title = Zduplikować zapis „{ $name }”?
duplicate-body = Kopia, „{ $copy }”, trafi do nowego slotu profilu. Zapis „{ $name }” pozostanie bez zmian.
duplicate-confirm = Duplikuj
duplicate-name = { $name } (kopia)
duplicated-title = Zduplikowano jako „{ $name }”
duplicated-body = Zapis „{ $original }” jest bez zmian.
duplicate-failed = Nie udało się zduplikować: „{ $name }”
saved-title = Zapisano i sprawdzono zapis „{ $name }”
saved-backup = Poprzednia wersja jest w Kopiach zapasowych.
save-failed = Nie udało się zapisać: „{ $name }”
save-profile-failed = Zapis gry został zapisany, ale nazwa firmy nie: wciąż czeka na zapisanie

## Warnings

newer-game-warning = Ten zapis pochodzi z nowszej wersji gry niż ta, z którą edytor był testowany. Wszystko, czego edytor nie rozumie, zostaje bez zmian, ale sprawdź swoje zmiany w grze i zachowaj kopię zapasową.

## Undo and redo

undo = Cofnij
redo = Ponów
save-tooltip = Przejrzyj zmiany i zapisz (Ctrl+S)
undo-tooltip = Cofnij (Ctrl+Z)
redo-tooltip = Ponów (Ctrl+Shift+Z)

## Jobs

page-jobs = Zlecenia
jobs-summary = { $count ->
    [one] 1 oferta zlecenia
    [few] { $amount } oferty zleceń
   *[many] { $amount } ofert zleceń
}
jobs-offers = Oferty zleceń
jobs-keep = Zachowaj każdą ofertę na tydzień
jobs-keep-tooltip = Każda oferta zlecenia będzie ważna co najmniej tydzień czasu gry, więc ta, której chcesz, wciąż tam będzie.
jobs-kept-week = Zachowane na co najmniej tydzień
jobs-table = Oferty zleceń
jobs-search = Szukaj po mieście, firmie lub ładunku
jobs-filter-my-garages = Z moich garaży
jobs-filter-urgent = Pilne
jobs-filter-no-ferry = Bez promu
column-from = Skąd
column-to = Dokąd
column-cargo = Ładunek
column-distance = Dystans
column-expires = Wygasa
column-urgency = Pilność
job-place = { $company }, { $city }
job-urgency-standard = Standardowe
job-urgency-important = Ważne
job-urgency-urgent = Pilne
new-job-open = Utwórz zlecenie…
new-job-title = Utwórz zlecenie
new-job-description = Przy zapisie dodaje zlecenie na giełdę ładunków: od firmy, która wysyła ładunek, do takiej, która go przyjmuje, na naczepie, na której gra już wozi ten ładunek.
new-job-from = Skąd
new-job-cargo = Ładunek
new-job-to = Dokąd
new-job-trailer-label = Naczepa
new-job-pick = Wybierz…
new-job-company = { $company }, { $city }
new-job-cargo-on = { $cargo } · { $body }
new-job-trailer = { $body }, { $chassis } · { $count ->
    [one] 1 jednostka
    [few] { $count } jednostki
    [many] { $count } jednostek
   *[other] { $count } jednostki
}
new-job-add = Dodaj zlecenie
new-job-added = Zlecenie trafi na giełdę przy zapisie
new-job-incomplete = Wybierz skąd, ładunek, dokąd i naczepę.
new-job-no-route = Brak oferty między tymi miastami, z której można wziąć dystans, a mapa nie jest jeszcze wczytana.
new-job = Nowe zlecenie
new-job-before = Brak
new-job-after = { $cargo }, { $from } → { $to }
job-expires-in = { $minutes ->
    [one] za 1 minutę
    [few] za { $minutes } minuty
   *[many] za { $minutes } minut
}
job-expires-in-hours = { $hours ->
    [one] za 1 godzinę
    [few] za { $hours } godziny
   *[many] za { $hours } godzin
}
job-expires-in-days = { $days ->
    [one] za 1 dzień
    [few] za { $days } dni
   *[many] za { $days } dni
}
job-expired = Wygasło
job-ferry = { $distance } · prom

## Detail panels

detail-truck = Ciężarówka
detail-coach = Autokar
detail-trailer = Naczepa
detail-driver = Kierowca
detail-garage-in = Garaż: { $city }
detail-about = Informacje
detail-gone = Tego już nie ma w zapisie.
part-engine = Silnik
part-transmission = Skrzynia biegów
part-cabin = Kabina
part-chassis = Podwozie
part-body = Nadwozie
part-wheels = Koła
repair-all-parts = Napraw wszystko
fill-tank = Zatankuj do pełna
driver-from = Miasto rodzinne: { $city }
driver-now-in = Obecnie: { $city }
driver-max = Maksymalizuj tego kierowcę
garage-empty = Brak
garage-make-large = Rozbuduj do dużego
garage-buy-large = Kup jako duży

## Filters

filter-count = { $shown } z { $total }
filter-no-matches = Nic nie pasuje
filter-no-matches-body = Spróbuj innego wyszukiwania albo wyczyść filtry.
drivers-none = Nie zatrudniono jeszcze kierowców
drivers-none-body = Dodaj kierowcę tutaj albo zatrudnij go w agencji pracy w grze.
jobs-none = Brak ofert zleceń
jobs-none-body = Gra dodaje oferty zleceń podczas jazdy; ten zapis jeszcze żadnych nie ma.
filter-clear = Wyczyść filtry
fleet-search = Szukaj po modelu, rejestracji lub garażu
fleet-filter-worn = Wymaga naprawy
fleet-filter-no-garage = Bez garażu
fleet-filter-yours = Twoje
fleet-yours = Twoja
garages-search = Szukaj po mieście
garages-filter-owned = Posiadane
garages-filter-not-large = Nie duże
drivers-search = Szukaj po mieście
drivers-filter-not-maxed = Niezmaksymalizowani
map-search = Szukaj po mieście
map-filter-not-visited = Nieodwiedzone
map-filter-dealer-locked = Dealer jeszcze nieodkryty
map-filter-recruitment-locked = Agencja jeszcze nieodkryta

## Quick start

quick-start = Szybki start
quick-start-open = Szybki start…
quick-start-description = Typowe zmiany dla nowej kariery, za jednym razem. Załóż nowy profil w grze, otwórz tutaj jego zapis i wybierz, co chcesz. Jedno Cofnij wycofuje wszystko, a nic nie jest zapisywane, dopóki nie zapiszesz.
quick-start-rich = Bogaty start
quick-start-everything = Wszystko odblokowane
quick-start-money = Ustaw pieniądze
quick-start-hq-garage = Duży garaż: { $city }
quick-start-apply = Zastosuj
quick-start-no-coaches = Ten zapis nie ma kariery autokarowej (DLC Coaches).
quick-start-no-hq = Ten zapis nie ma jeszcze miasta siedziby firmy.
quick-start-hq-large = Garaż w siedzibie firmy jest już duży.
quick-start-needs-game = Wymaga gry zainstalowanej na tym komputerze: jej dane mówią, które miasta je mają.
quick-start-online-dealer = Odblokuj zakup ciężarówek online
quick-start-online-dealer-open = Możesz już kupować ciężarówki online.
quick-start-online-dealer-needs-dealer = Wymaga odkrytego dealera ciężarówek: zaznacz też Odblokuj każdego dealera.

## Settings

page-settings = Ustawienia
page-game-settings = Ustawienia gry
settings-language = Język
settings-language-description = Język aplikacji. Nazwy z samej gry (miasta, ładunki, rangi) też się zmieniają, jeśli gra ma je w tym języku.
settings-appearance = Wygląd
settings-appearance-system = Jak w systemie
theme = Motyw
theme-edit = Edytuj motyw…
theme-edit-palette = Edytuj motyw
settings-appearance-description = Motyw edytora: zawsze jeden albo jeden, gdy system jest jasny, i jeden, gdy jest ciemny. Zmiana kolorów motywu czyni go twoim własnym, a motyw można udostępnić jako tekst.
settings-theme-for-light = Gdy system jest jasny
settings-theme-for-dark = Gdy system jest ciemny
theme-builtin-light = Jasny
theme-builtin-dark = Ciemny
theme-old-steam = Stary Steam
theme-xp = XP
theme-retro = Retro
theme-retro-light = Retro jasny
theme-night-cab = Nocna kabina
theme-copy-name = { $theme } (własny)
theme-pasted-name = Wklejony motyw
theme-description = Wszystkie kolory wyświetlanego motywu. Zmianę widać od razu.
theme-built-in = Wbudowany motyw. Zmiana koloru tworzy jego kopię, twoją własną.
theme-unofficial = Nieoficjalny wygląd w stylu starszej aplikacji, niestworzony ani niepopierany przez jej twórców.
theme-name = Nazwa
theme-copy-tooltip = Kopiuje wyświetlany motyw jako jedną linię tekstu do udostępnienia.
theme-paste-tooltip = Dodaje do twoich motywów motyw udostępniony jako tekst, ze schowka.
theme-added = Dodano motyw: { $theme }
theme-delete = Usuń motyw…
theme-delete-built-in = Wbudowanych motywów nie można usunąć.
theme-delete-confirm-title = Usunąć motyw: { $theme }?
theme-delete-confirm-description = Jego kolory znikną na zawsze: najpierw go skopiuj, aby je zachować. Tam, gdzie był wybrany, pojawi się zamiast niego motyw: { $based_on }.
theme-delete-confirm = Usuń
theme-search = Szukaj kolorów
theme-changed = Zmienione
theme-colour-changed = { $colour } · zmieniony
theme-reset-colour = Przywróć
theme-copy = Kopiuj motyw
theme-copied = Skopiowano motyw
theme-paste = Wklej motyw
theme-not-a-theme = Schowek nie zawiera motywu. Skopiuj go przyciskiem Kopiuj motyw, a potem wklej tutaj.
theme-group-shape = Kształt i rozmiar
theme-shape-radius = Narożniki
theme-shape-radius-large = Narożniki okien dialogowych i powiadomień
theme-shape-size = Rozmiar tekstu i odstępów
theme-shape-shadows = Cienie pod przyciskami i polami
theme-shape-bevels = Fazowane przyciski i pola
theme-colour-gradient = Gradient { $from } → { $to }
theme-gradient = Gradient
theme-gradient-to = Przechodzi w
theme-gradient-to-colour = Kolor, w który przechodzi: { $colour }
theme-gradient-down = Z góry na dół
theme-gradient-across = Od lewej do prawej
theme-bevel-light = Jasna krawędź
theme-bevel-dark = Ciemna krawędź
theme-shape-pixels = { $value } px
theme-group-general = Ogólne
theme-group-accents = Akcenty
theme-group-status = Stan
theme-group-buttons = Przyciski
theme-group-lists = Listy i tabele
theme-group-navigation = Pasek boczny i karty
theme-group-controls = Kontrolki i wykresy
theme-group-palette = Paleta
theme-group-other = Inne
settings-game = Folder gry
settings-game-description = Gdzie jest zainstalowany { $game }. Edytor czyta z niego tabele poziomów, nazwy i ikony i nigdy niczego tam nie zmienia.
settings-game-found = Znaleziony automatycznie
settings-game-picked = Wybrany przez ciebie
settings-game-not-found = Nie znaleziono. Wybierz folder, w którym zainstalowana jest gra.
settings-game-not-game = W tym folderze nie ma gry: brakuje pliku def.scs.
settings-game-choose = Wybierz folder…
settings-game-automatic = Znajdź automatycznie
settings-backups = Kopie zapasowe
settings-backups-description = Kopia zapasowa slotu powstaje przy każdym zapisaniu i jest przechowywana tutaj, poza folderami gry.
settings-backups-open = Otwórz folder
settings-backups-change = Wybierz folder…
settings-backups-change-tooltip = Przechowuj kopie zapasowe w innym folderze, na przykład na innym dysku.
settings-backups-choose = Wybierz folder na kopie zapasowe
settings-backups-default = Użyj zwykłego folderu
settings-backups-default-tooltip = Kopie zapasowe znów będą w folderze: { $folder }
settings-backups-inside-saves = Ten folder leży w folderze, w którym gra trzyma zapisy: { $folder }. Kopie zapasowe w nim mogłyby zostać wysłane przez Steam Cloud albo uznane przez grę za profil. Wybierz folder poza nim.
settings-backups-not-writable = Edytor nie może zapisywać w tym folderze. Wybierz inny.
settings-backups-moving = Przenoszenie kopii zapasowych…
backups-move-title = Przenieść kopie zapasowe do nowego folderu?
backups-move-body = Dotychczasowe kopie zapasowe są w folderze: { $folder }. Przenieś je albo zostaw tam. Pozostawione kopie nie pojawią się na liście kopii zapasowych, dopóki znów nie wybierzesz tego folderu.
backups-move = Przenieś kopie zapasowe
backups-leave = Zostaw je tam
backups-moved = Kopie zapasowe przeniesiono do folderu: { $folder }
backups-move-failed = Nie udało się przenieść kopii zapasowych. Wszystkie są tam, gdzie były, i nowe nadal tam trafiają: { $folder }
game-settings = W grze
game-settings-description = Ustawienia samej gry, w jej pliku config.cfg. Przed każdą zmianą tworzona jest kopia zapasowa pliku.
game-settings-console = Konsola deweloperska (otwierasz ją w grze klawiszem ~)
game-settings-convoy = Konwoje do { $count } ciężarówek
game-settings-running = Zamknij grę, aby to zmienić: zapisuje ona swoje ustawienia przy wyjściu.
game-settings-none = Nie znaleziono pliku ustawień gry. Uruchom grę raz, a potem wróć.
game-settings-failed = Nie udało się zmienić ustawień gry: { $error }
settings-updates = Aktualizacje
settings-updates-description = Edytor może zapytać GitHub, czy wyszła nowsza wersja. Tylko wtedy korzysta z internetu i nie wysyła nic o tobie ani o twoich zapisach. Aktualizacja to pobranie nowej wersji i podmiana pliku .exe; twoje ustawienia i kopie zapasowe zostają.
updates-not-checked = Jeszcze nie sprawdzono.
updates-checking = Sprawdzanie…
updates-up-to-date = Masz najnowszą wersję ({ $version }).
updates-available = Dostępna jest wersja { $version }.
updates-download = Pobierz…
updates-failed = Nie udało się połączyć z GitHubem. Sprawdź połączenie i spróbuj ponownie.
updates-check-now = Sprawdź teraz
updates-check-on-start = Sprawdzaj przy uruchomieniu edytora
updates-banner = Dostępna jest wersja { $version }
updates-sidebar = Zaktualizuj do { $version }…
update-dialog-body = Masz wersję { $current }. Pobierz przeniesie cię na GitHuba, gdzie pobierzesz nową wersję.
update-skip = Pomiń tę wersję
update-later = Przypomnij później
settings-live-log = Dziennik Live
settings-live-log-description = Do zgłaszania problemu z Live. Zawiera tylko pomiary czasu, nic z twoich zapisów.
settings-live-log-on = Zapisuj dziennik Live
settings-live-log-open = Otwórz folder
settings-reset = Resetuj edytor
settings-reset-description = Przywraca ustawienia edytora do stanu z pierwszego uruchomienia: język, motyw, folder gry, foldery dodane na ekranie startowym i sprawdzanie aktualizacji. Twoje motywy, zapisy i kopie zapasowe pozostają bez zmian.
settings-reset-button = Resetuj ustawienia…
settings-reset-confirm-title = Zresetować ustawienia edytora?
settings-reset-confirm = Resetuj
settings-reset-themes-button = Resetuj ustawienia i motywy…
settings-reset-themes-none = Nie masz własnych motywów do usunięcia.
settings-reset-themes-confirm-title = { $count ->
    [one] Zresetować ustawienia edytora i usunąć twój motyw?
    [few] Zresetować ustawienia edytora i usunąć twoje { $count } motywy?
    [many] Zresetować ustawienia edytora i usunąć twoich { $count } motywów?
   *[other] Zresetować ustawienia edytora i usunąć twoje motywy ({ $count })?
}
settings-reset-themes-description = { $count ->
    [one] Przywraca ustawienia edytora do stanu z pierwszego uruchomienia i na zawsze usuwa motyw, który utworzyłeś lub wkleiłeś: najpierw go skopiuj, aby go zachować. Twoje zapisy i kopie zapasowe pozostają bez zmian.
    [few] Przywraca ustawienia edytora do stanu z pierwszego uruchomienia i na zawsze usuwa { $count } motywy, które utworzyłeś lub wkleiłeś: najpierw skopiuj te, które chcesz zachować. Twoje zapisy i kopie zapasowe pozostają bez zmian.
    [many] Przywraca ustawienia edytora do stanu z pierwszego uruchomienia i na zawsze usuwa { $count } motywów, które utworzyłeś lub wkleiłeś: najpierw skopiuj te, które chcesz zachować. Twoje zapisy i kopie zapasowe pozostają bez zmian.
   *[other] Przywraca ustawienia edytora do stanu z pierwszego uruchomienia i na zawsze usuwa motywy, które utworzyłeś lub wkleiłeś ({ $count }): najpierw skopiuj te, które chcesz zachować. Twoje zapisy i kopie zapasowe pozostają bez zmian.
}
settings-reset-themes-confirm = Resetuj i usuń
settings-about = Informacje
settings-version = Wersja { $version }
settings-source = Kod źródłowy na GitHubie
licences-open = Licencje open source
licences-title = Licencje open source
licences-description = Edytor jest zbudowany z kodu innych projektów, na ich licencjach. Najpierw kod do niego dostosowany, potem każda biblioteka w edytorze z jej licencją (otwórz jedną, aby ją przeczytać).
settings-not-affiliated = Niepowiązany z SCS Software ani przez nią niepopierany.

## Command palette

palette-open = Polecenia…
palette-shortcut = Ctrl+K
settings-shortcut = Ctrl+,
palette-placeholder = Wpisz polecenie lub stronę…
palette-group-pages = Przejdź do
palette-group-actions = Akcje
palette-group-app = Zapis i aplikacja
palette-go = { $page }
palette-max-truck-skills = Maksymalizuj wszystkie zdolności kierowcy ciężarówki
palette-max-coach-skills = Maksymalizuj wszystkie zdolności kierowcy autokaru
palette-all-adr = { $game ->
    [ats] Wszystkie klasy zagrożenia
   *[other] Wszystkie klasy ADR
}
palette-repair-trucks = Napraw wszystkie ciężarówki
palette-repair-coaches = Napraw wszystkie autokary
palette-repair-trailers = Napraw wszystkie naczepy
palette-refuel-all = Zatankuj wszystkie zbiorniki
palette-save = Zapisz…
palette-buy-all-garages = Kup każdy garaż, wszystkie duże
palette-upgrade-owned-garages = Rozbuduj posiadane garaże do dużych
palette-discard = Odrzuć zmiany
palette-theme = Przełącz tryb jasny lub ciemny
report-problem = Zgłoś problem…
support = Wesprzyj rozwój
support-tip = Podoba ci się edytor? Zostaw napiwek na Buy Me a Coffee. Otwiera się w przeglądarce.
thanks-title = Podoba ci się edytor?
thanks-body = { $app } jest za darmo. Jeśli ci się przydał, możesz wesprzeć jego rozwój napiwkiem. To jedyny raz, kiedy o to pyta.
thanks-close = Nie, dziękuję
report-this = Zgłoś ten problem
report-description = Otwiera nowe zgłoszenie na GitHubie w przeglądarce, z już wpisaną wersją edytora. Nic nie zostanie wysłane, dopóki go nie opublikujesz.
crash-title = Ostatnim razem edytor nieoczekiwanie się zamknął
crash-body = Coś poszło nie tak i musiał się zatrzymać. Twoje zapisy nie zostały naruszone: nic nie jest zapisywane bez kopii zapasowej. Zgłoszenie otwiera zgłoszenie na GitHubie z opisem zdarzenia, do sprawdzenia i opublikowania.
crash-dismiss = Zamknij
palette-live-settings = Ustawienia Live
palette-save-as-text = Pokaż zapis jako tekst
palette-report = Zgłoś problem na GitHubie

## Backups

backups = Kopie zapasowe
backups-intro = Kopia zapasowa slotu powstaje przy każdym zapisaniu i jest przechowywana poza folderami gry. Przywracanie najpierw tworzy kopię tego, co jest tam teraz, więc też można je cofnąć.
backups-none = Brak kopii zapasowych
backups-none-body = Pierwsza powstanie, gdy po raz pierwszy zapiszesz ten slot.
backup-made-at = Utworzona { $time } (UTC)
backup-show = Pokaż w folderze
backup-restore = Przywróć
restore-title = Przywrócić zapis „{ $name }” z tej kopii zapasowej?
restore-body = { $changes ->
    [0] Najpierw powstanie kopia zapasowa tego, co jest teraz w slocie.
    [one] Najpierw powstanie kopia zapasowa tego, co jest teraz w slocie. Twoja niezapisana zmiana przepadnie.
    [few] Najpierw powstanie kopia zapasowa tego, co jest teraz w slocie. Twoje { $changes } niezapisane zmiany przepadną.
   *[many] Najpierw powstanie kopia zapasowa tego, co jest teraz w slocie. Twoich { $changes } niezapisanych zmian przepadnie.
}
restored-title = Przywrócono zapis „{ $name }”
restored-body = Slot jest znów otwarty w stanie z kopii zapasowej.
restore-failed = Nie udało się przywrócić zapisu „{ $name }”

## Overview

amount-hint = Spróbuj 2.5m, 10k, +1m lub -500k.
company-section = Twoja firma
profile-name = Nazwa profilu
company-name = Nazwa firmy
company-name-description = Nazwa twojej firmy i twojego profilu, dla całego profilu: każdego zapisu w nim. Są przechowywane w pliku profilu, którego kopia zapasowa powstaje przed zapisaniem.
money = Pieniądze
money-description = Saldo konta twojej firmy.
money-label = Saldo konta
experience = Doświadczenie kierowcy ciężarówki
experience-description = Twój poziom jako kierowcy ciężarówki.
experience-label = Punkty doświadczenia kierowcy ciężarówki
coach-experience = Doświadczenie kierowcy autokaru
coach-experience-description = Autokary to osobna kariera.
coach-experience-label = Punkty doświadczenia kierowcy autokaru
experience-unit = XP
experience-amount = { $amount } XP
skills = Zdolności kierowcy ciężarówki
level-number = Poziom { $level }
level-progress = { $percent }% do poziomu { $next }
level-progress-label = Postęp do następnego poziomu
level-step = { $count ->
    [one] 1 poziom
    [few] { $count } poziomy
   *[many] { $count } poziomów
}
coach-skills = Zdolności kierowcy autokaru
coach-skills-description = Każda zdolność kierowcy autokaru ma do 3 poziomów.
coach-services = Kursy autokarowe
coach-services-description = Twoja kariera kierowcy autokaru tak, jak pokazują ją statystyki gry. Gra wylicza je z zapisanych kursów, więc pasażerowie są rozdzielani między nie.
coach-service-count = Kursy
coach-passengers = Przewiezieni pasażerowie
coach-average-satisfaction = Średnie zadowolenie
coach-best-satisfaction = Najlepsze zadowolenie
coach-distance = Dystans autokarem
coach-stops = Odkryte przystanki
coach-stops-found = { $found } z { $count }
coach-perfect-satisfaction = Pełne zadowolenie
coach-perfect-satisfaction-tooltip = Pasażerowie każdego zapisanego kursu wysiadają w pełni zadowoleni, więc średnia i najlepszy wynik to 100 %.
coach-discover-stops = Odkryj wszystkie przystanki
coach-discover-stops-tooltip = Oznacza każdy przystanek na mapie jako odkryty, jakbyś był na każdym.
coach-skill-longer-duties = Dłuższe kursy
coach-skill-longer-duties-description = Więcej przystanków na kurs
coach-skill-demanding-timetables = Wymagające rozkłady jazdy
coach-skill-demanding-timetables-description = Surowsze rozkłady, za które jest więcej PD
coach-skill-premium-service = Obsługa premium
coach-skill-premium-service-description = Pasażerowie, którzy płacą więcej, ale mniej wybaczają
coach-skill-cushioned-journey = Komfortowa jazda
coach-skill-cushioned-journey-description = Płynna jazda daje więcej pieniędzy i PD
coach-skill-passenger-favourite = Ulubieniec pasażerów
coach-skill-passenger-favourite-description = Bezbłędna jazda podnosi zadowolenie
coach-skill-ecodriving = Ekologiczna jazda
coach-skill-ecodriving-description = Mniejsze zużycie paliwa
skills-description = Kliknij poziom, aby go ustawić. Kliknij ponownie najwyższy wypełniony poziom, aby go obniżyć.
skills-max = Maksymalizuj wszystkie zdolności
skill-level = Poziom { $level }
skill-level-of = { $skill }: poziom { $level } z { $max }
skill-long-distance = Długodystansowiec
skill-long-distance-description = Odblokowuje zlecenia na dłuższych trasach
skill-high-value-cargo = Ładunek o wysokiej wartości
skill-high-value-cargo-description = Cenne ładunki, za które płacą więcej
skill-fragile-cargo = Delikatny ładunek
skill-fragile-cargo-description = Ładunki, które łatwo uszkodzić
skill-just-in-time = Dostawa na czas
skill-just-in-time-description = Pilne zlecenia z krótkimi terminami
skill-ecodriving = Ekologiczna jazda
skill-ecodriving-description = Mniejsze zużycie paliwa
adr = { $game ->
    [ats] Niebezpieczny ładunek
   *[other] ADR
}
adr-description = Towary niebezpieczne, które może przewozić twój kierowca.
adr-all = Wszystkie klasy
adr-none = Brak
adr-some = { $count } z { $total } klas
adr-explosives = Materiały wybuchowe
adr-gases = Gazy
adr-flammable-liquids = Ciecze łatwopalne
adr-flammable-solids = Materiały stałe zapalne
adr-toxic = Materiały trujące
adr-corrosive = Substancje żrące
hq = Siedziba

## All data

all-data-intro = Każda jednostka w zapisie i każda wartość w niej. Wybierz rodzaj, potem jednostkę, a potem wartość do zmiany.
all-data-search = Szukaj w każdej wartości, polu i jednostce
all-data-search-count = { $count ->
    [0] Nic nie pasuje
    [one] 1 trafienie
    [few] { $amount } trafienia
   *[many] { $amount } trafień
}
all-data-search-more = Pierwsze trafienia: { $count }
all-data-results = Wyniki wyszukiwania
all-data-kinds = Rodzaje
all-data-units = Jednostki
all-data-values = Wartości
all-data-filter = Filtruj rodzaje
all-data-kind = Rodzaj
all-data-count = Jednostki
all-data-unit = Jednostka
all-data-field = Pole
all-data-value = Wartość
all-data-items = { $count ->
    [one] 1 element
    [few] { $count } elementy
   *[many] { $count } elementów
}
all-data-pick-value = Wybierz wartość
all-data-apply = Zastosuj
all-data-revert = Przywróć poprzednią
all-data-wrong-shape = Ta wartość przechowuje { $expected }; wpisz coś takiego (tekst zachowuje cudzysłowy).
all-data-view-values = Wartości
all-data-view-text = Tekst
all-data-text-intro = Plik tak, jak czyta go gra, ze zmianami, których jeszcze nie zapisano. Edytuj go i zastosuj albo przeszukaj go przez Ctrl+F.
all-data-text-game = Sam zapis
all-data-text-info = Podsumowanie widoczne na liście zapisów w grze: pieniądze, poziom, DLC
all-data-text-label = Jako tekst: { $file }
all-data-save-copy = Zapisz kopię…
all-data-save-copy-tooltip = Zapisuje plik jako tekst, do otwarcia w edytorze tekstu lub zachowania: { $file }. Sam zapis się nie zmienia.
all-data-copied = Zapisano kopię: { $file }
all-data-copy-failed = Nie udało się zapisać kopii: { $file }
all-data-import-not-a-save = To nie jest plik game.sii, info.sii ani profile.sii: { $file }
all-data-import-tooltip = Bierze zmiany z kopii plików game.sii, info.sii lub profile.sii tego zapisu (jako tekst lub tak, jak zapisuje je gra), do przejrzenia i zapisania.
all-data-import = Importuj…
all-data-text-problem-login = Loginu World of Trucks nie można tu zmienić.
all-data-text-problem-empty = { $line ->
    [0] Element listy nie ma wartości, może brakować wiersza: { $field }
   *[other] Wiersz { $line }: element listy nie ma wartości, może brakować wiersza: { $field }
}
all-data-text-problem-shape = { $line ->
    [0] Pole zawiera { $expected }; wpisz coś takiego (tekst zachowuje cudzysłowy): { $field }
   *[other] Wiersz { $line }: pole zawiera { $expected }; wpisz coś takiego (tekst zachowuje cudzysłowy): { $field }
}
all-data-text-problem-list = { $line ->
    [0] Pole nie może zmienić się z wartości w listę ani odwrotnie: { $field }
   *[other] Wiersz { $line }: pole nie może zmienić się z wartości w listę ani odwrotnie: { $field }
}
all-data-text-problem-fields = { $line ->
    [0] Pola jednostki nie zgadzają się z zapisem (nie można dodawać, usuwać, zmieniać nazw ani przenosić pól): { $unit }
   *[other] Wiersz { $line }: pola jednostki nie zgadzają się z zapisem (nie można dodawać, usuwać, zmieniać nazw ani przenosić pól): { $unit }
}
all-data-text-problem-units = { $line ->
    [0] Jednostki nie zgadzają się z tym zapisem. Nie można tu dodawać, usuwać ani przenosić jednostek, a kopia może pochodzić z innego zapisu albo sprzed ponownego zapisu gry.
   *[other] Wiersz { $line }: jednostki nie zgadzają się z tym zapisem. Nie można tu dodawać, usuwać ani przenosić jednostek, a kopia może pochodzić z innego zapisu albo sprzed ponownego zapisu gry.
}
all-data-text-problem-unreadable = { $line ->
    [0] Tekstu nie da się odczytać jako zapisu: może brakować nawiasu, dwukropka lub cudzysłowu.
   *[other] Wiersza { $line } nie da się odczytać jako części zapisu: może brakować nawiasu, dwukropka lub cudzysłowu.
}
all-data-text-overridden = { $count ->
    [one] Jedną wpisaną wartość ustawia też inna zmiana (np. Wszystko na maks.), która wygrywa. Cofnij tę zmianę, aby zachować swoją.
    [few] { $count } wpisane wartości ustawiają też inne zmiany (np. Wszystko na maks.), które wygrywają. Cofnij te zmiany, aby zachować swoje.
    [many] { $count } wpisanych wartości ustawiają też inne zmiany (np. Wszystko na maks.), które wygrywają. Cofnij te zmiany, aby zachować swoje.
   *[other] { $count } wpisanej wartości ustawiają też inne zmiany (np. Wszystko na maks.), które wygrywają. Cofnij te zmiany, aby zachować swoje.
}
all-data-text-applied = { $count ->
    [one] Jedna zmiana z tekstu, na liście zmian do zapisania.
    [few] { $count } zmiany z tekstu, na liście zmian do zapisania.
    [many] { $count } zmian z tekstu, na liście zmian do zapisania.
   *[other] { $count } zmiany z tekstu, na liście zmian do zapisania.
}
all-data-text-same = Brak różnic względem zapisu.
all-data-text-busy = Najpierw zastosuj lub odrzuć edycję.
all-data-text-apply-tooltip = Zamienia to, co zmieniono, na zmiany do zapisania, sprawdzone jak edycje w Wartościach. Nic nie jest zapisywane, dopóki nie zapiszesz.
all-data-text-discard = Odrzuć edycję
all-data-text-edited = Jeszcze nie zastosowano
all-data-text-profile = Profil: nazwa firmy i profilu, twarz, mody. Dla każdego zapisu w nim
all-data-text-intro-profile = Wspólny dla wszystkich zapisów w profilu, pokazany bez loginu World of Trucks. Edytuj go i zastosuj albo przeszukaj go przez Ctrl+F.
shape-bool = true lub false
shape-number = liczbę
shape-text = tekst w cudzysłowie
shape-id = identyfikator lub nazwę
shape-vector = liczby w nawiasach
shape-value = wartość

## Map

map-summary = Odwiedzone miasta: { $visited } z { $count }
map-visit-all = Odwiedź każde miasto
map-visit-all-tooltip = Oznacz każde miasto jako odwiedzone, jakbyś przejechał przez każde z nich.
map-visits = { $count ->
    [0] Nieodwiedzone
    [one] Raz
    [few] { $count } razy
   *[many] { $count } razy
}
column-visits = Odwiedzone
map-table = Miasta
map-dealers = Dealerzy ciężarówek
map-recruitments = Agencje pracy
map-dealers-summary = { $unlocked } z { $count ->
    [one] 1 dealera ciężarówek
    [few] { $count } dealerów ciężarówek
   *[many] { $count } dealerów ciężarówek
}
map-recruitments-summary = { $unlocked } z { $count ->
    [one] 1 agencji pracy
    [few] { $count } agencji pracy
   *[many] { $count } agencji pracy
}
map-unlocked-count = Odblokowane: { $count }
map-unlocked-of = Odblokowane: { $unlocked } z { $count }
map-unlock-dealers = Odblokuj każdego dealera
buy-online = Zakup ciężarówek online
buy-online-locked = Zablokowany
buy-online-unlocked = Odblokowany
map-unlock-dealers-tooltip = Odblokuj dealera ciężarówek w każdym mieście, które go ma, jakbyś przejechał obok każdego.
map-unlock-recruitments = Odblokuj każdą agencję
map-unlock-recruitments-tooltip = Odblokuj agencję pracy w każdym mieście, które ją ma, jakbyś przejechał obok każdej.
map-needs-game = Odblokowanie dealerów i agencji wymaga gry zainstalowanej na tym komputerze: jej dane mówią, które miasta je mają.
map-agencies-reading = To, które miasta mają agencję pracy, jest odczytywane z mapy gry, chwilę po reszcie jej danych.
column-dealer = Dealer ciężarówek
column-recruitment = Agencja pracy
map-place-unlocked = Odblokowane
map-place-locked = Jeszcze nieodkryte
city-place-missing = Brak w tym mieście
city-place-unknown = Nieznane
city-visit = Oznacz jako odwiedzone
city-visit-tooltip = Oznacz miasto jako odwiedzone, jakbyś przez nie przejechał.
city-unlock = Odblokuj
city-unlock-tooltip = Odblokuj, jakbyś przejechał obok.
city-unvisit = Oznacz jako nieodwiedzone
city-unvisit-tooltip = Oznacz miasto jako nigdy nieodwiedzone, jak w nowym profilu. Gra policzy je ponownie, gdy następnym razem przez nie przejedziesz.
city-lock = Zablokuj
city-lock-tooltip = Zablokuj ponownie, jakbyś nigdy obok nie przejechał.
city-open-garage = Otwórz
city-show-on-map = Pokaż na mapie

## Garages

garages = Garaże
garages-before = Tak jak były
garages-after = { $bought ->
    [0] { $upgraded ->
        [one] 1 rozbudowany do dużego
        [few] { $upgraded } rozbudowane do dużych
       *[many] { $upgraded } rozbudowanych do dużych
    }
   *[other] { $upgraded ->
        [0] Kupione: { $bought }, wszystkie duże
       *[other] Kupione: { $bought }, rozbudowane: { $upgraded }, wszystkie duże
    }
}
garages-summary = { $count ->
    [one] 1 miasto
    [few] { $count } miasta
   *[many] { $count } miast
} · posiadane: { $owned } · duże: { $large }
garages-upgrade-owned = Rozbuduj posiadane
garages-upgrade-owned-tooltip = Rozbuduj każdy posiadany garaż do dużego: 5 ciężarówek i 5 kierowców.
garages-buy-all = Kup wszystkie
garages-buy-all-tooltip = Kup garaż w każdym mieście, wszystkie duże.
garage-not-owned = Nieposiadany
garage-large = Duży
garage-slots = { $count ->
    [one] 1 miejsce
    [few] { $count } miejsca
   *[many] { $count } miejsc
}
garage-filled = { $filled } z { $slots }
column-city = Miasto
column-garage-size = Garaż
column-trucks = Ciężarówki
column-drivers = Kierowcy
garages-table = Garaże

## Drivers

drivers-summary = { $count ->
    [0] Nie zatrudniono jeszcze kierowców
    [one] 1 kierowca
    [few] { $count } kierowców
   *[many] { $count } kierowców
} · { $maxed ->
    [0] żaden w pełni wyszkolony
   *[other] w pełni wyszkoleni: { $maxed }
}
drivers-max-all = Maksymalizuj wszystkich kierowców
drivers-max-all-tooltip = { $game ->
    [ats] Każda zdolność na najwyższym poziomie i wszystkie klasy zagrożenia, dla każdego zatrudnionego kierowcy.
   *[other] Każda zdolność na najwyższym poziomie i wszystkie klasy ADR, dla każdego zatrudnionego kierowcy.
}
drivers-maxed = { $count ->
    [one] Zmaksymalizowano 1 kierowcę
    [few] Zmaksymalizowano { $count } kierowców
   *[many] Zmaksymalizowano { $count } kierowców
}
column-hometown = Miasto rodzinne
column-location = Teraz w
column-experience = Doświadczenie
column-skills = Zdolności
column-adr = { $game ->
    [ats] Niebezpieczny ładunek
   *[other] ADR
}
drivers-table = Kierowcy
skills-short = { $long } · { $value } · { $fragile } · { $urgent } · { $eco }
adr-count = { $count } z { $total }

## Fleet

fleet-trucks = { $count ->
    [one] 1 ciężarówka
    [few] { $amount } ciężarówki
   *[many] { $amount } ciężarówek
}
fleet-worn = { $count ->
    [0] wszystkie w dobrym stanie
    [one] 1 wymaga naprawy
    [few] { $amount } wymagają naprawy
   *[many] { $amount } wymaga naprawy
}
fleet-coaches = { $count ->
    [one] 1 autokar
    [few] { $amount } autokary
   *[many] { $amount } autokarów
}
fleet-tab-trucks = Ciężarówki · { $count }
fleet-tab-coaches = Autokary · { $count }
fleet-summary = { $vehicles } · { $worn }
fleet-none = Nie masz jeszcze własnych ciężarówek
fleet-none-body = Dodaj ją tutaj albo kup u dealera w grze.
fleet-none-trailers = Nie masz jeszcze własnych naczep
fleet-none-trailers-body = Dodaj ją tutaj albo kup u dealera naczep w grze.
repair-all = Napraw wszystkie
repairs = Naprawy
repairs-before = Zużyte
repairs-after = { $count ->
    [one] Naprawiono 1 pojazd
    [few] Naprawiono { $count } pojazdy
   *[many] Naprawiono { $count } pojazdów
}
column-truck = Model
column-plate = Rejestracja
column-garage = Garaż
column-odometer = Przebieg
column-wear = Zużycie
repair = Napraw
refuel-all = Zatankuj wszystkie
refuel-all-tooltip = Zatankuj do pełna każdą ciężarówkę lub autokar z tej listy.
column-fuel = Paliwo
vehicle-in-use = W trasie
vehicle-parked = Zaparkowany: { $city }
fuel = Paliwo
fuel-before = Tak jak było
fuel-after = { $count ->
    [one] Zatankowano 1 zbiornik
    [few] Zatankowano { $count } zbiorniki
   *[many] Zatankowano { $count } zbiorników
}
fleet-trailers = { $count ->
    [one] 1 naczepa
    [few] { $amount } naczepy
   *[many] { $amount } naczep
}
fleet-tab-trailers = Naczepy · { $count }
no-garage = Bez garażu
percent = { $amount }%
amount-with-unit = { $amount } { $unit }
unit-km = km
unit-mi = mil
unit-kg = kg
unit-lb = lb
unit-t = t
trucks-table = Pojazdy
unknown-truck = Nieznany model

# Moving trucks and drivers; the current job
move-garage-full = { $city } · pełny
move-what-truck = { $model } · { $plate }
move-what-driver = Kierowca · { $city }
driver-truck = Ciężarówka
driver-truck-none = Brak ciężarówki
driver-truck-open = Otwórz ciężarówkę
garage-driver-open = Otwórz kierowcę
move-hint = Wybierz inny garaż, aby go tam przenieść.
move-with-driver = Jej kierowca przenosi się razem z nią.
move-with-truck = Jego ciężarówka przenosi się razem z nim.
move-no-room = Żaden inny garaż nie ma wolnego miejsca. Kup lub rozbuduj jakiś w zakładce Garaże.
move-is-players = Tą jeździsz ty: jedzie tam, gdzie ją zabierzesz.
current-job = Bieżące zlecenie
current-job-summary = { $cargo } · cel: { $city }
current-job-no-deadline = Bez terminu
current-job-cancelled = Anulowane
current-job-deadline = Termin
current-job-late = Spóźnione
current-job-remove-deadline = Usuń termin
current-job-cancel = Anuluj zlecenie
current-job-redirect = Zmień cel…
current-job-redirect-tip = Wyślij do innej firmy albo z powrotem tam, gdzie zlecenie się zaczęło.
current-job-redirect-unavailable = Takie zlecenia można zmienić tylko w grze.
current-job-destination = Cel
job-destination-title = Zmień cel
job-destination-description = Wybierz firmę, do której dostarczysz ładunek. Ładunek, naczepa i zapłata się nie zmienią. Wybierz miejsce początkowe, aby ukończyć zlecenie bez wyjeżdżania z placu.
job-destination-start = Miejsce początkowe: { $company }, { $city }
current-job-cancelled-note = Anulowane przy zapisaniu, bez opłaty za anulowanie. Cofnij przywraca je.
current-job-freight-market = Z rynku przesyłek, twoją ciężarówką z naczepą firmy. Anulowanie tutaj nic nie kosztuje.
current-job-external = Zlecenie zewnętrzne, twoją ciężarówką z naczepą firmy. Anulowanie tutaj nic nie kosztuje.
current-job-quick-job = Szybkie zlecenie ciężarówką firmy. Edytor nie umie jeszcze go anulować: anuluj je w grze.
current-job-own-trailer = Zlecenie z rynku ładunków z twoją własną naczepą. Edytor nie umie jeszcze go anulować: anuluj je w grze.
current-job-special = Transport specjalny. Edytor nie może go anulować: anuluj go w grze.

# Removing from the company; roads
remove-truck = Usuń ciężarówkę
remove-trailer = Usuń naczepę
remove-driver = Usuń kierowcę
remove-garage = Usuń garaż
remove-tooltip = Usuwa to z twojej firmy przy zapisaniu. W przeciwieństwie do sprzedaży w grze nie dostajesz za to pieniędzy. Cofnij przywraca je.
remove-why-yours = Tą jeździsz ty: zostaje.
remove-why-your-trailer = Ciągniesz tę naczepę: zostaje.
remove-why-has-driver = Tą ciężarówką jeździ kierowca. Najpierw usuń lub przenieś kierowcę.
remove-why-in-use = Ta naczepa jest używana w bieżącym zleceniu.
remove-why-headquarters = To twoja siedziba firmy. Najpierw ustaw inny garaż jako siedzibę firmy.
remove-why-not-empty = Najpierw przenieś lub usuń jego ciężarówki, kierowców i naczepy.
remove-why-unknown = Listy w tym zapisie mają kształt, którego edytor nie zna (nowsza wersja gry?), więc nie będzie zgadywać.
removal-before = W twojej firmie
removal-after = Usunięte
copy-to-garage = Kopiuj do garażu
copy-tooltip = Dodaje kopię do twojej firmy przy zapisie, w wybranym garażu: te same części, lakier i zużycie, z własną tablicą. Cofnij odwraca zmianę.
copy-no-room = Żaden z twoich garaży nie ma miejsca na kolejny: kup lub rozbuduj garaż w zakładce Garaże albo zwolnij miejsce.
copy-change = Nowa kopia
copy-change-before = Brak
buy-truck = Dodaj ciężarówkę…
buy-truck-title = Dodaj ciężarówkę
buy-truck-description = Dodaje nową ciężarówkę do twojej firmy przy zapisie, tak jak dealerzy w grze sprzedają ją gotową, w garażu z wolnym miejscem. Nic nie jest płacone: twoje pieniądze pozostają bez zmian. Cofnij odwraca zmianę.
buy-truck-model = Ciężarówka
buy-truck-option = { $chassis } · { $engine } · { $price }
buy-button = Dodaj
buy-truck-added = Ciężarówka dodana: dołączy do twojej firmy przy zapisie.
buy-truck-choose = Wybierz ciężarówkę i garaż.
buy-reading = Odczytywanie dealerów gry…
buy-needs-game = Ciężarówki i naczepy pochodzą od dealerów gry, co wymaga gry zainstalowanej na tym komputerze (zobacz Ustawienia gry).
buy-truck-no-room = Żaden z twoich garaży nie ma wolnego miejsca na ciężarówkę: kup lub rozbuduj garaż w zakładce Garaże albo zwolnij miejsce.
buy-change = Nowa ciężarówka
buy-change-many = { $count }, miejsce: { $place }
buy-trailer = Dodaj naczepę…
buy-trailer-title = Dodaj naczepę
buy-trailer-description = Dodaje nową naczepę do twojej firmy przy zapisie, tak jak dealer w grze sprzedaje ją gotową, w garażu z miejscem na nią. Nic nie jest płacone: twoje pieniądze pozostają bez zmian. Cofnij odwraca zmianę.
buy-trailer-model = Naczepa
buy-trailer-option = { $chassis } · { $price }
buy-trailer-option-train = { $chassis } · { $count ->
    [few] zestaw { $count } naczep
    [many] zestaw { $count } naczep
   *[other] zestaw { $count } naczep
} · { $price }
buy-trailer-added = Naczepa dodana: dołączy do twojej firmy przy zapisie.
buy-trailer-choose = Wybierz naczepę i garaż.
buy-trailer-no-room = Żaden z twoich garaży nie ma miejsca na kolejną naczepę (garaż mieści ich tyle, ile ma miejsc na ciężarówki): kup lub rozbuduj garaż w zakładce Garaże.
buy-trailer-change = Nowa naczepa
buy-coach = Dodaj autokar…
buy-coach-title = Dodaj autokar
buy-coach-description = Dodaje nowy autokar do twoich autokarów przy zapisie, tak jak dealer autokarów w grze sprzedaje go gotowego. Nic nie jest płacone: twoje pieniądze pozostają bez zmian. Cofnij odwraca zmianę.
buy-coach-model = Autokar
buy-coach-added = Autokar dodany: dołączy do twoich autokarów przy zapisie.
buy-coach-choose = Wybierz autokar.
buy-coach-change = Nowy autokar
hire-driver = Dodaj kierowcę…
hire-driver-title = Dodaj kierowcę
hire-driver-description = Dodaje do twojej firmy przy zapisie jednego z kierowców, których ten zapis ma jeszcze do zatrudnienia, w garażu z wolnym miejscem dla kierowcy. Nic nie jest płacone: twoje pieniądze pozostają bez zmian. Cofnij odwraca zmianę.
hire-driver-option = { $levels ->
    [0] Brak poziomów umiejętności
    [one] 1 poziom umiejętności
    [few] { $levels } poziomy umiejętności
    [many] { $levels } poziomów umiejętności
   *[other] { $levels } poziomu umiejętności
} · { $experience } XP
hire-driver-skill = { $skill } { $level }
hire-driver-hazard = { $game ->
    [ats] Ładunki niebezpieczne: { $classes }
   *[other] ADR: { $classes }
}
hire-driver-no-skills = Jeszcze bez umiejętności
hire-driver-added = Kierowca dodany: dołączy do twojej firmy przy zapisie.
hire-driver-choose = Wybierz garaż i kierowcę.
hire-driver-no-room = Żaden z twoich garaży nie ma wolnego miejsca dla kierowcy: kup lub rozbuduj garaż w zakładce Garaże albo zwolnij miejsce.
hire-driver-none-left = Nie ma już kierowców do dodania: wszyscy kierowcy, których ten zapis ma do zatrudnienia, są już w twojej firmie.
hire-driver-garage-full = Ten garaż nie ma wolnego miejsca dla kierowcy.
hire-driver-quick = Dodaj kierowcę
hire-driver-quick-tooltip = Dodaje do tego garażu przy zapisie najlepiej wyszkolonego kierowcę, który jest jeszcze do zatrudnienia. Nic nie jest płacone. Cofnij odwraca zmianę. Aby samodzielnie wybrać kierowcę, użyj Dodaj kierowcę… w zakładce Kierowcy.
truck-driver = Kierowca
truck-driver-none = Brak kierowcy
truck-driver-you = Ty
hire-driver-for-truck-tooltip = Przy zapisie tą ciężarówką zacznie jeździć najlepiej wyszkolony kierowca, który jest jeszcze do zatrudnienia. Nic nie jest płacone. Cofnij odwraca zmianę.
hire-fill = Zapełnij garaże
hire-fill-tooltip = Dodaje przy zapisie kierowcę na każde wolne miejsce dla kierowcy, najlepszych do ciężarówek bez kierowcy (do dodania: { $count }). Nic nie jest płacone. Cofnij odwraca zmianę.
hire-fill-done = { $count ->
    [one] Dodano 1 kierowcę: dołączy do twojej firmy przy zapisie.
    [few] Dodano { $count } kierowców: dołączą do twojej firmy przy zapisie.
    [many] Dodano { $count } kierowców: dołączą do twojej firmy przy zapisie.
   *[other] Dodano { $count } kierowcy: dołączą do twojej firmy przy zapisie.
}
hire-fill-ran-out = Część miejsc pozostaje wolna: ten zapis nie ma więcej kierowców do zatrudnienia.
hire-fill-these = Zapełnij kierowcami
hire-fill-these-tooltip = Dodaje tutaj przy zapisie kierowcę na każde wolne miejsce dla kierowcy, najlepszych do ciężarówek bez kierowcy. Nic nie jest płacone. Cofnij odwraca zmianę.
hire-fill-these-no-room = Nie ma tu wolnego miejsca dla kierowcy do zapełnienia.
buy-fill = Zapełnij ciężarówkami…
buy-fill-title = Zapełnij ciężarówkami
buy-fill-description = Dodaje tutaj przy zapisie wybraną ciężarówkę na każde wolne miejsce na ciężarówkę, tak jak dealerzy w grze sprzedają ją gotową, każdą z własną tablicą. Nic nie jest płacone: twoje pieniądze pozostają bez zmian. Cofnij odwraca zmianę.
buy-fill-count = { $trucks ->
    [one] 1 ciężarówka
    [few] { $trucks } ciężarówki
    [many] { $trucks } ciężarówek
   *[other] { $trucks } ciężarówki
}, garaże: { $garages }
buy-fill-added = { $count ->
    [one] Dodano 1 ciężarówkę: dołączy do twojej firmy przy zapisie.
    [few] Dodano { $count } ciężarówki: dołączą do twojej firmy przy zapisie.
    [many] Dodano { $count } ciężarówek: dołączą do twojej firmy przy zapisie.
   *[other] Dodano { $count } ciężarówki: dołączą do twojej firmy przy zapisie.
}
buy-fill-no-room = Nie ma tu wolnego miejsca na ciężarówkę do zapełnienia.
buy-fill-choose = Wybierz ciężarówkę.
hire-change = Nowi kierowcy
hire-change-after = { $count ->
    [one] 1 kierowca
    [few] { $count } kierowców
    [many] { $count } kierowców
   *[other] { $count } kierowcy
}
coach-change-after = Twoje autokary
fleet-none-coaches = Nie masz jeszcze własnych autokarów
fleet-none-coaches-body = Dodaj go tutaj albo kup u dealera autokarów w grze.
copy-coach = Kopiuj autokar
copy-coach-tooltip = Dodaje kopię do twoich autokarów przy zapisie: te same części, lakier i zużycie, z własną tablicą. Cofnij odwraca zmianę.
change-career = Kariera
change-you = Ty
change-cities = Miasta
change-wear = Zużycie: { $part }
change-on = Jest
changes-none = Nic nie różni się od zapisu na dysku.
roads-what = Odwiedzone drogi
roads-count = { $count ->
    [one] Jeden odcinek drogi
    [few] { $amount } odcinki dróg
   *[many] { $amount } odcinków dróg
}
roads-none = Brak
map-forget-roads = Zapomnij odwiedzone drogi
map-forget-roads-tooltip = Odkryte drogi na mapie zaczynają się od nowa, jak na nowym profilu. Odwiedzone miasta pozostają odwiedzone.
map-discover-roads = Odkryj wszystkie drogi
map-discover-roads-tooltip = Oznacza każdą drogę i skrzyżowanie na mapie jako przejechane, także w twoich DLC z mapami, na podstawie mapy z gry. Miasta, w których nie byłeś, pozostają nieodwiedzone.
map-discover-roads-needs-game = Wymaga gry zainstalowanej na tym komputerze: jej mapa mówi, gdzie są drogi.
map-discover-roads-confirm-title = Odkryć wszystkie drogi?
map-discover-roads-confirm-body = Każda droga i skrzyżowanie na mapie, także w twoich DLC z mapami, zostaną oznaczone jako przejechane. Gra może zaliczyć te drogi do swoich osiągnięć{ $game ->
    [ats] {""}
   *[other] , np. Pathfinder (40 000 km odkrytych dróg)
}, ale nie wiadomo, czy i kiedy to zrobi. Cofnij odwraca zmianę do czasu zapisu, a zapis jest najpierw kopiowany.
map-view-driven = Przejechane
map-view-not-driven = Jeszcze nie przejechane
map-view-undrivable = Drogi niedostępne do jazdy
map-view-hide-undrivable = Ukryj drogi niedostępne do jazdy
map-view-truck = Twoja ciężarówka
map-view-as-dots = Drogi jako kropki
map-view-garages = Twoje garaże
map-view-names = Nazwy miast
map-view-hide = Kliknij, aby ukryć
map-view-show = Kliknij, aby pokazać
map-view-drawing = Rysowanie mapy…
map-view-needs-game = Wymaga gry zainstalowanej na tym komputerze: mapa pochodzi z jej plików.
map-view-hint = Przewiń, aby powiększyć, przeciągnij, aby przesunąć, kliknij, aby otworzyć
map-view-zoom-in = Powiększ
map-view-zoom-out = Pomniejsz
map-view-fit = Cała mapa
map-view-find = Znajdź miasto…

# Truck and trailer details
plate-colours = Kolory tablicy
plate-colours-pick = Wybierz…
plate-world-of-trucks = Twoja ciężarówka zawsze ma tablicę z World of Trucks: gra zakłada ją na ciężarówkę, która jest twoja, przy każdym wczytaniu zapisu. Zmień ją na World of Trucks: My page → Profile customization (Game default oddaje tablicę z powrotem grze).
plate-plain = Tablica z gry
plate-black-on-yellow = Czarne na żółtym
plate-black-on-white = Czarne na białym
plate-white-on-black = Białe na czarnym
plate-white-on-blue = Białe na niebieskim
plate-white-on-red = Białe na czerwonym
plate-white-on-green = Białe na zielonym
plate-gold-on-black = Złote na czarnym
plate-custom = Inne kolory
truck-engine = Silnik
truck-transmission = Skrzynia biegów
truck-part-pick = Wybierz…
truck-part-loading = Czytanie danych gry…
preview-needs-game = Widok 3D wymaga gry zainstalowanej na tym komputerze.
preview-unknown = Tego pojazdu nie można pokazać w 3D. Pochodzi z moda lub z DLC, którego nie masz zainstalowanego.
preview-label = Widok 3D. Strzałki obracają, + i − przybliżają i oddalają.
preview-hint = Przeciągnij, aby obrócić. Kliknij, a potem przewijaj, aby przybliżyć.
preview-hint-large = Przeciągnij, aby obrócić, przewijaj, aby przybliżyć
preview-title = Widok 3D
preview-large = Większy widok
preview-missing = { $count ->
    [one] Jedna część nie jest pokazana: pochodzi z moda lub niezainstalowanego DLC.
    [few] { $count } części nie są pokazane: pochodzą z moda lub niezainstalowanego DLC.
    [many] { $count } części nie jest pokazanych: pochodzą z moda lub niezainstalowanego DLC.
   *[other] { $count } części nie jest pokazanych: pochodzą z moda lub niezainstalowanego DLC.
}
parts-title = Części
parts-title-of = Części: { $name }
parts-area = Miejsce
parts-none = Brak
parts-other-dlcs = Więcej części jest w DLC, których ten zapis nie ma: { $dlcs }
parts-change = Zmień części…
parts-change-tip = Zmień zderzaki, światła, koła i inne części.
parts-needs-game = Wymaga gry zainstalowanej na tym komputerze.
parts-area-bumpers = Zderzaki i orurowanie
parts-area-front = Przód i grill
parts-area-lights = Światła
parts-area-roof = Dach
parts-area-mirrors = Lusterka
parts-area-cab = Drzwi i boki kabiny
parts-area-fenders = Błotniki i chlapacze
parts-area-sides = Osłony boczne i zbiorniki
parts-area-exhausts = Wydechy
parts-area-rear = Tył
parts-area-front-wheels = Koła przednie
parts-area-rear-wheels = Koła tylne
parts-area-interior = Wnętrze kabiny
parts-area-decorations = Dekoracje
parts-area-other = Inne
parts-slot-front-bumper = Zderzak przedni
parts-slot-rear-bumper = Zderzak tylny
parts-slot-bumper-bar = Orurowanie zderzaka
parts-slot-front-bar = Orurowanie przednie
parts-slot-bull-bar = Orurowanie ochronne
parts-slot-air-dam = Spojler zderzaka
parts-slot-headlight-guards = Osłony reflektorów
parts-slot-side-sensor = Czujnik boczny
parts-slot-grille = Atrapa chłodnicy
parts-slot-lower-grille = Dolna atrapa chłodnicy
parts-slot-grille-insert = Wkładka atrapy chłodnicy
parts-slot-lower-grille-insert = Dolna wkładka atrapy chłodnicy
parts-slot-grille-trim = Listwa atrapy chłodnicy
parts-slot-lower-grille-trim = Dolna listwa atrapy chłodnicy
parts-slot-windscreen-bar = Orurowanie pod szybą przednią
parts-slot-windscreen-trim = Listwa szyby przedniej
parts-slot-front-logo = Logo z przodu
parts-slot-lower-front-logo = Dolne logo z przodu
parts-slot-front-badge = Emblemat z przodu
parts-slot-front-banner = Baner z przodu
parts-slot-front-trim = Listwa przednia
parts-slot-front-equipment = Wyposażenie z przodu
parts-slot-hood = Maska
parts-slot-hood-ornament = Figurka na masce
parts-slot-stone-guard = Osłona przed kamieniami
parts-slot-bug-deflector = Osłona przed owadami
parts-slot-fender-guards = Osłony błotników
parts-slot-headlights = Reflektory
parts-slot-bumper-lights = Światła w zderzaku
parts-slot-grille-lights = Światła przy atrapie chłodnicy
parts-slot-upper-lights = Górne światła przednie
parts-slot-turn-signals = Kierunkowskazy
parts-slot-rear-lights = Światła tylne
parts-slot-beacon = Kogut ostrzegawczy
parts-slot-chassis-beacon = Kogut ostrzegawczy na podwoziu
parts-slot-roof-marker-lights = Światła obrysowe na dachu
parts-slot-side-marker-lights = Boczne światła obrysowe
parts-slot-side-reflectors = Odblaski boczne
parts-slot-sun-visor = Osłona przeciwsłoneczna
parts-slot-roof-bar = Orurowanie dachowe
parts-slot-roof-fairing = Owiewka dachowa
parts-slot-roof-deflector = Spojler dachowy
parts-slot-roof-window = Okno dachowe
parts-slot-left-horn = Lewy klakson
parts-slot-right-horn = Prawy klakson
parts-slot-horns = Klaksony
parts-slot-side-mirrors = Lusterka boczne
parts-slot-front-mirror = Lusterko przednie
parts-slot-kerb-mirror = Lusterko krawężnikowe
parts-slot-left-front-mirror = Lewe lusterko przednie
parts-slot-right-front-mirror = Prawe lusterko przednie
parts-slot-mirror-guards = Osłony lusterek
parts-slot-inside-mirror = Lusterko wewnętrzne
parts-slot-door-handles = Klamki
parts-slot-steps = Stopnie
parts-slot-cab-steps = Stopnie kabiny
parts-slot-doors = Drzwi
parts-slot-side-panels = Panele boczne
parts-slot-side-badge = Emblemat z boku
parts-slot-side-logo = Logo z boku
parts-slot-power-badge = Emblemat mocy
parts-slot-side-deflectors = Owiewki boczne
parts-slot-corner-deflectors = Owiewki narożne
parts-slot-side-trim = Listwy boczne
parts-slot-decals = Naklejki
parts-slot-warning-sticker = Naklejka ostrzegawcza
parts-slot-handrails = Poręcze
parts-slot-windscreen = Szyba przednia
parts-slot-air-filters = Filtry powietrza
parts-slot-air-intake = Wlot powietrza
parts-slot-air-filter-cover = Osłona filtra powietrza
parts-slot-front-fenders-cab = Błotniki przednie, kabina
parts-slot-front-fenders-chassis = Błotniki przednie, podwozie
parts-slot-rear-fenders = Błotniki tylne
parts-slot-rear-fender-tops = Błotniki tylne, góra
parts-slot-front-mudflaps = Chlapacze przednie
parts-slot-rear-mudflaps = Chlapacze tylne
parts-slot-mudflaps = Chlapacze
parts-slot-mudguards = Osłony przeciwbłotne
parts-slot-side-skirts = Osłony boczne
parts-slot-side-skirt-bars = Orurowanie osłon bocznych
parts-slot-side-skirt-holders = Uchwyty osłon bocznych
parts-slot-fuel-tank = Zbiornik paliwa
parts-slot-air-tank = Zbiornik powietrza
parts-slot-exhaust = Wydech
parts-slot-left-exhaust = Lewy wydech
parts-slot-middle-exhaust = Środkowy wydech
parts-slot-right-exhaust = Prawy wydech
parts-slot-chassis-cover = Osłona podwozia
parts-slot-trailer-cables = Przewody naczepy
parts-slot-headache-rack = Osłona tyłu kabiny
parts-slot-back-of-cab = Tył kabiny
parts-slot-rear-window = Tylne okno
parts-slot-rear-panel = Panel tylny
parts-slot-rear-badge = Emblemat z tyłu
parts-slot-rear-logo = Logo z tyłu
parts-slot-destination-sign = Tablica kierunkowa
parts-slot-tyres = Opony
parts-slot-rims = Felgi
parts-slot-hubs = Piasty
parts-slot-wheel-nuts = Nakrętki kół
parts-slot-wheel-covers = Kołpaki
parts-slot-steering-wheel = Kierownica
parts-slot-driver-seat = Fotel kierowcy
parts-slot-passenger-seat = Fotel pasażera
parts-slot-passenger-seats = Fotele pasażerów
parts-slot-carpet = Wykładzina
parts-slot-curtains = Zasłony
parts-slot-windscreen-curtain = Zasłonka szyby przedniej
parts-slot-door-trim = Wykończenie drzwi
parts-slot-window-trim = Wykończenie okien
parts-slot-interior-trim = Wykończenie wnętrza
parts-slot-display = Wyświetlacz
parts-slot-lit-sign = Podświetlany znak
parts-slot-interior-lights = Oświetlenie wnętrza
parts-slot-dashboard-space = Miejsce na rzeczy na desce rozdzielczej
parts-slot-cup-holders = Uchwyty na kubki
parts-slot-windscreen-space = Miejsce na rzeczy na szybie przedniej
parts-slot-phone = Telefon lub nawigacja
parts-slot-cabinet = Szafka
parts-slot-in-cup-holder = W uchwycie na kubek
parts-slot-pillow = Poduszka
parts-slot-windscreen-sign = Znak na szybie przedniej
parts-slot-on-air-vent = Na nawiewie
parts-slot-on-bed = Na łóżku
parts-slot-large-item = Większy przedmiot
parts-slot-small-item = Mały przedmiot
parts-slot-on-seat = Na fotelu
parts-slot-on-dashboard = Na desce rozdzielczej
parts-slot-hanging = Wisząca ozdoba
parts-slot-left-flag = Lewa flaga
parts-slot-right-flag = Prawa flaga
parts-slot-front-left-flag = Flaga z przodu po lewej
parts-slot-front-right-flag = Flaga z przodu po prawej
parts-slot-other = Inna część
outfit-change = Części i lakier
outfit-before = Własne
outfit-after = Skopiowane
outfit-copy = Kopiuj części i lakier
outfit-copy-tooltip = Potem wklej je do innego pojazdu tego samego modelu, w tym lub innym zapisie.
outfit-wear = Wklej części i lakier
outfit-paste = Wklej
outfit-wear-tooltip = Zastępuje części i lakier skopiowanymi.
outfit-why-none = Najpierw skopiuj części i lakier innego pojazdu tego samego modelu.
outfit-why-model = Skopiowane części i lakier są z innego modelu.
outfit-why-format = Skopiowane części i lakier są z zapisu z innej wersji gry.
outfit-why-dlc = Skopiowane części lub lakier wymagają DLC, którego ten zapis nie ma.
outfit-copied = Skopiowano części i lakier
paint = Lakier
paint-job = Malowanie
paint-job-pick = Wybierz malowanie
paint-base = Kolor bazowy
paint-colour-1 = Pierwszy kolor
paint-colour-2 = Drugi kolor
paint-colour-3 = Trzeci kolor
paint-locked = Kolory tego malowania ustala gra.
saved-colours = Zapisane kolory
saved-colours-count = { $count ->
    [0] Brak
    [one] 1 kolor
    [few] { $count } kolory
    [many] { $count } kolorów
   *[other] { $count } koloru
}
saved-colours-open = Zapisane kolory…
saved-colours-description = Kolory zapisane na ekranie lakierowania w grze, dla całej firmy: 8, każdy do czterech kolorów (gra zapisuje kolory malowania razem; pojedynczy kolor używa pierwszego). Pojawiają się jako szybki wybór w lakierze każdego pojazdu.
saved-colours-slot = Zapisany kolor { $slot }
saved-colours-colour = Zapisany kolor { $slot }, kolor { $colour }
saved-colours-copy = Kopiuj jako tekst
saved-colours-copy-tooltip = Kopiuje kolory jako tekst do udostępnienia: #RRGGBB dla każdego zapisanego koloru, kolory zestawu połączone znakiem /.
saved-colours-copied = Skopiowano kolory
saved-colours-paste = Wklej tekst
saved-colours-paste-tooltip = Pobiera ze schowka kolory udostępnione jako tekst (#RRGGBB, zestaw połączony znakiem /, - dla pustego), od pierwszego zapisanego koloru.
saved-colours-not-colours = Schowek nie zawiera kolorów jako tekstu: #RRGGBB dla każdego zapisanego koloru, oddzielone spacjami.
truck-badge = Emblemat boczny
truck-remove-badge = Usuń go
truck-remove-badge-tooltip = Usuwa emblemat silnika z boków kabiny (emblemat z przodu zostaje).
trailer-load = Ładunek
trailer-cargo = Ładunek
trailer-empty-weight = Masa własna
trailer-countries = { $game ->
    [ats] Stany
   *[other] Kraje
}
trailer-everywhere = Wszędzie
trailer-allow-everywhere = Zezwól wszędzie
edit-restricted = { $game ->
    [ats] Tylko niektóre stany
   *[other] Tylko niektóre kraje
}
edit-unrestricted = Wszędzie
edit-fuel = { $percent } % paliwa
edit-badge = Z emblematem bocznym
edit-no-badge = Bez emblematu bocznego
edit-plate = { $plate } · { $colours }
edit-wear = { $part }: { $percent } % zużycia

# Profile tools
profile-tools-open = Narzędzia profilu…
profile-tools-title = Profil „{ $name }”
profile-tools-backup = Utwórz kopię zapasową profilu
profile-tools-backup-description = Kopia całego profilu (każdy zapis, jego zdjęcia i ustawienia), przechowywana z innymi kopiami zapasowymi.
profile-tools-backup-now = Utwórz kopię teraz
profile-tools-backed-up = Utworzono kopię zapasową ({ $size } MB).
profile-tools-copy = Utwórz kopię
profile-tools-copy-description = Drugi profil ze wszystkim, co jest w tym, pod nową nazwą. Powstaje na tym komputerze (Steam Cloud pokazuje tylko profile utworzone przez grę) i bez twojego logowania do World of Trucks: połącz go w grze, jeśli chcesz.
profile-tools-copy-suggestion = { $name } kopia
profile-tools-copy-now = Utwórz kopię
profile-tools-copied = Utworzono profil „{ $name }”. Jest na liście profili w grze.
profile-tools-copy-name-empty = Nadaj kopii nazwę.
profile-tools-copy-name-taken = Profil o tej nazwie już istnieje.
profile-tools-copy-no-documents = Nie znaleziono folderu gry w Dokumentach. Uruchom grę raz, a potem spróbuj ponownie.
profile-tools-settings = Skopiuj ustawienia
profile-tools-settings-description = Grafika, sterowanie i opcje rozgrywki tego profilu, w miejsce ustawień innego profilu. Najpierw powstaje kopia zapasowa ustawień tamtego profilu.
profile-tools-settings-pick = Wybierz profil…
profile-tools-settings-now = Skopiuj ustawienia
profile-tools-settings-copied = Skopiowano do profilu „{ $name }”.
profile-tools-settings-none = Nie ma innego profilu z ustawieniami, do którego można by je skopiować.
profile-tools-running = Najpierw zamknij grę: zapisuje ona profile przy wyjściu.
profile-tools-failed = Nie udało się: { $error }

# The player's truck and position
player-truck = Twoja ciężarówka
player-truck-row = Twoja ciężarówka
player-truck-yours = Tą jeździsz ty
player-drive = Jedź nią sam
player-drive-tooltip = Czyni ją twoją ciężarówką: kto nią jeździł, dostaje twoją, a jej garaż staje się twoją siedzibą firmy. Będzie w twojej pozycji, gdy wczytasz zapis.
player-why-on-job = Najpierw ukończ lub anuluj bieżące zlecenie.
player-why-not-in-garage = Twoją może być tylko ciężarówka w garażu.
player-position = Twoja pozycja
player-position-somewhere = Gdzieś na mapie
player-position-from = { $place }, jak w zapisie „{ $save }”
player-position-now = Pozycja twojej ciężarówki: { $place }.
player-position-away = Twoja ciężarówka jest w trasie, poza miastami.
player-position-no-truck = Nie masz jeszcze własnej ciężarówki.
player-position-unknown = Zapis nie mówi, gdzie jest twoja ciężarówka.
player-quick-travel = Szybka podróż po wczytaniu
player-quick-travel-tooltip = Po wczytaniu zapisu gra pokaże „Game change detected” i pozwoli bezpłatnie wybrać dowolne odwiedzone miasto dla ciężarówki (i autobusu). Nie działa w trakcie zlecenia, więc nic nie zostanie anulowane.
player-quick-travel-asked = Po wczytaniu zapisu gra pokaże „Game change detected” i pozwoli bezpłatnie wybrać miasto dla ciężarówki (i autobusu). Cofnij odwraca zmianę.
player-quick-travel-after = Szybka podróż po wczytaniu
player-quick-travel-unavailable = Ten zapis nie może poprosić gry o szybką podróż (starsza wersja gry).
player-why-no-truck = Szybka podróż przenosi twoje własne pojazdy, więc wymaga własnej ciężarówki.
player-move = Miejsce z innego zapisu…
player-move-pick = Wybierz zapis…
player-move-description = Twoja ciężarówka przeniesie się tam, gdzie stoi w innym zapisie tego profilu.
player-move-reading = Czytanie zapisu „{ $save }”…
player-move-no-position = „{ $save }” nie mówi, gdzie jest twoja ciężarówka.
player-move-hitched = Najpierw odczep naczepę w grze: ona też potrzebowałaby miejsca.

# Your day
day-section = Twój dzień
day-description = Jak długo jedziesz, twoja kartoteka policyjna i zegar. Zmiany tutaj są zapisywane przy zapisaniu, jak pozostałe.
day-since-break = Od ostatniej przerwy
day-rest = Odpocznij
day-rest-tooltip = Jakbyś się wyspał: bez zmęczenia i bez zaległej przerwy.
day-rest-what = Zmęczenie
day-rested = Wypoczęty
day-record = Kartoteka policyjna
day-record-summary = { $count ->
    [0] Czysta
    [one] Jedno wykroczenie, mandaty: { $amount }
    [few] { $count } wykroczenia, mandaty: { $amount }
   *[many] { $count } wykroczeń, mandaty: { $amount }
}
day-record-clear-button = Wyczyść kartotekę
day-record-tooltip = Usuwa każde wykroczenie z kartoteki. Już zapłacone mandaty pozostają zapłacone.
day-record-clear = Czysta
day-cargo-damage = Uszkodzenia ładunku
day-repair-cargo = Napraw ładunek
day-time = Czas
day-time-on-job = Przestawienie zegara spóźniłoby twoje zlecenie.
day-skip-morning = Rano (08:00)
day-skip-noon = Południe (12:00)
day-skip-evening = Wieczór (18:00)
day-skip-night = Noc (22:00)
day-and-time = { $day } { $time }
day-monday = Poniedziałek
day-tuesday = Wtorek
day-wednesday = Środa
day-thursday = Czwartek
day-friday = Piątek
day-saturday = Sobota
day-sunday = Niedziela
duration-minutes = { $minutes } min
duration-hours = { $hours } h { $minutes } min
player-trailer = Twoja naczepa
player-trailer-row = Twoja naczepa
player-trailer-none = Brak
player-trailer-yours = Ciągniesz tę
player-pull = Ciągnij ją sam
player-pull-tooltip = Czyni ją naczepą, którą ciągniesz. Nie jest podczepiona: podczep ją w grze.

# Picking rows
picks-count = { $count ->
    [one] Wybrano jeden
    [few] Wybrano { $count }
   *[many] Wybrano { $count }
}
picks-max = Maksymalizuj ich zdolności
picks-large = Rozbuduj je do dużych
picks-move = Przenieś do garażu…
picks-refuel = Zatankuj zbiorniki
picks-remove = Usuń
picks-moved = Przeniesiono { $moved } z { $count }: pozostałe się tam nie zmieściły.
picks-removed = Usunięto { $removed } z { $count }: reszty nie można usunąć (otwórz jeden, aby zobaczyć dlaczego).
picks-moved-all = { $count ->
    [one] Przeniesiono.
    [few] Przeniesiono wszystkie { $count }.
   *[many] Przeniesiono wszystkie { $count }.
}
picks-removed-all = { $count ->
    [one] Usunięto.
    [few] Usunięto wszystkie { $count }.
   *[many] Usunięto wszystkie { $count }.
}
picks-clear = Wyczyść
picks-done-repair = { $count ->
    [one] Naprawiono 1 pojazd
    [few] Naprawiono { $count } pojazdy
    [many] Naprawiono { $count } pojazdów
   *[other] Naprawiono { $count } pojazdu
}
picks-done-refuel = { $count ->
    [one] Zatankowano 1 zbiornik
    [few] Zatankowano { $count } zbiorniki
    [many] Zatankowano { $count } zbiorników
   *[other] Zatankowano { $count } zbiornika
}
picks-done-max = { $count ->
    [one] Zmaksymalizowano umiejętności 1 kierowcy
    [few] Zmaksymalizowano umiejętności { $count } kierowców
    [many] Zmaksymalizowano umiejętności { $count } kierowców
   *[other] Zmaksymalizowano umiejętności { $count } kierowcy
}
picks-done-large = { $count ->
    [one] Powiększono 1 garaż
    [few] Powiększono { $count } garaże
    [many] Powiększono { $count } garaży
   *[other] Powiększono { $count } garażu
}
picks-done-body = Cofnij odwraca zmianę. Nic nie zostanie zapisane, dopóki nie zapiszesz.
picks-all = Wybierz każdy widoczny wiersz
picks-row = Wybierz: { $name }
picks-unlock-dealers = Odblokuj dealerów
picks-lock-dealers = Zablokuj dealerów
picks-unlock-agencies = Odblokuj agencje
picks-lock-agencies = Zablokuj agencje
picks-done-changed = { $count ->
    [one] Zmieniono 1 wiersz
    [few] Zmieniono { $count } wiersze
    [many] Zmieniono { $count } wierszy
   *[other] Zmieniono { $count } wiersza
}
picks-done-nothing = Nic do zmiany: wybrane wiersze już takie są.

## Statistics
page-statistics = Statystyki
page-coach-career = Kariera kierowcy autokaru
stats-deliveries = Dostawy
stats-income = Zarobione na dostawach
stats-xp = PD z dostaw
stats-driven = Przejechane łącznie
stats-days = Dni w trasie
stats-average = Średnio na dostawę
stats-favourite = Najczęściej przewożony
stats-favourite-value = { $cargo } ({ $count })
stats-cancelled = Anulowane zlecenia
stats-note = Z dziennika dostaw gry. Tylko do odczytu: gra sama prowadzi te liczby.
stats-search = Szukaj po ładunku lub mieście
stats-filter-damaged = Uszkodzony ładunek
stats-table = Dostawy
stats-none = Brak dostaw
stats-none-body = Każdy dostarczony ładunek pojawia się tutaj, od najnowszego.
stats-when = { $days ->
    [0] Dzisiaj
    [1] Wczoraj
    [few] { $days } dni temu
   *[many] { $days } dni temu
}
column-when = Kiedy
column-income = Dochód
column-xp = PD
column-damage = Uszkodzenia
column-passengers = Pasażerowie
column-satisfaction = Zadowolenie
coach-earned = Zarobione na kursach
coach-log-note = Z dziennika kursów autokarowych gry. Tylko do odczytu: gra sama prowadzi te liczby.
coach-log-search = Szukaj po mieście
coach-log-table = Kursy autokarowe
coach-log-none = Brak kursów autokarowych
coach-log-none-body = Każdy przejechany kurs autokarowy pojawi się tutaj, najnowszy na górze.

## What the save needs
needs = DLC i modyfikacje
needs-description = { $mods ->
    [0] Ten zapis powstał z użyciem DLC: { $dlcs }. Gra wczyta go tylko z zainstalowanymi tymi, których potrzebuje.
   *[other] Ten zapis powstał z użyciem DLC: { $dlcs } i modyfikacji: { $mods }. Gra wczyta go tylko z zainstalowanymi tymi, których potrzebuje.
}
needs-unknown = Nie można sprawdzić bez gry. Wybierz jej folder w Ustawieniach.
needs-all-here = Wszystko, z czym powstał, jest zainstalowane.
needs-missing = { $count ->
    [one] Brakuje jednego elementu, którego potrzebuje zapis. Zainstaluj go, inaczej gra nie wczyta tego zapisu:
    [few] Brakuje { $count } elementów, których potrzebuje zapis. Zainstaluj je, inaczej gra nie wczyta tego zapisu:
   *[many] Brakuje { $count } elementów, których potrzebuje zapis. Zainstaluj je, inaczej gra nie wczyta tego zapisu:
}
needs-missing-extras = { $count ->
    [one] Brakuje jednego opcjonalnego elementu (zapis wczyta się bez niego):
    [few] Brakuje { $count } opcjonalnych elementów (zapis wczyta się bez nich):
   *[many] Brakuje { $count } opcjonalnych elementów (zapis wczyta się bez nich):
}
needs-mods = Modyfikacje
needs-installed = Zainstalowane
needs-not-installed = Niezainstalowane

## Galeria: punkty widokowe i trofea fotograficzne (słowa gry)

gallery-viewpoint = Punkt widokowy
gallery-viewpoints = Punkty widokowe
gallery-photo-trophy = Trofeum fotograficzne
gallery-photo-trophies = Trofea fotograficzne
gallery-visited = Odwiedzony
gallery-found = Odkryty, nieobejrzany
gallery-not-found = Jeszcze nieodkryty
gallery-captured = Zdobyte
gallery-not-captured = Jeszcze niezdobyte
gallery-visited-of = Odwiedzone: { $visited } z { $count }
gallery-viewpoints-summary = Odwiedzone punkty widokowe: { $visited } z { $count }
gallery-photo-trophies-summary = Zdobyte trofea fotograficzne: { $captured } z { $count }
gallery-where-kept = Punkty widokowe są zapisane w tym zapisie gry, więc każdy zapis ma własne. Trofea fotograficzne są zapisane w profilu i wspólne dla wszystkich jego zapisów.
gallery-column-name = Nazwa
gallery-column-kind = Rodzaj
gallery-column-country = { $game ->
    [ats] Stan
   *[other] Kraj
}
gallery-column-progress = Postęp
gallery-filter-viewpoints = Punkty widokowe
gallery-filter-photo-trophies = Trofea fotograficzne
gallery-filter-to-do = Jeszcze nie zrobione
gallery-search = { $game ->
    [ats] Szukaj po nazwie lub stanie
   *[other] Szukaj po nazwie lub kraju
}
gallery-table = Punkty widokowe i trofea fotograficzne
gallery-visit-all = Odwiedź każdy punkt widokowy
gallery-visit-all-tooltip = Oznacz każdy punkt widokowy jako odwiedzony, jakbyś obejrzał każdy z nich. Galeria może wtedy odtworzyć wszystkie.
gallery-visit = Oznacz jako odwiedzony
gallery-visit-tooltip = Jakbyś go obejrzał: liczy się jako odwiedzony, a Galeria może go odtworzyć.
gallery-forget = Oznacz jako nieodkryty
gallery-forget-tooltip = Jakbyś nigdy tam nie był: gra odkryje go znowu, gdy będziesz przejeżdżać obok.
gallery-needs-game = Galeria potrzebuje gry zainstalowanej na tym komputerze: jej dane zawierają listę punktów widokowych i trofeów fotograficznych.
gallery-photo-trophy-note = Trofea fotograficzne to twoje własne zdjęcia, zapisane w profilu, więc edytor tylko je pokazuje: w grze zdobędziesz je, robiąc im zdjęcie.
gallery-map-not-read = Mapa gry jest jeszcze wczytywana albo nie została znaleziona.
gallery-map-hover = { $name }: { $progress }

## Live: the running game (the truck on the map, the drive in numbers)
page-live = Na żywo
map-view-live = Pozycja na żywo
unit-kmh = km/h
unit-mph = mph
unit-l = l
unit-gal = gal
live-setup = Zobacz swoją jazdę na bieżąco
live-setup-description = Twoje położenie na mapie, prędkość, paliwo i zlecenie oraz to, co się właśnie wydarzyło. Gra przekazuje to edytorowi przez małą wtyczkę w swoim folderze.
live-plugin-not-added = Wtyczki nie ma jeszcze w folderze gry.
live-plugin-added = Wtyczka jest w folderze gry. Uruchom grę (ponownie, jeśli już działała) i jedź.
live-plugin-add = Dodaj wtyczkę do gry
live-plugin-add-tooltip = Umieszcza wtyczkę w folderze gry (bin\win_x64\plugins). Gra wczyta ją przy następnym uruchomieniu.
live-plugin-remove = Usuń wtyczkę
live-plugin-failed = Nie udało się: { $error }
live-needs-game-folder = Nie znaleziono folderu gry. Najpierw wybierz go w Ustawieniach gry.
live-needs-plugin-file = Ta kompilacja edytora nie zawiera wtyczki. Wydana wersja edytora ją zawiera.
live-follow = Śledź gracza
live-map-window-title = Mapa na żywo — { $app }
live-map-window-open = Otwórz mapę na żywo w osobnym oknie
live-map-window-waiting = Czekam na grę. Strona Na żywo w edytorze pokazuje, jak dodać wtyczkę.
live-map-window-settings = Ustawienia okna mapy
live-settings = Ustawienia Live
live-north-up = Północ u góry
live-north-up-note = Gdy mapa podąża za tobą, północ zostaje u góry. Po wyłączeniu mapa obraca się podczas jazdy.
live-hide-undrivable-note = Jak mapa w grze: pomija ulice i drogi, do których ciężarówka nie dojedzie. Funkcja nieco eksperymentalna.
live-settings-panels = Panele
live-settings-map = Na mapie
live-part-speed = Prędkość i ograniczenie
live-part-drive = Paliwo, odpoczynek i czas
live-part-truck = Zużycie pojazdu
live-part-job = Zlecenie
live-part-driven = Przejechane drogi
live-part-not-driven = Jeszcze nie przejechane drogi
live-part-trail = Droga przejechana w tej sesji
live-part-destination = Cel zlecenia
live-part-saved-truck = Miejsce ostatniego zapisu
live-gear = Bieg
live-gear-neutral = N
live-gear-reverse = R{ $gear }
live-fuel = Paliwo
live-rest = Odpoczynek za
live-job-pays = Zapłata
live-job-distance-left = Pozostały dystans
live-job-time-left = Pozostały czas
live-job-late = Spóźnione
live-percent = { $percent } %
live-events-none = Dostawy, mandaty, opłaty drogowe i promy pojawią się tutaj, gdy się wydarzą.
live-event-delivered = Dostarczono: { $amount }, { $xp } PD
live-event-cancelled = Zlecenie anulowane: { $amount } kary
live-event-fined = Mandat: { $amount }
live-event-toll = Opłata drogowa: { $amount }
live-event-ferry = Prom: { $from } → { $to }, { $amount }
live-event-train = Pociąg: { $from } → { $to }, { $amount }
live-coach = Kurs autokarowy
live-coach-note = Z najnowszego zapisu: gra zgłasza na żywo tylko zlecenia towarowe, więc to odświeża się, gdy gra zapisuje.
live-coach-stage-value = { $stage } z { $stages }
live-state-driving = W trasie
live-state-paused = Pauza
live-state-off = Nie działa
live-experimental = Eksperymentalne
live-over-limit = Powyżej limitu
live-cruise = Tempomat
live-fuel-value = { $amount } · { $range }
live-job-cargo = { $cargo } · { $weight }
live-session = Ta sesja
live-session-driven = Przejechano
live-session-earned = Zarobiono
live-session-xp = PD
live-session-costs = Mandaty i opłaty
live-session-needs-update = Wtyczka w grze jest starsza i tego nie zlicza. Zaktualizuj ją z menu Wtyczka; gra wczyta nową przy następnym uruchomieniu.
live-plugin = Wtyczka
live-plugin-title = Wtyczka Na żywo
live-plugin-state-in-use = W folderze gry i używana przez działającą grę.
live-plugin-state-removed-in-use = Usunięta. Działająca gra będzie jej używać, dopóki jej nie zamkniesz.
live-plugin-older = Ten edytor zawiera nowszą wtyczkę.
live-plugin-update = Zaktualizuj wtyczkę
live-plugin-open-folder = Otwórz folder
live-plugin-in-use-note = Wtyczkę możesz usunąć w każdej chwili. Działająca gra używa jej do zamknięcia i nie wczyta jej ponownie.
live-step-start = Uruchom grę
live-step-start-note = Za każdym razem prosi o potwierdzenie użycia funkcji SDK: wybierz OK.
live-step-drive = Jedź
live-step-drive-note = Ta strona wypełni się sama.
live-facts = Co robi wtyczka
live-fact-reads = Tylko czyta.
live-fact-reads-note = Korzysta z SDK gry, które nie pozwala zmieniać gry ani zapisów.
live-fact-local = Nic nie opuszcza tego komputera.
live-fact-local-note = Komunikuje się tylko z edytorem na tym komputerze.
live-fact-remove = Możesz ją usunąć w każdej chwili.
live-fact-remove-note = Z menu Wtyczka na tej stronie, także gdy gra działa.
sidebar-live = Gra
live-vehicle = Twój pojazd
live-other-game = Działa gra: { $running }, ale otwarty zapis pochodzi z gry: { $open }, więc to nie ta mapa i twoja pozycja nie jest pokazana. Otwórz zapis z gry: { $running }, aby zobaczyć, gdzie jesteś.

## Wrapped: kariera jako opowieść w obrazach. Komunikaty od `wrapped-label-…` do
## `wrapped-fines-thousands` są rysowane dużą czcionką na samych obrazach: mają być krótkie.
## Wersja robocza z tłumaczenia maszynowego, czeka na sprawdzenie przez rodzimego użytkownika.

page-wrapped = Wrapped
wrapped-reading = Wyznaczanie tras…
wrapped-previous = Poprzedni obraz
wrapped-next = Następny obraz
wrapped-play = Odtwórz
wrapped-pause = Pauza
wrapped-position = Obraz { $slide } z { $count }
wrapped-colour = Kolor
wrapped-accent-amber = Bursztynowy
wrapped-accent-orange = Pomarańczowy
wrapped-accent-pink = Różowy
wrapped-accent-violet = Fioletowy
wrapped-accent-sky = Błękitny
wrapped-accent-mint = Miętowy
wrapped-accent-lime = Limonkowy
wrapped-slides = Obrazy
wrapped-slide-cover = Okładka
wrapped-slide-card = Podsumowanie
wrapped-title = Tytuł
wrapped-language = Język
wrapped-language-app = Jak w aplikacji
wrapped-options = Opcje
wrapped-light = Jasny
wrapped-hide-bank = Ukryj stan konta
wrapped-credit = { $app } · { $link }
wrapped-about-trips = O trasach
wrapped-reset = Resetuj
wrapped-reset-hint = Przywraca domyślny kolor, tytuł, język, opcje i obrazy.
wrapped-export-picture = Eksportuj ten obraz…
wrapped-export-picture-hint = Ten obraz jako PNG, 1080 × 1920.
wrapped-exported-picture = Zapisano jako: { $file }
wrapped-export-pictures = Eksportuj wszystkie obrazy…
wrapped-export-pictures-hint = Wszystkie obrazy jako PNG, 1080 × 1920.
wrapped-export-film = Eksportuj wideo…
wrapped-export-film-hint = Cała opowieść jako wideo lub GIF.
wrapped-export-film-needs-ffmpeg = Eksport wideo wymaga ffmpeg, którego nie zainstalowano. Zainstaluj go i uruchom edytor ponownie.
wrapped-ffmpeg-about = Eksport wideo wymaga ffmpeg, darmowego narzędzia.
wrapped-ffmpeg-install = Zainstaluj ffmpeg
wrapped-ffmpeg-install-hint = Pobranie 100 MB przez winget, menedżer pakietów systemu Windows.
wrapped-ffmpeg-installing = Instalowanie ffmpeg… To może potrwać kilka minut.
wrapped-ffmpeg-failed = Nie udało się zainstalować ffmpeg. { $error } Można też pobrać go z ffmpeg.org i uruchomić edytor ponownie.
wrapped-film-mp4 = MP4
wrapped-film-webm = WebM
wrapped-film-gif = GIF
wrapped-export-folder = Eksportuj tutaj
wrapped-exporting = Eksportowanie… { $percent } %
wrapped-exported-pictures = { $count ->
        [one] Zapisano { $count } obraz w: { $folder }
        [few] Zapisano { $count } obrazy w: { $folder }
        [many] Zapisano { $count } obrazów w: { $folder }
       *[other] Zapisano { $count } obrazu w: { $folder }
    }
wrapped-exported-film = Wideo zapisano jako: { $file }
wrapped-export-failed = Nie udało się wyeksportować: { $error }
wrapped-note = Trasy na okładce to przybliżenie: najkrótsza droga po drogach, którymi jechałeś. Zapisy pamiętają początek i koniec dostawy, nie trasę.
wrapped-money = { $amount } { $currency }
wrapped-times = { $count }×
wrapped-label-distance = Dystans
wrapped-label-trucks = Twoje ciężarówki
wrapped-label-time = Czas
wrapped-label-cargo = Ładunek
wrapped-label-borders = Granice
wrapped-label-haul = Najdłuższa trasa
wrapped-label-fines = Mandaty
wrapped-label-road = Po drodze
wrapped-label-business = Firma
wrapped-label-class = Klasa kierowcy
wrapped-cover-lead = Wszystkie drogi do tej pory.
wrapped-cover-home = Baza: { $city }
wrapped-distance-before = Przejechano
wrapped-distance-after = { $unit ->
        [mi] mil ciężarówką.
       *[km] kilometrów ciężarówką.
    }
wrapped-laps = To { $laps } okrążenia Ziemi.
wrapped-coach = Do tego { $distance } autokarem, pasażerów: { $passengers ->
       *[other] { $shown }
    }.
wrapped-trucks-headline = { $deliveries ->
        [one] Dostawy marką { $brand }: { $in_brand } z { $deliveries }.
       *[other] Dostawy marką { $brand }: { $in_brand } z { $deliveries }.
    }
wrapped-trucks-owned = { $owned ->
       *[other] Ciężarówki w firmie: { $shown }. Prowadzone: { $used }.
    }
wrapped-hours-lead = prawdziwych godzin za kierownicą.
wrapped-game-days = dni w grze, około { $years ->
        [one] { $years } rok
        [few] { $years } lata
        [many] { $years } lat
       *[other] { $years } roku
    }
wrapped-workshops = wizyty w warsztacie
wrapped-fuel-stops = tankowania
wrapped-cargo-headline = { $cargo }, { $count } razy.
wrapped-cargo-never-twice = Nigdy dwa razy ten sam ładunek.
wrapped-cargo-kinds = Różne ładunki: { $kinds }.
wrapped-borders-headline = Miasta: { $cities }, { $game ->
        [ats] stany: { $regions }
       *[ets2] kraje: { $regions }
    }.
wrapped-borders-lead = Najwięcej dostaw trafiło do:
wrapped-haul-headline = { $from } – { $to }
wrapped-haul-about = { $cargo }, { $distance }, w jednym zleceniu.
wrapped-haul-damaged = Ładunek dotarł uszkodzony w { $damage } %.
wrapped-haul-unpaid = Zapłaty nie było.
wrapped-fines-lead = { $offences ->
        [one] { $shown } wykroczenie, na { $distance }.
        [few] { $shown } wykroczenia. Jedno co { $distance }.
        [many] { $shown } wykroczeń. Jedno co { $distance }.
       *[other] { $shown } wykroczenia. Jedno co { $distance }.
    }
wrapped-offence-collision = Kolizje
wrapped-offence-no-sleep = Jazda bez snu
wrapped-offence-wrong-way = Jazda pod prąd
wrapped-offence-speed-camera = Fotoradary
wrapped-offence-no-lights = Jazda bez świateł
wrapped-offence-red-light = Czerwone światła
wrapped-offence-speeding = Prędkość, zatrzymanie
wrapped-offence-weighing = Ominięte ważenie
wrapped-offence-trailer = Niedozwolona naczepa
wrapped-offence-inspection = Ominięta kontrola
wrapped-offence-border = Nielegalna granica
wrapped-offence-hard-shoulder = Pas awaryjny
wrapped-offence-damaged-vehicle = Uszkodzony pojazd
wrapped-offence-other = Inne wykroczenia
wrapped-road-headline = { $ferries ->
        [none] Paliwo i kolizje.
       *[some] Paliwo, kolizje i promy.
    }
wrapped-fuel-litres = { $amount } L
wrapped-fuel-gallons = { $amount } gal
wrapped-fuel-per-100 = oleju napędowego, około { $amount } L na 100 km
wrapped-fuel-mpg = oleju napędowego, około { $amount } mil na galon
wrapped-collisions = kolizje
wrapped-ferries = promy i pociągi, liczba tras: { $routes }
wrapped-earned = to Twój zarobek.
wrapped-earned-with-drivers = to Twój zarobek. Kierowcy ({ $drivers ->
       *[other] { $shown }
    }) zarobili { $revenue }.
wrapped-best-job = Najlepiej płatne zlecenie
wrapped-best-job-line = { $cargo }, { $distance }, { $income }
wrapped-bank = W banku
wrapped-bank-beyond = Nie pytamy.
wrapped-bank-earned = Po rachunkach.
wrapped-class-lead = { $class ->
       *[other] Czyli jesteś:
    }
wrapped-class-fresh-start = Nowicjusz
wrapped-class-amber-gambler = Mistrz żółtego
wrapped-class-lead-foot = Ciężka noga
wrapped-class-model-citizen = Wzorowy kierowca
wrapped-class-long-hauler = Maratończyk
wrapped-class-road-regular = Stały bywalec dróg
wrapped-why-fresh-start = { $deliveries ->
        [0] Jeszcze żadnych dostaw.
       *[other] Dostawy do tej pory: { $deliveries }. To dopiero początek.
    }
wrapped-why-amber-gambler = Czerwone światła: { $red_lights } na { $deliveries } dostaw. Mandaty za prędkość: { $speeding }. Jazda pod prąd: { $wrong_way }.
wrapped-why-lead-foot = Mandaty za prędkość: { $speeding } na { $deliveries } dostaw.
wrapped-why-model-citizen = { $deliveries ->
        [one] { $deliveries } dostawa i ani jednego mandatu.
        [few] { $deliveries } dostawy i ani jednego mandatu.
        [many] { $deliveries } dostaw i ani jednego mandatu.
       *[other] { $deliveries } dostawy i ani jednego mandatu.
    }
wrapped-why-long-hauler = Bierzesz zlecenia przez całą mapę.
wrapped-why-road-regular = Dostawy: { $deliveries }, mandaty: { $offences }, a Ty wciąż w trasie.
wrapped-caption-distance = { $unit ->
        [mi] { $count ->
            [one] mila
            [few] mile
            [many] mil
           *[other] mili
        }
       *[km] { $count ->
            [one] kilometr
            [few] kilometry
            [many] kilometrów
           *[other] kilometra
        }
    }
wrapped-caption-deliveries = { $count ->
        [one] dostawa
        [few] dostawy
        [many] dostaw
       *[other] dostawy
    }
wrapped-caption-cities = { $count ->
        [one] miasto
        [few] miasta
        [many] miast
       *[other] miasta
    }
wrapped-caption-regions = { $game ->
        [ats] { $count ->
            [one] stan
            [few] stany
            [many] stanów
           *[other] stanu
        }
       *[ets2] { $count ->
            [one] kraj
            [few] kraje
            [many] krajów
           *[other] kraju
        }
    }
wrapped-caption-fines = w mandatach
wrapped-caption-class = klasa kierowcy
wrapped-fines-thousands = { $amount } tys. { $currency }
