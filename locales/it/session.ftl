## Sign out, power off and restart dialog

end-session-log-out-user = Esci: { $userName }
end-session-log-out-title = Esci
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } uscirà automaticamente tra { $seconds } secondo
       *[other] { $userName } uscirà automaticamente tra { $seconds } secondi
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Uscirai automaticamente tra { $seconds } secondo
       *[other] Uscirai automaticamente tra { $seconds } secondi
    }
end-session-log-out-button = Esci
end-session-power-off-title = Spegni
end-session-power-off-updates-title = Installa aggiornamenti e spegni
end-session-power-off-countdown =
    { $seconds ->
        [one] Il sistema si spegnerà automaticamente tra { $seconds } secondo
       *[other] Il sistema si spegnerà automaticamente tra { $seconds } secondi
    }
end-session-power-off-button = Spegni
end-session-restart-title = Riavvia
end-session-restart-updates-title = Installa aggiornamenti e riavvia
end-session-restart-countdown =
    { $seconds ->
        [one] Il sistema si riavvierà automaticamente tra { $seconds } secondo
       *[other] Il sistema si riavvierà automaticamente tra { $seconds } secondi
    }
end-session-restart-button = Riavvia
end-session-update-restart-title = Riavvia e installa aggiornamenti
end-session-update-restart-countdown =
    { $seconds ->
        [one] Il sistema si riavvierà e installerà gli aggiornamenti automaticamente tra { $seconds } secondo
       *[other] Il sistema si riavvierà e installerà gli aggiornamenti automaticamente tra { $seconds } secondi
    }
end-session-update-restart-button = Riavvia e installa
end-session-install-updates = Installa gli aggiornamenti in sospeso
end-session-install-version = Installa la versione { $version }
end-session-version-nightly = { $release } Nightly { $number }
end-session-low-battery = Batteria scarica: collega l’alimentatore prima di installare gli aggiornamenti
end-session-busy-apps = Alcune app sono occupate o hanno lavoro non salvato
end-session-other-users = Altri utenti hanno eseguito l’accesso
end-session-cancel = Annulla
end-session-boot-options = Opzioni di avvio
end-session-remote-user = { $userName } (remoto)
end-session-console-user = { $userName } (console)
