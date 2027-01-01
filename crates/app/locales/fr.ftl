# French.
#
# Texte français de Truck Save Editor.
#
# Format Fluent : https://projectfluent.org/fluent/guide/
# Une idée, un mot : si un mot désigne quelque chose ici, c’est le même partout.
# Les nombres passés dans $count choisissent la forme du pluriel (en français, 0 et 1 prennent
# le singulier, d’où le nombre écrit avec sa variable) ; les montants arrivent déjà formatés.
# Chaque message de en.ftl est aussi ici, avec les mêmes variables (un test le vérifie).

## Start screen

start-choose = Choisis une sauvegarde à modifier
start-looking = Recherche de tes sauvegardes…
start-none-title = Aucune sauvegarde trouvée
start-none-body = Aucun des emplacements ci-dessous ne contient de profil du jeu. Si tu joues sur ce PC, lance le jeu et enregistre une fois : la liste se met à jour quand tu reviens à cette fenêtre. Si tes sauvegardes sont ailleurs, par exemple dans une copie de sécurité ou sur un autre disque, ajoute ce dossier.
start-look-again = Chercher à nouveau
start-your-saves = Tes sauvegardes
start-game-saves = Enregistrées par le jeu
start-game-saves-hint = Sauvegardes automatiques et rapides. Le jeu les remplace pendant que tu joues.
start-game-saves-more = { $count ->
    [one] En afficher { $count } de plus
   *[other] En afficher { $count } de plus
}
start-game-saves-fewer = En afficher moins
start-showing-cloud = { $count ->
    [one] { $count } sauvegarde dans « { $name } », conservée dans Steam Cloud, donc la même sur chaque PC où tu joues.
   *[other] { $count } sauvegardes dans « { $name } », conservées dans Steam Cloud, donc les mêmes sur chaque PC où tu joues.
}
start-showing-local = { $count ->
    [one] { $count } sauvegarde dans « { $name } », conservée sur ce PC uniquement.
   *[other] { $count } sauvegardes dans « { $name } », conservées sur ce PC uniquement.
}
start-profile-empty-title = Pas encore de sauvegarde dans « { $name } »
start-profile-empty-body = Enregistre une fois dans le jeu et elle apparaît ici. La liste se met à jour quand tu reviens à cette fenêtre.
start-folders = Où les sauvegardes sont cherchées
start-folders-description = Le jeu conserve chaque profil dans Steam Cloud ou sur ce PC, selon les réglages du profil dans le jeu.
start-folders-missing = { $count ->
    [one] { $count } autre dossier cherché n’existe pas sur ce PC
   *[other] { $count } autres dossiers cherchés n’existent pas sur ce PC
}
start-folders-missing-hide = Masquer les dossiers qui n’existent pas
start-folder-added = Ajouté par toi
start-folder-profiles = { $count ->
    [one] { $count } profil
   *[other] { $count } profils
}
start-folder-empty = Aucun profil
start-folder-missing = Introuvable
start-folder-no-steam = Steam est introuvable sur ce PC
start-folder-show = Afficher le dossier
start-folder-remove = Ne plus chercher ici
start-folder-add = Ajouter un dossier…
start-folder-drop = Ou dépose un dossier de sauvegarde ou de profil sur cette fenêtre.
start-folder-choose = Choisis un dossier contenant des sauvegardes
start-folder-not-saves = Aucune sauvegarde ni profil dans { $path }. Choisis le dossier des profils du jeu, le dossier d’un profil ou celui d’une sauvegarde.
start-slot-missing = { $count ->
    [one] Nécessite { $count } DLC ou mod qui n’est pas installé
   *[other] Nécessite { $count } DLC ou mods qui ne sont pas installés
}
start-slot-number = Emplacement { $number }
start-slot-search = Rechercher par nom ou emplacement
start-profile = Profil
start-profile-search = Rechercher des profils…
profile-place = { $name } · { $place }
profile-game-place = { $name } · { $game } · { $place }
start-game-detail = { $profiles ->
    [one] { $profiles } profil
   *[other] { $profiles } profils
} · { $saves ->
    [one] { $saves } sauvegarde
   *[other] { $saves } sauvegardes
}
start-game-none = Introuvable sur ce PC
location-steam-cloud = Steam Cloud
location-this-pc = Ce PC
location-loose = Une sauvegarde isolée

## Lists

list-separator = { ", " }

## Save slot names (for saves without a name of their own)

slot-unnamed = Sauvegarde sans nom
slot-autosave = Sauvegarde automatique
slot-autosave-drive = Sauvegarde automatique en route
slot-autosave-job = Sauvegarde automatique en mission
slot-quicksave = Sauvegarde rapide
slot-multiplayer-backup = Avant le convoi

## How long ago

time-just-now = à l’instant
time-minutes-ago = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
}
time-hours-ago = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
}
time-days-ago = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
time-weeks-ago = { $count ->
    [one] il y a { $count } semaine
   *[other] il y a { $count } semaines
}
time-months-ago = { $count ->
    [one] il y a { $count } mois
   *[other] il y a { $count } mois
}
time-years-ago = { $count ->
    [one] il y a { $count } an
   *[other] il y a { $count } ans
}

## Sidebar and pages

sidebar-new = Nouveau
sidebar-career = Carrière
sidebar-company = Entreprise
sidebar-map = Carte
sidebar-advanced = Avancé
page-overview = Vue d’ensemble
page-fleet = Flotte
page-garages = Garages
headquarters = Siège social
headquarters-pick = Choisis une ville
page-drivers = Chauffeurs
page-map = Carte
page-cities = Villes
page-world-map = Carte du monde
page-gallery = Galerie
page-all-data = Toutes les données
switch-save = Changer de sauvegarde

## Header

header-subtitle = { $game } · { $place }
changes-count = { $count ->
    [0] Aucune modification
    [one] { $count } modification
   *[other] { $count } modifications
}
discard = Abandonner
save = Enregistrer
save-open = Enregistrer…
details-open = Détails…
settings-open = Paramètres…
game-settings-open = Paramètres du jeu…
saving = Enregistrement…

## Opening, closing and saving

opening = Ouverture de « { $name } »…
open-failed = Impossible d’ouvrir « { $name } »
close-unsaved-title = Fermer « { $name } » sans enregistrer ?
close-unsaved-body = { $count ->
    [one] Ta modification sera perdue.
   *[other] Tes { $count } modifications seront perdues.
}
close-unsaved-confirm = Fermer sans enregistrer
quit-unsaved-title = Quitter sans enregistrer « { $name } » ?
quit-unsaved-confirm = Quitter sans enregistrer
save-confirm-title = Enregistrer les modifications dans « { $name } » ?
cancel = Annuler
save-as-new-slot = Enregistrer dans un nouvel emplacement
save-as-new-slot-tooltip = Écrit les modifications dans un nouvel emplacement et laisse celui-ci tel quel.
save-as-new-slot-loose = Cette sauvegarde est isolée, hors d’un profil : il n’y a donc pas de profil où ajouter un emplacement.
save-as-new-slot-running = Ferme d’abord le jeu : une nouvelle sauvegarde peut ne pas apparaître dans la liste du jeu lancé.
new-slot-name = { $name } (modifiée)
saved-as-new-title = Enregistrée et vérifiée sous « { $name } »
saved-as-new-body = « { $original } » est inchangée. Tu modifies maintenant le nouvel emplacement.
save-confirm-note = Une copie de sécurité de l’emplacement est faite d’abord, et la sauvegarde est relue et vérifiée après l’écriture.
save-confirm-running = Le jeu est lancé. Après l’enregistrement, charge cette sauvegarde depuis le menu du jeu (l’écraser d’abord dans le jeu ferait perdre les modifications). Pour la modifier à nouveau après l’avoir chargée, écrase-la dans le jeu, puis rouvre-la ici.
save-running-game-slot = Le jeu est lancé, et il écrit lui-même cette sauvegarde pendant que tu joues. Ferme le jeu pour enregistrer ici, ou utilise Enregistrer sur une autre… pour garder les modifications dans une de tes sauvegardes.
save-running-profile = Le jeu est lancé, et certaines de ces modifications concernent le profil (comme le nom de l’entreprise), que le jeu écrit quand il se ferme. Ferme le jeu pour les enregistrer.
save-running-cloud = Le jeu est lancé, et ce profil est dans Steam Cloud : le jeu lit ses sauvegardes par Steam, il ne verra donc une modification qu’après avoir redémarré. Ferme le jeu pour enregistrer.
save-running-loaded = Le jeu a chargé cette sauvegarde depuis son dernier enregistrement, et garde cette copie jusqu’à ce qu’il l’écrase ou redémarre : il ne verrait donc pas ces modifications. Écrase cette sauvegarde dans le jeu, puis rouvre-la ici et fais les modifications.
save-changed-on-disk = Cette sauvegarde a changé depuis que tu l’as ouverte : le jeu l’a écrasée. Enregistrer ces modifications ferait perdre cette sauvegarde. Rouvre-la et fais les modifications à ce moment-là.
save-over-slot-games-own = Le jeu l’écrit lui-même
save-over-slot-loaded = Chargée dans le jeu : écrase-la d’abord là-bas
save-confirm-cloud = Ce profil est dans Steam Cloud : si Steam demande quelle copie garder, choisis celle de ce PC. Enregistrer dans un nouvel emplacement est désactivé, car le jeu ne liste que les sauvegardes qu’il a faites lui-même ; pour garder cette sauvegarde telle quelle, enregistre plutôt sur une autre.
save-prepare-failed = Impossible de préparer la sauvegarde
save-no-backup-folder-title = Impossible d’enregistrer
save-no-backup-folder = Il n’y a pas de dossier où conserver les copies de sécurité, donc rien n’a été écrit.
save-over-other = Enregistrer sur une autre…
save-over-other-tooltip = Écrit les modifications sur une autre sauvegarde de ce profil et laisse celle-ci telle quelle. Fonctionne avec Steam Cloud.
save-over-pick-title = Enregistrer sur quelle sauvegarde ?
save-over-pick-body = Celle que tu choisis est copiée par sécurité, puis remplacée par « { $original } » avec tes modifications. Elle garde son nom. « { $original } » reste telle quelle.
save-over-confirm-title = Remplacer « { $name } » ?
save-over-confirm-body = « { $name } » est d’abord copiée par sécurité, puis remplacée par « { $original } » avec tes modifications, sous son propre nom. « { $original } » reste telle quelle, et tu continues à modifier « { $name } ».
save-over-confirm = La remplacer
save-over-no-backups = Il n’y a nulle part où conserver la copie de sécurité, donc rien n’a été écrit.
saved-over-title = Enregistrée sur « { $name } » et vérifiée
saved-over-body = « { $original } » est inchangée. Tu modifies maintenant l’autre sauvegarde.
duplicate-tooltip = Dupliquer…
duplicate-cloud = Dans Steam Cloud, le jeu ne liste que les sauvegardes qu’il a écrites lui-même : une copie faite ici n’apparaîtrait donc pas dans le jeu. Enregistre dans un nouvel emplacement dans le jeu, ou copie tout le profil en profil local (Outils du profil).
duplicate-loose = Une sauvegarde isolée n’a pas de profil où mettre une copie.
duplicate-title = Dupliquer « { $name } » ?
duplicate-body = Une copie, « { $copy } », va dans un nouvel emplacement du profil. « { $name } » reste telle quelle.
duplicate-confirm = Dupliquer
duplicate-name = { $name } (copie)
duplicated-title = Dupliquée sous « { $name } »
duplicated-body = « { $original } » est inchangée.
duplicate-failed = Impossible de dupliquer « { $name } »
saved-title = « { $name } » enregistrée et vérifiée
saved-backup = La version précédente est dans Copies de sécurité.
save-failed = Impossible d’enregistrer « { $name } »
save-profile-failed = La sauvegarde a été écrite, mais pas le nom de l’entreprise : il attend toujours d’être enregistré

## Warnings

newer-game-warning = Cette sauvegarde vient d’une version du jeu plus récente que celles avec lesquelles cet éditeur a été testé. Tout ce que l’éditeur ne comprend pas est gardé tel quel, mais vérifie tes modifications dans le jeu et garde la copie de sécurité.

## Undo and redo

undo = Annuler
redo = Rétablir
save-tooltip = Revoir les modifications et enregistrer (Ctrl+S)
undo-tooltip = Annuler (Ctrl+Z)
redo-tooltip = Rétablir (Ctrl+Shift+Z)

## Jobs

page-jobs = Missions
jobs-summary = { $count ->
    [one] { $amount } offre de mission
   *[other] { $amount } offres de mission
}
jobs-offers = Offres de mission
jobs-keep = Garder chaque offre une semaine
jobs-keep-tooltip = Fait durer chaque offre de mission au moins une semaine de temps de jeu, pour que celle que tu veux soit encore là.
jobs-kept-week = Gardées au moins une semaine
jobs-table = Offres de mission
jobs-search = Rechercher par ville, entreprise ou marchandise
jobs-filter-my-garages = Depuis mes garages
jobs-filter-urgent = Impératives
jobs-filter-no-ferry = Sans ferry
column-from = De
column-to = Vers
column-cargo = Marchandises
column-distance = Distance
column-expires = Expire
column-urgency = Urgence
job-place = { $company }, { $city }
job-urgency-standard = Standard
job-urgency-important = Importante
job-urgency-urgent = Impérative
new-job-open = Créer une mission…
new-job-title = Créer une mission
new-job-description = Met une mission dans les offres de traction quand tu enregistres : d’une entreprise qui expédie la marchandise à une qui la reçoit, sur une remorque avec laquelle le jeu transporte déjà cette marchandise.
new-job-from = De
new-job-cargo = Marchandises
new-job-to = Vers
new-job-trailer-label = Remorque
new-job-pick = Choisir…
new-job-company = { $company }, { $city }
new-job-cargo-on = { $cargo } · { $body }
new-job-trailer = { $body }, { $chassis } · { $count ->
    [one] { $count } unité
   *[other] { $count } unités
}
new-job-add = Ajouter la mission
new-job-added = La mission arrive dans les offres quand tu enregistres
new-job-incomplete = Choisis le départ, la marchandise, la destination et la remorque.
new-job-no-route = Il n’y a aucune offre entre ces villes pour en tirer la distance, et la carte n’est pas encore lue.
new-job = Nouvelle mission
new-job-before = Aucune
new-job-after = { $cargo }, { $from } → { $to }
job-expires-in = { $minutes ->
    [one] dans { $minutes } minute
   *[other] dans { $minutes } minutes
}
job-expires-in-hours = { $hours ->
    [one] dans { $hours } heure
   *[other] dans { $hours } heures
}
job-expires-in-days = { $days ->
    [one] dans { $days } jour
   *[other] dans { $days } jours
}
job-expired = Expirée
job-ferry = { $distance } · ferry

## Detail panels

detail-truck = Camion
detail-coach = Autocar
detail-trailer = Remorque
detail-driver = Chauffeur
detail-garage-in = Garage à { $city }
detail-about = À propos
detail-gone = Ceci n’est plus dans la sauvegarde.
part-engine = Moteur
part-transmission = Transmission
part-cabin = Cabine
part-chassis = Châssis
part-body = Carrosserie
part-wheels = Roues
repair-all-parts = Tout réparer
fill-tank = Faire le plein
driver-from = Vient de { $city }
driver-now-in = Actuellement à { $city }
driver-max = Mettre ce chauffeur au maximum
garage-empty = Aucun
garage-make-large = L’agrandir
garage-buy-large = L’acheter, grand

## Filters

filter-count = { $shown } sur { $total }
filter-no-matches = Aucun résultat
filter-no-matches-body = Essaie une autre recherche, ou efface les filtres.
drivers-none = Aucun chauffeur embauché pour l’instant
drivers-none-body = Ajoute un chauffeur ici, ou embauches-en un dans une agence de recrutement dans le jeu.
jobs-none = Aucune offre de mission
jobs-none-body = Le jeu remplit le marché du travail pendant que tu roules ; cette sauvegarde n’a encore aucune offre.
filter-clear = Effacer les filtres
fleet-search = Rechercher par modèle, plaque ou garage
fleet-filter-worn = À réparer
fleet-filter-no-garage = Sans garage
fleet-filter-yours = Le tien
fleet-yours = Le tien
garages-search = Rechercher par ville
garages-filter-owned = Possédés
garages-filter-not-large = Pas grands
drivers-search = Rechercher par ville
drivers-filter-not-maxed = Pas au maximum
map-search = Rechercher par ville
map-filter-not-visited = Non visitées
map-filter-dealer-locked = Concessionnaire pas encore trouvé
map-filter-recruitment-locked = Agence pas encore trouvée

## Quick start

quick-start = Démarrage rapide
quick-start-open = Démarrage rapide…
quick-start-description = Les modifications habituelles pour une nouvelle carrière, en une fois. Crée un nouveau profil dans le jeu, ouvre sa sauvegarde ici et choisis ce que tu veux. Un seul Annuler reprend tout, et rien n’est écrit tant que tu n’enregistres pas.
quick-start-rich = Départ fortuné
quick-start-everything = Tout débloqué
quick-start-money = Définir l’argent
quick-start-hq-garage = Un grand garage à { $city }
quick-start-apply = Appliquer
quick-start-no-coaches = Cette sauvegarde n’a pas de carrière en autocar (DLC Coaches).
quick-start-no-hq = Cette sauvegarde n’a pas encore de ville de siège social.
quick-start-hq-large = Le garage de ton siège social est déjà grand.
quick-start-needs-game = Nécessite le jeu installé sur ce PC : ses données disent quelles villes en ont.
quick-start-online-dealer = Débloquer l’achat de camions en ligne
quick-start-online-dealer-open = Tu peux déjà acheter des camions en ligne.
quick-start-online-dealer-needs-dealer = Nécessite un concessionnaire découvert : coche aussi Débloquer tous les concessionnaires.

## Settings

page-settings = Paramètres
page-game-settings = Paramètres du jeu
settings-language = Langue
settings-language-description = La langue de l’application. Les noms du jeu (villes, marchandises, rangs) la suivent quand le jeu les a dans cette langue.
settings-appearance = Apparence
settings-appearance-system = Comme le système
theme = Thème
theme-edit = Modifier le thème…
theme-edit-palette = Modifier le thème
settings-appearance-description = Le thème de l’éditeur : toujours le même, ou un quand le système est clair et un quand il est sombre. Changer les couleurs d’un thème en fait le tien, et un thème se partage en texte.
settings-theme-for-light = Quand le système est clair
settings-theme-for-dark = Quand le système est sombre
theme-builtin-light = Clair
theme-builtin-dark = Sombre
theme-old-steam = Ancien Steam
theme-xp = XP
theme-retro = Rétro
theme-retro-light = Rétro clair
theme-night-cab = Cabine de nuit
theme-copy-name = { $theme } (perso)
theme-pasted-name = Thème collé
theme-description = Toutes les couleurs du thème affiché. Un changement se voit tout de suite.
theme-built-in = Un thème intégré. Changer une couleur en fait une copie, la tienne.
theme-unofficial = Un look non officiel dans le style d’une ancienne app, ni créé ni approuvé par ses auteurs.
theme-name = Nom
theme-copy-tooltip = Copie le thème affiché en une ligne de texte à partager.
theme-paste-tooltip = Ajoute à tes thèmes un thème partagé en texte, depuis le presse-papiers.
theme-added = Thème ajouté : { $theme }
theme-delete = Supprimer le thème…
theme-delete-built-in = Les thèmes intégrés ne peuvent pas être supprimés.
theme-delete-confirm-title = Supprimer « { $theme } » ?
theme-delete-confirm-description = Ses couleurs disparaissent pour de bon : copie-le d’abord pour les garder. Là où il était choisi, { $based_on } s’affiche à la place.
theme-delete-confirm = Supprimer
theme-search = Chercher une couleur
theme-changed = Changées
theme-colour-changed = { $colour } · changée
theme-reset-colour = Rétablir
theme-copy = Copier le thème
theme-copied = Thème copié
theme-paste = Coller un thème
theme-not-a-theme = Le presse-papiers ne contient pas de thème. Copies-en un avec Copier le thème, puis colle-le ici.
theme-group-shape = Forme et taille
theme-shape-radius = Coins
theme-shape-radius-large = Coins des boîtes de dialogue et des notifications
theme-shape-size = Taille du texte et des espacements
theme-shape-shadows = Ombres sous les boutons et les champs
theme-shape-bevels = Biseaux sur les boutons et les champs
theme-colour-gradient = Dégradé { $from } → { $to }
theme-gradient = Dégradé
theme-gradient-to = Vers
theme-gradient-to-colour = La couleur vers laquelle { $colour } se dégrade
theme-gradient-down = De haut en bas
theme-gradient-across = De gauche à droite
theme-bevel-light = Bord clair
theme-bevel-dark = Bord sombre
theme-shape-pixels = { $value } px
theme-group-general = Général
theme-group-accents = Accents
theme-group-status = États
theme-group-buttons = Boutons
theme-group-lists = Listes et tableaux
theme-group-navigation = Barre latérale et onglets
theme-group-controls = Commandes et graphiques
theme-group-palette = Palette
theme-group-other = Autres
settings-game = Dossier du jeu
settings-game-description = Où { $game } est installé. L’éditeur y lit les tables de niveaux, les noms et les icônes, et n’y change jamais rien.
settings-game-found = Trouvé automatiquement
settings-game-picked = Choisi par toi
settings-game-not-found = Introuvable. Choisis le dossier où le jeu est installé.
settings-game-not-game = Ce dossier ne contient pas le jeu : il n’a pas de def.scs.
settings-game-choose = Choisir un dossier…
settings-game-automatic = Le trouver automatiquement
settings-backups = Copies de sécurité
settings-backups-description = Une copie de sécurité d’un emplacement est faite chaque fois que tu l’enregistres, et conservée ici, hors des dossiers du jeu.
settings-backups-open = Ouvrir le dossier
settings-backups-change = Choisir un dossier…
settings-backups-change-tooltip = Garde les copies de sécurité dans un autre dossier, par exemple sur un autre disque.
settings-backups-choose = Choisir un dossier pour les copies de sécurité
settings-backups-default = Utiliser le dossier habituel
settings-backups-default-tooltip = Remet les copies de sécurité dans { $folder }.
settings-backups-inside-saves = Ce dossier est dans { $folder }, où le jeu garde ses sauvegardes. Des copies de sécurité à cet endroit pourraient être envoyées par Steam Cloud ou prises pour un profil par le jeu : choisis un dossier en dehors.
settings-backups-not-writable = L’éditeur ne peut pas écrire dans ce dossier. Choisis-en un autre.
settings-backups-moving = Déplacement des copies de sécurité…
backups-move-title = Déplacer les copies de sécurité dans le nouveau dossier ?
backups-move-body = Les copies de sécurité faites jusqu’ici sont dans { $folder }. Déplace-les aussi, ou laisse-les là : celles laissées n’apparaissent plus dans Copies de sécurité tant que ce dossier n’est pas choisi à nouveau.
backups-move = Déplacer les copies
backups-leave = Les laisser là
backups-moved = Copies de sécurité déplacées dans { $folder }
backups-move-failed = Impossible de déplacer les copies de sécurité : elles sont toutes encore dans { $folder }, et les nouvelles y vont toujours
game-settings = Dans le jeu
game-settings-description = Les paramètres du jeu lui-même, dans son config.cfg. Le fichier est copié par sécurité avant chaque modification.
game-settings-console = Console de développement (ouvre-la dans le jeu avec ~)
game-settings-convoy = Convois jusqu’à { $count } camions
game-settings-running = Ferme le jeu pour changer ceci : il écrit ses paramètres quand il se ferme.
game-settings-none = Le fichier de paramètres du jeu est introuvable. Lance le jeu une fois, puis reviens.
game-settings-failed = Impossible de changer les paramètres du jeu : { $error }
settings-updates = Mises à jour
settings-updates-description = L’éditeur peut demander à GitHub si une version plus récente est sortie. C’est le seul moment où il utilise Internet, et rien sur toi ni sur tes sauvegardes n’est envoyé. Mettre à jour, c’est télécharger la nouvelle version et remplacer le .exe ; tes paramètres et tes copies de sécurité restent.
updates-not-checked = Pas encore vérifié.
updates-checking = Vérification…
updates-up-to-date = Tu as la dernière version ({ $version }).
updates-available = La version { $version } est disponible.
updates-download = Télécharger…
updates-failed = Impossible de joindre GitHub. Vérifie la connexion et réessaie.
updates-check-now = Vérifier maintenant
updates-check-on-start = Vérifier au démarrage de l’éditeur
updates-banner = La version { $version } est disponible
updates-sidebar = Mettre à jour vers { $version }…
update-dialog-body = Tu as la version { $current }. Télécharger t’emmène sur GitHub, où tu peux récupérer la nouvelle version.
update-skip = Ignorer cette version
update-later = Me le rappeler plus tard
settings-live-log = Journal de Live
settings-live-log-description = Pour signaler un problème avec Live. Il ne contient que des temps, rien de tes sauvegardes.
settings-live-log-on = Écrire le journal de Live
settings-live-log-open = Ouvrir le dossier
settings-reset = Réinitialiser l’éditeur
settings-reset-description = Remet les paramètres de l’éditeur comme la première fois : langue, thème, dossier du jeu, dossiers ajoutés sur l’écran de départ et vérification des mises à jour. Tes thèmes, tes sauvegardes et tes copies de sécurité restent tels quels.
settings-reset-button = Réinitialiser les paramètres…
settings-reset-confirm-title = Réinitialiser les paramètres de l’éditeur ?
settings-reset-confirm = Réinitialiser
settings-reset-themes-button = Réinitialiser les paramètres et les thèmes…
settings-reset-themes-none = Tu n’as aucun thème perso à supprimer.
settings-reset-themes-confirm-title = { $count ->
    [one] Réinitialiser les paramètres de l’éditeur et supprimer ton thème ?
   *[other] Réinitialiser les paramètres de l’éditeur et supprimer tes { $count } thèmes ?
}
settings-reset-themes-description = { $count ->
    [one] Remet les paramètres de l’éditeur comme la première fois et supprime pour de bon le thème que tu as créé ou collé : copie-le d’abord pour le garder. Tes sauvegardes et tes copies de sécurité restent telles quelles.
   *[other] Remet les paramètres de l’éditeur comme la première fois et supprime pour de bon les { $count } thèmes que tu as créés ou collés : copie d’abord ceux que tu veux garder. Tes sauvegardes et tes copies de sécurité restent telles quelles.
}
settings-reset-themes-confirm = Réinitialiser et supprimer
settings-about = À propos
settings-version = Version { $version }
settings-source = Code source sur GitHub
licences-open = Licences open source
licences-title = Licences open source
licences-description = L’éditeur est construit avec du code d’autres projets, sous leurs licences. D’abord le code adapté pour lui, puis chaque bibliothèque de l’éditeur, avec sa licence (ouvres-en une pour la lire).
settings-not-affiliated = Non affilié à SCS Software ni approuvé par SCS Software.

## Command palette

palette-open = Commandes…
palette-shortcut = Ctrl+K
settings-shortcut = Ctrl+,
palette-placeholder = Tape une commande ou une page…
palette-group-pages = Aller à
palette-group-actions = Actions
palette-group-app = Sauvegarde et application
palette-go = { $page }
palette-max-truck-skills = Toutes les compétences camion au maximum
palette-max-coach-skills = Toutes les compétences autocar au maximum
palette-all-adr = { $game ->
    [ats] Toutes les classes de marchandises dangereuses
   *[other] Toutes les classes de produits dangereux
}
palette-repair-trucks = Réparer tous les camions
palette-repair-coaches = Réparer tous les autocars
palette-repair-trailers = Réparer toutes les remorques
palette-refuel-all = Faire tous les pleins
palette-save = Enregistrer…
palette-buy-all-garages = Acheter tous les garages, tous grands
palette-upgrade-owned-garages = Agrandir les garages possédés
palette-discard = Abandonner les modifications
palette-theme = Basculer entre mode clair et mode sombre
report-problem = Signaler un problème…
support = Soutenir le développement
support-tip = L’éditeur te plaît ? Laisse un pourboire sur Buy Me a Coffee. S’ouvre dans ton navigateur.
thanks-title = L’éditeur te plaît ?
thanks-body = { $app } est gratuit. S’il t’a été utile, tu peux soutenir son développement avec un pourboire. Il ne te le demandera que cette fois.
thanks-close = Non merci
report-this = Signaler ce problème
report-description = Ouvre un nouveau ticket sur GitHub dans ton navigateur, avec la version de l’éditeur déjà remplie. Rien n’est envoyé tant que tu ne le publies pas.
crash-title = L’éditeur s’est fermé de façon inattendue la dernière fois
crash-body = Quelque chose s’est mal passé et il a dû s’arrêter. Tes sauvegardes n’ont pas été touchées : rien n’est écrit sans copie de sécurité. Le signaler ouvre un ticket GitHub avec ce qui s’est passé, que tu peux vérifier et publier.
crash-dismiss = Ignorer
palette-live-settings = Réglages de Live
palette-save-as-text = Afficher la sauvegarde en texte
palette-report = Signaler un problème sur GitHub

## Backups

backups = Copies de sécurité
backups-intro = Une copie de sécurité de l’emplacement est faite chaque fois que tu enregistres, et conservée hors des dossiers du jeu. En restaurer une copie d’abord ce qui s’y trouve maintenant, donc cela peut s’annuler aussi.
backups-none = Aucune copie de sécurité pour l’instant
backups-none-body = Une copie est faite la première fois que tu enregistres cet emplacement.
backup-made-at = Faite le { $time } (UTC)
backup-show = Afficher dans le dossier
backup-restore = Restaurer
restore-title = Restaurer « { $name } » depuis cette copie de sécurité ?
restore-body = { $changes ->
    [0] Ce qui est dans l’emplacement maintenant est d’abord copié par sécurité.
    [one] Ce qui est dans l’emplacement maintenant est d’abord copié par sécurité. Ta modification non enregistrée sera perdue.
   *[other] Ce qui est dans l’emplacement maintenant est d’abord copié par sécurité. Tes { $changes } modifications non enregistrées seront perdues.
}
restored-title = « { $name } » restaurée
restored-body = L’emplacement est rouvert tel qu’il était dans la copie de sécurité.
restore-failed = Impossible de restaurer « { $name } »

## Overview

amount-hint = Essaie 2,5m, 10k, +1m ou -500k.
company-section = Ton entreprise
profile-name = Nom du profil
company-name = Nom de l’entreprise
company-name-description = Le nom de ton entreprise et celui de ton profil, pour tout le profil : chaque sauvegarde qu’il contient. Ils sont conservés dans le fichier du profil, qui est copié par sécurité avant d’être écrit.
money = Argent
money-description = Le solde bancaire de ton entreprise.
money-label = Solde bancaire
experience = Expérience camion
experience-description = Ton niveau de chauffeur de camion.
experience-label = Points d’expérience camion
coach-experience = Expérience autocar
coach-experience-description = L’autocar est une carrière à part.
coach-experience-label = Points d’expérience autocar
experience-unit = XP
experience-amount = { $amount } XP
skills = Compétences camion
level-number = Niveau { $level }
level-progress = { $percent } % vers le niveau { $next }
level-progress-label = Progression vers le niveau suivant
level-step = { $count ->
    [one] { $count } niveau
   *[other] { $count } niveaux
}
coach-skills = Compétences autocar
coach-skills-description = Chaque compétence autocar monte jusqu’au niveau 3.
coach-services = Services d’autocar
coach-services-description = Ta carrière en autocar telle que les statistiques du jeu la montrent. Le jeu les calcule à partir des services qu’il a enregistrés, donc les passagers sont répartis entre eux.
coach-service-count = Services
coach-passengers = Passagers transportés
coach-average-satisfaction = Satisfaction moyenne
coach-best-satisfaction = Meilleure satisfaction
coach-distance = Distance en autocar
coach-stops = Arrêts de bus trouvés
coach-stops-found = { $found } sur { $count }
coach-perfect-satisfaction = Satisfaction parfaite
coach-perfect-satisfaction-tooltip = Les passagers de chaque service enregistré repartent pleinement satisfaits, donc la moyenne et la meilleure passent à 100 %.
coach-discover-stops = Découvrir tous les arrêts de bus
coach-discover-stops-tooltip = Marque chaque arrêt de bus de la carte comme trouvé, comme si tu étais passé à chacun.
coach-skill-longer-duties = Services plus longs
coach-skill-longer-duties-description = Plus d’arrêts par service
coach-skill-demanding-timetables = Plannings exigeants
coach-skill-demanding-timetables-description = Des horaires plus stricts qui rapportent plus d’XP
coach-skill-premium-service = Service premium
coach-skill-premium-service-description = Des passagers qui paient plus et pardonnent moins
coach-skill-cushioned-journey = Voyage confortable
coach-skill-cushioned-journey-description = Une conduite souple paie et rapporte plus
coach-skill-passenger-favourite = Chouchou des passagers
coach-skill-passenger-favourite-description = Une conduite sans faute augmente la satisfaction
coach-skill-ecodriving = Éco-conduite
coach-skill-ecodriving-description = Consomme moins de carburant
skills-description = Clique sur un niveau pour le définir. Clique à nouveau sur le plus haut niveau rempli pour le baisser.
skills-max = Toutes les compétences au maximum
skill-level = Niveau { $level }
skill-level-of = { $skill } : niveau { $level } sur { $max }
skill-long-distance = Longue distance
skill-long-distance-description = Débloque des missions sur de plus longs trajets
skill-high-value-cargo = Marchandises de grande valeur
skill-high-value-cargo-description = Des chargements précieux qui paient plus
skill-fragile-cargo = Marchandises fragiles
skill-fragile-cargo-description = Des chargements qui se cassent facilement
skill-just-in-time = Livraison urgente
skill-just-in-time-description = Des missions urgentes aux délais serrés
skill-ecodriving = Éco-conduite
skill-ecodriving-description = Consomme moins de carburant
adr = { $game ->
    [ats] Marchandise dangereuse
   *[other] Produits dangereux
}
adr-description = Les matières dangereuses que ton chauffeur peut transporter.
adr-all = Toutes les classes
adr-none = Aucune
adr-some = { $count } classes sur { $total }
adr-explosives = Explosifs
adr-gases = Gaz
adr-flammable-liquids = Liquides inflammables
adr-flammable-solids = Matières inflammables
adr-toxic = Matières toxiques
adr-corrosive = Matières corrosives
hq = Siège

## All data

all-data-intro = Chaque unité de la sauvegarde, et chaque valeur qu’elle contient. Choisis un type, puis une unité, puis une valeur à changer.
all-data-search = Rechercher dans chaque valeur, champ et unité
all-data-search-count = { $count ->
    [0] Aucun résultat
    [one] { $amount } résultat
   *[other] { $amount } résultats
}
all-data-search-more = Les { $count } premiers résultats
all-data-results = Résultats de la recherche
all-data-kinds = Types
all-data-units = Unités
all-data-values = Valeurs
all-data-filter = Filtrer les types
all-data-kind = Type
all-data-count = Unités
all-data-unit = Unité
all-data-field = Champ
all-data-value = Valeur
all-data-items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
all-data-pick-value = Choisis une valeur
all-data-apply = Appliquer
all-data-revert = Remettre l’ancienne
all-data-wrong-shape = Cette valeur contient { $expected } ; tapes-en une de cette forme (le texte garde ses guillemets).
all-data-view-values = Valeurs
all-data-view-text = Texte
all-data-text-intro = Le fichier tel que le jeu le lit, avec les changements pas encore enregistrés. Modifie-le puis applique, ou cherche dedans avec Ctrl+F.
all-data-text-game = La sauvegarde elle-même
all-data-text-info = Le résumé que montre la liste des sauvegardes du jeu : argent, niveau, DLC
all-data-text-label = { $file } en texte
all-data-save-copy = Enregistrer une copie…
all-data-save-copy-tooltip = Enregistre { $file } en fichier texte, à ouvrir dans un éditeur de texte ou à garder. La sauvegarde elle-même ne change pas.
all-data-copied = Copie de { $file } enregistrée
all-data-copy-failed = Impossible d’enregistrer une copie de { $file }
all-data-import-not-a-save = { $file } n’est pas un game.sii, un info.sii ni un profile.sii.
all-data-import-tooltip = Reprend les changements d’une copie du game.sii, de l’info.sii ou du profile.sii de cette sauvegarde (en texte, ou tel que le jeu l’écrit), à vérifier puis enregistrer.
all-data-import = Importer…
all-data-text-problem-login = La connexion World of Trucks ne peut pas être changée ici.
all-data-text-problem-empty = { $line ->
    [0] Un élément de { $field } n’a pas de valeur : il manque peut-être une ligne.
   *[other] Ligne { $line } : un élément de { $field } n’a pas de valeur : il manque peut-être une ligne.
}
all-data-text-problem-shape = { $line ->
    [0] { $field } contient { $expected } ; tape une valeur de ce genre (un texte garde ses guillemets).
   *[other] Ligne { $line } : { $field } contient { $expected } ; tape une valeur de ce genre (un texte garde ses guillemets).
}
all-data-text-problem-list = { $line ->
    [0] { $field } ne peut pas passer d’une valeur à une liste, ni l’inverse.
   *[other] Ligne { $line } : { $field } ne peut pas passer d’une valeur à une liste, ni l’inverse.
}
all-data-text-problem-fields = { $line ->
    [0] Les champs de { $unit } ne correspondent pas à la sauvegarde : on ne peut pas en ajouter, en retirer, en renommer ou en déplacer.
   *[other] Ligne { $line } : les champs de { $unit } ne correspondent pas à la sauvegarde : on ne peut pas en ajouter, en retirer, en renommer ou en déplacer.
}
all-data-text-problem-units = { $line ->
    [0] Les unités ne correspondent pas à celles de cette sauvegarde. On ne peut pas en ajouter, en retirer ou en déplacer ici, et une copie peut venir d’une autre sauvegarde, ou d’avant un nouvel enregistrement du jeu.
   *[other] Ligne { $line } : les unités ne correspondent pas à celles de cette sauvegarde. On ne peut pas en ajouter, en retirer ou en déplacer ici, et une copie peut venir d’une autre sauvegarde, ou d’avant un nouvel enregistrement du jeu.
}
all-data-text-problem-unreadable = { $line ->
    [0] Le texte ne se lit pas comme une sauvegarde : il manque peut-être une accolade, deux-points ou un guillemet.
   *[other] La ligne { $line } ne se lit pas comme une partie de sauvegarde : il manque peut-être une accolade, deux-points ou un guillemet.
}
all-data-text-overridden = { $count ->
    [one] Une valeur que tu as tapée est aussi fixée par un autre changement (comme Tout au max), qui l’emporte. Annule ce changement pour garder la tienne.
   *[other] { $count } valeurs que tu as tapées sont aussi fixées par d’autres changements (comme Tout au max), qui l’emportent. Annule ces changements pour garder les tiennes.
}
all-data-text-applied = { $count ->
    [one] Un changement tiré du texte, dans la liste des changements à enregistrer.
   *[other] { $count } changements tirés du texte, dans la liste des changements à enregistrer.
}
all-data-text-same = Aucune différence avec la sauvegarde.
all-data-text-busy = Applique ou annule d’abord tes modifications.
all-data-text-apply-tooltip = Transforme ce que tu as changé en changements à enregistrer, vérifiés comme dans Valeurs. Rien n’est écrit avant que tu enregistres.
all-data-text-discard = Annuler les modifications
all-data-text-edited = Pas encore appliqué
all-data-text-profile = Le profil : nom de l’entreprise et du profil, visage, mods. Pour chaque sauvegarde du profil
all-data-text-intro-profile = Commun à toutes les sauvegardes du profil, et montré sans ta connexion World of Trucks. Modifie-le puis applique, ou cherche dedans avec Ctrl+F.
shape-bool = true ou false
shape-number = un nombre
shape-text = du texte entre guillemets
shape-id = un identifiant ou un nom
shape-vector = des nombres entre parenthèses
shape-value = une valeur

## Map

map-summary = { $visited } villes visitées sur { $count }
map-visit-all = Visiter toutes les villes
map-visit-all-tooltip = Marque chaque ville comme visitée, comme si tu avais traversé chacune.
map-visits = { $count ->
    [0] Non visitée
    [one] { $count } fois
   *[other] { $count } fois
}
column-visits = Visitée
map-table = Villes
map-dealers = Concessionnaires
map-recruitments = Agences de recrutement
map-dealers-summary = { $unlocked } sur { $count ->
    [one] { $count } concessionnaire
   *[other] { $count } concessionnaires
}
map-recruitments-summary = { $unlocked } sur { $count ->
    [one] { $count } agence de recrutement
   *[other] { $count } agences de recrutement
}
map-unlocked-count = { $count } débloqués
map-unlocked-of = { $unlocked } débloqués sur { $count }
map-unlock-dealers = Débloquer tous les concessionnaires
buy-online = Achat de camions en ligne
buy-online-locked = Verrouillé
buy-online-unlocked = Débloqué
map-unlock-dealers-tooltip = Débloque le concessionnaire de chaque ville qui en a un, comme si tu étais passé devant chacun.
map-unlock-recruitments = Débloquer toutes les agences
map-unlock-recruitments-tooltip = Débloque l’agence de recrutement de chaque ville qui en a une, comme si tu étais passé devant chacune.
map-needs-game = Débloquer les concessionnaires et les agences nécessite le jeu installé sur ce PC : ses données disent quelles villes en ont.
map-agencies-reading = Les villes qui ont une agence de recrutement sont lues dans la carte du jeu, un instant après le reste de ses données.
column-dealer = Concessionnaire
column-recruitment = Agence de recrutement
map-place-unlocked = Débloqué
map-place-locked = Pas encore trouvé
city-place-missing = Aucun dans cette ville
city-place-unknown = Inconnu
city-visit = Marquer comme visitée
city-visit-tooltip = Marque la ville comme visitée, comme si tu l’avais traversée.
city-unlock = Débloquer
city-unlock-tooltip = Le débloque, comme si tu étais passé devant.
city-unvisit = Marquer comme non visitée
city-unvisit-tooltip = Marque la ville comme jamais visitée, comme sur un nouveau profil. Le jeu la compte à nouveau la prochaine fois que tu la traverses.
city-lock = Verrouiller
city-lock-tooltip = Le verrouille à nouveau, comme si tu n’étais jamais passé devant.
city-open-garage = Ouvrir
city-show-on-map = Afficher sur la carte

## Garages

garages = Garages
garages-before = Comme avant
garages-after = { $bought ->
    [0] { $upgraded ->
        [one] { $upgraded } agrandi
       *[other] { $upgraded } agrandis
    }
    [one] { $upgraded ->
        [0] { $bought } acheté, grand
       *[other] { $bought } acheté et { $upgraded } agrandis, tous grands
    }
   *[other] { $upgraded ->
        [0] { $bought } achetés, tous grands
       *[other] { $bought } achetés et { $upgraded } agrandis, tous grands
    }
}
garages-summary = { $count ->
    [one] { $count } ville
   *[other] { $count } villes
} · { $owned } possédés · { $large } grands
garages-upgrade-owned = Agrandir les possédés
garages-upgrade-owned-tooltip = Rend grand chaque garage que tu possèdes : 5 camions et 5 chauffeurs.
garages-buy-all = Tout acheter
garages-buy-all-tooltip = Achète le garage de chaque ville, tous grands.
garage-not-owned = Non possédé
garage-large = Grand
garage-slots = { $count ->
    [one] { $count } place
   *[other] { $count } places
}
garage-filled = { $filled } sur { $slots }
column-city = Ville
column-garage-size = Garage
column-trucks = Camions
column-drivers = Chauffeurs
garages-table = Garages

## Drivers

drivers-summary = { $count ->
    [0] Aucun chauffeur embauché pour l’instant
    [one] { $count } chauffeur
   *[other] { $count } chauffeurs
} · { $maxed ->
    [0] aucun au maximum
   *[other] { $maxed } au maximum
}
drivers-max-all = Tous les chauffeurs au maximum
drivers-max-all-tooltip = { $game ->
    [ats] Chaque compétence à son plus haut niveau et toutes les classes de marchandises dangereuses, pour chaque chauffeur embauché.
   *[other] Chaque compétence à son plus haut niveau et toutes les classes de produits dangereux, pour chaque chauffeur embauché.
}
drivers-maxed = { $count ->
    [one] { $count } chauffeur mis au maximum
   *[other] { $count } chauffeurs mis au maximum
}
column-hometown = Ville d’origine
column-location = Actuellement à
column-experience = Expérience
column-skills = Compétences
column-adr = { $game ->
    [ats] Marchandise dangereuse
   *[other] Produits dangereux
}
drivers-table = Chauffeurs
skills-short = { $long } · { $value } · { $fragile } · { $urgent } · { $eco }
adr-count = { $count } sur { $total }

## Fleet

fleet-trucks = { $count ->
    [one] { $amount } camion
   *[other] { $amount } camions
}
fleet-worn = { $count ->
    [0] tous en bon état
    [one] { $amount } à réparer
   *[other] { $amount } à réparer
}
fleet-coaches = { $count ->
    [one] { $amount } autocar
   *[other] { $amount } autocars
}
fleet-tab-trucks = Camions · { $count }
fleet-tab-coaches = Autocars · { $count }
fleet-summary = { $vehicles } · { $worn }
fleet-none = Pas encore de camion à toi
fleet-none-body = Ajoutes-en un ici, ou achètes-en un chez un concessionnaire dans le jeu.
fleet-none-trailers = Pas encore de remorque à toi
fleet-none-trailers-body = Ajoutes-en une ici, ou achètes-en une chez un vendeur de remorques dans le jeu.
repair-all = Tout réparer
repairs = Réparations
repairs-before = Usé
repairs-after = { $count ->
    [one] { $count } véhicule réparé
   *[other] { $count } véhicules réparés
}
column-truck = Modèle
column-plate = Plaque
column-garage = Garage
column-odometer = Kilométrage
column-wear = Usure
repair = Réparer
refuel-all = Faire tous les pleins
refuel-all-tooltip = Remplit le réservoir de chaque camion ou autocar de cette liste.
column-fuel = Carburant
vehicle-in-use = En route
vehicle-parked = Garé à { $city }
fuel = Carburant
fuel-before = Comme avant
fuel-after = { $count ->
    [one] { $count } plein fait
   *[other] { $count } pleins faits
}
fleet-trailers = { $count ->
    [one] { $amount } remorque
   *[other] { $amount } remorques
}
fleet-tab-trailers = Remorques · { $count }
no-garage = Sans garage
percent = { $amount } %
amount-with-unit = { $amount } { $unit }
unit-km = km
unit-mi = mi
unit-kg = kg
unit-lb = lb
unit-t = t
trucks-table = Véhicules
unknown-truck = Modèle inconnu

# Moving trucks and drivers; the current job
move-garage-full = { $city } · complet
move-what-truck = { $model } · { $plate }
move-what-driver = Chauffeur venant de { $city }
driver-truck = Camion
driver-truck-none = Pas de camion
driver-truck-open = Ouvrir le camion
garage-driver-open = Ouvrir le chauffeur
move-hint = Choisis un autre garage pour l’y déplacer.
move-with-driver = Son chauffeur le suit.
move-with-truck = Son camion le suit.
move-no-room = Aucun autre garage n’a de place libre. Achètes-en un ou agrandis-en un dans Garages.
move-is-players = C’est toi qui le conduis : il va là où tu l’emmènes.
current-job = Mission en cours
current-job-summary = { $cargo } vers { $city }
current-job-no-deadline = Sans délai
current-job-cancelled = Annulée
current-job-deadline = Délai
current-job-late = En retard
current-job-remove-deadline = Supprimer le délai
current-job-cancel = Annuler la mission
current-job-redirect = Changer la destination…
current-job-redirect-tip = L'envoyer à une autre entreprise, ou là où la mission a commencé.
current-job-redirect-unavailable = Ce type de mission ne peut être modifié que dans le jeu.
current-job-destination = Destination
job-destination-title = Changer la destination
job-destination-description = Choisis l'entreprise où livrer. Le fret, la remorque et la paie ne changent pas. Choisis le point de départ pour terminer la mission sans quitter le site.
job-destination-start = Point de départ : { $company }, { $city }
current-job-cancelled-note = Annulée quand tu enregistres, sans frais d’annulation. Annuler (Ctrl+Z) la ramène.
current-job-freight-market = Vient des offres de traction, avec ton camion et la remorque de l’entreprise. L’annuler ici ne coûte rien.
current-job-external = Une mission externe, avec ton camion et la remorque de l’entreprise. L’annuler ici ne coûte rien.
current-job-quick-job = Une mission rapide avec le camion de l’entreprise. L’éditeur ne peut pas encore les annuler : annule-la dans le jeu.
current-job-own-trailer = Une mission des offres de fret avec ta propre remorque. L’éditeur ne peut pas encore les annuler : annule-la dans le jeu.
current-job-special = Un convoi exceptionnel. L’éditeur ne peut pas les annuler : annule-le dans le jeu.

# Removing from the company; roads
remove-truck = Retirer le camion
remove-trailer = Retirer la remorque
remove-driver = Retirer le chauffeur
remove-garage = Retirer le garage
remove-tooltip = Le retire de ton entreprise quand tu enregistres. Contrairement à une vente dans le jeu, tu ne reçois pas d’argent. Annuler (Ctrl+Z) le ramène.
remove-why-yours = C’est toi qui le conduis : il reste.
remove-why-your-trailer = Tu tractes cette remorque : elle reste.
remove-why-has-driver = Un chauffeur conduit ce camion. Retire d’abord le chauffeur, ou déplace-le.
remove-why-in-use = Cette remorque sert à la mission en cours.
remove-why-headquarters = C’est ton siège social. Fais d’abord d’un autre garage ton siège social.
remove-why-not-empty = Déplace ou retire d’abord ses camions, chauffeurs et remorques.
remove-why-unknown = Les listes de cette sauvegarde n’ont pas une forme que l’éditeur connaît (une version du jeu plus récente ?), donc il ne devine pas.
removal-before = Dans ton entreprise
removal-after = Retiré
copy-to-garage = Copier dans un garage
copy-tooltip = En ajoute une copie à ton entreprise quand tu enregistres, dans le garage que tu choisis : mêmes pièces, même peinture et même usure, et sa propre plaque. Annuler (Ctrl+Z) la retire.
copy-no-room = Aucun de tes garages n’a de place pour un de plus : achètes-en un ou agrandis-en un dans Garages, ou libère une place.
copy-change = Nouvelle copie
copy-change-before = Aucune
buy-truck = Ajouter un camion…
buy-truck-title = Ajouter un camion
buy-truck-description = Ajoute un camion neuf à ton entreprise quand tu enregistres, tel que les concessionnaires du jeu le vendent tout prêt, dans un garage avec une place libre. Rien n’est payé : ton argent ne change pas. Annuler (Ctrl+Z) le retire.
buy-truck-model = Camion
buy-truck-option = { $chassis } · { $engine } · { $price }
buy-button = Ajouter
buy-truck-added = Camion ajouté : il rejoint ton entreprise quand tu enregistres.
buy-truck-choose = Choisis un camion et un garage.
buy-reading = Lecture des concessionnaires du jeu…
buy-needs-game = Les camions et les remorques viennent des concessionnaires du jeu, ce qui nécessite le jeu installé sur ce PC (voir Paramètres du jeu).
buy-truck-no-room = Aucun de tes garages n’a de place libre pour un camion : achètes-en un ou agrandis-en un dans Garages, ou libère une place.
buy-change = Nouveau camion
buy-change-many = { $count } à { $place }
buy-trailer = Ajouter une remorque…
buy-trailer-title = Ajouter une remorque
buy-trailer-description = Ajoute une remorque neuve à ton entreprise quand tu enregistres, telle que le vendeur de remorques du jeu la propose toute prête, dans un garage qui a de la place. Rien n’est payé : ton argent ne change pas. Annuler (Ctrl+Z) la retire.
buy-trailer-model = Remorque
buy-trailer-option = { $chassis } · { $price }
buy-trailer-option-train = { $chassis } · train routier de { $count } · { $price }
buy-trailer-added = Remorque ajoutée : elle rejoint ton entreprise quand tu enregistres.
buy-trailer-choose = Choisis une remorque et un garage.
buy-trailer-no-room = Aucun de tes garages n’a de place pour une remorque de plus (un garage en contient autant qu’il a de places de camion) : achètes-en un ou agrandis-en un dans Garages.
buy-trailer-change = Nouvelle remorque
buy-coach = Ajouter un autocar…
buy-coach-title = Ajouter un autocar
buy-coach-description = Ajoute un autocar neuf à tes autocars quand tu enregistres, tel que le concessionnaire d’autocars du jeu le vend tout prêt. Rien n’est payé : ton argent ne change pas. Annuler (Ctrl+Z) le retire.
buy-coach-model = Autocar
buy-coach-added = Autocar ajouté : il rejoint tes autocars quand tu enregistres.
buy-coach-choose = Choisis un autocar.
buy-coach-change = Nouvel autocar
hire-driver = Ajouter un chauffeur…
hire-driver-title = Ajouter un chauffeur
hire-driver-description = Ajoute à ton entreprise, quand tu enregistres, un des chauffeurs que cette sauvegarde propose encore à l’embauche, dans un garage avec une place de chauffeur libre. Rien n’est payé : ton argent ne change pas. Annuler (Ctrl+Z) le retire.
hire-driver-option = { $levels ->
    [0] Aucun niveau de compétence
    [one] { $levels } niveau de compétence
   *[other] { $levels } niveaux de compétence
} · { $experience } XP
hire-driver-skill = { $skill } { $level }
hire-driver-hazard = { $game ->
    [ats] Marchandise dangereuse : { $classes }
   *[other] Produits dangereux : { $classes }
}
hire-driver-no-skills = Pas encore de compétences
hire-driver-added = Chauffeur ajouté : il rejoint ton entreprise quand tu enregistres.
hire-driver-choose = Choisis un garage et un chauffeur.
hire-driver-no-room = Aucun de tes garages n’a de place de chauffeur libre : achètes-en un ou agrandis-en un dans Garages, ou libère une place.
hire-driver-none-left = Plus aucun chauffeur à ajouter : tous ceux que cette sauvegarde propose à l’embauche sont déjà dans ton entreprise.
hire-driver-garage-full = Ce garage n’a pas de place de chauffeur libre.
hire-driver-quick = Ajouter un chauffeur
hire-driver-quick-tooltip = Ajoute à ce garage, quand tu enregistres, le chauffeur le plus compétent encore à l’embauche. Rien n’est payé. Annuler (Ctrl+Z) le retire. Pour choisir toi-même le chauffeur, utilise Ajouter un chauffeur… dans Chauffeurs.
truck-driver = Chauffeur
truck-driver-none = Pas de chauffeur
truck-driver-you = Toi
hire-driver-for-truck-tooltip = Quand tu enregistres, le chauffeur le plus compétent encore à l’embauche conduit ce camion. Rien n’est payé. Annuler (Ctrl+Z) le retire.
hire-fill = Remplir les garages
hire-fill-tooltip = Ajoute un chauffeur à chaque place de chauffeur libre quand tu enregistres, les plus compétents aux camions qui n’en ont pas ({ $count } à ajouter). Rien n’est payé. Annuler (Ctrl+Z) les retire.
hire-fill-done = { $count ->
    [one] { $count } chauffeur ajouté : il rejoint ton entreprise quand tu enregistres.
   *[other] { $count } chauffeurs ajoutés : ils rejoignent ton entreprise quand tu enregistres.
}
hire-fill-ran-out = Des places restent libres : cette sauvegarde n’a plus de chauffeurs à l’embauche.
hire-fill-these = Remplir de chauffeurs
hire-fill-these-tooltip = Ajoute un chauffeur à chaque place de chauffeur libre ici quand tu enregistres, les plus compétents aux camions qui n’en ont pas. Rien n’est payé. Annuler (Ctrl+Z) les retire.
hire-fill-these-no-room = Il n’y a pas de place de chauffeur libre à remplir ici.
buy-fill = Remplir de camions…
buy-fill-title = Remplir de camions
buy-fill-description = Ajoute le camion que tu choisis à chaque place de camion libre ici quand tu enregistres, tel que les concessionnaires du jeu le vendent tout prêt, chacun avec sa propre plaque. Rien n’est payé : ton argent ne change pas. Annuler (Ctrl+Z) les retire.
buy-fill-count = { $trucks ->
    [one] { $trucks } camion
   *[other] { $trucks } camions
} dans { $garages ->
    [one] { $garages } garage
   *[other] { $garages } garages
}
buy-fill-added = { $count ->
    [one] { $count } camion ajouté : il rejoint ton entreprise quand tu enregistres.
   *[other] { $count } camions ajoutés : ils rejoignent ton entreprise quand tu enregistres.
}
buy-fill-no-room = Il n’y a pas de place de camion libre à remplir ici.
buy-fill-choose = Choisis un camion.
hire-change = Nouveaux chauffeurs
hire-change-after = { $count ->
    [one] { $count } chauffeur
   *[other] { $count } chauffeurs
}
coach-change-after = Tes autocars
fleet-none-coaches = Pas encore d’autocar à toi
fleet-none-coaches-body = Ajoutes-en un ici, ou achètes-en un chez le concessionnaire d’autocars dans le jeu.
copy-coach = Copier l’autocar
copy-coach-tooltip = En ajoute une copie à tes autocars quand tu enregistres : mêmes pièces, même peinture et même usure, et sa propre plaque. Annuler (Ctrl+Z) la retire.
change-career = Carrière
change-you = Toi
change-cities = Villes
change-wear = Usure : { $part }
change-on = Activé
changes-none = Rien ne diffère de la sauvegarde sur le disque.
roads-what = Routes visitées
roads-count = { $count ->
    [one] { $amount } tronçon de route
   *[other] { $amount } tronçons de route
}
roads-none = Aucune
map-forget-roads = Oublier les routes visitées
map-forget-roads-tooltip = Les routes découvertes de la carte repartent de zéro, comme sur un nouveau profil. Les villes que tu as visitées restent visitées.
map-discover-roads = Découvrir toutes les routes
map-discover-roads-tooltip = Marque chaque route et chaque carrefour de la carte comme parcourus, les tiens et ceux de tes DLC de carte, lus dans la carte du jeu. Les villes où tu n’es pas allé restent non visitées.
map-discover-roads-needs-game = Nécessite le jeu installé sur ce PC : sa carte dit où sont les routes.
map-discover-roads-confirm-title = Découvrir toutes les routes ?
map-discover-roads-confirm-body = Chaque route et chaque carrefour de la carte, les tiens et ceux de tes DLC de carte, sont marqués comme parcourus. Le jeu peut compter ces routes pour ses succès{ $game ->
    [ats] {""}
   *[other] , comme Pathfinder (40 000 km de routes découvertes)
}, mais on ne sait pas s’il le fait, ni quand. Annuler (Ctrl+Z) revient en arrière tant que tu n’as pas enregistré, et la sauvegarde est d’abord copiée par sécurité.
map-view-driven = Parcourues
map-view-not-driven = Pas encore parcourues
map-view-undrivable = Routes non praticables
map-view-hide-undrivable = Masquer les routes non praticables
map-view-truck = Ton camion
map-view-as-dots = Routes en points
map-view-garages = Tes garages
map-view-names = Noms des villes
map-view-hide = Clique pour masquer
map-view-show = Clique pour afficher
map-view-drawing = Dessin de la carte…
map-view-needs-game = Nécessite le jeu installé sur ce PC : la carte vient de ses fichiers.
map-view-hint = Molette pour zoomer, glisser pour déplacer, cliquer pour ouvrir
map-view-zoom-in = Zoom avant
map-view-zoom-out = Zoom arrière
map-view-fit = Toute la carte
map-view-find = Trouver une ville…

# Truck and trailer details
plate-colours = Couleurs de la plaque
plate-colours-pick = Choisir…
plate-world-of-trucks = Ton camion porte toujours ta plaque World of Trucks : le jeu la met sur le camion qui est le tien à chaque chargement d’une sauvegarde. Change-la sur World of Trucks : My page → Profile customization (Game default rend la plaque au jeu).
plate-plain = La plaque du jeu
plate-black-on-yellow = Noir sur jaune
plate-black-on-white = Noir sur blanc
plate-white-on-black = Blanc sur noir
plate-white-on-blue = Blanc sur bleu
plate-white-on-red = Blanc sur rouge
plate-white-on-green = Blanc sur vert
plate-gold-on-black = Or sur noir
plate-custom = Autres couleurs
truck-engine = Moteur
truck-transmission = Transmission
truck-part-pick = Choisir…
truck-part-loading = Lecture du jeu…
preview-needs-game = La vue 3D a besoin du jeu installé sur ce PC.
preview-unknown = Impossible d'afficher ce véhicule en 3D. Il vient d'un mod, ou d'un DLC que tu n'as pas installé.
preview-label = Vue 3D. Les flèches font tourner, + et − zooment.
preview-hint = Glisse pour tourner. Clique, puis utilise la molette pour zoomer.
preview-hint-large = Glisse pour tourner, utilise la molette pour zoomer
preview-title = Vue 3D
preview-large = Vue agrandie
preview-missing = { $count ->
    [one] Une pièce n'est pas affichée. Elle vient d'un mod, ou d'un DLC que tu n'as pas installé.
   *[other] { $count } pièces ne sont pas affichées. Elles viennent d'un mod, ou d'un DLC que tu n'as pas installé.
}
parts-title = Pièces
parts-title-of = Pièces : { $name }
parts-area = Zone
parts-none = Aucune
parts-other-dlcs = Il y a d'autres pièces dans des DLC que cette sauvegarde n'a pas : { $dlcs }
parts-change = Changer les pièces…
parts-change-tip = Change les pare-chocs, les feux, les roues et plus encore.
parts-needs-game = A besoin du jeu installé sur ce PC.
parts-area-bumpers = Pare-chocs et barres
parts-area-front = Avant et calandre
parts-area-lights = Éclairage
parts-area-roof = Toit
parts-area-mirrors = Rétroviseurs
parts-area-cab = Portes et côtés de la cabine
parts-area-fenders = Ailes et bavettes
parts-area-sides = Jupes latérales et réservoirs
parts-area-exhausts = Échappements
parts-area-rear = Arrière
parts-area-front-wheels = Roues avant
parts-area-rear-wheels = Roues arrière
parts-area-interior = Dans la cabine
parts-area-decorations = Décorations
parts-area-other = Autre
parts-slot-front-bumper = Pare-chocs avant
parts-slot-rear-bumper = Pare-chocs arrière
parts-slot-bumper-bar = Barre de pare-chocs
parts-slot-front-bar = Barre avant
parts-slot-bull-bar = Pare-buffle
parts-slot-air-dam = Spoiler avant
parts-slot-headlight-guards = Protections de phares
parts-slot-side-sensor = Capteur latéral
parts-slot-grille = Calandre
parts-slot-lower-grille = Calandre inférieure
parts-slot-grille-insert = Insert de calandre
parts-slot-lower-grille-insert = Insert de calandre inférieur
parts-slot-grille-trim = Baguette de calandre
parts-slot-lower-grille-trim = Baguette de calandre inférieure
parts-slot-windscreen-bar = Barre sous le pare-brise
parts-slot-windscreen-trim = Garniture de pare-brise
parts-slot-front-logo = Logo avant
parts-slot-lower-front-logo = Logo avant inférieur
parts-slot-front-badge = Emblème avant
parts-slot-front-banner = Bannière avant
parts-slot-front-trim = Garniture avant
parts-slot-front-equipment = Équipement avant
parts-slot-hood = Capot
parts-slot-hood-ornament = Mascotte de capot
parts-slot-stone-guard = Pare-pierres
parts-slot-bug-deflector = Déflecteur d'insectes
parts-slot-fender-guards = Protections d'ailes
parts-slot-headlights = Phares
parts-slot-bumper-lights = Feux de pare-chocs
parts-slot-grille-lights = Feux de calandre
parts-slot-upper-lights = Feux avant supérieurs
parts-slot-turn-signals = Clignotants
parts-slot-rear-lights = Feux arrière
parts-slot-beacon = Gyrophare
parts-slot-chassis-beacon = Gyrophare de châssis
parts-slot-roof-marker-lights = Feux de gabarit du toit
parts-slot-side-marker-lights = Feux de gabarit latéraux
parts-slot-side-reflectors = Réflecteurs latéraux
parts-slot-sun-visor = Pare-soleil
parts-slot-roof-bar = Barre de toit
parts-slot-roof-fairing = Carénage de toit
parts-slot-roof-deflector = Déflecteur de toit
parts-slot-roof-window = Fenêtre de toit
parts-slot-left-horn = Klaxon gauche
parts-slot-right-horn = Klaxon droit
parts-slot-horns = Klaxons
parts-slot-side-mirrors = Rétroviseurs latéraux
parts-slot-front-mirror = Rétroviseur avant
parts-slot-kerb-mirror = Rétroviseur de trottoir
parts-slot-left-front-mirror = Rétroviseur avant gauche
parts-slot-right-front-mirror = Rétroviseur avant droit
parts-slot-mirror-guards = Protections de rétroviseurs
parts-slot-inside-mirror = Rétroviseur intérieur
parts-slot-door-handles = Poignées de porte
parts-slot-steps = Marchepieds
parts-slot-cab-steps = Marchepieds de cabine
parts-slot-doors = Portes
parts-slot-side-panels = Panneaux latéraux
parts-slot-side-badge = Emblème latéral
parts-slot-side-logo = Logo latéral
parts-slot-power-badge = Emblème de puissance
parts-slot-side-deflectors = Déflecteurs latéraux
parts-slot-corner-deflectors = Déflecteurs d'angle
parts-slot-side-trim = Baguettes latérales
parts-slot-decals = Autocollants
parts-slot-warning-sticker = Autocollant d'avertissement
parts-slot-handrails = Mains courantes
parts-slot-windscreen = Pare-brise
parts-slot-air-filters = Filtres à air
parts-slot-air-intake = Prise d'air
parts-slot-air-filter-cover = Couvercle de filtre à air
parts-slot-front-fenders-cab = Ailes avant, cabine
parts-slot-front-fenders-chassis = Ailes avant, châssis
parts-slot-rear-fenders = Ailes arrière
parts-slot-rear-fender-tops = Ailes arrière, dessus
parts-slot-front-mudflaps = Bavettes avant
parts-slot-rear-mudflaps = Bavettes arrière
parts-slot-mudflaps = Bavettes
parts-slot-mudguards = Garde-boue
parts-slot-side-skirts = Jupes latérales
parts-slot-side-skirt-bars = Barres de jupes latérales
parts-slot-side-skirt-holders = Supports de jupes latérales
parts-slot-fuel-tank = Réservoir
parts-slot-air-tank = Réservoir d'air
parts-slot-exhaust = Échappement
parts-slot-left-exhaust = Échappement gauche
parts-slot-middle-exhaust = Échappement central
parts-slot-right-exhaust = Échappement droit
parts-slot-chassis-cover = Cache-châssis
parts-slot-trailer-cables = Câbles de remorque
parts-slot-headache-rack = Protège-cabine
parts-slot-back-of-cab = Arrière de la cabine
parts-slot-rear-window = Lunette arrière
parts-slot-rear-panel = Panneau arrière
parts-slot-rear-badge = Emblème arrière
parts-slot-rear-logo = Logo arrière
parts-slot-destination-sign = Girouette
parts-slot-tyres = Pneus
parts-slot-rims = Jantes
parts-slot-hubs = Moyeux
parts-slot-wheel-nuts = Écrous de roue
parts-slot-wheel-covers = Enjoliveurs
parts-slot-steering-wheel = Volant
parts-slot-driver-seat = Siège conducteur
parts-slot-passenger-seat = Siège passager
parts-slot-passenger-seats = Sièges passagers
parts-slot-carpet = Tapis
parts-slot-curtains = Rideaux
parts-slot-windscreen-curtain = Rideau de pare-brise
parts-slot-door-trim = Garniture de porte
parts-slot-window-trim = Garniture de fenêtre
parts-slot-interior-trim = Garniture intérieure
parts-slot-display = Écran
parts-slot-lit-sign = Enseigne lumineuse
parts-slot-interior-lights = Éclairage intérieur
parts-slot-dashboard-space = Place pour des objets sur le tableau de bord
parts-slot-cup-holders = Porte-gobelets
parts-slot-windscreen-space = Place pour des objets sur le pare-brise
parts-slot-phone = Téléphone ou GPS
parts-slot-cabinet = Placard
parts-slot-in-cup-holder = Dans le porte-gobelet
parts-slot-pillow = Oreiller
parts-slot-windscreen-sign = Enseigne de pare-brise
parts-slot-on-air-vent = Sur l'aérateur
parts-slot-on-bed = Sur le lit
parts-slot-large-item = Grand objet
parts-slot-small-item = Petit objet
parts-slot-on-seat = Sur le siège
parts-slot-on-dashboard = Sur le tableau de bord
parts-slot-hanging = Décoration suspendue
parts-slot-left-flag = Drapeau gauche
parts-slot-right-flag = Drapeau droit
parts-slot-front-left-flag = Drapeau avant gauche
parts-slot-front-right-flag = Drapeau avant droit
parts-slot-other = Autre pièce
outfit-change = Pièces et peinture
outfit-before = Les siennes
outfit-after = Copiées
outfit-copy = Copier les pièces et la peinture
outfit-copy-tooltip = Colle-les ensuite sur un autre véhicule du même modèle, dans cette sauvegarde ou une autre.
outfit-wear = Coller les pièces et la peinture
outfit-paste = Coller
outfit-wear-tooltip = Remplace ses pièces et sa peinture par celles que tu as copiées.
outfit-why-none = Copie d'abord les pièces et la peinture d'un autre véhicule du même modèle.
outfit-why-model = Ce que tu as copié vient d'un autre modèle.
outfit-why-format = Ce que tu as copié vient d'une sauvegarde faite avec une autre version du jeu.
outfit-why-dlc = Ce que tu as copié utilise un DLC que cette sauvegarde n'a pas.
outfit-copied = Pièces et peinture copiées
paint = Peinture
paint-job = Peinture
paint-job-pick = Choisis une peinture
paint-base = Couleur de base
paint-colour-1 = Première couleur
paint-colour-2 = Deuxième couleur
paint-colour-3 = Troisième couleur
paint-locked = Les couleurs de cette peinture sont fixées par le jeu.
saved-colours = Couleurs enregistrées
saved-colours-count = { $count ->
    [0] Aucune
    [one] { $count } couleur
   *[other] { $count } couleurs
}
saved-colours-open = Couleurs enregistrées…
saved-colours-description = Les couleurs enregistrées dans l’écran de peinture du jeu, pour toute l’entreprise : 8, chacune jusqu’à quatre couleurs (le jeu enregistre ensemble les couleurs d’une peinture ; une couleur seule utilise la première). Elles apparaissent en choix rapides dans la peinture de chaque véhicule.
saved-colours-slot = Couleur enregistrée { $slot }
saved-colours-colour = Couleur enregistrée { $slot }, couleur { $colour }
saved-colours-copy = Copier en texte
saved-colours-copy-tooltip = Copie les couleurs en texte à partager : #RRGGBB pour chaque couleur enregistrée, les couleurs d’un ensemble jointes par /.
saved-colours-copied = Couleurs copiées
saved-colours-paste = Coller le texte
saved-colours-paste-tooltip = Prend dans le presse-papiers des couleurs partagées en texte (#RRGGBB, un ensemble joint par /, - pour une vide), à partir de la première couleur enregistrée.
saved-colours-not-colours = Le presse-papiers ne contient pas de couleurs en texte : #RRGGBB pour chaque couleur enregistrée, séparées par des espaces.
truck-badge = Badge latéral
truck-remove-badge = Le retirer
truck-remove-badge-tooltip = Enlève le badge du moteur des côtés de la cabine (le badge à l’avant reste).
trailer-load = Chargement
trailer-cargo = Marchandises
trailer-empty-weight = Poids à vide
trailer-countries = { $game ->
    [ats] États
   *[other] Pays
}
trailer-everywhere = Partout
trailer-allow-everywhere = Autoriser partout
edit-restricted = { $game ->
    [ats] Certains États seulement
   *[other] Certains pays seulement
}
edit-unrestricted = Partout
edit-fuel = { $percent } % de carburant
edit-badge = Avec le badge latéral
edit-no-badge = Sans badge latéral
edit-plate = { $plate } · { $colours }
edit-wear = { $part } : usure { $percent } %

# Profile tools
profile-tools-open = Outils du profil…
profile-tools-title = Profil « { $name } »
profile-tools-backup = Faire une copie de sécurité du profil
profile-tools-backup-description = Une copie de tout le profil (chaque sauvegarde, ses photos et ses paramètres), conservée avec les autres copies de sécurité.
profile-tools-backup-now = Copier maintenant
profile-tools-backed-up = Copie de sécurité faite ({ $size } Mo).
profile-tools-copy = Faire une copie
profile-tools-copy-description = Un second profil avec tout ce que contient celui-ci, sous un nouveau nom. Il est créé sur ce PC (Steam Cloud ne montre que les profils créés par le jeu), et sans ta connexion World of Trucks : associe-le dans le jeu si tu veux.
profile-tools-copy-suggestion = { $name } copie
profile-tools-copy-now = Faire la copie
profile-tools-copied = « { $name } » créé. Il est dans la liste des profils du jeu.
profile-tools-copy-name-empty = Donne un nom à la copie.
profile-tools-copy-name-taken = Il y a déjà un profil avec ce nom.
profile-tools-copy-no-documents = Le dossier du jeu dans Documents est introuvable. Lance le jeu une fois, puis réessaie.
profile-tools-settings = Copier les paramètres
profile-tools-settings-description = Les options graphiques, de commandes et de jeu de ce profil, par-dessus celles d’un autre profil. Les paramètres de l’autre profil sont d’abord copiés par sécurité.
profile-tools-settings-pick = Choisis un profil…
profile-tools-settings-now = Copier les paramètres
profile-tools-settings-copied = Copiés vers « { $name } ».
profile-tools-settings-none = Il n’y a pas d’autre profil avec des paramètres vers lequel copier.
profile-tools-running = Ferme d’abord le jeu : il écrit les profils quand il se ferme.
profile-tools-failed = Cela n’a pas fonctionné : { $error }

# The player's truck and position
player-truck = Ton camion
player-truck-row = Ton camion
player-truck-yours = C’est toi qui le conduis
player-drive = Le conduire toi-même
player-drive-tooltip = En fait ton camion : celui qui le conduisait reçoit le tien, et son garage devient ton siège social. Il est à ta position quand tu charges la sauvegarde.
player-why-on-job = Termine ou annule d’abord la mission en cours.
player-why-not-in-garage = Seuls les camions dans un garage peuvent devenir le tien.
player-position = Ta position
player-position-somewhere = Quelque part sur la carte
player-position-from = { $place }, comme dans « { $save } »
player-position-now = Ton camion est à { $place }.
player-position-away = Ton camion est sur la route, loin des villes.
player-position-no-truck = Tu n’as pas encore de camion à toi.
player-position-unknown = La sauvegarde ne dit pas où est ton camion.
player-quick-travel = Voyage rapide au chargement de la sauvegarde
player-quick-travel-tooltip = Au chargement de la sauvegarde, le jeu dit « Changements en jeu détectés » et te laisse choisir, gratuitement, n’importe quelle ville visitée pour ton camion (et ton autocar). C’est désactivé pendant une mission, donc rien n’est annulé.
player-quick-travel-asked = Au chargement de la sauvegarde, le jeu dit « Changements en jeu détectés » et te laisse choisir, gratuitement, une ville pour ton camion (et ton autocar). Annuler (Ctrl+Z) revient en arrière.
player-quick-travel-after = Voyage rapide au chargement de la sauvegarde
player-quick-travel-unavailable = Cette sauvegarde ne peut pas demander un voyage rapide au jeu (une version du jeu plus ancienne).
player-why-no-truck = Le voyage rapide déplace tes propres véhicules, donc il faut un camion à toi.
player-move = Là où se trouve une autre sauvegarde…
player-move-pick = Choisis une sauvegarde…
player-move-description = Ton camion va là où il se trouve dans une autre sauvegarde de ce profil.
player-move-reading = Lecture de « { $save } »…
player-move-no-position = « { $save } » ne dit pas où est ton camion.
player-move-hitched = Dételle d’abord ta remorque dans le jeu : il lui faudrait une place aussi.

# Your day
day-section = Ta journée
day-description = Depuis combien de temps tu conduis, ton casier auprès de la police, et l’heure. Les modifications ici sont écrites quand tu enregistres, comme le reste.
day-since-break = Depuis ta dernière pause
day-rest = Se reposer
day-rest-tooltip = Comme si tu avais dormi : pas de fatigue et pas de pause à prendre.
day-rest-what = Fatigue
day-rested = Reposé
day-record = Casier de police
day-record-summary = { $count ->
    [0] Vierge
    [one] { $count } infraction, { $amount } d’amendes
   *[other] { $count } infractions, { $amount } d’amendes
}
day-record-clear-button = Effacer le casier
day-record-tooltip = Retire chaque infraction du casier. Les amendes déjà payées restent payées.
day-record-clear = Vierge
day-cargo-damage = Dégâts des marchandises
day-repair-cargo = Réparer les marchandises
day-time = Heure
day-time-on-job = Changer l’heure mettrait ta mission en retard.
day-skip-morning = Matin (08:00)
day-skip-noon = Midi (12:00)
day-skip-evening = Soir (18:00)
day-skip-night = Nuit (22:00)
day-and-time = { $day } { $time }
day-monday = Lundi
day-tuesday = Mardi
day-wednesday = Mercredi
day-thursday = Jeudi
day-friday = Vendredi
day-saturday = Samedi
day-sunday = Dimanche
duration-minutes = { $minutes } min
duration-hours = { $hours } h { $minutes } min
player-trailer = Ta remorque
player-trailer-row = Ta remorque
player-trailer-none = Aucune
player-trailer-yours = C’est toi qui la tractes
player-pull = La tracter toi-même
player-pull-tooltip = En fait la remorque que tu tractes. Elle n’est pas attelée : attelle-la dans le jeu.

# Picking rows
picks-count = { $count ->
    [one] { $count } sélectionné
   *[other] { $count } sélectionnés
}
picks-max = Compétences au maximum
picks-large = Les agrandir
picks-move = Déplacer vers un garage…
picks-refuel = Faire les pleins
picks-remove = Retirer
picks-moved = { $moved } déplacés sur { $count } : les autres n’y tenaient pas.
picks-removed = { $removed } retirés sur { $count } : les autres ne peuvent pas l’être (ouvres-en un pour voir pourquoi).
picks-moved-all = { $count ->
    [one] Déplacé.
   *[other] Les { $count } sont déplacés.
}
picks-removed-all = { $count ->
    [one] Retiré.
   *[other] Les { $count } sont retirés.
}
picks-clear = Désélectionner
picks-done-repair = { $count ->
    [one] { $count } véhicule réparé
   *[other] { $count } véhicules réparés
}
picks-done-refuel = { $count ->
    [one] { $count } plein fait
   *[other] { $count } pleins faits
}
picks-done-max = { $count ->
    [one] Compétences de { $count } chauffeur au maximum
   *[other] Compétences de { $count } chauffeurs au maximum
}
picks-done-large = { $count ->
    [one] { $count } garage agrandi
   *[other] { $count } garages agrandis
}
picks-done-body = Annuler (Ctrl+Z) revient en arrière. Rien n’est écrit tant que tu n’enregistres pas.
picks-all = Sélectionner chaque ligne affichée
picks-row = Sélectionner { $name }
picks-unlock-dealers = Débloquer les concessionnaires
picks-lock-dealers = Verrouiller les concessionnaires
picks-unlock-agencies = Débloquer les agences
picks-lock-agencies = Verrouiller les agences
picks-done-changed = { $count ->
    [one] { $count } ligne modifiée
   *[other] { $count } lignes modifiées
}
picks-done-nothing = Rien à changer : les lignes sélectionnées sont déjà ainsi.

## Statistics
page-statistics = Statistiques
page-coach-career = Carrière en autocar
stats-deliveries = Livraisons
stats-income = Gagné avec les livraisons
stats-xp = XP des livraisons
stats-driven = Parcouru en tout
stats-days = Jours sur la route
stats-average = Moyenne par livraison
stats-favourite = Le plus transporté
stats-favourite-value = { $cargo } ({ $count })
stats-cancelled = Missions annulées
stats-note = Tiré du journal des livraisons du jeu. Lecture seule : le jeu tient ces chiffres lui-même.
stats-search = Rechercher par marchandise ou ville
stats-filter-damaged = Marchandises endommagées
stats-table = Livraisons
stats-none = Aucune livraison pour l’instant
stats-none-body = Chaque marchandise que tu livres apparaît ici, la plus récente en premier.
stats-when = { $days ->
    [0] Aujourd’hui
    [1] Hier
   *[other] Il y a { $days } jours
}
column-when = Quand
column-income = Gains
column-xp = XP
column-damage = Dégâts
column-passengers = Passagers
column-satisfaction = Satisfaction
coach-earned = Gagné avec les services
coach-log-note = Tiré du journal des missions d’autocar du jeu. Lecture seule : le jeu tient ces chiffres lui-même.
coach-log-search = Rechercher par ville
coach-log-table = Services d’autocar
coach-log-none = Aucun service d’autocar pour l’instant
coach-log-none-body = Chaque service d’autocar que tu effectues apparaît ici, le plus récent en premier.

## What the save needs
needs = DLC et mods
needs-description = { $mods ->
    [0] Cette sauvegarde a été faite avec { $dlcs } DLC. Le jeu ne la charge que si ceux dont elle a besoin sont installés.
   *[other] Cette sauvegarde a été faite avec { $dlcs } DLC et { $mods } mods. Le jeu ne la charge que si ceux dont elle a besoin sont installés.
}
needs-unknown = Impossible de vérifier sans le jeu. Choisis son dossier dans Paramètres.
needs-all-here = Tout ce avec quoi elle a été faite est installé.
needs-missing = { $count ->
    [one] Il en manque { $count } dont la sauvegarde a besoin. Installe-le, sinon le jeu ne chargera pas cette sauvegarde :
   *[other] Il en manque { $count } dont la sauvegarde a besoin. Installe-les, sinon le jeu ne chargera pas cette sauvegarde :
}
needs-missing-extras = { $count ->
    [one] { $count } extra manquant (la sauvegarde se charge sans lui) :
   *[other] { $count } extras manquants (la sauvegarde se charge sans eux) :
}
needs-mods = Mods
needs-installed = Installé
needs-not-installed = Non installé

## Gallery: viewpoints and photo trophies (the game's words)

gallery-viewpoint = Point d’intérêt
gallery-viewpoints = Points d’intérêt
gallery-photo-trophy = Trophée photo
gallery-photo-trophies = Trophées photo
gallery-visited = Visité
gallery-found = Trouvé, pas regardé
gallery-not-found = Pas encore trouvé
gallery-captured = Capturé
gallery-not-captured = Pas encore capturé
gallery-visited-of = { $visited } visités sur { $count }
gallery-viewpoints-summary = { $visited } points d’intérêt visités sur { $count }
gallery-photo-trophies-summary = { $captured } trophées photo capturés sur { $count }
gallery-where-kept = Les points d’intérêt sont conservés dans cette sauvegarde, donc chaque sauvegarde a les siens. Les trophées photo sont conservés dans le profil, partagés par toutes ses sauvegardes.
gallery-column-name = Nom
gallery-column-kind = Type
gallery-column-country = { $game ->
    [ats] État
   *[other] Pays
}
gallery-column-progress = Progression
gallery-filter-viewpoints = Points d’intérêt
gallery-filter-photo-trophies = Trophées photo
gallery-filter-to-do = Pas encore faits
gallery-search = { $game ->
    [ats] Rechercher par nom ou État
   *[other] Rechercher par nom ou pays
}
gallery-table = Points d’intérêt et trophées photo
gallery-visit-all = Visiter tous les points d’intérêt
gallery-visit-all-tooltip = Marque chaque point d’intérêt comme visité, comme si tu avais regardé chacun. La Galerie peut alors tous les lire.
gallery-visit = Marquer comme visité
gallery-visit-tooltip = Comme si tu l’avais regardé : il compte comme visité, et la Galerie peut le lire.
gallery-forget = Marquer comme non trouvé
gallery-forget-tooltip = Comme si tu n’y étais jamais allé : le jeu le retrouve quand tu passes devant.
gallery-needs-game = La Galerie nécessite le jeu installé sur ce PC : ses données listent les points d’intérêt et les trophées photo.
gallery-photo-trophy-note = Les trophées photo sont tes propres photos, conservées avec le profil, donc l’éditeur ne fait que les montrer : captures-en un dans le jeu en le prenant en photo.
gallery-map-not-read = La carte du jeu est encore en cours de lecture, ou est introuvable.
gallery-map-hover = { $name } : { $progress }

## Live: the running game (the truck on the map, the drive in numbers)
page-live = Live
map-view-live = Position en direct
unit-kmh = km/h
unit-mph = mph
unit-l = l
unit-gal = gal
live-setup = Vois ton trajet en direct
live-setup-description = Où tu es sur la carte, ta vitesse, ton carburant et ta mission, et ce qui vient de se passer. Le jeu le dit à l’éditeur par un petit plugin dans son dossier.
live-plugin-not-added = Le plugin n’est pas encore dans le dossier du jeu.
live-plugin-added = Le plugin est dans le dossier du jeu. Lance le jeu (relance-le s’il tournait déjà) et roule.
live-plugin-add = Ajouter le plugin au jeu
live-plugin-add-tooltip = Met le plugin dans le dossier du jeu (bin\win_x64\plugins). Le jeu le charge à son prochain démarrage.
live-plugin-remove = Retirer le plugin
live-plugin-failed = Cela n’a pas fonctionné : { $error }
live-needs-game-folder = Le dossier du jeu est introuvable. Choisis-le d’abord dans Paramètres du jeu.
live-needs-plugin-file = Cette version de l’éditeur ne contient pas le plugin. L’éditeur publié le contient.
live-follow = Suivre le joueur
live-map-window-title = Carte Live — { $app }
live-map-window-open = Ouvrir la carte Live dans sa propre fenêtre
live-map-window-waiting = En attente du jeu. Live, dans l’éditeur, montre comment ajouter le plugin.
live-map-window-settings = Réglages de la fenêtre de carte
live-settings = Réglages de Live
live-north-up = Nord en haut
live-north-up-note = Tant que la carte te suit, le nord reste en haut. Désactivé, la carte tourne quand tu roules.
live-hide-undrivable-note = Comme la carte du jeu : n’affiche pas les rues et routes qu’un camion ne peut pas atteindre. Encore un peu expérimental.
live-settings-panels = Panneaux
live-settings-map = Sur la carte
live-part-speed = Vitesse et limite
live-part-drive = Carburant, repos et heure
live-part-truck = Usure du véhicule
live-part-job = Mission
live-part-driven = Routes parcourues
live-part-not-driven = Routes pas encore parcourues
live-part-trail = Route parcourue cette session
live-part-destination = Destination de la mission
live-part-saved-truck = Où tu as sauvegardé
live-gear = Rapport
live-gear-neutral = N
live-gear-reverse = R{ $gear }
live-fuel = Carburant
live-rest = Repos dans
live-job-pays = Paie
live-job-distance-left = Distance restante
live-job-time-left = Temps restant
live-job-late = En retard
live-percent = { $percent } %
live-events-none = Les livraisons, amendes, péages et ferries apparaissent ici au fur et à mesure.
live-event-delivered = Livré : { $amount }, { $xp } XP
live-event-cancelled = Mission annulée : { $amount } de pénalité
live-event-fined = Amende : { $amount }
live-event-toll = Péage : { $amount }
live-event-ferry = Ferry : { $from } → { $to }, { $amount }
live-event-train = Train : { $from } → { $to }, { $amount }
live-coach = Service d’autocar
live-coach-note = D’après ta sauvegarde la plus récente : le jeu ne rapporte en direct que les missions de fret, donc ceci se met à jour quand le jeu enregistre.
live-coach-stage-value = { $stage } sur { $stages }
live-state-driving = En route
live-state-paused = En pause
live-state-off = Pas lancé
live-experimental = Expérimental
live-over-limit = Au-dessus de la limite
live-cruise = Régulateur
live-fuel-value = { $amount } · { $range }
live-job-cargo = { $cargo } · { $weight }
live-session = Cette session
live-session-driven = Parcouru
live-session-earned = Gagné
live-session-xp = XP
live-session-costs = Amendes et péages
live-session-needs-update = Le plugin dans le jeu est une version plus ancienne qui ne compte pas ceci. Mets-le à jour depuis le menu Plugin ; le jeu charge le nouveau à son prochain démarrage.
live-plugin = Plugin
live-plugin-title = Plugin Live
live-plugin-state-in-use = Dans le dossier du jeu, et utilisé par le jeu en cours.
live-plugin-state-removed-in-use = Retiré. Le jeu en cours continue de l’utiliser jusqu’à ce que tu le fermes.
live-plugin-older = Un plugin plus récent est fourni avec cet éditeur.
live-plugin-update = Mettre à jour le plugin
live-plugin-open-folder = Ouvrir le dossier
live-plugin-in-use-note = Tu peux retirer le plugin à tout moment. Un jeu en cours continue de l’utiliser jusqu’à sa fermeture, et ne le chargera plus ensuite.
live-step-start = Lance le jeu
live-step-start-note = Il te demande à chaque fois de confirmer qu’il utilise des fonctions du SDK : choisis OK.
live-step-drive = Roule
live-step-drive-note = Cette page se remplit toute seule.
live-facts = Ce que fait le plugin
live-fact-reads = Il ne fait que lire.
live-fact-reads-note = Il utilise le SDK du jeu, qui n’a aucun moyen de changer le jeu ni tes sauvegardes.
live-fact-local = Rien ne quitte ce PC.
live-fact-local-note = Il ne parle qu’à l’éditeur, sur cet ordinateur.
live-fact-remove = Tu peux le retirer à tout moment.
live-fact-remove-note = Depuis le menu Plugin de cette page, même pendant que le jeu tourne.
sidebar-live = Jeu
live-vehicle = Ton véhicule
live-other-game = { $running } est lancé, mais la sauvegarde ouverte vient de { $open } : ce n’est donc pas la bonne carte et ta position n’est pas affichée. Ouvre une sauvegarde de { $running } pour voir où tu es.

## Wrapped: the career as a story of slides. The `wrapped-label-…` to `wrapped-fines-thousands`
## messages are drawn on the slides themselves, large: keep them short.

page-wrapped = Wrapped
wrapped-reading = Calcul de tes trajets…
wrapped-previous = Diapositive précédente
wrapped-next = Diapositive suivante
wrapped-play = Lire
wrapped-pause = Pause
wrapped-position = Diapositive { $slide } sur { $count }
wrapped-colour = Couleur
wrapped-accent-amber = Ambre
wrapped-accent-orange = Orange
wrapped-accent-pink = Rose
wrapped-accent-violet = Violet
wrapped-accent-sky = Bleu ciel
wrapped-accent-mint = Menthe
wrapped-accent-lime = Citron vert
wrapped-slides = Diapositives
wrapped-slide-cover = Couverture
wrapped-slide-card = Carte récapitulative
wrapped-title = Titre
wrapped-language = Langue
wrapped-language-app = Comme l’application
wrapped-options = Options
wrapped-light = Clair
wrapped-hide-bank = Masquer le solde bancaire
wrapped-credit = { $app } · { $link }
wrapped-about-trips = À propos des trajets
wrapped-reset = Réinitialiser
wrapped-reset-hint = Retour à la couleur, au titre, à la langue, aux options et aux diapositives par défaut.
wrapped-export-picture = Exporter cette diapositive…
wrapped-export-picture-hint = Cette diapositive en PNG de 1080 × 1920.
wrapped-exported-picture = Enregistrée sous { $file }
wrapped-export-pictures = Exporter toutes les diapositives…
wrapped-export-pictures-hint = Toutes les diapositives en PNG de 1080 × 1920.
wrapped-export-film = Exporter la vidéo…
wrapped-export-film-hint = Toute l’histoire en vidéo ou en GIF.
wrapped-export-film-needs-ffmpeg = L’export vidéo nécessite ffmpeg, qui n’est pas installé. Installe-le et redémarre l’éditeur.
wrapped-ffmpeg-about = L’export vidéo nécessite ffmpeg, un outil gratuit.
wrapped-ffmpeg-install = Installer ffmpeg
wrapped-ffmpeg-install-hint = Un téléchargement de 100 Mo par winget, le gestionnaire de paquets de Windows.
wrapped-ffmpeg-installing = Installation de ffmpeg… Cela peut prendre quelques minutes.
wrapped-ffmpeg-failed = Impossible d’installer ffmpeg. { $error } Ou télécharge-le sur ffmpeg.org et redémarre l’éditeur.
wrapped-film-mp4 = MP4
wrapped-film-webm = WebM
wrapped-film-gif = GIF
wrapped-export-folder = Exporter ici
wrapped-exporting = Export… { $percent } %
wrapped-exported-pictures = { $count ->
        [one] { $count } diapositive enregistrée dans { $folder }
       *[other] { $count } diapositives enregistrées dans { $folder }
    }
wrapped-exported-film = Vidéo enregistrée sous { $file }
wrapped-export-failed = Impossible d’exporter : { $error }
wrapped-note = Les trajets de la couverture sont une estimation : l’itinéraire le plus court par les routes que tu as parcourues. Les sauvegardes retiennent où une livraison a commencé et fini, pas l’itinéraire.
wrapped-money = { $amount } { $currency }
wrapped-times = { $count }×
wrapped-label-distance = Distance
wrapped-label-trucks = Tes camions
wrapped-label-time = Temps
wrapped-label-cargo = Marchandises
wrapped-label-borders = Frontières
wrapped-label-haul = Plus long trajet
wrapped-label-fines = Amendes
wrapped-label-road = En chemin
wrapped-label-business = L’entreprise
wrapped-label-class = Classe de chauffeur
wrapped-cover-lead = Toutes les routes jusqu’ici.
wrapped-cover-home = Basé à { $city }
wrapped-distance-before = Tu as parcouru
wrapped-distance-after = { $unit ->
        [mi] miles en camion.
       *[km] kilomètres en camion.
    }
wrapped-laps = Soit { $laps } fois le tour de la Terre.
wrapped-coach = Plus { $distance } en autocar, avec { $passengers ->
        [one] { $shown } passager
       *[other] { $shown } passagers
    }.
wrapped-trucks-headline = { $deliveries ->
        [one] { $in_brand } livraison, en { $brand }.
       *[other] { $in_brand } livraisons sur { $deliveries } en { $brand }.
    }
wrapped-trucks-owned = { $owned ->
        [one] Tu possèdes { $shown } camion. Tu en as conduit { $used }.
       *[other] Tu possèdes { $shown } camions. Tu en as conduit { $used }.
    }
wrapped-hours-lead = heures réelles au volant.
wrapped-game-days = jours de jeu, environ { $years ->
        [one] { $years } an
       *[other] { $years } ans
    }
wrapped-workshops = passages à l’atelier
wrapped-fuel-stops = pleins de carburant
wrapped-cargo-headline = { $cargo }, { $count } fois.
wrapped-cargo-never-twice = Jamais deux fois le même chargement.
wrapped-cargo-kinds = { $kinds ->
        [one] { $kinds } type de marchandise jusqu’ici.
       *[other] { $kinds } marchandises différentes.
    }
wrapped-borders-headline = { $cities ->
        [one] { $cities } ville
       *[other] { $cities } villes
    }, { $game ->
        [ats] { $regions ->
            [one] { $regions } État
           *[other] { $regions } États
        }
       *[ets2] { $regions ->
            [one] { $regions } pays
           *[other] { $regions } pays
        }
    }.
wrapped-borders-lead = La plupart des livraisons sont allées à :
wrapped-haul-headline = { $from } – { $to }
wrapped-haul-about = { $cargo }, { $distance }, en une seule mission.
wrapped-haul-damaged = Arrivé endommagé à { $damage } %.
wrapped-haul-unpaid = Tu n’as rien été payé.
wrapped-fines-lead = { $offences ->
        [one] { $shown } infraction, en { $distance }.
       *[other] { $shown } infractions. Une tous les { $distance }.
    }
wrapped-offence-collision = Collisions
wrapped-offence-no-sleep = Conduite sans sommeil
wrapped-offence-wrong-way = Contresens
wrapped-offence-speed-camera = Radars
wrapped-offence-no-lights = Sans phares
wrapped-offence-red-light = Feux rouges
wrapped-offence-speeding = Excès de vitesse, arrêté
wrapped-offence-weighing = Pesée évitée
wrapped-offence-trailer = Remorque illégale
wrapped-offence-inspection = Contrôle évité
wrapped-offence-border = Frontière illégale
wrapped-offence-hard-shoulder = Bande d’arrêt d’urgence
wrapped-offence-damaged-vehicle = Véhicule endommagé
wrapped-offence-other = Autres infractions
wrapped-road-headline = { $ferries ->
        [none] Carburant et accidents.
       *[some] Carburant, accidents et ferries.
    }
wrapped-fuel-litres = { $amount } L
wrapped-fuel-gallons = { $amount } gal
wrapped-fuel-per-100 = de diesel, environ { $amount } L aux 100 km
wrapped-fuel-mpg = de diesel, environ { $amount } miles par gallon
wrapped-collisions = accidents
wrapped-ferries = ferries et trains, sur { $routes ->
        [one] { $routes } ligne
       *[other] { $routes } lignes
    }
wrapped-earned = gagnés toi-même.
wrapped-earned-with-drivers = gagnés toi-même. { $drivers ->
        [one] Ton chauffeur ({ $shown }) a rapporté
       *[other] Tes { $shown } chauffeurs ont rapporté
    } { $revenue }.
wrapped-best-job = Mission la mieux payée
wrapped-best-job-line = { $cargo }, { $distance }, { $income }
wrapped-bank = En banque
wrapped-bank-beyond = On ne demandera pas.
wrapped-bank-earned = Après les factures.
wrapped-class-lead = { $class ->
       *[other] Ce qui fait de toi un
    }
wrapped-class-fresh-start = Débutant
wrapped-class-amber-gambler = Grilleur de feux
wrapped-class-lead-foot = Pied de plomb
wrapped-class-model-citizen = Citoyen modèle
wrapped-class-long-hauler = Grand routier
wrapped-class-road-regular = Habitué de la route
wrapped-why-fresh-start = { $deliveries ->
        [0] Aucune livraison pour l’instant.
        [one] { $deliveries } livraison jusqu’ici. Ce n’est que le début.
       *[other] { $deliveries } livraisons jusqu’ici. Ce n’est que le début.
    }
wrapped-why-amber-gambler = { $red_lights } feux rouges en { $deliveries } livraisons. { $speeding ->
        [one] { $speeding } amende pour excès de vitesse
       *[other] { $speeding } amendes pour excès de vitesse
    }. { $wrong_way ->
        [one] { $wrong_way } fois
       *[other] { $wrong_way } fois
    } à contresens.
wrapped-why-lead-foot = { $speeding } amendes pour excès de vitesse en { $deliveries } livraisons.
wrapped-why-model-citizen = { $deliveries ->
        [one] { $deliveries } livraison et pas une amende.
       *[other] { $deliveries } livraisons et pas une amende.
    }
wrapped-why-long-hauler = Tu prends les missions qui traversent toute la carte.
wrapped-why-road-regular = { $deliveries } livraisons, { $offences ->
        [one] { $offences } amende
       *[other] { $offences } amendes
    }, et toujours sur la route.
wrapped-caption-distance = { $unit ->
        [mi] { $count ->
            [one] mile
           *[other] miles
        }
       *[km] { $count ->
            [one] kilomètre
           *[other] kilomètres
        }
    }
wrapped-caption-deliveries = { $count ->
        [one] livraison
       *[other] livraisons
    }
wrapped-caption-cities = { $count ->
        [one] ville
       *[other] villes
    }
wrapped-caption-regions = { $game ->
        [ats] { $count ->
            [one] État
           *[other] États
        }
       *[ets2] { $count ->
            [one] pays
           *[other] pays
        }
    }
wrapped-caption-fines = d’amendes
wrapped-caption-class = classe de chauffeur
wrapped-fines-thousands = { $amount }k { $currency }
