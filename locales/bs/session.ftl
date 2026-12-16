## Sign out, power off and restart dialog

end-session-log-out-user = Odjava: { $userName }
end-session-log-out-title = Odjava
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } se automatski odjavljuje za { $seconds } sekundu
        [few] { $userName } se automatski odjavljuje za { $seconds } sekunde
       *[other] { $userName } se automatski odjavljuje za { $seconds } sekundi
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Automatski ćete biti odjavljeni za { $seconds } sekundu
        [few] Automatski ćete biti odjavljeni za { $seconds } sekunde
       *[other] Automatski ćete biti odjavljeni za { $seconds } sekundi
    }
end-session-log-out-button = Odjava
end-session-power-off-title = Isključivanje
end-session-power-off-updates-title = Instaliranje ažuriranja i isključivanje
end-session-power-off-countdown =
    { $seconds ->
        [one] Sistem se automatski isključuje za { $seconds } sekundu
        [few] Sistem se automatski isključuje za { $seconds } sekunde
       *[other] Sistem se automatski isključuje za { $seconds } sekundi
    }
end-session-power-off-button = Isključi
end-session-restart-title = Ponovno pokretanje
end-session-restart-updates-title = Instaliranje ažuriranja i ponovno pokretanje
end-session-restart-countdown =
    { $seconds ->
        [one] Sistem se automatski ponovo pokreće za { $seconds } sekundu
        [few] Sistem se automatski ponovo pokreće za { $seconds } sekunde
       *[other] Sistem se automatski ponovo pokreće za { $seconds } sekundi
    }
end-session-restart-button = Ponovo pokreni
end-session-update-restart-title = Ponovno pokretanje i instaliranje ažuriranja
end-session-update-restart-countdown =
    { $seconds ->
        [one] Sistem se automatski ponovo pokreće i instalira ažuriranja za { $seconds } sekundu
        [few] Sistem se automatski ponovo pokreće i instalira ažuriranja za { $seconds } sekunde
       *[other] Sistem se automatski ponovo pokreće i instalira ažuriranja za { $seconds } sekundi
    }
end-session-update-restart-button = Ponovo pokreni i instaliraj
end-session-install-updates = Instaliraj ažuriranja na čekanju
end-session-install-version = Instaliraj verziju { $version }
end-session-version-nightly = { $release } noćna verzija { $number }
end-session-low-battery = Baterija je slaba: priključite punjač prije instaliranja ažuriranja
end-session-busy-apps = Neke aplikacije su zauzete ili imaju nesačuvan rad
end-session-other-users = Prijavljeni su i drugi korisnici
end-session-cancel = Otkaži
end-session-boot-options = Opcije pokretanja
end-session-remote-user = { $userName } (udaljeno)
end-session-console-user = { $userName } (konzola)
