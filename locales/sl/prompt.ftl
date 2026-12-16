## Access

access-dialog-deny = Zavrni
access-dialog-allow = Dovoli

## Portal dialogs

portal-cancel = Prekliči
portal-allow = Dovoli
portal-share = Deli
portal-unknown-app-subject = Aplikacija
portal-unknown-app-object = aplikacija
portal-account-title = Ali naj { $appName } vidi vaše ime in sliko?
portal-wallpaper-title = Želite to nastaviti za ozadje?
portal-wallpaper-description = { $appName } želi spremeniti vaše ozadje. Uporablja se v svetlem in temnem načinu ter na zaklenjenem zaslonu.
portal-wallpaper-set = Nastavi ozadje
portal-app-chooser-open-title = Odpri „{ $name }“
portal-app-chooser-open-description = Izberite aplikacijo, s katero ga želite odpreti.
portal-app-chooser-open-kind = Izberite aplikacijo, s katero ga želite odpreti ({ $kind }).
portal-app-chooser-title = Izberite aplikacijo
portal-app-chooser-description = Za nadaljevanje izberite aplikacijo.
portal-app-chooser-kind = Izberite aplikacijo za to vrsto datoteke ({ $kind }).
portal-app-chooser-nothing-installed = Nobena nameščena aplikacija tega ne more odpreti
portal-app-chooser-find = Poišči aplikacijo
portal-app-chooser-open = Odpri

## Screen sharing

screen-share-title = Ali naj { $appName } vidi vaš zaslon?
screen-share-description = { $appName } lahko vidi, kar izberete.
screen-share-remote-desktop-title = Ali naj { $appName } upravlja vaš računalnik?
screenshot-take = Zajemi posnetek zaslona

## Keyboard shortcuts

inhibit-shortcuts-title = Dovoli onemogočanje bližnjic
inhibit-shortcuts-app = Aplikacija { $appName } želi onemogočiti bližnjice
inhibit-shortcuts-unknown-app = Neka aplikacija želi onemogočiti bližnjice
inhibit-shortcuts-titled-app = Aplikacija z oknom „{ $title }“ želi onemogočiti bližnjice
inhibit-shortcuts-deny = Zavrni
inhibit-shortcuts-allow = Dovoli

## Plugged-in audio

audio-device-title = Izberite zvočno napravo
audio-device-cancel = Prekliči
audio-device-sound-settings = Nastavitve zvoka
audio-device-headphones = Slušalke
audio-device-headset = Slušalke z mikrofonom
audio-device-microphone = Mikrofon

## Keyring

keyring-save = Shrani v zbirko ključev
keyring-remember-for-app = Zapomni si za to aplikacijo
keyring-fingerprint-allow = Za dovolitev se dotaknite bralnika prstnih odtisov
keyring-fingerprint-alternative = Ali pa se dotaknite bralnika prstnih odtisov
keyring-confirm = Potrditev
keyring-allow = Dovoli
keyring-deny = Ne dovoli
keyring-password = Geslo

## Administrator access

polkit-cancel = Prekliči

## USB devices

usb-title =
    { $count ->
        [one] Ali naj { $appName } uporablja to napravo?
        [two] Ali naj { $appName } uporablja ti napravi?
        [few] Ali naj { $appName } uporablja te naprave?
       *[other] Ali naj { $appName } uporablja te naprave?
    }
usb-description =
    { $count ->
        [one] Dokler je naprava priključena, lahko { $appName } z njo komunicira neposredno.
        [two] Dokler sta napravi priključeni, lahko { $appName } z njima komunicira neposredno.
        [few] Dokler so naprave priključene, lahko { $appName } z njimi komunicira neposredno.
       *[other] Dokler so naprave priključene, lahko { $appName } z njimi komunicira neposredno.
    }
usb-unknown-maker = Neznan proizvajalec
usb-unknown-device = Neznana naprava

## Printing

print-title = Tiskanje
print-title-from-app = Tiskanje iz aplikacije { $appName }
print-accept = Natisni
print-no-printers = Ni nastavljenih tiskalnikov.
print-printer = Tiskalnik
print-printer-not-accepting = Trenutno ne sprejema dokumentov
print-printer-paused = Začasno ustavljen
print-back = Nazaj
print-copies = Kopije
print-pages = Strani
print-pages-all = Vse
print-pages-current = Trenutna
print-pages-selection = Izbor
print-pages-range = Obseg
print-pages-range-hint = Na primer 1-3, 5
print-paper = Papir
print-paper-letter = Letter
print-paper-legal = Legal
print-paper-executive = Executive
print-paper-tabloid = Tabloid
print-paper-statement = Statement
print-paper-envelope = Kuverta { $size }
print-orientation = Usmerjenost
print-orientation-portrait = Pokončno
print-orientation-landscape = Ležeče
print-two-sided = Obojestransko
print-two-sided-off = Izklopljeno
print-two-sided-long-edge = Daljši rob
print-two-sided-short-edge = Krajši rob
print-color = Barva
print-color-mode-color = Barvno
print-color-mode-monochrome = Črno-belo

## More keyring and administrator words

keyring-cancel = Prekliči
keyring-unlock = Odkleni
polkit-administrator = Skrbnik
