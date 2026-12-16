## Sign out, power off and restart dialog

end-session-log-out-user = Sínigh amach { $userName }
end-session-log-out-title = Sínigh amach
end-session-log-out-user-countdown =
    { $seconds ->
        [one] Sínfear { $userName } amach go huathoibríoch i gceann { $seconds } shoicind
        [two] Sínfear { $userName } amach go huathoibríoch i gceann { $seconds } shoicind
        [few] Sínfear { $userName } amach go huathoibríoch i gceann { $seconds } shoicind
        [many] Sínfear { $userName } amach go huathoibríoch i gceann { $seconds } soicind
       *[other] Sínfear { $userName } amach go huathoibríoch i gceann { $seconds } soicind
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Sínfear amach thú go huathoibríoch i gceann { $seconds } shoicind
        [two] Sínfear amach thú go huathoibríoch i gceann { $seconds } shoicind
        [few] Sínfear amach thú go huathoibríoch i gceann { $seconds } shoicind
        [many] Sínfear amach thú go huathoibríoch i gceann { $seconds } soicind
       *[other] Sínfear amach thú go huathoibríoch i gceann { $seconds } soicind
    }
end-session-log-out-button = Sínigh amach
end-session-power-off-title = Múch
end-session-power-off-updates-title = Suiteáil nuashonruithe agus múch
end-session-power-off-countdown =
    { $seconds ->
        [one] Múchfar an córas go huathoibríoch i gceann { $seconds } shoicind
        [two] Múchfar an córas go huathoibríoch i gceann { $seconds } shoicind
        [few] Múchfar an córas go huathoibríoch i gceann { $seconds } shoicind
        [many] Múchfar an córas go huathoibríoch i gceann { $seconds } soicind
       *[other] Múchfar an córas go huathoibríoch i gceann { $seconds } soicind
    }
end-session-power-off-button = Múch
end-session-restart-title = Atosaigh
end-session-restart-updates-title = Suiteáil nuashonruithe agus atosaigh
end-session-restart-countdown =
    { $seconds ->
        [one] Atosófar an córas go huathoibríoch i gceann { $seconds } shoicind
        [two] Atosófar an córas go huathoibríoch i gceann { $seconds } shoicind
        [few] Atosófar an córas go huathoibríoch i gceann { $seconds } shoicind
        [many] Atosófar an córas go huathoibríoch i gceann { $seconds } soicind
       *[other] Atosófar an córas go huathoibríoch i gceann { $seconds } soicind
    }
end-session-restart-button = Atosaigh
end-session-update-restart-title = Atosaigh agus suiteáil nuashonruithe
end-session-update-restart-countdown =
    { $seconds ->
        [one] Atosófar an córas agus suiteálfar nuashonruithe go huathoibríoch i gceann { $seconds } shoicind
        [two] Atosófar an córas agus suiteálfar nuashonruithe go huathoibríoch i gceann { $seconds } shoicind
        [few] Atosófar an córas agus suiteálfar nuashonruithe go huathoibríoch i gceann { $seconds } shoicind
        [many] Atosófar an córas agus suiteálfar nuashonruithe go huathoibríoch i gceann { $seconds } soicind
       *[other] Atosófar an córas agus suiteálfar nuashonruithe go huathoibríoch i gceann { $seconds } soicind
    }
end-session-update-restart-button = Atosaigh agus suiteáil
end-session-install-updates = Suiteáil na nuashonruithe bogearraí atá ag fanacht
end-session-install-version = Suiteáil leagan { $version }
end-session-version-nightly = { $release } leagan oíche { $number }
end-session-low-battery = Ceallra íseal: plugáil isteach sula suiteálann tú nuashonruithe
end-session-busy-apps = Tá roinnt aipeanna gnóthach nó tá obair gan sábháil iontu
end-session-other-users = Tá úsáideoirí eile sínithe isteach
end-session-cancel = Cealaigh
end-session-boot-options = Roghanna tosaithe
end-session-remote-user = { $userName } (cian)
end-session-console-user = { $userName } (consól)
