## Sign out, power off and restart dialog

end-session-log-out-user = Odjava – { $userName }
end-session-log-out-title = Odjava
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } – samodejna odjava čez { $seconds } sekundo
        [two] { $userName } – samodejna odjava čez { $seconds } sekundi
        [few] { $userName } – samodejna odjava čez { $seconds } sekunde
       *[other] { $userName } – samodejna odjava čez { $seconds } sekund
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Samodejno boste odjavljeni čez { $seconds } sekundo
        [two] Samodejno boste odjavljeni čez { $seconds } sekundi
        [few] Samodejno boste odjavljeni čez { $seconds } sekunde
       *[other] Samodejno boste odjavljeni čez { $seconds } sekund
    }
end-session-log-out-button = Odjava
end-session-power-off-title = Zaustavitev sistema
end-session-power-off-updates-title = Namesti posodobitve in zaustavi sistem
end-session-power-off-countdown =
    { $seconds ->
        [one] Sistem se bo samodejno zaustavil čez { $seconds } sekundo
        [two] Sistem se bo samodejno zaustavil čez { $seconds } sekundi
        [few] Sistem se bo samodejno zaustavil čez { $seconds } sekunde
       *[other] Sistem se bo samodejno zaustavil čez { $seconds } sekund
    }
end-session-power-off-button = Zaustavi sistem
end-session-restart-title = Vnovični zagon
end-session-restart-updates-title = Namesti posodobitve in znova zaženi
end-session-restart-countdown =
    { $seconds ->
        [one] Sistem se bo samodejno znova zagnal čez { $seconds } sekundo
        [two] Sistem se bo samodejno znova zagnal čez { $seconds } sekundi
        [few] Sistem se bo samodejno znova zagnal čez { $seconds } sekunde
       *[other] Sistem se bo samodejno znova zagnal čez { $seconds } sekund
    }
end-session-restart-button = Znova zaženi
end-session-update-restart-title = Znova zaženi in namesti posodobitve
end-session-update-restart-countdown =
    { $seconds ->
        [one] Sistem se bo čez { $seconds } sekundo samodejno znova zagnal in namestil posodobitve
        [two] Sistem se bo čez { $seconds } sekundi samodejno znova zagnal in namestil posodobitve
        [few] Sistem se bo čez { $seconds } sekunde samodejno znova zagnal in namestil posodobitve
       *[other] Sistem se bo čez { $seconds } sekund samodejno znova zagnal in namestil posodobitve
    }
end-session-update-restart-button = Znova zaženi in namesti
end-session-install-updates = Namesti čakajoče posodobitve programske opreme
end-session-install-version = Namesti različico { $version }
end-session-version-nightly = { $release } nočna različica { $number }
end-session-low-battery = Baterija je skoraj prazna. Pred nameščanjem posodobitev priključite napajanje.
end-session-busy-apps = Nekatere aplikacije so zasedene ali imajo neshranjeno delo
end-session-other-users = Prijavljeni so drugi uporabniki
end-session-cancel = Prekliči
end-session-boot-options = Možnosti zagona
end-session-remote-user = { $userName } (oddaljeno)
end-session-console-user = { $userName } (konzola)
