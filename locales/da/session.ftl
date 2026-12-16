## Sign out, power off and restart dialog

end-session-log-out-user = Log { $userName } ud
end-session-log-out-title = Log ud
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } logges automatisk ud om { $seconds } sekund
       *[other] { $userName } logges automatisk ud om { $seconds } sekunder
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Du logges automatisk ud om { $seconds } sekund
       *[other] Du logges automatisk ud om { $seconds } sekunder
    }
end-session-log-out-button = Log ud
end-session-power-off-title = Sluk
end-session-power-off-updates-title = Installer opdateringer og sluk
end-session-power-off-countdown =
    { $seconds ->
        [one] Computeren slukker automatisk om { $seconds } sekund
       *[other] Computeren slukker automatisk om { $seconds } sekunder
    }
end-session-power-off-button = Sluk
end-session-restart-title = Genstart
end-session-restart-updates-title = Installer opdateringer og genstart
end-session-restart-countdown =
    { $seconds ->
        [one] Computeren genstarter automatisk om { $seconds } sekund
       *[other] Computeren genstarter automatisk om { $seconds } sekunder
    }
end-session-restart-button = Genstart
end-session-update-restart-title = Genstart og installer opdateringer
end-session-update-restart-countdown =
    { $seconds ->
        [one] Computeren genstarter automatisk og installerer opdateringer om { $seconds } sekund
       *[other] Computeren genstarter automatisk og installerer opdateringer om { $seconds } sekunder
    }
end-session-update-restart-button = Genstart og installer
end-session-install-updates = Installer ventende softwareopdateringer
end-session-install-version = Installer version { $version }
end-session-version-nightly = { $release } natlig build { $number }
end-session-low-battery = Lavt batteriniveau: Tilslut strøm, før du installerer opdateringer
end-session-busy-apps = Nogle apps er optaget eller har arbejde, der ikke er gemt
end-session-other-users = Andre brugere er logget ind
end-session-cancel = Annuller
end-session-boot-options = Opstartsindstillinger
end-session-remote-user = { $userName } (ekstern)
end-session-console-user = { $userName } (konsol)
