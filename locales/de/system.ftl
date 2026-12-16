## Notices

messages-system-source = System

## Health

health-gpu-reset-title = Der Grafiktreiber hat nicht mehr reagiert
health-gpu-reset-body =
    { $day ->
        [today] Dein Computer hat sich heute um { $time } selbst neu gestartet. In den Einstellungen siehst du, was das künftig verhindern kann.
       *[other] Dein Computer hat sich am { $date } um { $time } selbst neu gestartet. In den Einstellungen siehst du, was das künftig verhindern kann.
    }
health-gpu-reset-details = Details

## Memory

memory-low-title = Luft hat kaum noch Arbeitsspeicher
memory-low-app-body = { $app } belegt { $size }. Erzwinge das Beenden, damit alles andere flüssig bleibt.
memory-low-container-body = Ein Container belegt { $size }. Erzwinge das Beenden, damit alles andere flüssig bleibt.
memory-low-force-quit = Beenden erzwingen
oom-app-closed-title = { $app } wurde geschlossen, um Arbeitsspeicher freizugeben
oom-container-closed-title = Ein Container wurde geschlossen, um Arbeitsspeicher freizugeben
oom-closed-body = Der Arbeitsspeicher wurde knapp. Damit alles andere flüssig bleibt, wurde es geschlossen.
oom-closed-body-with-size = Der Arbeitsspeicher wurde knapp. Damit alles andere flüssig bleibt, wurde es geschlossen. Es hat { $size } belegt.

## Updates

updates-available-title = Systemupdates sind verfügbar
updates-available-body = Öffne die Einstellungen, um sie herunterzuladen und zu installieren.
updates-ready-title = Updates sind bereit zur Installation
updates-ready-body = Starte neu, wann es dir passt, um sie zu installieren.
