## Sign out, power off and restart dialog

end-session-log-out-user = Deconectare { $userName }
end-session-log-out-title = Deconectare
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } se va deconecta automat în { $seconds } secundă
        [few] { $userName } se va deconecta automat în { $seconds } secunde
       *[other] { $userName } se va deconecta automat în { $seconds } de secunde
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Vă veți deconecta automat în { $seconds } secundă
        [few] Vă veți deconecta automat în { $seconds } secunde
       *[other] Vă veți deconecta automat în { $seconds } de secunde
    }
end-session-log-out-button = Deconectare
end-session-power-off-title = Oprire
end-session-power-off-updates-title = Instalează actualizările și oprește
end-session-power-off-countdown =
    { $seconds ->
        [one] Computerul se va opri automat în { $seconds } secundă
        [few] Computerul se va opri automat în { $seconds } secunde
       *[other] Computerul se va opri automat în { $seconds } de secunde
    }
end-session-power-off-button = Oprește
end-session-restart-title = Repornire
end-session-restart-updates-title = Instalează actualizările și repornește
end-session-restart-countdown =
    { $seconds ->
        [one] Computerul va reporni automat în { $seconds } secundă
        [few] Computerul va reporni automat în { $seconds } secunde
       *[other] Computerul va reporni automat în { $seconds } de secunde
    }
end-session-restart-button = Repornește
end-session-update-restart-title = Repornește și instalează actualizările
end-session-update-restart-countdown =
    { $seconds ->
        [one] Computerul va reporni automat și va instala actualizările în { $seconds } secundă
        [few] Computerul va reporni automat și va instala actualizările în { $seconds } secunde
       *[other] Computerul va reporni automat și va instala actualizările în { $seconds } de secunde
    }
end-session-update-restart-button = Repornește și instalează
end-session-install-updates = Instalează actualizările în așteptare
end-session-install-version = Instalează versiunea { $version }
end-session-version-nightly = { $release } Nightly { $number }
end-session-low-battery = Baterie descărcată: conectați încărcătorul înainte de a instala actualizările
end-session-busy-apps = Unele aplicații sunt ocupate sau au lucru nesalvat
end-session-other-users = Alți utilizatori sunt conectați
end-session-cancel = Anulează
end-session-boot-options = Opțiuni de pornire
end-session-remote-user = { $userName } (la distanță)
end-session-console-user = { $userName } (consolă)
