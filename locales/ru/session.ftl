## Sign out, power off and restart dialog

end-session-log-out-user = Выход: { $userName }
end-session-log-out-title = Выход
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName }: автоматический выход через { $seconds } секунду
        [few] { $userName }: автоматический выход через { $seconds } секунды
        [many] { $userName }: автоматический выход через { $seconds } секунд
       *[other] { $userName }: автоматический выход через { $seconds } секунды
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Автоматический выход через { $seconds } секунду
        [few] Автоматический выход через { $seconds } секунды
        [many] Автоматический выход через { $seconds } секунд
       *[other] Автоматический выход через { $seconds } секунды
    }
end-session-log-out-button = Выйти
end-session-power-off-title = Выключение
end-session-power-off-updates-title = Установить обновления и выключить
end-session-power-off-countdown =
    { $seconds ->
        [one] Компьютер автоматически выключится через { $seconds } секунду
        [few] Компьютер автоматически выключится через { $seconds } секунды
        [many] Компьютер автоматически выключится через { $seconds } секунд
       *[other] Компьютер автоматически выключится через { $seconds } секунды
    }
end-session-power-off-button = Выключить
end-session-restart-title = Перезагрузка
end-session-restart-updates-title = Установить обновления и перезагрузить
end-session-restart-countdown =
    { $seconds ->
        [one] Компьютер автоматически перезагрузится через { $seconds } секунду
        [few] Компьютер автоматически перезагрузится через { $seconds } секунды
        [many] Компьютер автоматически перезагрузится через { $seconds } секунд
       *[other] Компьютер автоматически перезагрузится через { $seconds } секунды
    }
end-session-restart-button = Перезагрузить
end-session-update-restart-title = Перезагрузить и установить обновления
end-session-update-restart-countdown =
    { $seconds ->
        [one] Через { $seconds } секунду компьютер автоматически перезагрузится и установит обновления
        [few] Через { $seconds } секунды компьютер автоматически перезагрузится и установит обновления
        [many] Через { $seconds } секунд компьютер автоматически перезагрузится и установит обновления
       *[other] Через { $seconds } секунды компьютер автоматически перезагрузится и установит обновления
    }
end-session-update-restart-button = Перезагрузить и установить
end-session-install-updates = Установить ожидающие обновления
end-session-install-version = Установить версию { $version }
end-session-version-nightly = { $release } ночная сборка { $number }
end-session-low-battery = Низкий заряд батареи. Подключите питание перед установкой обновлений
end-session-busy-apps = Некоторые приложения заняты или содержат несохранённые данные
end-session-other-users = В системе работают другие пользователи
end-session-cancel = Отмена
end-session-boot-options = Параметры загрузки
end-session-remote-user = { $userName } (удалённо)
end-session-console-user = { $userName } (консоль)
