+++
title = "rudist"
date = "2026-09-05"
description = "Un servidor compatible amb Redis amb el qual pots depurar — pensat primer per a l'observabilitat, fet per al desenvolupament local i la CI."
status = "in_progress"
github = "https://github.com/iSaborit/rudist"
featured = true
tags = ["rust", "redis", "networking", "systems"]
source_hash = "b6c001f2f082"
+++

Un servidor compatible amb Redis que destaca per deixar-te veure què passa a dins: `MONITOR`/`INFO`/`SLOWLOG`, un rellotge simulat per a proves deterministes i un bolcat complet de l'estat en JSON. Fet per al cicle de desenvolupament i la CI, no per a producció.
