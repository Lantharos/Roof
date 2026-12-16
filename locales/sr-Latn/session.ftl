## Sign out, power off and restart dialog

end-session-log-out-user = Odjava: { $userName }
end-session-log-out-title = Odjava
end-session-log-out-user-countdown =
    { $seconds ->
        [one] Korisnik { $userName } će automatski biti odjavljen za { $seconds } sekundu
        [few] Korisnik { $userName } će automatski biti odjavljen za { $seconds } sekunde
       *[other] Korisnik { $userName } će automatski biti odjavljen za { $seconds } sekundi
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Automatska odjava za { $seconds } sekundu
        [few] Automatska odjava za { $seconds } sekunde
       *[other] Automatska odjava za { $seconds } sekundi
    }
end-session-log-out-button = Odjavi se
end-session-power-off-title = Isključivanje
end-session-power-off-updates-title = Instaliranje ažuriranja i isključivanje
end-session-power-off-countdown =
    { $seconds ->
        [one] Sistem će se automatski isključiti za { $seconds } sekundu
        [few] Sistem će se automatski isključiti za { $seconds } sekunde
       *[other] Sistem će se automatski isključiti za { $seconds } sekundi
    }
end-session-power-off-button = Isključi
end-session-restart-title = Ponovno pokretanje
end-session-restart-updates-title = Instaliranje ažuriranja i ponovno pokretanje
end-session-restart-countdown =
    { $seconds ->
        [one] Sistem će se automatski ponovo pokrenuti za { $seconds } sekundu
        [few] Sistem će se automatski ponovo pokrenuti za { $seconds } sekunde
       *[other] Sistem će se automatski ponovo pokrenuti za { $seconds } sekundi
    }
end-session-restart-button = Ponovo pokreni
end-session-update-restart-title = Ponovno pokretanje i instaliranje ažuriranja
end-session-update-restart-countdown =
    { $seconds ->
        [one] Sistem će se automatski ponovo pokrenuti i instalirati ažuriranja za { $seconds } sekundu
        [few] Sistem će se automatski ponovo pokrenuti i instalirati ažuriranja za { $seconds } sekunde
       *[other] Sistem će se automatski ponovo pokrenuti i instalirati ažuriranja za { $seconds } sekundi
    }
end-session-update-restart-button = Ponovo pokreni i instaliraj
end-session-install-updates = Instaliraj ažuriranja na čekanju
end-session-install-version = Instaliraj verziju { $version }
end-session-version-nightly = { $release } noćna verzija { $number }
end-session-low-battery = Baterija je skoro prazna: priključite punjač pre instaliranja ažuriranja
end-session-busy-apps = Neke aplikacije su zauzete ili imaju nesačuvan rad
end-session-other-users = Prijavljeni su i drugi korisnici
end-session-cancel = Otkaži
end-session-boot-options = Opcije pokretanja
end-session-remote-user = { $userName } (udaljeno)
end-session-console-user = { $userName } (konzola)
