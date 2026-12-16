## Sign out, power off and restart dialog

end-session-log-out-user = Déconnecter { $userName }
end-session-log-out-title = Se déconnecter
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } sera déconnecté automatiquement dans { $seconds } seconde
       *[other] { $userName } sera déconnecté automatiquement dans { $seconds } secondes
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Vous serez déconnecté automatiquement dans { $seconds } seconde
       *[other] Vous serez déconnecté automatiquement dans { $seconds } secondes
    }
end-session-log-out-button = Se déconnecter
end-session-power-off-title = Éteindre
end-session-power-off-updates-title = Installer les mises à jour et éteindre
end-session-power-off-countdown =
    { $seconds ->
        [one] L’ordinateur s’éteindra automatiquement dans { $seconds } seconde
       *[other] L’ordinateur s’éteindra automatiquement dans { $seconds } secondes
    }
end-session-power-off-button = Éteindre
end-session-restart-title = Redémarrer
end-session-restart-updates-title = Installer les mises à jour et redémarrer
end-session-restart-countdown =
    { $seconds ->
        [one] L’ordinateur redémarrera automatiquement dans { $seconds } seconde
       *[other] L’ordinateur redémarrera automatiquement dans { $seconds } secondes
    }
end-session-restart-button = Redémarrer
end-session-update-restart-title = Redémarrer et installer les mises à jour
end-session-update-restart-countdown =
    { $seconds ->
        [one] L’ordinateur redémarrera automatiquement et installera les mises à jour dans { $seconds } seconde
       *[other] L’ordinateur redémarrera automatiquement et installera les mises à jour dans { $seconds } secondes
    }
end-session-update-restart-button = Redémarrer et installer
end-session-install-updates = Installer les mises à jour en attente
end-session-install-version = Installer la version { $version }
end-session-version-nightly = { $release } Nightly { $number }
end-session-low-battery = Batterie faible : branchez l’ordinateur avant d’installer les mises à jour
end-session-busy-apps = Certaines applications sont occupées ou ont du travail non enregistré
end-session-other-users = D’autres utilisateurs sont connectés
end-session-cancel = Annuler
end-session-boot-options = Options de démarrage
end-session-remote-user = { $userName } (à distance)
end-session-console-user = { $userName } (console)
