# Spanish (Spain).
#
# Texto en español de Truck Save Editor.
#
# Formato Fluent: https://projectfluent.org/fluent/guide/
# Una idea, un nombre: si aquí se usa una palabra para algo, es la misma en todas partes.
# Los números que llegan en $count eligen la forma del plural; los importes llegan ya formateados.
# Cada mensaje de en.ftl está también aquí, con las mismas variables (una prueba lo comprueba).

## Start screen

start-choose = Elige una partida para editar
start-looking = Buscando tus partidas…
start-none-title = No se han encontrado partidas
start-none-body = Ninguno de los lugares de abajo tiene un perfil del juego. Si juegas en este PC, inicia el juego y guarda una vez: la lista se actualiza cuando vuelves a esta ventana. Si tus partidas están en otro sitio, como una copia de seguridad u otro disco, añade esa carpeta.
start-look-again = Buscar de nuevo
start-your-saves = Tus partidas
start-game-saves = Guardadas por el juego
start-game-saves-hint = Autoguardados y guardados rápidos. El juego los reemplaza mientras juegas.
start-game-saves-more = { $count ->
    [one] Mostrar 1 más
   *[other] Mostrar { $count } más
}
start-game-saves-fewer = Mostrar menos
start-showing-cloud = { $count ->
    [one] 1 partida en «{ $name }», guardada en Steam Cloud, así que es la misma en cada PC en el que juegas.
   *[other] { $count } partidas en «{ $name }», guardadas en Steam Cloud, así que son las mismas en cada PC en el que juegas.
}
start-showing-local = { $count ->
    [one] 1 partida en «{ $name }», guardada solo en este PC.
   *[other] { $count } partidas en «{ $name }», guardadas solo en este PC.
}
start-profile-empty-title = Aún no hay partidas en «{ $name }»
start-profile-empty-body = Guarda una vez en el juego y aparecerá aquí. La lista se actualiza cuando vuelves a esta ventana.
start-folders = Dónde se buscan las partidas
start-folders-description = El juego guarda cada perfil en Steam Cloud o en este PC, según digan los ajustes del perfil en el juego.
start-folders-missing = { $count ->
    [one] También se ha buscado en 1 carpeta que no está en este PC
   *[other] También se ha buscado en { $count } carpetas que no están en este PC
}
start-folders-missing-hide = Ocultar las carpetas que no están
start-folder-added = Añadida por ti
start-folder-profiles = { $count ->
    [one] 1 perfil
   *[other] { $count } perfiles
}
start-folder-empty = Sin perfiles
start-folder-missing = No está
start-folder-no-steam = No se ha encontrado Steam en este PC
start-folder-show = Mostrar la carpeta
start-folder-remove = Dejar de buscar aquí
start-folder-add = Añadir una carpeta…
start-folder-drop = O suelta una carpeta de partida o de perfil en esta ventana.
start-folder-choose = Elige una carpeta con partidas
start-folder-not-saves = No hay partidas ni perfiles en { $path }. Elige la carpeta de perfiles del juego, la de un perfil o la de una partida.
start-slot-missing = { $count ->
    [one] Necesita 1 DLC o mod que no está instalado
   *[other] Necesita { $count } DLC o mods que no están instalados
}
start-slot-number = Ranura { $number }
start-slot-search = Buscar por nombre o ranura
start-profile = Perfil
start-profile-search = Buscar perfiles…
profile-place = { $name } · { $place }
profile-game-place = { $name } · { $game } · { $place }
start-game-detail = { $profiles ->
    [one] 1 perfil
   *[other] { $profiles } perfiles
} · { $saves ->
    [one] 1 partida
   *[other] { $saves } partidas
}
start-game-none = No encontrado en este PC
location-steam-cloud = Steam Cloud
location-this-pc = Este PC
location-loose = Una partida suelta

## Lists

list-separator = { ", " }

## Save slot names (for saves without a name of their own)

slot-unnamed = Partida sin nombre
slot-autosave = Autoguardado
slot-autosave-drive = Autoguardado en ruta
slot-autosave-job = Autoguardado en un trabajo
slot-quicksave = Guardado rápido
slot-multiplayer-backup = Antes del convoy

## How long ago

time-just-now = ahora mismo
time-minutes-ago = { $count ->
    [one] hace 1 minuto
   *[other] hace { $count } minutos
}
time-hours-ago = { $count ->
    [one] hace 1 hora
   *[other] hace { $count } horas
}
time-days-ago = { $count ->
    [one] hace 1 día
   *[other] hace { $count } días
}
time-weeks-ago = { $count ->
    [one] hace 1 semana
   *[other] hace { $count } semanas
}
time-months-ago = { $count ->
    [one] hace 1 mes
   *[other] hace { $count } meses
}
time-years-ago = { $count ->
    [one] hace 1 año
   *[other] hace { $count } años
}

## Sidebar and pages

sidebar-new = Nuevo
sidebar-career = Carrera
sidebar-company = Empresa
sidebar-map = Mapa
sidebar-advanced = Avanzado
page-overview = Resumen
page-fleet = Flota
page-garages = Garajes
headquarters = Oficina central
headquarters-pick = Elige una ciudad
page-drivers = Conductores
page-map = Mapa
page-cities = Ciudades
page-world-map = Mapa del mundo
page-gallery = Álbum fotográfico
page-all-data = Todos los datos
switch-save = Cambiar de partida

## Header

header-subtitle = { $game } · { $place }
changes-count = { $count ->
    [0] Sin cambios
    [one] 1 cambio
   *[other] { $count } cambios
}
discard = Descartar
save = Guardar
save-open = Guardar…
details-open = Detalles…
settings-open = Ajustes…
game-settings-open = Ajustes del juego…
saving = Guardando…

## Opening, closing and saving

opening = Abriendo «{ $name }»…
open-failed = No se ha podido abrir «{ $name }»
close-unsaved-title = ¿Cerrar «{ $name }» sin guardar?
close-unsaved-body = { $count ->
    [one] Perderás tu cambio.
   *[other] Perderás tus { $count } cambios.
}
close-unsaved-confirm = Cerrar sin guardar
quit-unsaved-title = ¿Salir sin guardar «{ $name }»?
quit-unsaved-confirm = Salir sin guardar
save-confirm-title = ¿Guardar los cambios en «{ $name }»?
cancel = Cancelar
save-as-new-slot = Guardar en una ranura nueva
save-as-new-slot-tooltip = Escribe los cambios en una ranura nueva y deja esta como está.
save-as-new-slot-loose = Esta partida está suelta, fuera de un perfil, así que no hay perfil al que añadir una ranura.
save-as-new-slot-running = Cierra antes el juego: puede que una partida nueva no aparezca en la lista del juego abierto.
new-slot-name = { $name } (editada)
saved-as-new-title = Guardada y comprobada como «{ $name }»
saved-as-new-body = «{ $original }» no ha cambiado. Ahora editas la ranura nueva.
save-confirm-note = Primero se hace una copia de seguridad de la ranura, y la partida se vuelve a leer y se comprueba después de escribirla.
save-confirm-running = El juego está abierto. Después de guardar, carga esta partida desde el menú del juego (si antes la sobrescribes en el juego, se pierden los cambios). Para volver a cambiarla después de cargarla, sobrescríbela en el juego y vuelve a abrirla aquí.
save-running-game-slot = El juego está abierto, y escribe esta partida por su cuenta mientras juegas. Cierra el juego para guardar aquí, o usa Guardar sobre otra… para conservar los cambios en una de tus partidas.
save-running-profile = El juego está abierto, y algunos de estos cambios son del perfil (como el nombre de la empresa), que el juego escribe al salir. Cierra el juego para guardarlos.
save-running-cloud = El juego está abierto, y este perfil está en Steam Cloud: el juego lee sus partidas a través de Steam, así que solo ve un cambio después de reiniciarse. Cierra el juego para guardar.
save-running-loaded = El juego ha cargado esta partida desde la última vez que la guardó, y conserva esa copia hasta que la sobrescriba o se reinicie, así que no vería estos cambios. Sobrescribe esta partida en el juego, vuelve a abrirla aquí y haz los cambios entonces.
save-changed-on-disk = Esta partida ha cambiado desde que la abriste: el juego la sobrescribió. Guardar estos cambios haría perder esa partida. Vuelve a abrirla y haz los cambios ahí.
save-over-slot-games-own = El juego la escribe por su cuenta
save-over-slot-loaded = Cargada en el juego: sobrescríbela allí primero
save-confirm-cloud = Este perfil está en Steam Cloud: si Steam pregunta qué copia conservar, elige la de este PC. Guardar en una ranura nueva está desactivado, porque el juego solo lista las partidas que ha hecho él mismo; para conservar esta partida como está, guarda sobre otra.
save-prepare-failed = No se ha podido preparar la partida
save-no-backup-folder-title = No se ha podido guardar
save-no-backup-folder = No hay carpeta donde guardar las copias de seguridad, así que no se ha escrito nada.
save-over-other = Guardar sobre otra…
save-over-other-tooltip = Escribe los cambios sobre otra partida de este perfil y deja esta como está. Funciona con Steam Cloud.
save-over-pick-title = ¿Sobre qué partida guardar?
save-over-pick-body = De la que elijas se hace una copia de seguridad, y luego se reemplaza por «{ $original }» con tus cambios. Conserva su nombre. «{ $original }» se queda como está.
save-over-confirm-title = ¿Reemplazar «{ $name }»?
save-over-confirm-body = Primero se hace una copia de seguridad de «{ $name }», y luego se reemplaza por «{ $original }» con tus cambios, con su propio nombre. «{ $original }» se queda como está, y sigues editando «{ $name }».
save-over-confirm = Reemplazarla
save-over-no-backups = No hay dónde guardar la copia de seguridad, así que no se ha escrito nada.
saved-over-title = Guardada sobre «{ $name }» y comprobada
saved-over-body = «{ $original }» no ha cambiado. Ahora editas la otra partida.
duplicate-tooltip = Duplicar…
duplicate-cloud = En Steam Cloud el juego solo lista las partidas que ha escrito él mismo, así que una copia hecha aquí no aparecería en el juego. Guarda en una ranura nueva en el juego, o copia todo el perfil como perfil local (Herramientas del perfil).
duplicate-loose = Una partida suelta no tiene perfil donde poner una copia.
duplicate-title = ¿Duplicar «{ $name }»?
duplicate-body = Una copia, «{ $copy }», va a una ranura nueva del perfil. «{ $name }» se queda como está.
duplicate-confirm = Duplicar
duplicate-name = { $name } (copia)
duplicated-title = Duplicada como «{ $name }»
duplicated-body = «{ $original }» no ha cambiado.
duplicate-failed = No se ha podido duplicar «{ $name }»
saved-title = «{ $name }» guardada y comprobada
saved-backup = La versión anterior está en Copias de seguridad.
save-failed = No se ha podido guardar «{ $name }»
save-profile-failed = La partida se ha escrito, pero el nombre de la empresa no: sigue pendiente de guardar

## Warnings

newer-game-warning = Esta partida es de una versión del juego más reciente que las probadas con este editor. Todo lo que el editor no entiende se conserva como está, pero comprueba tus cambios en el juego y conserva la copia de seguridad.

## Undo and redo

undo = Deshacer
redo = Rehacer
save-tooltip = Revisar los cambios y guardar (Ctrl+S)
undo-tooltip = Deshacer (Ctrl+Z)
redo-tooltip = Rehacer (Ctrl+Shift+Z)

## Jobs

page-jobs = Trabajos
jobs-summary = { $count ->
    [one] 1 oferta de trabajo
   *[other] { $amount } ofertas de trabajo
}
jobs-offers = Ofertas de trabajo
jobs-keep = Conservar cada oferta una semana
jobs-keep-tooltip = Hace que cada oferta de trabajo dure al menos una semana de tiempo de juego, para que la que quieres siga ahí.
jobs-kept-week = Conservadas al menos una semana
jobs-table = Ofertas de trabajo
jobs-search = Buscar por ciudad, empresa o mercancía
jobs-filter-my-garages = Desde mis garajes
jobs-filter-urgent = Urgentes
jobs-filter-no-ferry = Sin ferri
column-from = Origen
column-to = Destino
column-cargo = Mercancía
column-distance = Distancia
column-expires = Caduca
column-urgency = Urgencia
job-place = { $company }, { $city }
job-urgency-standard = Estándar
job-urgency-important = Importante
job-urgency-urgent = Urgente
new-job-open = Crear un trabajo…
new-job-title = Crear un trabajo
new-job-description = Pone un trabajo en el mercado de transportes al guardar: de una empresa que envía la mercancía a una que la recibe, en un remolque en el que el juego ya lleva esa mercancía.
new-job-from = Origen
new-job-cargo = Mercancía
new-job-to = Destino
new-job-trailer-label = Remolque
new-job-pick = Elegir…
new-job-company = { $company }, { $city }
new-job-cargo-on = { $cargo } · { $body }
new-job-trailer = { $body }, { $chassis } · { $count ->
    [one] 1 unidad
   *[other] { $count } unidades
}
new-job-add = Añadir el trabajo
new-job-added = El trabajo entra en el mercado al guardar
new-job-incomplete = Elige el origen, la mercancía, el destino y el remolque.
new-job-no-route = No hay ninguna oferta entre estas ciudades de la que tomar la distancia, y el mapa aún no se ha leído.
new-job = Trabajo nuevo
new-job-before = Ninguno
new-job-after = { $cargo }, { $from } → { $to }
job-expires-in = { $minutes ->
    [one] en 1 minuto
   *[other] en { $minutes } minutos
}
job-expires-in-hours = { $hours ->
    [one] en 1 hora
   *[other] en { $hours } horas
}
job-expires-in-days = { $days ->
    [one] en 1 día
   *[other] en { $days } días
}
job-expired = Caducada
job-ferry = { $distance } · ferri

## Detail panels

detail-truck = Camión
detail-coach = Autocar
detail-trailer = Remolque
detail-driver = Conductor
detail-garage-in = Garaje en { $city }
detail-about = Información
detail-gone = Esto ya no está en la partida.
part-engine = Motor
part-transmission = Transmisión
part-cabin = Cabina
part-chassis = Chasis
part-body = Carrocería
part-wheels = Ruedas
repair-all-parts = Reparar todo
fill-tank = Llenar el depósito
driver-from = De { $city }
driver-now-in = Ahora en { $city }
driver-max = Poner a este conductor al máximo
garage-empty = Ninguno
garage-make-large = Hacerlo grande
garage-buy-large = Comprarlo, grande

## Filters

filter-count = { $shown } de { $total }
filter-no-matches = Nada coincide
filter-no-matches-body = Prueba otra búsqueda, o borra los filtros.
drivers-none = Aún no hay conductores contratados
drivers-none-body = Añade un conductor aquí, o contrata uno en una agencia de empleo en el juego.
jobs-none = Sin ofertas de trabajo
jobs-none-body = El juego llena el mercado de trabajo mientras conduces; esta partida aún no tiene ninguna oferta.
filter-clear = Borrar los filtros
fleet-search = Buscar por modelo, matrícula o garaje
fleet-filter-worn = Necesita reparación
fleet-filter-no-garage = Sin garaje
fleet-filter-yours = El tuyo
fleet-yours = El tuyo
garages-search = Buscar por ciudad
garages-filter-owned = Adquiridos
garages-filter-not-large = No grandes
drivers-search = Buscar por ciudad
drivers-filter-not-maxed = No al máximo
map-search = Buscar por ciudad
map-filter-not-visited = No visitadas
map-filter-dealer-locked = Concesionario sin descubrir
map-filter-recruitment-locked = Agencia sin descubrir

## Quick start

quick-start = Inicio rápido
quick-start-open = Inicio rápido…
quick-start-description = Los cambios habituales para una carrera nueva, de una vez. Crea un perfil nuevo en el juego, abre su partida aquí y elige lo que quieras. Un solo Deshacer lo revierte todo, y no se escribe nada hasta que guardas.
quick-start-rich = Inicio con dinero
quick-start-everything = Todo desbloqueado
quick-start-money = Fijar el dinero
quick-start-hq-garage = Un garaje grande en { $city }
quick-start-apply = Aplicar
quick-start-no-coaches = Esta partida no tiene carrera de autocar (DLC Coaches).
quick-start-no-hq = Esta partida aún no tiene ciudad de oficina central.
quick-start-hq-large = El garaje de tu oficina central ya es grande.
quick-start-needs-game = Necesita el juego instalado en este PC: sus datos dicen qué ciudades los tienen.
quick-start-online-dealer = Desbloquear la compra de camiones en línea
quick-start-online-dealer-open = Ya puedes comprar camiones en línea.
quick-start-online-dealer-needs-dealer = Necesita un concesionario descubierto: marca también Desbloquear todos los concesionarios.

## Settings

page-settings = Ajustes
page-game-settings = Ajustes del juego
settings-language = Idioma
settings-language-description = El idioma de la aplicación. Los nombres del juego (ciudades, mercancías, rangos) lo siguen cuando el juego los tiene en ese idioma.
settings-appearance = Apariencia
settings-appearance-system = Como el sistema
theme = Tema
theme-edit = Editar tema…
theme-edit-palette = Editar tema
settings-appearance-description = El tema del editor: siempre uno, o uno para cuando el sistema está claro y otro para cuando está oscuro. Cambiar los colores de un tema lo hace tuyo, y un tema se puede compartir como texto.
settings-theme-for-light = Cuando el sistema está claro
settings-theme-for-dark = Cuando el sistema está oscuro
theme-builtin-light = Claro
theme-builtin-dark = Oscuro
theme-old-steam = Steam antiguo
theme-xp = XP
theme-retro = Retro
theme-retro-light = Retro claro
theme-night-cab = Cabina nocturna
theme-copy-name = { $theme } (personalizado)
theme-pasted-name = Tema pegado
theme-description = Todos los colores del tema que se muestra. Un cambio se ve al momento.
theme-built-in = Un tema incluido. Cambiar un color crea una copia, la tuya.
theme-unofficial = Un aspecto no oficial al estilo de una aplicación antigua, sin la creación ni el respaldo de sus autores.
theme-name = Nombre
theme-copy-tooltip = Copia el tema que se muestra como una línea de texto para compartir.
theme-paste-tooltip = Añade a tus temas un tema compartido como texto, desde el portapapeles.
theme-added = Tema añadido: { $theme }
theme-delete = Eliminar tema…
theme-delete-built-in = Los temas incluidos no se pueden eliminar.
theme-delete-confirm-title = ¿Eliminar «{ $theme }»?
theme-delete-confirm-description = Sus colores desaparecen para siempre: cópialo antes para conservarlos. Donde estaba elegido, se muestra { $based_on } en su lugar.
theme-delete-confirm = Eliminar
theme-search = Buscar colores
theme-changed = Cambiados
theme-colour-changed = { $colour } · cambiado
theme-reset-colour = Restablecer
theme-copy = Copiar tema
theme-copied = Tema copiado
theme-paste = Pegar tema
theme-not-a-theme = El portapapeles no contiene un tema. Copia uno con Copiar tema y pégalo aquí.
theme-group-shape = Forma y tamaño
theme-shape-radius = Esquinas
theme-shape-radius-large = Esquinas de diálogos y notificaciones
theme-shape-size = Tamaño del texto y los espacios
theme-shape-shadows = Sombras bajo botones y campos
theme-shape-bevels = Biseles en botones y campos
theme-colour-gradient = Degradado { $from } → { $to }
theme-gradient = Degradado
theme-gradient-to = Pasa a
theme-gradient-to-colour = El color al que pasa { $colour }
theme-gradient-down = De arriba abajo
theme-gradient-across = De izquierda a derecha
theme-bevel-light = Borde claro
theme-bevel-dark = Borde oscuro
theme-shape-pixels = { $value } px
theme-group-general = General
theme-group-accents = Acentos
theme-group-status = Estados
theme-group-buttons = Botones
theme-group-lists = Listas y tablas
theme-group-navigation = Barra lateral y pestañas
theme-group-controls = Controles y gráficos
theme-group-palette = Paleta
theme-group-other = Otros
settings-game = Carpeta del juego
settings-game-description = Dónde está instalado { $game }. El editor lee de ahí las tablas de niveles, los nombres y los iconos, y nunca cambia nada.
settings-game-found = Encontrada automáticamente
settings-game-picked = Elegida por ti
settings-game-not-found = No encontrada. Elige la carpeta en la que está instalado el juego.
settings-game-not-game = Esa carpeta no contiene el juego: no tiene def.scs.
settings-game-choose = Elegir carpeta…
settings-game-automatic = Buscarla automáticamente
settings-backups = Copias de seguridad
settings-backups-description = Cada vez que guardas una ranura se hace una copia de seguridad, que se conserva aquí, fuera de las carpetas del juego.
settings-backups-open = Abrir carpeta
settings-backups-change = Elegir carpeta…
settings-backups-change-tooltip = Guarda las copias de seguridad en otra carpeta, por ejemplo en otra unidad.
settings-backups-choose = Elige una carpeta para las copias de seguridad
settings-backups-default = Usar la carpeta habitual
settings-backups-default-tooltip = Vuelve a guardar las copias de seguridad en { $folder }.
settings-backups-inside-saves = Esa carpeta está dentro de { $folder }, donde el juego guarda las partidas. Las copias de seguridad allí podrían subirse con Steam Cloud o el juego podría tomarlas por un perfil: elige una carpeta fuera de ella.
settings-backups-not-writable = El editor no puede escribir en esa carpeta. Elige otra.
settings-backups-moving = Moviendo las copias de seguridad…
backups-move-title = ¿Mover las copias de seguridad a la nueva carpeta?
backups-move-body = Las copias de seguridad hechas hasta ahora están en { $folder }. Muévelas también, o déjalas allí: las que se queden no aparecen en Copias de seguridad hasta que vuelvas a elegir esa carpeta.
backups-move = Mover copias
backups-leave = Dejarlas allí
backups-moved = Copias de seguridad movidas a { $folder }
backups-move-failed = No se pudieron mover las copias de seguridad: siguen todas en { $folder }, y las nuevas siguen yendo allí
game-settings = En el juego
game-settings-description = Ajustes del propio juego, en su config.cfg. Se hace una copia de seguridad del archivo antes de cada cambio.
game-settings-console = Consola de desarrollador (ábrela en el juego con ~)
game-settings-convoy = Convoyes de hasta { $count } camiones
game-settings-running = Cierra el juego para cambiar esto: escribe sus ajustes al salir.
game-settings-none = No se ha encontrado el archivo de ajustes del juego. Inicia el juego una vez y vuelve.
game-settings-failed = No se han podido cambiar los ajustes del juego: { $error }
settings-updates = Actualizaciones
settings-updates-description = El editor puede preguntar a GitHub si hay una versión más reciente. Es la única vez que usa internet, y no se envía nada sobre ti ni sobre tus partidas. Actualizar es descargar la versión nueva y reemplazar el .exe; tus ajustes y copias de seguridad se quedan.
updates-not-checked = Aún no se ha comprobado.
updates-checking = Comprobando…
updates-up-to-date = Tienes la última versión ({ $version }).
updates-available = La versión { $version } está disponible.
updates-download = Descargar…
updates-failed = No se ha podido contactar con GitHub. Comprueba la conexión e inténtalo de nuevo.
updates-check-now = Comprobar ahora
updates-check-on-start = Comprobar al iniciar el editor
updates-banner = La versión { $version } está disponible
updates-sidebar = Actualizar a { $version }…
update-dialog-body = Tienes la versión { $current }. Descargar te lleva a GitHub, donde puedes conseguir la nueva versión.
update-skip = Omitir esta versión
update-later = Recordármelo más tarde
settings-live-log = Registro de Live
settings-live-log-description = Para informar de un problema con Live. Solo contiene tiempos, nada de tus partidas.
settings-live-log-on = Escribir el registro de Live
settings-live-log-open = Abrir carpeta
settings-reset = Restablecer el editor
settings-reset-description = Deja los ajustes del editor como la primera vez: idioma, tema, carpeta del juego, carpetas añadidas en la pantalla de inicio y la comprobación de actualizaciones. Tus temas, partidas y copias de seguridad se quedan como están.
settings-reset-button = Restablecer los ajustes…
settings-reset-confirm-title = ¿Restablecer los ajustes del editor?
settings-reset-confirm = Restablecer
settings-reset-themes-button = Restablecer ajustes y temas…
settings-reset-themes-none = No tienes temas propios que eliminar.
settings-reset-themes-confirm-title = { $count ->
    [one] ¿Restablecer los ajustes del editor y eliminar tu tema?
   *[other] ¿Restablecer los ajustes del editor y eliminar tus { $count } temas?
}
settings-reset-themes-description = { $count ->
    [one] Deja los ajustes del editor como la primera vez y elimina para siempre el tema que creaste o pegaste: cópialo antes para conservarlo. Tus partidas y copias de seguridad se quedan como están.
   *[other] Deja los ajustes del editor como la primera vez y elimina para siempre los { $count } temas que creaste o pegaste: copia antes los que quieras conservar. Tus partidas y copias de seguridad se quedan como están.
}
settings-reset-themes-confirm = Restablecer y eliminar
settings-about = Acerca de
settings-version = Versión { $version }
settings-source = Código fuente en GitHub
licences-open = Licencias de código abierto
licences-title = Licencias de código abierto
licences-description = El editor está hecho con código de otros proyectos, bajo sus licencias. Primero el código adaptado para él, luego cada biblioteca del editor, con su licencia (abre una para leerla).
settings-not-affiliated = No afiliado a SCS Software ni respaldado por SCS Software.

## Command palette

palette-open = Comandos…
palette-shortcut = Ctrl+K
settings-shortcut = Ctrl+,
palette-placeholder = Escribe un comando o una página…
palette-group-pages = Ir a
palette-group-actions = Acciones
palette-group-app = Partida y aplicación
palette-go = { $page }
palette-max-truck-skills = Todas las habilidades de camión al máximo
palette-max-coach-skills = Todas las habilidades de autocar al máximo
palette-all-adr = { $game ->
    [ats] Todas las clases de mercancías peligrosas
   *[other] Todas las clases ADR
}
palette-repair-trucks = Reparar todos los camiones
palette-repair-coaches = Reparar todos los autocares
palette-repair-trailers = Reparar todos los remolques
palette-refuel-all = Llenar todos los depósitos
palette-save = Guardar…
palette-buy-all-garages = Comprar todos los garajes, todos grandes
palette-upgrade-owned-garages = Mejorar a grandes los garajes adquiridos
palette-discard = Descartar los cambios
palette-theme = Cambiar entre modo claro y oscuro
report-problem = Informar de un problema…
support = Apoyar el desarrollo
support-tip = ¿Te gusta el editor? Deja una propina en Buy Me a Coffee. Se abre en el navegador.
thanks-title = ¿Te gusta el editor?
thanks-body = { $app } es gratis. Si te ha sido útil, puedes apoyar su desarrollo con una propina. Solo te lo preguntará esta vez.
thanks-close = No, gracias
report-this = Informar de este problema
report-description = Abre una incidencia nueva en GitHub en tu navegador, con la versión del editor ya rellenada. No se envía nada hasta que la publicas.
crash-title = El editor se cerró de forma inesperada la última vez
crash-body = Algo fue mal y tuvo que detenerse. Tus partidas no se han tocado: no se escribe nada sin copia de seguridad. Informar de ello abre una incidencia en GitHub con lo ocurrido, para que la revises y la publiques.
crash-dismiss = Descartar
palette-live-settings = Ajustes de Live
palette-save-as-text = Mostrar la partida como texto
palette-report = Informar de un problema en GitHub

## Backups

backups = Copias de seguridad
backups-intro = Cada vez que guardas se hace una copia de seguridad de la ranura, que se conserva fuera de las carpetas del juego. Restaurar una hace antes una copia de lo que hay ahora, así que también se puede deshacer.
backups-none = Aún no hay copias de seguridad
backups-none-body = Se hace una la primera vez que guardas esta ranura.
backup-made-at = Hecha el { $time } (UTC)
backup-show = Mostrar en la carpeta
backup-restore = Restaurar
restore-title = ¿Restaurar «{ $name }» desde esta copia de seguridad?
restore-body = { $changes ->
    [0] Primero se hace una copia de seguridad de lo que hay ahora en la ranura.
    [one] Primero se hace una copia de seguridad de lo que hay ahora en la ranura. Perderás tu cambio sin guardar.
   *[other] Primero se hace una copia de seguridad de lo que hay ahora en la ranura. Perderás tus { $changes } cambios sin guardar.
}
restored-title = «{ $name }» restaurada
restored-body = La ranura vuelve a estar abierta como estaba en la copia de seguridad.
restore-failed = No se ha podido restaurar «{ $name }»

## Overview

amount-hint = Prueba 2,5m, 10k, +1m o -500k.
company-section = Tu empresa
profile-name = Nombre del perfil
company-name = Nombre de la empresa
company-name-description = El nombre de tu empresa y el de tu perfil, para todo el perfil: todas sus partidas. Se guardan en el archivo del perfil, del que se hace una copia de seguridad antes de escribirlo.
money = Dinero
money-description = El saldo bancario de tu empresa.
money-label = Saldo bancario
experience = Experiencia de camión
experience-description = Tu nivel como conductor de camión.
experience-label = Puntos de experiencia de camión
coach-experience = Experiencia de autocar
coach-experience-description = El autocar es una carrera aparte.
coach-experience-label = Puntos de experiencia de autocar
experience-unit = XP
experience-amount = { $amount } XP
skills = Habilidades de camión
level-number = Nivel { $level }
level-progress = { $percent } % para el nivel { $next }
level-progress-label = Progreso hacia el siguiente nivel
level-step = { $count ->
    [one] 1 nivel
   *[other] { $count } niveles
}
coach-skills = Habilidades de autocar
coach-skills-description = Cada habilidad de autocar llega hasta el nivel 3.
coach-services = Servicios de autocar
coach-services-description = Tu carrera de autocar tal como la muestran las estadísticas del juego. El juego las calcula a partir de los servicios que registró, así que los pasajeros se reparten entre ellos.
coach-service-count = Servicios
coach-passengers = Pasajeros transportados
coach-average-satisfaction = Satisfacción media
coach-best-satisfaction = Mejor satisfacción
coach-distance = Distancia en autocar
coach-stops = Paradas de autobús encontradas
coach-stops-found = { $found } de { $count }
coach-perfect-satisfaction = Satisfacción perfecta
coach-perfect-satisfaction-tooltip = Los pasajeros de cada servicio registrado se bajan del todo satisfechos, así que la media y la mejor pasan a ser 100 %.
coach-discover-stops = Descubrir todas las paradas de autobús
coach-discover-stops-tooltip = Marca cada parada de autobús del mapa como encontrada, como si hubieras estado en todas.
coach-skill-longer-duties = Jornadas más largas
coach-skill-longer-duties-description = Más paradas por jornada
coach-skill-demanding-timetables = Horarios estrictos
coach-skill-demanding-timetables-description = Horarios más ajustados que dan más XP
coach-skill-premium-service = Servicio prémium
coach-skill-premium-service-description = Pasajeros que pagan más y perdonan menos
coach-skill-cushioned-journey = Conducción suave
coach-skill-cushioned-journey-description = Conducir con suavidad paga y da más
coach-skill-passenger-favourite = Elección del pasajero
coach-skill-passenger-favourite-description = Conducir sin fallos sube la satisfacción
coach-skill-ecodriving = Conducción económica
coach-skill-ecodriving-description = Gasta menos combustible
skills-description = Haz clic en un nivel para fijarlo. Haz clic otra vez en el nivel más alto relleno para bajarlo.
skills-max = Todas las habilidades al máximo
skill-level = Nivel { $level }
skill-level-of = { $skill }: nivel { $level } de { $max }
skill-long-distance = Larga distancia
skill-long-distance-description = Desbloquea trabajos por rutas más largas
skill-high-value-cargo = Mercancía de gran valor
skill-high-value-cargo-description = Cargas valiosas que pagan más
skill-fragile-cargo = Mercancía frágil
skill-fragile-cargo-description = Cargas que se rompen con facilidad
skill-just-in-time = Entrega a tiempo
skill-just-in-time-description = Trabajos urgentes con plazos ajustados
skill-ecodriving = Conducción económica
skill-ecodriving-description = Gasta menos combustible
adr = { $game ->
    [ats] Mercancías peligrosas
   *[other] ADR
}
adr-description = Las mercancías peligrosas que tu conductor puede transportar.
adr-all = Todas las clases
adr-none = Ninguna
adr-some = { $count } de { $total } clases
adr-explosives = Explosivos
adr-gases = Gases
adr-flammable-liquids = Líquidos inflamables
adr-flammable-solids = Sólidos inflamables
adr-toxic = Sustancias tóxicas
adr-corrosive = Sustancias corrosivas
hq = Central

## All data

all-data-intro = Cada unidad de la partida, y cada valor que contiene. Elige un tipo, luego una unidad y luego un valor que cambiar.
all-data-search = Buscar en cada valor, campo y unidad
all-data-search-count = { $count ->
    [0] Nada coincide
    [one] 1 coincidencia
   *[other] { $amount } coincidencias
}
all-data-search-more = Las primeras { $count } coincidencias
all-data-results = Resultados de la búsqueda
all-data-kinds = Tipos
all-data-units = Unidades
all-data-values = Valores
all-data-filter = Filtrar tipos
all-data-kind = Tipo
all-data-count = Unidades
all-data-unit = Unidad
all-data-field = Campo
all-data-value = Valor
all-data-items = { $count ->
    [one] 1 elemento
   *[other] { $count } elementos
}
all-data-pick-value = Elige un valor
all-data-apply = Aplicar
all-data-revert = Revertir
all-data-wrong-shape = Este valor contiene { $expected }; escribe uno así (el texto conserva sus comillas).
all-data-view-values = Valores
all-data-view-text = Texto
all-data-text-intro = El archivo tal como lo lee el juego, con los cambios que aún no has guardado. Edítalo y aplica, o busca en él con Ctrl+F.
all-data-text-game = La partida en sí
all-data-text-info = El resumen que muestra la lista de partidas del juego: dinero, nivel, DLC
all-data-text-label = { $file } como texto
all-data-save-copy = Guardar una copia…
all-data-save-copy-tooltip = Guarda { $file } como archivo de texto, para abrirlo en un editor de texto o conservarlo. La partida en sí no cambia.
all-data-copied = Copia de { $file } guardada
all-data-copy-failed = No se ha podido guardar una copia de { $file }
all-data-import-not-a-save = { $file } no es un game.sii, info.sii ni profile.sii.
all-data-import-tooltip = Toma los cambios de una copia del game.sii, info.sii o profile.sii de esta partida (como texto, o tal como lo escribe el juego), para revisarlos y guardarlos.
all-data-import = Importar…
all-data-text-problem-login = El inicio de sesión de World of Trucks no se puede cambiar aquí.
all-data-text-problem-empty = { $line ->
    [0] Un elemento de { $field } no tiene valor: puede faltar una línea.
   *[other] Línea { $line }: un elemento de { $field } no tiene valor: puede faltar una línea.
}
all-data-text-problem-shape = { $line ->
    [0] { $field } contiene { $expected }; escribe algo así (el texto conserva sus comillas).
   *[other] Línea { $line }: { $field } contiene { $expected }; escribe algo así (el texto conserva sus comillas).
}
all-data-text-problem-list = { $line ->
    [0] { $field } no puede pasar de un valor a una lista, ni al revés.
   *[other] Línea { $line }: { $field } no puede pasar de un valor a una lista, ni al revés.
}
all-data-text-problem-fields = { $line ->
    [0] Los campos de { $unit } no coinciden con la partida: no se pueden añadir, quitar, renombrar ni mover campos.
   *[other] Línea { $line }: los campos de { $unit } no coinciden con la partida: no se pueden añadir, quitar, renombrar ni mover campos.
}
all-data-text-problem-units = { $line ->
    [0] Las unidades no coinciden con las de esta partida. Aquí no se pueden añadir, quitar ni mover unidades, y una copia puede ser de otra partida, o de antes de que el juego volviera a guardar.
   *[other] Línea { $line }: las unidades no coinciden con las de esta partida. Aquí no se pueden añadir, quitar ni mover unidades, y una copia puede ser de otra partida, o de antes de que el juego volviera a guardar.
}
all-data-text-problem-unreadable = { $line ->
    [0] El texto no se puede leer como una partida: puede faltar una llave, dos puntos o unas comillas.
   *[other] La línea { $line } no se puede leer como parte de una partida: puede faltar una llave, dos puntos o unas comillas.
}
all-data-text-overridden = { $count ->
    [one] Un valor que has escrito también lo fija otro cambio (como Todo al máximo), que gana. Deshaz ese cambio para conservar el tuyo.
   *[other] { $count } valores que has escrito también los fijan otros cambios (como Todo al máximo), que ganan. Deshaz esos cambios para conservar los tuyos.
}
all-data-text-applied = { $count ->
    [one] Un cambio del texto, en la lista de cambios por guardar.
   *[other] { $count } cambios del texto, en la lista de cambios por guardar.
}
all-data-text-same = No hay diferencias con la partida.
all-data-text-busy = Primero aplica o descarta tu edición.
all-data-text-apply-tooltip = Convierte lo que has cambiado en cambios por guardar, comprobados como en Valores. No se escribe nada hasta que guardes.
all-data-text-discard = Descartar la edición
all-data-text-edited = Aún sin aplicar
all-data-text-profile = El perfil: nombre de la empresa y del perfil, cara, mods. Para cada partida del perfil
all-data-text-intro-profile = Común a todas las partidas del perfil, y mostrado sin tu inicio de sesión de World of Trucks. Edítalo y aplica, o busca en él con Ctrl+F.
shape-bool = true o false
shape-number = un número
shape-text = texto entre comillas
shape-id = un identificador o un nombre
shape-vector = números entre paréntesis
shape-value = un valor

## Map

map-summary = { $visited } de { $count } ciudades visitadas
map-visit-all = Visitar todas las ciudades
map-visit-all-tooltip = Marca cada ciudad como visitada, como si hubieras pasado por todas.
map-visits = { $count ->
    [0] No visitada
    [one] 1 vez
   *[other] { $count } veces
}
column-visits = Visitada
map-table = Ciudades
map-dealers = Concesionarios
map-recruitments = Agencias de empleo
map-dealers-summary = { $unlocked } de { $count ->
    [one] 1 concesionario
   *[other] { $count } concesionarios
}
map-recruitments-summary = { $unlocked } de { $count ->
    [one] 1 agencia de empleo
   *[other] { $count } agencias de empleo
}
map-unlocked-count = { $count } desbloqueados
map-unlocked-of = { $unlocked } de { $count } desbloqueados
map-unlock-dealers = Desbloquear todos los concesionarios
buy-online = Compra de camiones en línea
buy-online-locked = Bloqueada
buy-online-unlocked = Desbloqueada
map-unlock-dealers-tooltip = Desbloquea el concesionario de cada ciudad que tiene uno, como si hubieras pasado por delante de todos.
map-unlock-recruitments = Desbloquear todas las agencias
map-unlock-recruitments-tooltip = Desbloquea la agencia de empleo de cada ciudad que tiene una, como si hubieras pasado por delante de todas.
map-needs-game = Desbloquear concesionarios y agencias necesita el juego instalado en este PC: sus datos dicen qué ciudades los tienen.
map-agencies-reading = Qué ciudades tienen agencia de empleo se lee del mapa del juego, un momento después que el resto de sus datos.
column-dealer = Concesionario
column-recruitment = Agencia de empleo
map-place-unlocked = Desbloqueado
map-place-locked = Sin descubrir
city-place-missing = No hay en esta ciudad
city-place-unknown = No se sabe
city-visit = Marcar como visitada
city-visit-tooltip = Marca la ciudad como visitada, como si hubieras pasado por ella.
city-unlock = Desbloquear
city-unlock-tooltip = Lo desbloquea, como si hubieras pasado por delante.
city-unvisit = Marcar como no visitada
city-unvisit-tooltip = Marca la ciudad como nunca visitada, como en un perfil nuevo. El juego la cuenta otra vez la próxima vez que pases por ella.
city-lock = Bloquear
city-lock-tooltip = Lo bloquea de nuevo, como si nunca hubieras pasado por delante.
city-open-garage = Abrir
city-show-on-map = Mostrar en el mapa

## Garages

garages = Garajes
garages-before = Como estaban
garages-after = { $bought ->
    [0] { $upgraded ->
        [one] 1 mejorado a grande
       *[other] { $upgraded } mejorados a grande
    }
    [one] { $upgraded ->
        [0] 1 comprado, grande
       *[other] 1 comprado y { $upgraded } mejorados, todos grandes
    }
   *[other] { $upgraded ->
        [0] { $bought } comprados, todos grandes
       *[other] { $bought } comprados y { $upgraded } mejorados, todos grandes
    }
}
garages-summary = { $count ->
    [one] 1 ciudad
   *[other] { $count } ciudades
} · { $owned } adquiridos · { $large } grandes
garages-upgrade-owned = Mejorar los adquiridos
garages-upgrade-owned-tooltip = Hace grande cada garaje que tienes: 5 camiones y 5 conductores.
garages-buy-all = Comprar todos
garages-buy-all-tooltip = Compra el garaje de cada ciudad, todos grandes.
garage-not-owned = No adquirido
garage-large = Grande
garage-slots = { $count ->
    [one] 1 espacio
   *[other] { $count } espacios
}
garage-filled = { $filled } de { $slots }
column-city = Ciudad
column-garage-size = Garaje
column-trucks = Camiones
column-drivers = Conductores
garages-table = Garajes

## Drivers

drivers-summary = { $count ->
    [0] Aún no hay conductores contratados
    [one] 1 conductor
   *[other] { $count } conductores
} · { $maxed ->
    [0] ninguno al máximo
   *[other] { $maxed } al máximo
}
drivers-max-all = Todos los conductores al máximo
drivers-max-all-tooltip = { $game ->
    [ats] Cada habilidad en su nivel más alto y todas las clases de mercancías peligrosas, para cada conductor contratado.
   *[other] Cada habilidad en su nivel más alto y todas las clases ADR, para cada conductor contratado.
}
drivers-maxed = { $count ->
    [one] 1 conductor puesto al máximo
   *[other] { $count } conductores puestos al máximo
}
column-hometown = Ciudad natal
column-location = Ahora en
column-experience = Experiencia
column-skills = Habilidades
column-adr = { $game ->
    [ats] Mercancías peligrosas
   *[other] ADR
}
drivers-table = Conductores
skills-short = { $long } · { $value } · { $fragile } · { $urgent } · { $eco }
adr-count = { $count } de { $total }

## Fleet

fleet-trucks = { $count ->
    [one] 1 camión
   *[other] { $amount } camiones
}
fleet-worn = { $count ->
    [0] todos en buen estado
    [one] 1 necesita reparación
   *[other] { $amount } necesitan reparación
}
fleet-coaches = { $count ->
    [one] 1 autocar
   *[other] { $amount } autocares
}
fleet-tab-trucks = Camiones · { $count }
fleet-tab-coaches = Autocares · { $count }
fleet-summary = { $vehicles } · { $worn }
fleet-none = Aún no tienes camiones propios
fleet-none-body = Añade uno aquí, o compra uno en un concesionario en el juego.
fleet-none-trailers = Aún no tienes remolques propios
fleet-none-trailers-body = Añade uno aquí, o compra uno en Comprar remolques en el juego.
repair-all = Reparar todo
repairs = Reparaciones
repairs-before = Desgastado
repairs-after = { $count ->
    [one] 1 vehículo reparado
   *[other] { $count } vehículos reparados
}
column-truck = Modelo
column-plate = Matrícula
column-garage = Garaje
column-odometer = Kilometraje
column-wear = Desgaste
repair = Reparar
refuel-all = Llenar todos los depósitos
refuel-all-tooltip = Llena el depósito de combustible de cada camión o autocar de esta lista.
column-fuel = Combustible
vehicle-in-use = En ruta ahora
vehicle-parked = Aparcado en { $city }
fuel = Combustible
fuel-before = Como estaba
fuel-after = { $count ->
    [one] 1 depósito lleno
   *[other] { $count } depósitos llenos
}
fleet-trailers = { $count ->
    [one] 1 remolque
   *[other] { $amount } remolques
}
fleet-tab-trailers = Remolques · { $count }
no-garage = Sin garaje
percent = { $amount } %
amount-with-unit = { $amount } { $unit }
unit-km = km
unit-mi = mi
unit-kg = kg
unit-lb = lb
unit-t = t
trucks-table = Vehículos
unknown-truck = Modelo desconocido

# Moving trucks and drivers; the current job
move-garage-full = { $city } · lleno
move-what-truck = { $model } · { $plate }
move-what-driver = Conductor de { $city }
driver-truck = Camión
driver-truck-none = Sin camión
driver-truck-open = Abrir el camión
garage-driver-open = Abrir el conductor
move-hint = Elige otro garaje para moverlo allí.
move-with-driver = Su conductor se mueve con él.
move-with-truck = Su camión se mueve con él.
move-no-room = Ningún otro garaje tiene un espacio libre. Compra o mejora uno en Garajes.
move-is-players = Este lo conduces tú: va adonde lo lleves.
current-job = Trabajo actual
current-job-summary = { $cargo } a { $city }
current-job-no-deadline = Sin plazo
current-job-cancelled = Cancelado
current-job-deadline = Plazo
current-job-late = Con retraso
current-job-remove-deadline = Quitar el plazo
current-job-cancel = Cancelar el trabajo
current-job-redirect = Cambiar el destino…
current-job-redirect-tip = Enviarlo a otra empresa, o de vuelta a donde empezó.
current-job-redirect-unavailable = Este tipo de trabajo solo se puede cambiar en el juego.
current-job-destination = Destino
job-destination-title = Cambiar el destino
job-destination-description = Elige una empresa donde entregar. La carga, el remolque y el pago no cambian. Elige el punto de partida para terminar el trabajo sin salir del recinto.
job-destination-start = Punto de partida: { $company }, { $city }
current-job-cancelled-note = Se cancela al guardar, sin penalización. Deshacer lo recupera.
current-job-freight-market = Del mercado de transportes, con tu camión y el remolque de la empresa. Cancelarlo aquí no cuesta nada.
current-job-external = Una entrega de WoT, con tu camión y el remolque de la empresa. Cancelarla aquí no cuesta nada.
current-job-quick-job = Un trabajo rápido con el camión de la empresa. El editor aún no puede cancelarlos: cancélalo en el juego.
current-job-own-trailer = Un trabajo del mercado de mercancías con tu propio remolque. El editor aún no puede cancelarlos: cancélalo en el juego.
current-job-special = Un transporte especial. El editor no puede cancelarlos: cancélalo en el juego.

# Removing from the company; roads
remove-truck = Quitar el camión
remove-trailer = Quitar el remolque
remove-driver = Quitar el conductor
remove-garage = Quitar el garaje
remove-tooltip = Lo saca de tu empresa al guardar. A diferencia de vender en el juego, no recibes dinero por él. Deshacer lo recupera.
remove-why-yours = Este lo conduces tú: se queda.
remove-why-your-trailer = Llevas este remolque: se queda.
remove-why-has-driver = Un conductor lleva este camión. Quita antes al conductor, o muévelo.
remove-why-in-use = Este remolque está en el trabajo en curso.
remove-why-headquarters = Esta es tu oficina central. Haz antes de otro garaje la oficina central.
remove-why-not-empty = Mueve o quita antes sus camiones, conductores y remolques.
remove-why-unknown = Las listas de esta partida no tienen una forma que el editor conozca (¿una versión más reciente del juego?), así que no va a adivinar.
removal-before = En tu empresa
removal-after = Quitado
copy-to-garage = Copiar a un garaje
copy-tooltip = Añade una copia a tu empresa al guardar, en el garaje que elijas: mismas piezas, pintura y desgaste, y una matrícula propia. Deshacer la quita.
copy-no-room = Ninguno de tus garajes tiene sitio para otro: compra o mejora uno en Garajes, o libera un espacio.
copy-change = Copia nueva
copy-change-before = Ninguna
buy-truck = Añadir un camión…
buy-truck-title = Añadir un camión
buy-truck-description = Añade un camión nuevo a tu empresa al guardar, tal como lo venden ya montado los concesionarios del juego, en un garaje con un espacio libre. No se paga nada: tu dinero se queda como está. Deshacer lo quita.
buy-truck-model = Camión
buy-truck-option = { $chassis } · { $engine } · { $price }
buy-button = Añadir
buy-truck-added = Camión añadido: entra en tu empresa al guardar.
buy-truck-choose = Elige un camión y un garaje.
buy-reading = Leyendo los concesionarios del juego…
buy-needs-game = Los camiones y remolques vienen de los propios concesionarios del juego, lo que necesita el juego instalado en este PC (ver Ajustes del juego).
buy-truck-no-room = Ninguno de tus garajes tiene un espacio de camión libre: compra o mejora uno en Garajes, o libera un espacio.
buy-change = Camión nuevo
buy-change-many = { $count } en { $place }
buy-trailer = Añadir un remolque…
buy-trailer-title = Añadir un remolque
buy-trailer-description = Añade un remolque nuevo a tu empresa al guardar, tal como lo vende ya montado el juego en Comprar remolques, en un garaje con sitio para uno. No se paga nada: tu dinero se queda como está. Deshacer lo quita.
buy-trailer-model = Remolque
buy-trailer-option = { $chassis } · { $price }
buy-trailer-option-train = { $chassis } · tren de carretera de { $count } · { $price }
buy-trailer-added = Remolque añadido: entra en tu empresa al guardar.
buy-trailer-choose = Elige un remolque y un garaje.
buy-trailer-no-room = Ninguno de tus garajes tiene sitio para otro remolque (en un garaje caben tantos como espacios de camión tiene): compra o mejora uno en Garajes.
buy-trailer-change = Remolque nuevo
buy-coach = Añadir un autocar…
buy-coach-title = Añadir un autocar
buy-coach-description = Añade un autocar nuevo a tus autocares al guardar, tal como lo vende ya montado el concesionario de autocares del juego. No se paga nada: tu dinero se queda como está. Deshacer lo quita.
buy-coach-model = Autocar
buy-coach-added = Autocar añadido: se suma a tus autocares al guardar.
buy-coach-choose = Elige un autocar.
buy-coach-change = Autocar nuevo
hire-driver = Añadir un conductor…
hire-driver-title = Añadir un conductor
hire-driver-description = Añade a tu empresa, al guardar, uno de los conductores que esta partida aún tiene para contratar, en un garaje con un espacio de conductor libre. No se paga nada: tu dinero se queda como está. Deshacer lo quita.
hire-driver-option = { $levels ->
    [0] Sin niveles de habilidad
    [one] 1 nivel de habilidad
   *[other] { $levels } niveles de habilidad
} · { $experience } XP
hire-driver-skill = { $skill } { $level }
hire-driver-hazard = { $game ->
    [ats] Mercancías peligrosas: { $classes }
   *[other] ADR: { $classes }
}
hire-driver-no-skills = Aún sin habilidades
hire-driver-added = Conductor añadido: entra en tu empresa al guardar.
hire-driver-choose = Elige un garaje y un conductor.
hire-driver-no-room = Ninguno de tus garajes tiene un espacio de conductor libre: compra o mejora uno en Garajes, o libera un espacio.
hire-driver-none-left = No quedan conductores que añadir: todos los que esta partida tiene para contratar ya están en tu empresa.
hire-driver-garage-full = Este garaje no tiene un espacio de conductor libre.
hire-driver-quick = Añadir un conductor
hire-driver-quick-tooltip = Añade a este garaje, al guardar, el conductor más hábil que queda por contratar. No se paga nada. Deshacer lo quita. Para elegir tú al conductor, usa Añadir un conductor… en Conductores.
truck-driver = Conductor
truck-driver-none = Sin conductor
truck-driver-you = Tú
hire-driver-for-truck-tooltip = Al guardar, el conductor más hábil que queda por contratar conduce este camión. No se paga nada. Deshacer lo quita.
hire-fill = Llenar los garajes
hire-fill-tooltip = Añade un conductor a cada espacio de conductor libre al guardar, los más hábiles a los camiones que no tienen ({ $count } por añadir). No se paga nada. Deshacer los quita.
hire-fill-done = { $count ->
    [one] 1 conductor añadido: entra en tu empresa al guardar.
   *[other] { $count } conductores añadidos: entran en tu empresa al guardar.
}
hire-fill-ran-out = Quedan espacios libres: esta partida no tiene más conductores para contratar.
hire-fill-these = Llenar de conductores
hire-fill-these-tooltip = Añade un conductor a cada espacio de conductor libre de aquí al guardar, los más hábiles a los camiones que no tienen. No se paga nada. Deshacer los quita.
hire-fill-these-no-room = Aquí no hay ningún espacio de conductor libre que llenar.
buy-fill = Llenar de camiones…
buy-fill-title = Llenar de camiones
buy-fill-description = Añade el camión que elijas a cada espacio de camión libre de aquí al guardar, tal como lo venden ya montado los concesionarios del juego, cada uno con una matrícula propia. No se paga nada: tu dinero se queda como está. Deshacer los quita.
buy-fill-count = { $trucks ->
    [one] 1 camión
   *[other] { $trucks } camiones
} en { $garages ->
    [one] 1 garaje
   *[other] { $garages } garajes
}
buy-fill-added = { $count ->
    [one] 1 camión añadido: entra en tu empresa al guardar.
   *[other] { $count } camiones añadidos: entran en tu empresa al guardar.
}
buy-fill-no-room = Aquí no hay ningún espacio de camión libre que llenar.
buy-fill-choose = Elige un camión.
hire-change = Conductores nuevos
hire-change-after = { $count ->
    [one] 1 conductor
   *[other] { $count } conductores
}
coach-change-after = Tus autocares
fleet-none-coaches = Aún no tienes autocares propios
fleet-none-coaches-body = Añade uno aquí, o compra uno en el concesionario de autocares en el juego.
copy-coach = Copiar el autocar
copy-coach-tooltip = Añade una copia a tus autocares al guardar: mismas piezas, pintura y desgaste, y una matrícula propia. Deshacer la quita.
change-career = Carrera
change-you = Tú
change-cities = Ciudades
change-wear = Desgaste: { $part }
change-on = Activado
changes-none = Nada difiere de la partida en disco.
roads-what = Carreteras visitadas
roads-count = { $count ->
    [one] 1 tramo de carretera
   *[other] { $amount } tramos de carretera
}
roads-none = Ninguna
map-forget-roads = Olvidar las carreteras visitadas
map-forget-roads-tooltip = Las carreteras descubiertas del mapa empiezan de cero, como en un perfil nuevo. Las ciudades que has visitado siguen visitadas.
map-discover-roads = Descubrir todas las carreteras
map-discover-roads-tooltip = Marca cada carretera y cruce del mapa como recorridos, los tuyos y los de tus DLC de mapa, leídos del propio mapa del juego. Las ciudades en las que no has estado siguen sin visitar.
map-discover-roads-needs-game = Necesita el juego instalado en este PC: su mapa dice dónde están las carreteras.
map-discover-roads-confirm-title = ¿Descubrir todas las carreteras?
map-discover-roads-confirm-body = Cada carretera y cruce del mapa, los tuyos y los de tus DLC de mapa, se marca como recorrido. Puede que el juego cuente estas carreteras para sus logros{ $game ->
    [ats] {""}
   *[other] , como Pathfinder (40.000 km de carreteras descubiertas)
}, pero no se sabe si lo hace, ni cuándo. Deshacer lo revierte hasta que guardas, y antes se hace una copia de seguridad de la partida.
map-view-driven = Recorridas
map-view-not-driven = Aún sin recorrer
map-view-undrivable = Carreteras no transitables
map-view-hide-undrivable = Ocultar carreteras no transitables
map-view-truck = Tu camión
map-view-as-dots = Carreteras como puntos
map-view-garages = Tus garajes
map-view-names = Nombres de ciudades
map-view-hide = Haz clic para ocultar
map-view-show = Haz clic para mostrar
map-view-drawing = Dibujando el mapa…
map-view-needs-game = Necesita el juego instalado en este PC: el mapa viene de sus archivos.
map-view-hint = Rueda para ampliar, arrastra para mover, haz clic para abrir
map-view-zoom-in = Acercar
map-view-zoom-out = Alejar
map-view-fit = Todo el mapa
map-view-find = Buscar una ciudad…

# Truck and trailer details
plate-colours = Colores de la matrícula
plate-colours-pick = Elegir…
plate-world-of-trucks = Tu camión lleva siempre tu matrícula de World of Trucks: el juego la pone en el camión que sea el tuyo cada vez que se carga una partida. Cámbiala en World of Trucks: My page → Profile customization (Game default devuelve la matrícula al juego).
plate-plain = La matrícula del juego
plate-black-on-yellow = Negro sobre amarillo
plate-black-on-white = Negro sobre blanco
plate-white-on-black = Blanco sobre negro
plate-white-on-blue = Blanco sobre azul
plate-white-on-red = Blanco sobre rojo
plate-white-on-green = Blanco sobre verde
plate-gold-on-black = Dorado sobre negro
plate-custom = Otros colores
truck-engine = Motor
truck-transmission = Transmisión
truck-part-pick = Elegir…
truck-part-loading = Leyendo el juego…
preview-needs-game = La vista 3D necesita el juego instalado en este PC.
preview-unknown = Este vehículo no se puede mostrar en 3D. Es de un mod, o de un DLC que no tienes instalado.
preview-label = Vista 3D. Las flechas giran, + y − acercan y alejan.
preview-hint = Arrastra para girar. Haz clic y usa la rueda para acercar.
preview-hint-large = Arrastra para girar, usa la rueda para acercar
preview-title = Vista 3D
preview-large = Vista ampliada
preview-missing = { $count ->
    [one] Una pieza no se muestra. Es de un mod, o de un DLC que no tienes instalado.
   *[other] { $count } piezas no se muestran. Son de un mod, o de un DLC que no tienes instalado.
}
parts-title = Piezas
parts-title-of = Piezas: { $name }
parts-area = Zona
parts-none = Ninguna
parts-other-dlcs = Hay más piezas en DLC que esta partida no tiene: { $dlcs }
parts-change = Cambiar piezas…
parts-change-tip = Cambia parachoques, luces, ruedas y más.
parts-needs-game = Necesita el juego instalado en este PC.
parts-area-bumpers = Parachoques y barras
parts-area-front = Frontal y parrilla
parts-area-lights = Luces
parts-area-roof = Techo
parts-area-mirrors = Espejos
parts-area-cab = Puertas y laterales de la cabina
parts-area-fenders = Guardabarros y faldillas
parts-area-sides = Faldones laterales y depósitos
parts-area-exhausts = Escapes
parts-area-rear = Parte trasera
parts-area-front-wheels = Ruedas delanteras
parts-area-rear-wheels = Ruedas traseras
parts-area-interior = Dentro de la cabina
parts-area-decorations = Decoración
parts-area-other = Otros
parts-slot-front-bumper = Parachoques delantero
parts-slot-rear-bumper = Parachoques trasero
parts-slot-bumper-bar = Barra del parachoques
parts-slot-front-bar = Barra delantera
parts-slot-bull-bar = Defensa delantera
parts-slot-air-dam = Spoiler delantero
parts-slot-headlight-guards = Protectores de faros
parts-slot-side-sensor = Sensor lateral
parts-slot-grille = Parrilla
parts-slot-lower-grille = Parrilla inferior
parts-slot-grille-insert = Inserto de la parrilla
parts-slot-lower-grille-insert = Inserto inferior de la parrilla
parts-slot-grille-trim = Moldura de la parrilla
parts-slot-lower-grille-trim = Moldura inferior de la parrilla
parts-slot-windscreen-bar = Barra bajo el parabrisas
parts-slot-windscreen-trim = Moldura del parabrisas
parts-slot-front-logo = Logo delantero
parts-slot-lower-front-logo = Logo delantero inferior
parts-slot-front-badge = Emblema delantero
parts-slot-front-banner = Cartel delantero
parts-slot-front-trim = Moldura delantera
parts-slot-front-equipment = Equipamiento delantero
parts-slot-hood = Capó
parts-slot-hood-ornament = Figura del capó
parts-slot-stone-guard = Rejilla antipiedras
parts-slot-bug-deflector = Deflector de insectos
parts-slot-fender-guards = Protectores de guardabarros
parts-slot-headlights = Faros
parts-slot-bumper-lights = Luces del parachoques
parts-slot-grille-lights = Luces de la parrilla
parts-slot-upper-lights = Luces delanteras superiores
parts-slot-turn-signals = Intermitentes
parts-slot-rear-lights = Luces traseras
parts-slot-beacon = Luz giratoria
parts-slot-chassis-beacon = Luz giratoria del chasis
parts-slot-roof-marker-lights = Luces de gálibo del techo
parts-slot-side-marker-lights = Luces de gálibo laterales
parts-slot-side-reflectors = Reflectantes laterales
parts-slot-sun-visor = Visera
parts-slot-roof-bar = Barra de techo
parts-slot-roof-fairing = Carenado de techo
parts-slot-roof-deflector = Deflector de techo
parts-slot-roof-window = Ventana de techo
parts-slot-left-horn = Bocina izquierda
parts-slot-right-horn = Bocina derecha
parts-slot-horns = Bocinas
parts-slot-side-mirrors = Espejos laterales
parts-slot-front-mirror = Espejo frontal
parts-slot-kerb-mirror = Espejo de bordillo
parts-slot-left-front-mirror = Espejo frontal izquierdo
parts-slot-right-front-mirror = Espejo frontal derecho
parts-slot-mirror-guards = Protectores de espejos
parts-slot-inside-mirror = Espejo interior
parts-slot-door-handles = Tiradores de las puertas
parts-slot-steps = Estribos
parts-slot-cab-steps = Estribos de la cabina
parts-slot-doors = Puertas
parts-slot-side-panels = Paneles laterales
parts-slot-side-badge = Emblema lateral
parts-slot-side-logo = Logo lateral
parts-slot-power-badge = Emblema de potencia
parts-slot-side-deflectors = Deflectores laterales
parts-slot-corner-deflectors = Deflectores de esquina
parts-slot-side-trim = Molduras laterales
parts-slot-decals = Calcomanías
parts-slot-warning-sticker = Adhesivo de advertencia
parts-slot-handrails = Pasamanos
parts-slot-windscreen = Parabrisas
parts-slot-air-filters = Filtros de aire
parts-slot-air-intake = Toma de aire
parts-slot-air-filter-cover = Cubierta del filtro de aire
parts-slot-front-fenders-cab = Guardabarros delanteros, cabina
parts-slot-front-fenders-chassis = Guardabarros delanteros, chasis
parts-slot-rear-fenders = Guardabarros traseros
parts-slot-rear-fender-tops = Guardabarros traseros, parte superior
parts-slot-front-mudflaps = Faldillas delanteras
parts-slot-rear-mudflaps = Faldillas traseras
parts-slot-mudflaps = Faldillas
parts-slot-mudguards = Guardafangos
parts-slot-side-skirts = Faldones laterales
parts-slot-side-skirt-bars = Barras de los faldones
parts-slot-side-skirt-holders = Soportes de los faldones
parts-slot-fuel-tank = Depósito de combustible
parts-slot-air-tank = Depósito de aire
parts-slot-exhaust = Escape
parts-slot-left-exhaust = Escape izquierdo
parts-slot-middle-exhaust = Escape central
parts-slot-right-exhaust = Escape derecho
parts-slot-chassis-cover = Cubierta del chasis
parts-slot-trailer-cables = Cables del remolque
parts-slot-headache-rack = Protector de cabina
parts-slot-back-of-cab = Parte trasera de la cabina
parts-slot-rear-window = Ventana trasera
parts-slot-rear-panel = Panel trasero
parts-slot-rear-badge = Emblema trasero
parts-slot-rear-logo = Logo trasero
parts-slot-destination-sign = Letrero de destino
parts-slot-tyres = Neumáticos
parts-slot-rims = Llantas
parts-slot-hubs = Bujes
parts-slot-wheel-nuts = Tuercas de rueda
parts-slot-wheel-covers = Tapacubos
parts-slot-steering-wheel = Volante
parts-slot-driver-seat = Asiento del conductor
parts-slot-passenger-seat = Asiento del acompañante
parts-slot-passenger-seats = Asientos de pasajeros
parts-slot-carpet = Alfombra
parts-slot-curtains = Cortinas
parts-slot-windscreen-curtain = Cortina del parabrisas
parts-slot-door-trim = Moldura de las puertas
parts-slot-window-trim = Moldura de las ventanillas
parts-slot-interior-trim = Molduras interiores
parts-slot-display = Pantalla
parts-slot-lit-sign = Letrero luminoso
parts-slot-interior-lights = Iluminación interior
parts-slot-dashboard-space = Espacio para objetos en el salpicadero
parts-slot-cup-holders = Portavasos
parts-slot-windscreen-space = Espacio para objetos en el parabrisas
parts-slot-phone = Teléfono o navegador
parts-slot-cabinet = Armario
parts-slot-in-cup-holder = En el portavasos
parts-slot-pillow = Almohada
parts-slot-windscreen-sign = Letrero del parabrisas
parts-slot-on-air-vent = En la rejilla de aire
parts-slot-on-bed = En la cama
parts-slot-large-item = Objeto grande
parts-slot-small-item = Objeto pequeño
parts-slot-on-seat = En el asiento
parts-slot-on-dashboard = En el salpicadero
parts-slot-hanging = Adorno colgante
parts-slot-left-flag = Bandera izquierda
parts-slot-right-flag = Bandera derecha
parts-slot-front-left-flag = Bandera delantera izquierda
parts-slot-front-right-flag = Bandera delantera derecha
parts-slot-other = Otra pieza
outfit-change = Piezas y pintura
outfit-before = Las suyas
outfit-after = Copiadas
outfit-copy = Copiar piezas y pintura
outfit-copy-tooltip = Luego pégalas en otro del mismo modelo, en esta partida o en otra.
outfit-wear = Pegar piezas y pintura
outfit-paste = Pegar
outfit-wear-tooltip = Cambia sus piezas y su pintura por las que copiaste.
outfit-why-none = Copia primero las piezas y la pintura de otro del mismo modelo.
outfit-why-model = Lo que copiaste es de otro modelo.
outfit-why-format = Lo que copiaste es de una partida hecha con otra versión del juego.
outfit-why-dlc = Lo que copiaste usa un DLC que esta partida no tiene.
outfit-copied = Piezas y pintura copiadas
paint = Pintura
paint-job = Pintura
paint-job-pick = Elige una pintura
paint-base = Color base
paint-colour-1 = Primer color
paint-colour-2 = Segundo color
paint-colour-3 = Tercer color
paint-locked = Los colores de esta pintura los fija el juego.
saved-colours = Colores guardados
saved-colours-count = { $count ->
    [0] Ninguno
    [one] 1 color
   *[other] { $count } colores
}
saved-colours-open = Colores guardados…
saved-colours-description = Los colores guardados en la pantalla de pintura del juego, para toda la empresa: 8, cada uno de hasta cuatro colores (el juego guarda juntos los colores de una pintura; un color solo usa el primero). Aparecen como opciones rápidas en la pintura de cada vehículo.
saved-colours-slot = Color guardado { $slot }
saved-colours-colour = Color guardado { $slot }, color { $colour }
saved-colours-copy = Copiar como texto
saved-colours-copy-tooltip = Copia los colores como texto para compartir: #RRGGBB por cada color guardado, los colores de un conjunto unidos por /.
saved-colours-copied = Colores copiados
saved-colours-paste = Pegar texto
saved-colours-paste-tooltip = Toma del portapapeles colores compartidos como texto (#RRGGBB, un conjunto unido por /, - para uno vacío), desde el primer color guardado en adelante.
saved-colours-not-colours = El portapapeles no contiene colores como texto: #RRGGBB por cada color guardado, separados por espacios.
truck-badge = Insignia lateral
truck-remove-badge = Quitarla
truck-remove-badge-tooltip = Quita la insignia del motor de los lados de la cabina (la insignia de delante se queda).
trailer-load = Carga
trailer-cargo = Mercancía
trailer-empty-weight = Peso en vacío
trailer-countries = { $game ->
    [ats] Estados
   *[other] Países
}
trailer-everywhere = En todas partes
trailer-allow-everywhere = Permitir en todas partes
edit-restricted = { $game ->
    [ats] Solo algunos estados
   *[other] Solo algunos países
}
edit-unrestricted = En todas partes
edit-fuel = { $percent } % de combustible
edit-badge = Con la insignia lateral
edit-no-badge = Sin insignia lateral
edit-plate = { $plate } · { $colours }
edit-wear = { $part }: desgaste del { $percent } %

# Profile tools
profile-tools-open = Herramientas del perfil…
profile-tools-title = Perfil «{ $name }»
profile-tools-backup = Hacer una copia de seguridad del perfil
profile-tools-backup-description = Una copia de todo el perfil (cada partida, sus fotos y ajustes), guardada con las demás copias de seguridad.
profile-tools-backup-now = Copiar ahora
profile-tools-backed-up = Copia de seguridad hecha ({ $size } MB).
profile-tools-copy = Hacer una copia
profile-tools-copy-description = Un segundo perfil con todo lo que tiene este, con un nombre nuevo. Se crea en este PC (Steam Cloud solo muestra los perfiles creados por el juego), y sin tu inicio de sesión de World of Trucks: vincúlalo en el juego si quieres.
profile-tools-copy-suggestion = { $name } copia
profile-tools-copy-now = Hacer la copia
profile-tools-copied = «{ $name }» creado. Está en la lista de perfiles del juego.
profile-tools-copy-name-empty = Ponle un nombre a la copia.
profile-tools-copy-name-taken = Ya hay un perfil con ese nombre.
profile-tools-copy-no-documents = No se ha encontrado la carpeta del juego en Documentos. Inicia el juego una vez y vuelve a intentarlo.
profile-tools-settings = Copiar los ajustes
profile-tools-settings-description = Las opciones de gráficos, controles y juego de este perfil, sobre las de otro perfil. Antes se hace una copia de seguridad de los ajustes del otro perfil.
profile-tools-settings-pick = Elige un perfil…
profile-tools-settings-now = Copiar los ajustes
profile-tools-settings-copied = Copiados a «{ $name }».
profile-tools-settings-none = No hay otro perfil con ajustes al que copiar.
profile-tools-running = Cierra antes el juego: escribe los perfiles al salir.
profile-tools-failed = No ha funcionado: { $error }

# The player's truck and position
player-truck = Tu camión
player-truck-row = Tu camión
player-truck-yours = Este lo conduces tú
player-drive = Conducirlo tú
player-drive-tooltip = Lo convierte en tu camión: quien lo conducía recibe el tuyo, y su garaje pasa a ser tu oficina central. Está en tu posición cuando cargas la partida.
player-why-on-job = Termina o cancela antes el trabajo en curso.
player-why-not-in-garage = Solo los camiones que están en un garaje pueden ser el tuyo.
player-position = Tu posición
player-position-somewhere = En algún lugar del mapa
player-position-from = { $place }, como en «{ $save }»
player-position-now = Tu camión está en { $place }.
player-position-away = Tu camión está en la carretera, lejos de las ciudades.
player-position-no-truck = Aún no tienes un camión propio.
player-position-unknown = La partida no dice dónde está tu camión.
player-quick-travel = Viaje rápido al cargar la partida
player-quick-travel-tooltip = Al cargar la partida, el juego dice «Se han detectado cambios importantes en el juego» y te deja elegir gratis cualquier ciudad que hayas visitado para tu camión (y tu autocar). Está desactivado durante un trabajo, así que no se cancela nada.
player-quick-travel-asked = Al cargar la partida, el juego dice «Se han detectado cambios importantes en el juego» y te deja elegir gratis una ciudad para tu camión (y tu autocar). Deshacer lo revierte.
player-quick-travel-after = Viaje rápido al cargar la partida
player-quick-travel-unavailable = Esta partida no puede pedir un viaje rápido al juego (una versión más antigua del juego).
player-why-no-truck = El viaje rápido mueve tus propios vehículos, así que necesita un camión tuyo.
player-move = Donde está otra partida…
player-move-pick = Elige una partida…
player-move-description = Tu camión va adonde está en otra partida de este perfil.
player-move-reading = Leyendo «{ $save }»…
player-move-no-position = «{ $save }» no dice dónde está tu camión.
player-move-hitched = Desacopla antes tu remolque en el juego: también necesitaría un sitio.

# Your day
day-section = Tu día
day-description = Cuánto llevas conduciendo, tu historial con la policía y el reloj. Los cambios de aquí se escriben al guardar, como el resto.
day-since-break = Desde tu último descanso
day-rest = Descansar
day-rest-tooltip = Como si hubieras dormido: sin cansancio y sin descanso pendiente.
day-rest-what = Cansancio
day-rested = Descansado
day-record = Historial policial
day-record-summary = { $count ->
    [0] Limpio
    [one] 1 infracción, { $amount } en multas
   *[other] { $count } infracciones, { $amount } en multas
}
day-record-clear-button = Limpiar el historial
day-record-tooltip = Quita todas las infracciones del historial. Las multas ya pagadas siguen pagadas.
day-record-clear = Limpio
day-cargo-damage = Daño de mercancía
day-repair-cargo = Reparar la mercancía
day-time = Hora
day-time-on-job = Mover el reloj haría que tu trabajo llegara con retraso.
day-skip-morning = Mañana (08:00)
day-skip-noon = Mediodía (12:00)
day-skip-evening = Tarde (18:00)
day-skip-night = Noche (22:00)
day-and-time = { $day } { $time }
day-monday = Lunes
day-tuesday = Martes
day-wednesday = Miércoles
day-thursday = Jueves
day-friday = Viernes
day-saturday = Sábado
day-sunday = Domingo
duration-minutes = { $minutes } min
duration-hours = { $hours } h { $minutes } min
player-trailer = Tu remolque
player-trailer-row = Tu remolque
player-trailer-none = Ninguno
player-trailer-yours = Este lo llevas tú
player-pull = Llevarlo tú
player-pull-tooltip = Lo convierte en el remolque que llevas. No queda acoplado: acóplalo en el juego.

# Picking rows
picks-count = { $count ->
    [one] 1 seleccionado
   *[other] { $count } seleccionados
}
picks-max = Habilidades al máximo
picks-large = Hacerlos grandes
picks-move = Mover a un garaje…
picks-refuel = Llenar los depósitos
picks-remove = Quitar
picks-moved = Movidos { $moved } de { $count }: los demás no cabían allí.
picks-removed = Quitados { $removed } de { $count }: el resto no se puede (abre uno para ver por qué).
picks-moved-all = { $count ->
    [one] Movido.
   *[other] Movidos los { $count }.
}
picks-removed-all = { $count ->
    [one] Quitado.
   *[other] Quitados los { $count }.
}
picks-clear = Deseleccionar
picks-done-repair = { $count ->
    [one] 1 vehículo reparado
   *[other] { $count } vehículos reparados
}
picks-done-refuel = { $count ->
    [one] 1 depósito lleno
   *[other] { $count } depósitos llenos
}
picks-done-max = { $count ->
    [one] Habilidades de 1 conductor al máximo
   *[other] Habilidades de { $count } conductores al máximo
}
picks-done-large = { $count ->
    [one] 1 garaje hecho grande
   *[other] { $count } garajes hechos grandes
}
picks-done-body = Deshacer lo revierte. No se escribe nada hasta que guardas.
picks-all = Seleccionar todas las filas mostradas
picks-row = Seleccionar { $name }
picks-unlock-dealers = Desbloquear concesionarios
picks-lock-dealers = Bloquear concesionarios
picks-unlock-agencies = Desbloquear agencias
picks-lock-agencies = Bloquear agencias
picks-done-changed = { $count ->
    [one] 1 fila cambiada
   *[other] { $count } filas cambiadas
}
picks-done-nothing = Nada que cambiar: las filas seleccionadas ya están así.

## Statistics
page-statistics = Estadísticas
page-coach-career = Carrera de autocar
stats-deliveries = Entregas
stats-income = Ganado con entregas
stats-xp = XP de entregas
stats-driven = Recorrido en total
stats-days = Días en la carretera
stats-average = Media por entrega
stats-favourite = Lo más transportado
stats-favourite-value = { $cargo } ({ $count })
stats-cancelled = Trabajos cancelados
stats-note = Del registro de entregas del juego. Solo lectura: el juego lleva estos números él mismo.
stats-search = Buscar por mercancía o ciudad
stats-filter-damaged = Mercancía dañada
stats-table = Entregas
stats-none = Aún no hay entregas
stats-none-body = Cada mercancía que entregas aparece aquí, la más reciente primero.
stats-when = { $days ->
    [0] Hoy
    [1] Ayer
   *[other] Hace { $days } días
}
column-when = Cuándo
column-income = Ingresos
column-xp = XP
column-damage = Daños
column-passengers = Pasajeros
column-satisfaction = Satisfacción
coach-earned = Ganado con servicios
coach-log-note = Del registro de trabajos de autocar del juego. Solo lectura: el juego lleva estos números él mismo.
coach-log-search = Buscar por ciudad
coach-log-table = Servicios de autocar
coach-log-none = Aún no hay servicios de autocar
coach-log-none-body = Cada servicio de autocar que haces aparece aquí, el más reciente primero.

## What the save needs
needs = DLC y mods
needs-description = { $mods ->
    [0] Esta partida se hizo con { $dlcs } DLC. El juego solo la carga si los que necesita están instalados.
   *[other] Esta partida se hizo con { $dlcs } DLC y { $mods } mods. El juego solo la carga si los que necesita están instalados.
}
needs-unknown = No se puede comprobar sin el juego. Elige su carpeta en Ajustes.
needs-all-here = Todo aquello con lo que se hizo está instalado.
needs-missing = { $count ->
    [one] Falta 1 que la partida necesita. Instálalo, o el juego no cargará esta partida:
   *[other] Faltan { $count } que la partida necesita. Instálalos, o el juego no cargará esta partida:
}
needs-missing-extras = { $count ->
    [one] Falta 1 extra (la partida carga sin él):
   *[other] Faltan { $count } extras (la partida carga sin ellos):
}
needs-mods = Mods
needs-installed = Instalado
needs-not-installed = No instalado

## Gallery: viewpoints and photo trophies (the game's words)

gallery-viewpoint = Mirador
gallery-viewpoints = Miradores
gallery-photo-trophy = Trofeo fotográfico
gallery-photo-trophies = Trofeos fotográficos
gallery-visited = Visitado
gallery-found = Encontrado, no visto
gallery-not-found = Sin descubrir
gallery-captured = Capturado
gallery-not-captured = No capturado
gallery-visited-of = { $visited } de { $count } visitados
gallery-viewpoints-summary = { $visited } de { $count } miradores visitados
gallery-photo-trophies-summary = { $captured } de { $count } trofeos fotográficos capturados
gallery-where-kept = Los miradores se guardan en esta partida, así que cada partida tiene los suyos. Los trofeos fotográficos se guardan en el perfil, compartidos por todas sus partidas.
gallery-column-name = Nombre
gallery-column-kind = Tipo
gallery-column-country = { $game ->
    [ats] Estado
   *[other] País
}
gallery-column-progress = Progreso
gallery-filter-viewpoints = Miradores
gallery-filter-photo-trophies = Trofeos fotográficos
gallery-filter-to-do = Sin hacer
gallery-search = { $game ->
    [ats] Buscar por nombre o estado
   *[other] Buscar por nombre o país
}
gallery-table = Miradores y trofeos fotográficos
gallery-visit-all = Visitar todos los miradores
gallery-visit-all-tooltip = Marca cada mirador como visitado, como si los hubieras visto todos. Así el Álbum fotográfico puede reproducirlos todos.
gallery-visit = Marcar como visitado
gallery-visit-tooltip = Como si lo hubieras visto: cuenta como visitado, y el Álbum fotográfico puede reproducirlo.
gallery-forget = Marcar como no encontrado
gallery-forget-tooltip = Como si nunca hubieras estado allí: el juego lo encuentra otra vez cuando pasas por delante.
gallery-needs-game = El Álbum fotográfico necesita el juego instalado en este PC: sus datos listan los miradores y los trofeos fotográficos.
gallery-photo-trophy-note = Los trofeos fotográficos son tus propias fotos, guardadas con el perfil, así que el editor solo los muestra: captura uno en el juego haciéndole una foto.
gallery-map-not-read = El mapa del juego aún se está leyendo, o no se ha encontrado.
gallery-map-hover = { $name }: { $progress }

## Live: the running game (the truck on the map, the drive in numbers)
page-live = Live
map-view-live = Posición en directo
unit-kmh = km/h
unit-mph = mph
unit-l = l
unit-gal = gal
live-setup = Mira tu viaje mientras ocurre
live-setup-description = Dónde estás en el mapa, tu velocidad, combustible y trabajo, y lo que acaba de pasar. El juego se lo cuenta al editor mediante un pequeño plugin en su carpeta.
live-plugin-not-added = El plugin aún no está en la carpeta del juego.
live-plugin-added = El plugin está en la carpeta del juego. Inicia el juego (otra vez, si ya estaba abierto) y conduce.
live-plugin-add = Añadir el plugin al juego
live-plugin-add-tooltip = Pone el plugin en la carpeta del juego (bin\win_x64\plugins). El juego lo carga la próxima vez que se inicia.
live-plugin-remove = Quitar el plugin
live-plugin-failed = No ha funcionado: { $error }
live-needs-game-folder = No se ha encontrado la carpeta del juego. Elígela antes en Ajustes del juego.
live-needs-plugin-file = Esta compilación del editor no lleva el plugin. El editor publicado sí.
live-follow = Seguir al jugador
live-map-window-title = Mapa de Live — { $app }
live-map-window-open = Abrir el mapa de Live en su propia ventana
live-map-window-waiting = Esperando al juego. Live, en el editor, muestra cómo añadir el plugin.
live-map-window-settings = Ajustes de la ventana del mapa
live-settings = Ajustes de Live
live-north-up = Norte arriba
live-north-up-note = Mientras el mapa te sigue, el norte se queda arriba. Desactivado, el mapa gira mientras conduces.
live-hide-undrivable-note = Como el mapa del juego: omite las calles y carreteras a las que un camión no llega. Algo experimental todavía.
live-settings-panels = Paneles
live-settings-map = En el mapa
live-part-speed = Velocidad y límite
live-part-drive = Combustible, descanso y hora
live-part-truck = Desgaste del vehículo
live-part-job = Trabajo
live-part-driven = Carreteras recorridas
live-part-not-driven = Carreteras aún sin recorrer
live-part-trail = Carretera recorrida en esta sesión
live-part-destination = Destino del trabajo
live-part-saved-truck = Donde guardaste por última vez
live-gear = Marcha
live-gear-neutral = N
live-gear-reverse = R{ $gear }
live-fuel = Combustible
live-rest = Descanso en
live-job-pays = Paga
live-job-distance-left = Distancia restante
live-job-time-left = Tiempo restante
live-job-late = Con retraso
live-percent = { $percent } %
live-events-none = Las entregas, multas, peajes y ferris aparecen aquí según ocurren.
live-event-delivered = Entregado: { $amount }, { $xp } XP
live-event-cancelled = Trabajo cancelado: { $amount } de penalización
live-event-fined = Multa: { $amount }
live-event-toll = Peaje: { $amount }
live-event-ferry = Ferri: { $from } → { $to }, { $amount }
live-event-train = Tren: { $from } → { $to }, { $amount }
live-coach = Servicio de autocar
live-coach-note = De tu partida más reciente: el juego solo informa en directo de los trabajos de mercancías, así que esto se actualiza cuando el juego guarda.
live-coach-stage-value = { $stage } de { $stages }
live-state-driving = Conduciendo
live-state-paused = En pausa
live-state-off = Cerrado
live-experimental = Experimental
live-over-limit = Por encima del límite
live-cruise = Crucero
live-fuel-value = { $amount } · { $range }
live-job-cargo = { $cargo } · { $weight }
live-session = Esta sesión
live-session-driven = Recorrido
live-session-earned = Ganado
live-session-xp = XP
live-session-costs = Multas y peajes
live-session-needs-update = El plugin del juego es uno más antiguo que no cuenta esto. Actualízalo desde el menú Plugin; el juego carga el nuevo la próxima vez que se inicia.
live-plugin = Plugin
live-plugin-title = Plugin de Live
live-plugin-state-in-use = En la carpeta del juego, y en uso por el juego abierto.
live-plugin-state-removed-in-use = Quitado. El juego abierto lo sigue usando hasta que lo cierres.
live-plugin-older = Este editor trae un plugin más reciente.
live-plugin-update = Actualizar el plugin
live-plugin-open-folder = Abrir la carpeta
live-plugin-in-use-note = Puedes quitar el plugin cuando quieras. Un juego abierto lo sigue usando hasta que se cierra, y no lo volverá a cargar.
live-step-start = Inicia el juego
live-step-start-note = Cada vez te pide confirmar que usa funciones del SDK: elige OK.
live-step-drive = Conduce
live-step-drive-note = Esta página se rellena sola.
live-facts = Qué hace el plugin
live-fact-reads = Solo lee.
live-fact-reads-note = Usa el propio SDK del juego, que no tiene forma de cambiar el juego ni tus partidas.
live-fact-local = Nada sale de este PC.
live-fact-local-note = Solo habla con el editor, en este ordenador.
live-fact-remove = Puedes quitarlo cuando quieras.
live-fact-remove-note = Desde el menú Plugin de esta página, también con el juego abierto.
sidebar-live = Juego
live-vehicle = Tu vehículo
live-other-game = { $running } está abierto, pero la partida abierta es de { $open }, así que este no es el mapa correcto y no se muestra tu posición. Abre una partida de { $running } para ver dónde estás.

## Wrapped: the career as a story of slides. The `wrapped-label-…` to `wrapped-fines-thousands`
## messages are drawn on the slides themselves, large: keep them short.

page-wrapped = Wrapped
wrapped-reading = Calculando tus rutas…
wrapped-previous = Diapositiva anterior
wrapped-next = Diapositiva siguiente
wrapped-play = Reproducir
wrapped-pause = Pausar
wrapped-position = Diapositiva { $slide } de { $count }
wrapped-colour = Color
wrapped-accent-amber = Ámbar
wrapped-accent-orange = Naranja
wrapped-accent-pink = Rosa
wrapped-accent-violet = Violeta
wrapped-accent-sky = Azul cielo
wrapped-accent-mint = Menta
wrapped-accent-lime = Lima
wrapped-slides = Diapositivas
wrapped-slide-cover = Portada
wrapped-slide-card = Tarjeta resumen
wrapped-title = Título
wrapped-language = Idioma
wrapped-language-app = Como la aplicación
wrapped-options = Opciones
wrapped-light = Claro
wrapped-hide-bank = Ocultar el saldo bancario
wrapped-credit = { $app } · { $link }
wrapped-about-trips = Sobre los viajes
wrapped-reset = Restablecer
wrapped-reset-hint = Vuelve al color, título, idioma, opciones y diapositivas por defecto.
wrapped-export-picture = Exportar esta diapositiva…
wrapped-export-picture-hint = Esta diapositiva como PNG de 1080 × 1920.
wrapped-exported-picture = Guardada como { $file }
wrapped-export-pictures = Exportar todas las diapositivas…
wrapped-export-pictures-hint = Todas las diapositivas como PNG de 1080 × 1920.
wrapped-export-film = Exportar vídeo…
wrapped-export-film-hint = Toda la historia como vídeo o GIF.
wrapped-export-film-needs-ffmpeg = Exportar vídeo necesita ffmpeg, que no está instalado. Instálalo y reinicia el editor.
wrapped-ffmpeg-about = Exportar vídeo necesita ffmpeg, una herramienta gratuita.
wrapped-ffmpeg-install = Instalar ffmpeg
wrapped-ffmpeg-install-hint = Una descarga de 100 MB mediante winget, el gestor de paquetes de Windows.
wrapped-ffmpeg-installing = Instalando ffmpeg… Puede tardar unos minutos.
wrapped-ffmpeg-failed = No se ha podido instalar ffmpeg. { $error } O descárgalo de ffmpeg.org y reinicia el editor.
wrapped-film-mp4 = MP4
wrapped-film-webm = WebM
wrapped-film-gif = GIF
wrapped-export-folder = Exportar aquí
wrapped-exporting = Exportando… { $percent } %
wrapped-exported-pictures = { $count ->
        [one] { $count } diapositiva guardada en { $folder }
       *[other] { $count } diapositivas guardadas en { $folder }
    }
wrapped-exported-film = Vídeo guardado como { $file }
wrapped-export-failed = No se ha podido exportar: { $error }
wrapped-note = Los viajes de la portada son una estimación: la ruta más corta por carreteras que has recorrido. Las partidas registran dónde empezó y acabó una entrega, no la ruta.
wrapped-money = { $amount } { $currency }
wrapped-times = { $count }×
wrapped-label-distance = Distancia
wrapped-label-trucks = Tus camiones
wrapped-label-time = Tiempo
wrapped-label-cargo = Mercancía
wrapped-label-borders = Fronteras
wrapped-label-haul = Viaje más largo
wrapped-label-fines = Multas
wrapped-label-road = Por el camino
wrapped-label-business = El negocio
wrapped-label-class = Clase de conductor
wrapped-cover-lead = Cada carretera hasta hoy.
wrapped-cover-home = Con base en { $city }
wrapped-distance-before = Has recorrido
wrapped-distance-after = { $unit ->
        [mi] millas en camión.
       *[km] kilómetros en camión.
    }
wrapped-laps = Son { $laps } vueltas a la Tierra.
wrapped-coach = Más { $distance } en autocar, con { $passengers ->
        [one] { $shown } pasajero
       *[other] { $shown } pasajeros
    }.
wrapped-trucks-headline = { $deliveries ->
        [one] { $in_brand } entrega, en un { $brand }.
       *[other] { $in_brand } de { $deliveries } entregas en un { $brand }.
    }
wrapped-trucks-owned = { $owned ->
        [one] Tienes { $shown } camión. Has conducido { $used }.
       *[other] Tienes { $shown } camiones. Has conducido { $used }.
    }
wrapped-hours-lead = horas reales al volante.
wrapped-game-days = días de juego, { $years ->
        [one] cerca de { $years } año
       *[other] unos { $years } años
    }
wrapped-workshops = visitas al taller
wrapped-fuel-stops = paradas para repostar
wrapped-cargo-headline = { $cargo }, { $count } veces.
wrapped-cargo-never-twice = Nunca la misma carga dos veces.
wrapped-cargo-kinds = { $kinds ->
        [one] { $kinds } tipo de mercancía hasta hoy.
       *[other] { $kinds } mercancías distintas.
    }
wrapped-borders-headline = { $cities ->
        [one] { $cities } ciudad
       *[other] { $cities } ciudades
    }, { $game ->
        [ats] { $regions ->
            [one] { $regions } estado
           *[other] { $regions } estados
        }
       *[ets2] { $regions ->
            [one] { $regions } país
           *[other] { $regions } países
        }
    }.
wrapped-borders-lead = La mayoría de las entregas fueron a:
wrapped-haul-headline = { $from } – { $to }
wrapped-haul-about = { $cargo }, { $distance }, en un solo trabajo.
wrapped-haul-damaged = Llegó con un { $damage } % de daños.
wrapped-haul-unpaid = No te pagaron nada.
wrapped-fines-lead = { $offences ->
        [one] { $shown } infracción, en { $distance }.
       *[other] { $shown } infracciones. Una cada { $distance }.
    }
wrapped-offence-collision = Colisiones
wrapped-offence-no-sleep = Conducir sin dormir
wrapped-offence-wrong-way = Sentido contrario
wrapped-offence-speed-camera = Radares
wrapped-offence-no-lights = Sin faros
wrapped-offence-red-light = Semáforos en rojo
wrapped-offence-speeding = Velocidad, te pararon
wrapped-offence-weighing = Pesaje saltado
wrapped-offence-trailer = Remolque ilegal
wrapped-offence-inspection = Inspección saltada
wrapped-offence-border = Cruce ilegal de frontera
wrapped-offence-hard-shoulder = Arcén
wrapped-offence-damaged-vehicle = Vehículo dañado
wrapped-offence-other = Otras infracciones
wrapped-road-headline = { $ferries ->
        [none] Combustible y choques.
       *[some] Combustible, choques y ferris.
    }
wrapped-fuel-litres = { $amount } L
wrapped-fuel-gallons = { $amount } gal
wrapped-fuel-per-100 = de diésel, unos { $amount } L cada 100 km
wrapped-fuel-mpg = de diésel, unas { $amount } millas por galón
wrapped-collisions = choques
wrapped-ferries = ferris y trenes, en { $routes ->
        [one] { $routes } ruta
       *[other] { $routes } rutas
    }
wrapped-earned = ganados por ti.
wrapped-earned-with-drivers = ganados por ti. { $drivers ->
        [one] Tu conductor ({ $shown }) ha ganado
       *[other] Tus { $shown } conductores han ganado
    } { $revenue }.
wrapped-best-job = Trabajo mejor pagado
wrapped-best-job-line = { $cargo }, { $distance }, { $income }
wrapped-bank = En el banco
wrapped-bank-beyond = No vamos a preguntar.
wrapped-bank-earned = Después de las facturas.
wrapped-class-lead = { $class ->
       *[other] Lo que te hace un
    }
wrapped-class-fresh-start = Novato
wrapped-class-amber-gambler = Apuraámbar
wrapped-class-lead-foot = Pie de plomo
wrapped-class-model-citizen = Ciudadano ejemplar
wrapped-class-long-hauler = Gran rutero
wrapped-class-road-regular = Habitual de la carretera
wrapped-why-fresh-start = { $deliveries ->
        [0] Aún no hay entregas.
        [one] { $deliveries } entrega hasta hoy. Es solo el principio.
       *[other] { $deliveries } entregas hasta hoy. Es solo el principio.
    }
wrapped-why-amber-gambler = { $red_lights } semáforos en rojo en { $deliveries } entregas. { $speeding ->
        [one] { $speeding } multa por exceso de velocidad
       *[other] { $speeding } multas por exceso de velocidad
    }. { $wrong_way ->
        [one] { $wrong_way } vez
       *[other] { $wrong_way } veces
    } en sentido contrario.
wrapped-why-lead-foot = { $speeding } multas por exceso de velocidad en { $deliveries } entregas.
wrapped-why-model-citizen = { $deliveries ->
        [one] { $deliveries } entrega y ni una multa.
       *[other] { $deliveries } entregas y ni una multa.
    }
wrapped-why-long-hauler = Coges los trabajos que cruzan todo el mapa.
wrapped-why-road-regular = { $deliveries } entregas, { $offences ->
        [one] { $offences } multa
       *[other] { $offences } multas
    }, y sigues en la carretera.
wrapped-caption-distance = { $unit ->
        [mi] { $count ->
            [one] milla
           *[other] millas
        }
       *[km] { $count ->
            [one] kilómetro
           *[other] kilómetros
        }
    }
wrapped-caption-deliveries = { $count ->
        [one] entrega
       *[other] entregas
    }
wrapped-caption-cities = { $count ->
        [one] ciudad
       *[other] ciudades
    }
wrapped-caption-regions = { $game ->
        [ats] { $count ->
            [one] estado
           *[other] estados
        }
       *[ets2] { $count ->
            [one] país
           *[other] países
        }
    }
wrapped-caption-fines = en multas
wrapped-caption-class = clase de conductor
wrapped-fines-thousands = { $amount }k { $currency }
