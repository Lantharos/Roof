## Access

access-dialog-deny = Denegar
access-dialog-allow = Permitir

## Portal dialogs

portal-cancel = Cancelar
portal-allow = Permitir
portal-share = Compartir
portal-unknown-app-subject = La aplicación
portal-unknown-app-object = la aplicación
portal-account-title = ¿Compartir tu nombre e imagen con { $appName }?
portal-wallpaper-title = ¿Usar como fondo de pantalla?
portal-wallpaper-description = { $appName } quiere cambiar tu fondo de pantalla. Se usa en el modo claro y en el oscuro, y en la pantalla de bloqueo.
portal-wallpaper-set = Usar como fondo
portal-app-chooser-open-title = Abrir «{ $name }»
portal-app-chooser-open-description = Elige una aplicación para abrirlo.
portal-app-chooser-open-kind = Elige una aplicación para abrirlo ({ $kind }).
portal-app-chooser-title = Elegir una aplicación
portal-app-chooser-description = Elige una aplicación para continuar.
portal-app-chooser-kind = Elige una aplicación para este tipo de archivo ({ $kind }).
portal-app-chooser-nothing-installed = Ninguna aplicación instalada puede abrir esto
portal-app-chooser-find = Buscar una aplicación
portal-app-chooser-open = Abrir

## Screen sharing

screen-share-title = ¿Compartir tu pantalla con { $appName }?
screen-share-description = { $appName } podrá ver lo que elijas.
screen-share-remote-desktop-title = ¿Permitir que { $appName } controle tu ordenador?
screenshot-take = Hacer captura de pantalla

## Keyboard shortcuts

inhibit-shortcuts-title = Permitir bloquear atajos
inhibit-shortcuts-app = La aplicación { $appName } quiere bloquear los atajos del sistema
inhibit-shortcuts-unknown-app = Una aplicación quiere bloquear los atajos del sistema
inhibit-shortcuts-titled-app = Una aplicación con la ventana «{ $title }» quiere bloquear los atajos del sistema
inhibit-shortcuts-deny = Denegar
inhibit-shortcuts-allow = Permitir

## Plugged-in audio

audio-device-title = Elegir dispositivo de audio
audio-device-cancel = Cancelar
audio-device-sound-settings = Configuración de sonido
audio-device-headphones = Auriculares
audio-device-headset = Auriculares con micrófono
audio-device-microphone = Micrófono

## Keyring

keyring-save = Guardar en el llavero
keyring-remember-for-app = Recordar para esta aplicación
keyring-fingerprint-allow = Toca el lector de huellas para permitirlo
keyring-fingerprint-alternative = O toca el lector de huellas
keyring-confirm = Confirmar
keyring-allow = Permitir
keyring-deny = No permitir
keyring-password = Contraseña

## Administrator access

polkit-cancel = Cancelar

## USB devices

usb-title =
    { $count ->
        [one] ¿Permitir que { $appName } use este dispositivo?
       *[other] ¿Permitir que { $appName } use estos dispositivos?
    }
usb-description =
    { $count ->
        [one] { $appName } podrá comunicarse directamente con el dispositivo mientras esté conectado.
       *[other] { $appName } podrá comunicarse directamente con los dispositivos mientras estén conectados.
    }
usb-unknown-maker = Fabricante desconocido
usb-unknown-device = Dispositivo desconocido

## Printing

print-title = Imprimir
print-title-from-app = Imprimir desde { $appName }
print-accept = Imprimir
print-no-printers = No hay impresoras configuradas.
print-printer = Impresora
print-printer-not-accepting = No acepta documentos en este momento
print-printer-paused = En pausa
print-back = Atrás
print-copies = Copias
print-pages = Páginas
print-pages-all = Todas
print-pages-current = Actual
print-pages-selection = Selección
print-pages-range = Intervalo
print-pages-range-hint = Por ejemplo, 1-3, 5
print-paper = Papel
print-paper-letter = Carta
print-paper-legal = Legal
print-paper-executive = Ejecutivo
print-paper-tabloid = Tabloide
print-paper-statement = Media carta
print-paper-envelope = Sobre { $size }
print-orientation = Orientación
print-orientation-portrait = Vertical
print-orientation-landscape = Horizontal
print-two-sided = Doble cara
print-two-sided-off = Desactivado
print-two-sided-long-edge = Borde largo
print-two-sided-short-edge = Borde corto
print-color = Color
print-color-mode-color = Color
print-color-mode-monochrome = Blanco y negro

## More keyring and administrator words

keyring-cancel = Cancelar
keyring-unlock = Desbloquear
polkit-administrator = Administrador
