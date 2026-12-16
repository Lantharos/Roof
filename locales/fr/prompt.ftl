## Access

access-dialog-deny = Refuser
access-dialog-allow = Autoriser

## Portal dialogs

portal-cancel = Annuler
portal-allow = Autoriser
portal-share = Partager
portal-unknown-app-subject = L’application
portal-unknown-app-object = l’application
portal-account-title = Partager votre nom et votre photo avec { $appName } ?
portal-wallpaper-title = Définir comme fond d’écran ?
portal-wallpaper-description = { $appName } veut changer votre fond d’écran. Il est utilisé en mode clair, en mode sombre et sur l’écran de verrouillage.
portal-wallpaper-set = Définir comme fond d’écran
portal-app-chooser-open-title = Ouvrir « { $name } »
portal-app-chooser-open-description = Choisissez une application pour l’ouvrir.
portal-app-chooser-open-kind = Choisissez une application pour l’ouvrir ({ $kind }).
portal-app-chooser-title = Choisir une application
portal-app-chooser-description = Choisissez une application pour continuer.
portal-app-chooser-kind = Choisissez une application pour ce type de fichier ({ $kind }).
portal-app-chooser-nothing-installed = Aucune application installée ne peut ouvrir cet élément
portal-app-chooser-find = Trouver une application
portal-app-chooser-open = Ouvrir

## Screen sharing

screen-share-title = Partager votre écran avec { $appName } ?
screen-share-description = { $appName } pourra voir ce que vous choisissez.
screen-share-remote-desktop-title = Autoriser { $appName } à contrôler votre ordinateur ?
screenshot-take = Prendre une capture d’écran

## Keyboard shortcuts

inhibit-shortcuts-title = Autoriser le blocage des raccourcis
inhibit-shortcuts-app = L’application { $appName } veut bloquer les raccourcis
inhibit-shortcuts-unknown-app = Une application veut bloquer les raccourcis
inhibit-shortcuts-titled-app = Une application avec la fenêtre « { $title } » veut bloquer les raccourcis
inhibit-shortcuts-deny = Refuser
inhibit-shortcuts-allow = Autoriser

## Plugged-in audio

audio-device-title = Choisir l’appareil audio
audio-device-cancel = Annuler
audio-device-sound-settings = Paramètres du son
audio-device-headphones = Casque
audio-device-headset = Casque-micro
audio-device-microphone = Microphone

## Keyring

keyring-save = Enregistrer dans votre trousseau
keyring-remember-for-app = Mémoriser pour cette application
keyring-fingerprint-allow = Touchez le lecteur d’empreintes pour autoriser
keyring-fingerprint-alternative = Ou touchez le lecteur d’empreintes
keyring-confirm = Confirmer
keyring-allow = Autoriser
keyring-deny = Ne pas autoriser
keyring-password = Mot de passe

## Administrator access

polkit-cancel = Annuler

## USB devices

usb-title =
    { $count ->
        [one] Autoriser { $appName } à utiliser cet appareil ?
       *[other] Autoriser { $appName } à utiliser ces appareils ?
    }
usb-description =
    { $count ->
        [one] { $appName } pourra communiquer directement avec l’appareil tant qu’il est branché.
       *[other] { $appName } pourra communiquer directement avec les appareils tant qu’ils sont branchés.
    }
usb-unknown-maker = Fabricant inconnu
usb-unknown-device = Appareil inconnu

## Printing

print-title = Imprimer
print-title-from-app = Imprimer depuis { $appName }
print-accept = Imprimer
print-no-printers = Aucune imprimante n’est configurée.
print-printer = Imprimante
print-printer-not-accepting = N’accepte pas de documents pour le moment
print-printer-paused = En pause
print-back = Retour
print-copies = Copies
print-pages = Pages
print-pages-all = Toutes
print-pages-current = Page actuelle
print-pages-selection = Sélection
print-pages-range = Plage
print-pages-range-hint = Par exemple 1-3, 5
print-paper = Papier
print-paper-letter = Lettre US
print-paper-legal = Légal US
print-paper-executive = Exécutive
print-paper-tabloid = Tabloïd
print-paper-statement = Statement
print-paper-envelope = Enveloppe { $size }
print-orientation = Orientation
print-orientation-portrait = Portrait
print-orientation-landscape = Paysage
print-two-sided = Recto verso
print-two-sided-off = Désactivé
print-two-sided-long-edge = Bord long
print-two-sided-short-edge = Bord court
print-color = Couleur
print-color-mode-color = Couleur
print-color-mode-monochrome = Noir et blanc

## More keyring and administrator words

keyring-cancel = Annuler
keyring-unlock = Déverrouiller
polkit-administrator = Administrateur
