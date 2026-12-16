## Notices

messages-system-source = System

## Health

health-gpu-reset-title = Grafikkdriveren sluttet å svare
health-gpu-reset-body =
    { $day ->
        [today] Datamaskinen startet seg selv på nytt i dag kl. { $time }. I Innstillinger ser du hva som kan hindre at det skjer igjen.
       *[other] Datamaskinen startet seg selv på nytt { $date } kl. { $time }. I Innstillinger ser du hva som kan hindre at det skjer igjen.
    }
health-gpu-reset-details = Detaljer

## Memory

memory-low-title = Luft har lite minne igjen
memory-low-app-body = { $app } bruker { $size }. Tving den til å avslutte, slik at alt annet fortsatt svarer.
memory-low-container-body = En container bruker { $size }. Tving den til å avslutte, slik at alt annet fortsatt svarer.
memory-low-force-quit = Tving avslutning
oom-app-closed-title = { $app } ble lukket for å frigjøre minne
oom-container-closed-title = En container ble lukket for å frigjøre minne
oom-closed-body = Datamaskinen var i ferd med å gå tom for minne, så den ble lukket slik at alt annet fortsatt svarer.
oom-closed-body-with-size = Datamaskinen var i ferd med å gå tom for minne, så den ble lukket slik at alt annet fortsatt svarer. Den brukte { $size }.

## Updates

updates-available-title = Systemoppdateringer er tilgjengelige
updates-available-body = Åpne Innstillinger for å laste dem ned og installere dem.
updates-ready-title = Oppdateringene er klare til å installeres
updates-ready-body = Start på nytt når det passer deg, så installeres de.
