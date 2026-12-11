+++
title = "rudist"
date = "2026-09-05"
description = "Un serveur compatible Redis conçu pour le débogage — axé sur l'observabilité, pensé pour le développement local et la CI."
status = "in_progress"
github = "https://github.com/iSaborit/rudist"
featured = true
tags = ["rust", "redis", "networking", "systems"]
source_hash = "b6c001f2f082"
+++

Un serveur compatible Redis dont le véritable atout est de laisser voir ce qui se passe à l'intérieur : `MONITOR`/`INFO`/`SLOWLOG`, une horloge simulée pour des tests déterministes et un export JSON complet de l'état. Conçu pour la boucle de développement et la CI, pas pour la production.
