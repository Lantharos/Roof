## Access

access-dialog-deny = Откажи
access-dialog-allow = Разреши

## Portal dialogs

portal-cancel = Отказ
portal-allow = Разреши
portal-share = Сподели
portal-unknown-app-subject = Приложението
portal-unknown-app-object = приложението
portal-account-title = Да се споделят ли името и снимката ви с { $appName }?
portal-wallpaper-title = Да се зададе ли като тапет?
portal-wallpaper-description = { $appName } иска да смени тапета ви. Той се използва в светлия и тъмния режим и на заключения екран.
portal-wallpaper-set = Задай тапет
portal-app-chooser-open-title = Отваряне на „{ $name }“
portal-app-chooser-open-description = Изберете приложение, с което да го отворите.
portal-app-chooser-open-kind = Изберете приложение, с което да го отворите ({ $kind }).
portal-app-chooser-title = Избор на приложение
portal-app-chooser-description = Изберете приложение, за да продължите.
portal-app-chooser-kind = Изберете приложение за този вид файл ({ $kind }).
portal-app-chooser-nothing-installed = Няма инсталирано приложение, което да отваря това
portal-app-chooser-find = Намери приложение
portal-app-chooser-open = Отвори

## Screen sharing

screen-share-title = Да се сподели ли екранът ви с { $appName }?
screen-share-description = { $appName } ще вижда това, което изберете.
screen-share-remote-desktop-title = Да се разреши ли на { $appName } да управлява компютъра ви?
screenshot-take = Направи екранна снимка

## Keyboard shortcuts

inhibit-shortcuts-title = Разрешаване на блокирането на клавишни комбинации
inhibit-shortcuts-app = Приложението { $appName } иска да блокира клавишните комбинации
inhibit-shortcuts-unknown-app = Приложение иска да блокира клавишните комбинации
inhibit-shortcuts-titled-app = Приложение с прозореца „{ $title }“ иска да блокира клавишните комбинации
inhibit-shortcuts-deny = Откажи
inhibit-shortcuts-allow = Разреши

## Plugged-in audio

audio-device-title = Избор на аудиоустройство
audio-device-cancel = Отказ
audio-device-sound-settings = Настройки на звука
audio-device-headphones = Слушалки
audio-device-headset = Слушалки с микрофон
audio-device-microphone = Микрофон

## Keyring

keyring-save = Запази в ключодържателя
keyring-remember-for-app = Запомни за това приложение
keyring-fingerprint-allow = Докоснете четеца на отпечатъци, за да разрешите
keyring-fingerprint-alternative = Или докоснете четеца на отпечатъци
keyring-confirm = Потвърждение
keyring-allow = Разреши
keyring-deny = Не разрешавай
keyring-password = Парола

## Administrator access

polkit-cancel = Отказ

## USB devices

usb-title =
    { $count ->
        [one] Да се разреши ли на { $appName } да използва това устройство?
       *[other] Да се разреши ли на { $appName } да използва тези устройства?
    }
usb-description =
    { $count ->
        [one] { $appName } ще може да комуникира пряко с устройството, докато е включено.
       *[other] { $appName } ще може да комуникира пряко с устройствата, докато са включени.
    }
usb-unknown-maker = Неизвестен производител
usb-unknown-device = Неизвестно устройство

## Printing

print-title = Печат
print-title-from-app = Печат от { $appName }
print-accept = Отпечатай
print-no-printers = Няма настроени принтери.
print-printer = Принтер
print-printer-not-accepting = В момента не приема документи
print-printer-paused = На пауза
print-back = Назад
print-copies = Копия
print-pages = Страници
print-pages-all = Всички
print-pages-current = Текущата
print-pages-selection = Избраното
print-pages-range = Диапазон
print-pages-range-hint = Например 1-3, 5
print-paper = Хартия
print-paper-letter = Letter
print-paper-legal = Legal
print-paper-executive = Executive
print-paper-tabloid = Tabloid
print-paper-statement = Statement
print-paper-envelope = Плик { $size }
print-orientation = Ориентация
print-orientation-portrait = Портретна
print-orientation-landscape = Пейзажна
print-two-sided = Двустранен печат
print-two-sided-off = Изкл.
print-two-sided-long-edge = По дългия ръб
print-two-sided-short-edge = По късия ръб
print-color = Цвят
print-color-mode-color = Цветно
print-color-mode-monochrome = Черно-бяло

## More keyring and administrator words

keyring-cancel = Отказ
keyring-unlock = Отключи
polkit-administrator = Администратор
