## Sign out, power off and restart dialog

end-session-log-out-user = Sair: { $userName }
end-session-log-out-title = Sair
end-session-log-out-user-countdown =
    { $seconds ->
        [one] A sessão de { $userName } será encerrada automaticamente em { $seconds } segundo
       *[other] A sessão de { $userName } será encerrada automaticamente em { $seconds } segundos
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Sua sessão será encerrada automaticamente em { $seconds } segundo
       *[other] Sua sessão será encerrada automaticamente em { $seconds } segundos
    }
end-session-log-out-button = Sair
end-session-power-off-title = Desligar
end-session-power-off-updates-title = Instalar atualizações e desligar
end-session-power-off-countdown =
    { $seconds ->
        [one] O computador será desligado automaticamente em { $seconds } segundo
       *[other] O computador será desligado automaticamente em { $seconds } segundos
    }
end-session-power-off-button = Desligar
end-session-restart-title = Reiniciar
end-session-restart-updates-title = Instalar atualizações e reiniciar
end-session-restart-countdown =
    { $seconds ->
        [one] O computador será reiniciado automaticamente em { $seconds } segundo
       *[other] O computador será reiniciado automaticamente em { $seconds } segundos
    }
end-session-restart-button = Reiniciar
end-session-update-restart-title = Reiniciar e instalar atualizações
end-session-update-restart-countdown =
    { $seconds ->
        [one] O computador será reiniciado e instalará as atualizações automaticamente em { $seconds } segundo
       *[other] O computador será reiniciado e instalará as atualizações automaticamente em { $seconds } segundos
    }
end-session-update-restart-button = Reiniciar e instalar
end-session-install-updates = Instalar atualizações pendentes
end-session-install-version = Instalar a versão { $version }
end-session-version-nightly = { $release } Nightly { $number }
end-session-low-battery = Bateria fraca: conecte o carregador antes de instalar atualizações
end-session-busy-apps = Alguns apps estão ocupados ou têm trabalho não salvo
end-session-other-users = Há outros usuários conectados
end-session-cancel = Cancelar
end-session-boot-options = Opções de inicialização
end-session-remote-user = { $userName } (remoto)
end-session-console-user = { $userName } (console)
