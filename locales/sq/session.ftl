## Sign out, power off and restart dialog

end-session-log-out-user = Dil si { $userName }
end-session-log-out-title = Dil
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } do të dalë automatikisht pas { $seconds } sekonde
       *[other] { $userName } do të dalë automatikisht pas { $seconds } sekondash
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Do të dalësh automatikisht pas { $seconds } sekonde
       *[other] Do të dalësh automatikisht pas { $seconds } sekondash
    }
end-session-log-out-button = Dil
end-session-power-off-title = Fik
end-session-power-off-updates-title = Instalo përditësimet dhe fik
end-session-power-off-countdown =
    { $seconds ->
        [one] Sistemi do të fiket automatikisht pas { $seconds } sekonde
       *[other] Sistemi do të fiket automatikisht pas { $seconds } sekondash
    }
end-session-power-off-button = Fik
end-session-restart-title = Rinis
end-session-restart-updates-title = Instalo përditësimet dhe rinis
end-session-restart-countdown =
    { $seconds ->
        [one] Sistemi do të riniset automatikisht pas { $seconds } sekonde
       *[other] Sistemi do të riniset automatikisht pas { $seconds } sekondash
    }
end-session-restart-button = Rinis
end-session-update-restart-title = Rinis dhe instalo përditësimet
end-session-update-restart-countdown =
    { $seconds ->
        [one] Sistemi do të riniset dhe do të instalojë përditësimet automatikisht pas { $seconds } sekonde
       *[other] Sistemi do të riniset dhe do të instalojë përditësimet automatikisht pas { $seconds } sekondash
    }
end-session-update-restart-button = Rinis dhe instalo
end-session-install-updates = Instalo përditësimet e softuerit në pritje
end-session-install-version = Instalo versionin { $version }
end-session-version-nightly = { $release } Nightly { $number }
end-session-low-battery = Bateria është e ulët: lidhe në korrent para se të instalosh përditësimet
end-session-busy-apps = Disa aplikacione janë të zëna ose kanë punë të paruajtur
end-session-other-users = Përdorues të tjerë kanë hyrë në sistem
end-session-cancel = Anulo
end-session-boot-options = Opsionet e nisjes
end-session-remote-user = { $userName } (në distancë)
end-session-console-user = { $userName } (konsolë)
