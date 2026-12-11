+++
title = "rudist"
date = "2026-09-05"
description = "Un servidor compatible con Redis sobre el que puedes depurar — observabilidad ante todo, pensado para desarrollo local y CI."
status = "in_progress"
github = "https://github.com/iSaborit/rudist"
featured = true
tags = ["rust", "redis", "networking", "systems"]
source_hash = "b6c001f2f082"
+++

Un servidor compatible con Redis cuya verdadera virtud es poder mirar dentro: `MONITOR`/`INFO`/`SLOWLOG`, un reloj simulado para tests deterministas y un volcado completo de estado en JSON. Diseñado para el ciclo de desarrollo y CI, no para producción.
