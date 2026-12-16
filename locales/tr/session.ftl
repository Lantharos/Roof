## Sign out, power off and restart dialog

end-session-log-out-user = Oturumu kapat: { $userName }
end-session-log-out-title = Oturumu kapat
end-session-log-out-user-countdown =
    { $seconds ->
        [one] { $userName } adlı kullanıcının oturumu { $seconds } saniye içinde otomatik olarak kapatılacak
       *[other] { $userName } adlı kullanıcının oturumu { $seconds } saniye içinde otomatik olarak kapatılacak
    }
end-session-log-out-countdown =
    { $seconds ->
        [one] Oturumunuz { $seconds } saniye içinde otomatik olarak kapatılacak
       *[other] Oturumunuz { $seconds } saniye içinde otomatik olarak kapatılacak
    }
end-session-log-out-button = Oturumu kapat
end-session-power-off-title = Bilgisayarı kapat
end-session-power-off-updates-title = Güncellemeleri yükle ve kapat
end-session-power-off-countdown =
    { $seconds ->
        [one] Sistem { $seconds } saniye içinde otomatik olarak kapanacak
       *[other] Sistem { $seconds } saniye içinde otomatik olarak kapanacak
    }
end-session-power-off-button = Kapat
end-session-restart-title = Yeniden başlat
end-session-restart-updates-title = Güncellemeleri yükle ve yeniden başlat
end-session-restart-countdown =
    { $seconds ->
        [one] Sistem { $seconds } saniye içinde otomatik olarak yeniden başlayacak
       *[other] Sistem { $seconds } saniye içinde otomatik olarak yeniden başlayacak
    }
end-session-restart-button = Yeniden başlat
end-session-update-restart-title = Yeniden başlat ve güncellemeleri yükle
end-session-update-restart-countdown =
    { $seconds ->
        [one] Sistem { $seconds } saniye içinde otomatik olarak yeniden başlayacak ve güncellemeleri yükleyecek
       *[other] Sistem { $seconds } saniye içinde otomatik olarak yeniden başlayacak ve güncellemeleri yükleyecek
    }
end-session-update-restart-button = Yeniden başlat ve yükle
end-session-install-updates = Bekleyen yazılım güncellemelerini yükle
end-session-install-version = { $version } sürümünü yükle
end-session-version-nightly = { $release } gecelik sürüm { $number }
end-session-low-battery = Pil zayıf. Güncellemeleri yüklemeden önce bilgisayarı prize takın.
end-session-busy-apps = Bazı uygulamalar meşgul ya da kaydedilmemiş çalışmalar içeriyor
end-session-other-users = Başka kullanıcıların oturumu açık
end-session-cancel = İptal
end-session-boot-options = Önyükleme seçenekleri
end-session-remote-user = { $userName } (uzak)
end-session-console-user = { $userName } (konsol)
