## Sign out, power off and restart dialog

end-session-log-out-user = Kirjaa { $userName } ulos
end-session-log-out-title = Kirjaudu ulos
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } kirjataan ulos automaattisesti { $seconds } sekunnin kuluttua
       *[other] { $userName } kirjataan ulos automaattisesti { $seconds } sekunnin kuluttua
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Sinut kirjataan ulos automaattisesti { $seconds } sekunnin kuluttua
       *[other] Sinut kirjataan ulos automaattisesti { $seconds } sekunnin kuluttua
    }
end-session-log-out-button = Kirjaudu ulos
end-session-power-off-title = Sammuta
end-session-power-off-updates-title = Asenna päivitykset ja sammuta
end-session-power-off-countdown =
    { $seconds ->
        [one] Järjestelmä sammuu automaattisesti { $seconds } sekunnin kuluttua
       *[other] Järjestelmä sammuu automaattisesti { $seconds } sekunnin kuluttua
    }
end-session-power-off-button = Sammuta
end-session-restart-title = Käynnistä uudelleen
end-session-restart-updates-title = Asenna päivitykset ja käynnistä uudelleen
end-session-restart-countdown =
    { $seconds ->
        [one] Järjestelmä käynnistyy uudelleen automaattisesti { $seconds } sekunnin kuluttua
       *[other] Järjestelmä käynnistyy uudelleen automaattisesti { $seconds } sekunnin kuluttua
    }
end-session-restart-button = Käynnistä uudelleen
end-session-update-restart-title = Käynnistä uudelleen ja asenna päivitykset
end-session-update-restart-countdown =
    { $seconds ->
        [one] Järjestelmä käynnistyy uudelleen ja asentaa päivitykset automaattisesti { $seconds } sekunnin kuluttua
       *[other] Järjestelmä käynnistyy uudelleen ja asentaa päivitykset automaattisesti { $seconds } sekunnin kuluttua
    }
end-session-update-restart-button = Käynnistä ja asenna
end-session-install-updates = Asenna odottavat päivitykset
end-session-install-version = Asenna versio { $version }
end-session-version-nightly = { $release } yökäännös { $number }
end-session-low-battery = Akun varaus on vähissä: kytke laturi ennen päivitysten asentamista
end-session-busy-apps = Jotkin sovellukset ovat kesken tai niissä on tallentamatonta työtä
end-session-other-users = Muita käyttäjiä on kirjautuneena
end-session-cancel = Peruuta
end-session-boot-options = Käynnistysvalinnat
end-session-remote-user = { $userName } (etä)
end-session-console-user = { $userName } (konsoli)
