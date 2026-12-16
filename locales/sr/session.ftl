## Sign out, power off and restart dialog

end-session-log-out-user = Одјава: { $userName }
end-session-log-out-title = Одјава
end-session-log-out-user-countdown =
    { $seconds ->
        [one] Корисник { $userName } ће аутоматски бити одјављен за { $seconds } секунду
        [few] Корисник { $userName } ће аутоматски бити одјављен за { $seconds } секунде
       *[other] Корисник { $userName } ће аутоматски бити одјављен за { $seconds } секунди
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Аутоматска одјава за { $seconds } секунду
        [few] Аутоматска одјава за { $seconds } секунде
       *[other] Аутоматска одјава за { $seconds } секунди
    }
end-session-log-out-button = Одјави се
end-session-power-off-title = Искључивање
end-session-power-off-updates-title = Инсталирање ажурирања и искључивање
end-session-power-off-countdown =
    { $seconds ->
        [one] Систем ће се аутоматски искључити за { $seconds } секунду
        [few] Систем ће се аутоматски искључити за { $seconds } секунде
       *[other] Систем ће се аутоматски искључити за { $seconds } секунди
    }
end-session-power-off-button = Искључи
end-session-restart-title = Поновно покретање
end-session-restart-updates-title = Инсталирање ажурирања и поновно покретање
end-session-restart-countdown =
    { $seconds ->
        [one] Систем ће се аутоматски поново покренути за { $seconds } секунду
        [few] Систем ће се аутоматски поново покренути за { $seconds } секунде
       *[other] Систем ће се аутоматски поново покренути за { $seconds } секунди
    }
end-session-restart-button = Поново покрени
end-session-update-restart-title = Поновно покретање и инсталирање ажурирања
end-session-update-restart-countdown =
    { $seconds ->
        [one] Систем ће се аутоматски поново покренути и инсталирати ажурирања за { $seconds } секунду
        [few] Систем ће се аутоматски поново покренути и инсталирати ажурирања за { $seconds } секунде
       *[other] Систем ће се аутоматски поново покренути и инсталирати ажурирања за { $seconds } секунди
    }
end-session-update-restart-button = Поново покрени и инсталирај
end-session-install-updates = Инсталирај ажурирања на чекању
end-session-install-version = Инсталирај верзију { $version }
end-session-version-nightly = { $release } ноћна верзија { $number }
end-session-low-battery = Батерија је скоро празна: прикључите пуњач пре инсталирања ажурирања
end-session-busy-apps = Неке апликације су заузете или имају несачуван рад
end-session-other-users = Пријављени су и други корисници
end-session-cancel = Откажи
end-session-boot-options = Опције покретања
end-session-remote-user = { $userName } (удаљено)
end-session-console-user = { $userName } (конзола)
