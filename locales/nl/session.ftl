## Sign out, power off and restart dialog

end-session-log-out-user = { $userName } afmelden
end-session-log-out-title = Afmelden
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } wordt over { $seconds } seconde automatisch afgemeld
       *[other] { $userName } wordt over { $seconds } seconden automatisch afgemeld
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Je wordt over { $seconds } seconde automatisch afgemeld
       *[other] Je wordt over { $seconds } seconden automatisch afgemeld
    }
end-session-log-out-button = Afmelden
end-session-power-off-title = Afsluiten
end-session-power-off-updates-title = Updates installeren en afsluiten
end-session-power-off-countdown =
    { $seconds ->
        [one] De computer wordt over { $seconds } seconde automatisch afgesloten
       *[other] De computer wordt over { $seconds } seconden automatisch afgesloten
    }
end-session-power-off-button = Afsluiten
end-session-restart-title = Opnieuw opstarten
end-session-restart-updates-title = Updates installeren en opnieuw opstarten
end-session-restart-countdown =
    { $seconds ->
        [one] De computer wordt over { $seconds } seconde automatisch opnieuw opgestart
       *[other] De computer wordt over { $seconds } seconden automatisch opnieuw opgestart
    }
end-session-restart-button = Opnieuw opstarten
end-session-update-restart-title = Opnieuw opstarten en updates installeren
end-session-update-restart-countdown =
    { $seconds ->
        [one] De computer wordt over { $seconds } seconde automatisch opnieuw opgestart om updates te installeren
       *[other] De computer wordt over { $seconds } seconden automatisch opnieuw opgestart om updates te installeren
    }
end-session-update-restart-button = Opnieuw opstarten en installeren
end-session-install-updates = Openstaande software-updates installeren
end-session-install-version = Versie { $version } installeren
end-session-version-nightly = { $release } Nightly { $number }
end-session-low-battery = Batterij bijna leeg: sluit de lader aan voordat je updates installeert
end-session-busy-apps = Sommige apps zijn bezig of hebben niet-opgeslagen werk
end-session-other-users = Er zijn andere gebruikers aangemeld
end-session-cancel = Annuleren
end-session-boot-options = Opstartopties
end-session-remote-user = { $userName } (op afstand)
end-session-console-user = { $userName } (console)
