## Sign out, power off and restart dialog

end-session-log-out-user = Izrakstīt: { $userName }
end-session-log-out-title = Izrakstīties
end-session-log-out-user-countdown =
    { $seconds ->
        [zero] Automātiska izrakstīšanās pēc { $seconds } sekundēm: { $userName }
        [one] Automātiska izrakstīšanās pēc { $seconds } sekundes: { $userName }
       *[other] Automātiska izrakstīšanās pēc { $seconds } sekundēm: { $userName }
    }
end-session-log-out-countdown =
    { $seconds ->
        [zero] Automātiska izrakstīšanās pēc { $seconds } sekundēm
        [one] Automātiska izrakstīšanās pēc { $seconds } sekundes
       *[other] Automātiska izrakstīšanās pēc { $seconds } sekundēm
    }
end-session-log-out-button = Izrakstīties
end-session-power-off-title = Izslēgt
end-session-power-off-updates-title = Instalēt atjauninājumus un izslēgt
end-session-power-off-countdown =
    { $seconds ->
        [zero] Sistēma automātiski izslēgsies pēc { $seconds } sekundēm
        [one] Sistēma automātiski izslēgsies pēc { $seconds } sekundes
       *[other] Sistēma automātiski izslēgsies pēc { $seconds } sekundēm
    }
end-session-power-off-button = Izslēgt
end-session-restart-title = Restartēt
end-session-restart-updates-title = Instalēt atjauninājumus un restartēt
end-session-restart-countdown =
    { $seconds ->
        [zero] Sistēma automātiski restartēsies pēc { $seconds } sekundēm
        [one] Sistēma automātiski restartēsies pēc { $seconds } sekundes
       *[other] Sistēma automātiski restartēsies pēc { $seconds } sekundēm
    }
end-session-restart-button = Restartēt
end-session-update-restart-title = Restartēt un instalēt atjauninājumus
end-session-update-restart-countdown =
    { $seconds ->
        [zero] Sistēma automātiski restartēsies un instalēs atjauninājumus pēc { $seconds } sekundēm
        [one] Sistēma automātiski restartēsies un instalēs atjauninājumus pēc { $seconds } sekundes
       *[other] Sistēma automātiski restartēsies un instalēs atjauninājumus pēc { $seconds } sekundēm
    }
end-session-update-restart-button = Restartēt un instalēt
end-session-install-updates = Instalēt gaidošos programmatūras atjauninājumus
end-session-install-version = Instalēt versiju { $version }
end-session-version-nightly = { $release } nakts būvējums { $number }
end-session-low-battery = Zems akumulatora līmenis: pirms atjauninājumu instalēšanas pievienojiet lādētāju
end-session-busy-apps = Dažas lietotnes ir aizņemtas vai tajās ir nesaglabāts darbs
end-session-other-users = Ir pierakstījušies citi lietotāji
end-session-cancel = Atcelt
end-session-boot-options = Sāknēšanas opcijas
end-session-remote-user = { $userName } (attālināti)
end-session-console-user = { $userName } (konsole)
