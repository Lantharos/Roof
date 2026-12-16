## Sign out, power off and restart dialog

end-session-log-out-user = Kijelentkezés: { $userName }
end-session-log-out-title = Kijelentkezés
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } { $seconds } másodperc múlva automatikusan kijelentkezik
       *[other] { $userName } { $seconds } másodperc múlva automatikusan kijelentkezik
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] { $seconds } másodperc múlva automatikusan kijelentkezik
       *[other] { $seconds } másodperc múlva automatikusan kijelentkezik
    }
end-session-log-out-button = Kijelentkezés
end-session-power-off-title = Leállítás
end-session-power-off-updates-title = Frissítések telepítése és leállítás
end-session-power-off-countdown =
    { $seconds ->
        [one] A rendszer { $seconds } másodperc múlva automatikusan leáll
       *[other] A rendszer { $seconds } másodperc múlva automatikusan leáll
    }
end-session-power-off-button = Leállítás
end-session-restart-title = Újraindítás
end-session-restart-updates-title = Frissítések telepítése és újraindítás
end-session-restart-countdown =
    { $seconds ->
        [one] A rendszer { $seconds } másodperc múlva automatikusan újraindul
       *[other] A rendszer { $seconds } másodperc múlva automatikusan újraindul
    }
end-session-restart-button = Újraindítás
end-session-update-restart-title = Újraindítás és frissítések telepítése
end-session-update-restart-countdown =
    { $seconds ->
        [one] A rendszer { $seconds } másodperc múlva automatikusan újraindul, és telepíti a frissítéseket
       *[other] A rendszer { $seconds } másodperc múlva automatikusan újraindul, és telepíti a frissítéseket
    }
end-session-update-restart-button = Újraindítás és telepítés
end-session-install-updates = Függőben lévő frissítések telepítése
end-session-install-version = { $version } verzió telepítése
end-session-version-nightly = { $release }, { $number }. éjszakai build
end-session-low-battery = Alacsony töltöttség: a frissítések telepítése előtt csatlakoztassa a töltőt
end-session-busy-apps = Néhány alkalmazás még dolgozik, vagy nem mentett munkát tartalmaz
end-session-other-users = Más felhasználók is be vannak jelentkezve
end-session-cancel = Mégse
end-session-boot-options = Rendszerindítási lehetőségek
end-session-remote-user = { $userName } (távoli)
end-session-console-user = { $userName } (konzol)
