## Access

access-dialog-deny = Odmów
access-dialog-allow = Zezwól

## Portal dialogs

portal-cancel = Anuluj
portal-allow = Zezwól
portal-share = Udostępnij
portal-unknown-app-subject = Aplikacja
portal-unknown-app-object = aplikacja
portal-account-title = Czy { $appName } może zobaczyć nazwę i zdjęcie twojego konta?
portal-wallpaper-title = Ustawić jako tapetę?
portal-wallpaper-description = { $appName } chce zmienić tapetę. Jest ona używana w trybie jasnym i ciemnym oraz na ekranie blokady.
portal-wallpaper-set = Ustaw tapetę
portal-app-chooser-open-title = Otwórz „{ $name }”
portal-app-chooser-open-description = Wybierz aplikację, aby otworzyć plik.
portal-app-chooser-open-kind = Wybierz aplikację, aby otworzyć plik ({ $kind }).
portal-app-chooser-title = Wybierz aplikację
portal-app-chooser-description = Wybierz aplikację, aby kontynuować.
portal-app-chooser-kind = Wybierz aplikację dla tego rodzaju plików ({ $kind }).
portal-app-chooser-nothing-installed = Żadna zainstalowana aplikacja nie może tego otworzyć
portal-app-chooser-find = Znajdź aplikację
portal-app-chooser-open = Otwórz

## Screen sharing

screen-share-title = Czy { $appName } może widzieć twój ekran?
screen-share-description = { $appName } będzie widzieć to, co wybierzesz.
screen-share-remote-desktop-title = Czy { $appName } może sterować twoim komputerem?
screenshot-take = Zrób zrzut ekranu

## Keyboard shortcuts

inhibit-shortcuts-title = Zezwolić na przejęcie skrótów?
inhibit-shortcuts-app = Aplikacja { $appName } chce przejąć skróty klawiaturowe
inhibit-shortcuts-unknown-app = Aplikacja chce przejąć skróty klawiaturowe
inhibit-shortcuts-titled-app = Aplikacja z oknem „{ $title }” chce przejąć skróty klawiaturowe
inhibit-shortcuts-deny = Odmów
inhibit-shortcuts-allow = Zezwól

## Plugged-in audio

audio-device-title = Wybierz urządzenie audio
audio-device-cancel = Anuluj
audio-device-sound-settings = Ustawienia dźwięku
audio-device-headphones = Słuchawki
audio-device-headset = Zestaw słuchawkowy
audio-device-microphone = Mikrofon

## Keyring

keyring-save = Zapisz w pęku kluczy
keyring-remember-for-app = Zapamiętaj dla tej aplikacji
keyring-fingerprint-allow = Dotknij czytnika linii papilarnych, aby zezwolić
keyring-fingerprint-alternative = Lub dotknij czytnika linii papilarnych
keyring-confirm = Potwierdź
keyring-allow = Zezwól
keyring-deny = Nie zezwalaj
keyring-password = Hasło

## Administrator access

polkit-cancel = Anuluj

## USB devices

usb-title =
    { $count ->
        [one] Czy { $appName } może używać tego urządzenia?
        [few] Czy { $appName } może używać tych urządzeń?
        [many] Czy { $appName } może używać tych urządzeń?
       *[other] Czy { $appName } może używać tych urządzeń?
    }
usb-description =
    { $count ->
        [one] { $appName } będzie mieć bezpośredni dostęp do urządzenia, dopóki jest ono podłączone.
        [few] { $appName } będzie mieć bezpośredni dostęp do urządzeń, dopóki są one podłączone.
        [many] { $appName } będzie mieć bezpośredni dostęp do urządzeń, dopóki są one podłączone.
       *[other] { $appName } będzie mieć bezpośredni dostęp do urządzeń, dopóki są one podłączone.
    }
usb-unknown-maker = Nieznany producent
usb-unknown-device = Nieznane urządzenie

## Printing

print-title = Drukuj
print-title-from-app = Drukuj z aplikacji { $appName }
print-accept = Drukuj
print-no-printers = Nie skonfigurowano żadnej drukarki.
print-printer = Drukarka
print-printer-not-accepting = Obecnie nie przyjmuje dokumentów
print-printer-paused = Wstrzymana
print-back = Wstecz
print-copies = Kopie
print-pages = Strony
print-pages-all = Wszystkie
print-pages-current = Bieżąca
print-pages-selection = Zaznaczenie
print-pages-range = Zakres
print-pages-range-hint = Na przykład 1-3, 5
print-paper = Papier
print-paper-letter = Letter
print-paper-legal = Legal
print-paper-executive = Executive
print-paper-tabloid = Tabloid
print-paper-statement = Statement
print-paper-envelope = Koperta { $size }
print-orientation = Orientacja
print-orientation-portrait = Pionowa
print-orientation-landscape = Pozioma
print-two-sided = Druk dwustronny
print-two-sided-off = Wyłączony
print-two-sided-long-edge = Wzdłuż dłuższej krawędzi
print-two-sided-short-edge = Wzdłuż krótszej krawędzi
print-color = Kolor
print-color-mode-color = Kolorowy
print-color-mode-monochrome = Czarno-biały

## More keyring and administrator words

keyring-cancel = Anuluj
keyring-unlock = Odblokuj
polkit-administrator = Administrator
