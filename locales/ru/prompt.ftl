## Access

access-dialog-deny = Запретить
access-dialog-allow = Разрешить

## Portal dialogs

portal-cancel = Отмена
portal-allow = Разрешить
portal-share = Поделиться
portal-unknown-app-subject = Приложение
portal-unknown-app-object = этому приложению
portal-account-title = Показать { $appName } ваше имя и фото?
portal-wallpaper-title = Установить как обои?
portal-wallpaper-description = { $appName } хочет сменить обои. Они используются в светлом и тёмном режимах и на экране блокировки.
portal-wallpaper-set = Установить обои
portal-app-chooser-open-title = Открыть «{ $name }»
portal-app-chooser-open-description = Выберите приложение, чтобы открыть файл.
portal-app-chooser-open-kind = Выберите приложение, чтобы открыть файл ({ $kind }).
portal-app-chooser-title = Выбор приложения
portal-app-chooser-description = Выберите приложение, чтобы продолжить.
portal-app-chooser-kind = Выберите приложение для файлов этого типа ({ $kind }).
portal-app-chooser-nothing-installed = Нет установленных приложений, которые могут это открыть
portal-app-chooser-find = Найти приложение
portal-app-chooser-open = Открыть

## Screen sharing

screen-share-title = Разрешить { $appName } видеть ваш экран?
screen-share-description = { $appName } увидит то, что вы выберете.
screen-share-remote-desktop-title = Разрешить { $appName } управлять компьютером?
screenshot-take = Сделать снимок экрана

## Keyboard shortcuts

inhibit-shortcuts-title = Разрешить перехват сочетаний клавиш
inhibit-shortcuts-app = Приложение { $appName } хочет перехватывать сочетания клавиш
inhibit-shortcuts-unknown-app = Приложение хочет перехватывать сочетания клавиш
inhibit-shortcuts-titled-app = Приложение с окном «{ $title }» хочет перехватывать сочетания клавиш
inhibit-shortcuts-deny = Запретить
inhibit-shortcuts-allow = Разрешить

## Plugged-in audio

audio-device-title = Выбор аудиоустройства
audio-device-cancel = Отмена
audio-device-sound-settings = Настройки звука
audio-device-headphones = Наушники
audio-device-headset = Гарнитура
audio-device-microphone = Микрофон

## Keyring

keyring-save = Сохранить в связке ключей
keyring-remember-for-app = Запомнить для этого приложения
keyring-fingerprint-allow = Прикоснитесь к сканеру отпечатков, чтобы разрешить
keyring-fingerprint-alternative = Или прикоснитесь к сканеру отпечатков
keyring-confirm = Подтверждение
keyring-allow = Разрешить
keyring-deny = Не разрешать
keyring-password = Пароль

## Administrator access

polkit-cancel = Отмена

## USB devices

usb-title =
    { $count ->
        [1] Разрешить { $appName } использовать это устройство?
       *[other] Разрешить { $appName } использовать эти устройства?
    }
usb-description =
    { $count ->
        [1] { $appName } сможет обращаться к устройству напрямую, пока оно подключено.
       *[other] { $appName } сможет обращаться к устройствам напрямую, пока они подключены.
    }
usb-unknown-maker = Неизвестный производитель
usb-unknown-device = Неизвестное устройство

## Printing

print-title = Печать
print-title-from-app = Печать из приложения { $appName }
print-accept = Печать
print-no-printers = Нет настроенных принтеров.
print-printer = Принтер
print-printer-not-accepting = Сейчас не принимает документы
print-printer-paused = Приостановлен
print-back = Назад
print-copies = Копии
print-pages = Страницы
print-pages-all = Все
print-pages-current = Текущая
print-pages-selection = Выделенные
print-pages-range = Диапазон
print-pages-range-hint = Например, 1-3, 5
print-paper = Бумага
print-paper-letter = Letter
print-paper-legal = Legal
print-paper-executive = Executive
print-paper-tabloid = Tabloid
print-paper-statement = Statement
print-paper-envelope = Конверт { $size }
print-orientation = Ориентация
print-orientation-portrait = Книжная
print-orientation-landscape = Альбомная
print-two-sided = Двусторонняя печать
print-two-sided-off = Нет
print-two-sided-long-edge = По длинному краю
print-two-sided-short-edge = По короткому краю
print-color = Цвет
print-color-mode-color = Цветная
print-color-mode-monochrome = Чёрно-белая

## More keyring and administrator words

keyring-cancel = Отмена
keyring-unlock = Разблокировать
polkit-administrator = Администратор
