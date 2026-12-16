## Notices

messages-system-source = Sistema

## Health

health-gpu-reset-title = El controlador gráfico ha dejado de responder
health-gpu-reset-body =
    { $day ->
        [today] El ordenador se ha reiniciado solo hoy a las { $time }. En Configuración puedes ver cómo evitar que vuelva a pasar.
       *[other] El ordenador se reinició solo el { $date } a las { $time }. En Configuración puedes ver cómo evitar que vuelva a pasar.
    }
health-gpu-reset-details = Detalles

## Memory

memory-low-title = A Luft le queda poca memoria
memory-low-app-body = { $app } está usando { $size }. Fuerza su cierre para que todo lo demás siga respondiendo.
memory-low-container-body = Un contenedor está usando { $size }. Fuerza su cierre para que todo lo demás siga respondiendo.
memory-low-force-quit = Forzar cierre
oom-app-closed-title = Se ha cerrado { $app } para liberar memoria
oom-container-closed-title = Se ha cerrado un contenedor para liberar memoria
oom-closed-body = El ordenador se estaba quedando sin memoria, así que se ha cerrado para que todo lo demás siga respondiendo.
oom-closed-body-with-size = El ordenador se estaba quedando sin memoria, así que se ha cerrado para que todo lo demás siga respondiendo. Estaba usando { $size }.

## Updates

updates-available-title = Hay actualizaciones del sistema disponibles
updates-available-body = Abre Configuración para descargarlas e instalarlas.
updates-ready-title = Las actualizaciones están listas para instalarse
updates-ready-body = Reinicia cuando te venga bien para instalarlas.
