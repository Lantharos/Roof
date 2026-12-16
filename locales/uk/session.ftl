## Sign out, power off and restart dialog

end-session-log-out-user = Вихід: { $userName }
end-session-log-out-title = Вийти
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName }: автоматичний вихід через { $seconds } секунду
        [few] { $userName }: автоматичний вихід через { $seconds } секунди
        [many] { $userName }: автоматичний вихід через { $seconds } секунд
       *[other] { $userName }: автоматичний вихід через { $seconds } секунди
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Автоматичний вихід через { $seconds } секунду
        [few] Автоматичний вихід через { $seconds } секунди
        [many] Автоматичний вихід через { $seconds } секунд
       *[other] Автоматичний вихід через { $seconds } секунди
    }
end-session-log-out-button = Вийти
end-session-power-off-title = Вимкнути
end-session-power-off-updates-title = Встановити оновлення й вимкнути
end-session-power-off-countdown =
    { $seconds ->
        [one] Комп’ютер автоматично вимкнеться через { $seconds } секунду
        [few] Комп’ютер автоматично вимкнеться через { $seconds } секунди
        [many] Комп’ютер автоматично вимкнеться через { $seconds } секунд
       *[other] Комп’ютер автоматично вимкнеться через { $seconds } секунди
    }
end-session-power-off-button = Вимкнути
end-session-restart-title = Перезавантажити
end-session-restart-updates-title = Встановити оновлення й перезавантажити
end-session-restart-countdown =
    { $seconds ->
        [one] Комп’ютер автоматично перезавантажиться через { $seconds } секунду
        [few] Комп’ютер автоматично перезавантажиться через { $seconds } секунди
        [many] Комп’ютер автоматично перезавантажиться через { $seconds } секунд
       *[other] Комп’ютер автоматично перезавантажиться через { $seconds } секунди
    }
end-session-restart-button = Перезавантажити
end-session-update-restart-title = Перезавантажити і встановити оновлення
end-session-update-restart-countdown =
    { $seconds ->
        [one] Комп’ютер автоматично перезавантажиться і встановить оновлення через { $seconds } секунду
        [few] Комп’ютер автоматично перезавантажиться і встановить оновлення через { $seconds } секунди
        [many] Комп’ютер автоматично перезавантажиться і встановить оновлення через { $seconds } секунд
       *[other] Комп’ютер автоматично перезавантажиться і встановить оновлення через { $seconds } секунди
    }
end-session-update-restart-button = Перезавантажити і встановити
end-session-install-updates = Встановити наявні оновлення
end-session-install-version = Встановити версію { $version }
end-session-version-nightly = { $release } нічна збірка { $number }
end-session-low-battery = Низький заряд акумулятора: перед встановленням оновлень під’єднайте живлення
end-session-busy-apps = Деякі програми зайняті або мають незбережені зміни
end-session-other-users = У системі є інші користувачі
end-session-cancel = Скасувати
end-session-boot-options = Параметри завантаження
end-session-remote-user = { $userName } (віддалено)
end-session-console-user = { $userName } (консоль)
