## Notices

messages-system-source = Sistema

## Health

health-gpu-reset-title = O driver de vídeo parou de responder
health-gpu-reset-body =
    { $day ->
        [today] O computador reiniciou sozinho hoje às { $time }. As Configurações mostram o que pode evitar que isso aconteça de novo.
       *[other] O computador reiniciou sozinho em { $date } às { $time }. As Configurações mostram o que pode evitar que isso aconteça de novo.
    }
health-gpu-reset-details = Detalhes

## Memory

memory-low-title = O Luft está ficando sem memória
memory-low-app-body = { $app } está usando { $size }. Force o encerramento para que todo o resto continue respondendo.
memory-low-container-body = Um contêiner está usando { $size }. Force o encerramento para que todo o resto continue respondendo.
memory-low-force-quit = Forçar encerramento
oom-app-closed-title = { $app } foi fechado para liberar memória
oom-container-closed-title = Um contêiner foi fechado para liberar memória
oom-closed-body = O computador estava ficando sem memória, então ele foi fechado para que todo o resto continue respondendo.
oom-closed-body-with-size = O computador estava ficando sem memória, então ele foi fechado para que todo o resto continue respondendo. Ele estava usando { $size }.

## Updates

updates-available-title = Há atualizações do sistema disponíveis
updates-available-body = Abra as Configurações para baixá-las e instalá-las.
updates-ready-title = As atualizações estão prontas para instalar
updates-ready-body = Reinicie quando for conveniente para instalá-las.
