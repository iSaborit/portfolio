+++
title = "Haz lo que no quieres hacer"
date = "2026-07-26"
description = "Atascado esperando la idea perfecta, acabé construyendo un clon deliberadamente inútil de htop — y aprendí más en diez horas que en meses pensando."
tags = ["learning", "systems", "rust"]
source_hash = "3434e0ad03e8"
+++

*Escrito el 26 de julio de 2026 — revisado y reenfocado en octubre de 2026.*

Pasé años esperando a que llegara la idea perfecta. Nunca me consideré una persona creativa y, aun así, tenía la cabeza llena de medias ideas. Ambicioso, además — tanto que sentía que tenía que hacer algo grande. Pero nada encajaba del todo con mis objetivos, así que me quedaba ahí, cuaderno abierto, boli en mano, esperando la inspiración.

La verdad, por vergonzosa que sea, es que no hacía nada. Ni grande ni pequeño. Solo pensar, con la tranquila certeza de que algún día, tal vez, haría algo importante.

## El bloqueo

El patrón era siempre el mismo. Aparecía una idea e inmediatamente aparecían con ella sus defectos: mal entorno, mal alcance, mal momento — o simplemente mi propia falta de confianza vetándola en silencio. Cada idea tenía que superar un juicio antes de que existiera una sola línea de código, y ninguna lo pasaba.

Entonces, el año pasado, choqué contra un muro. Mi ambición pedía más a gritos, pero el miedo a que «no fuera lo bastante grande» me dejaba paralizado. Así que me impuse una regla, deliberadamente tosca: haz algo — lo que sea — ya. Se acabó esperar a la perfección.

## Un proyecto deliberadamente inútil

Soy programador, para bien y para mal, así que hice lo que siempre hago para aprender algo: reinventar la rueda. Elegí el proyecto más inútil que se me ocurrió — una especie de htop, un gestor de tareas en terminal. Nadie lo usaría jamás. Ni siquiera yo.

Ese era precisamente el objetivo. Con cero expectativas, no había ningún listón que alcanzar. Abrí el editor y me puse a escribir código: procesos, bucles de refresco, ordenación, la fontanería poco glamurosa de leer qué está haciendo el sistema operativo y sacarlo por pantalla.

No era óptimo. Ni siquiera era bueno. Pero estaba terminado — y terminarlo sentó de maravilla. Por primera vez en muchísimo tiempo tenía algo que funcionaba, algo que podía enseñar, en lugar de otra página de notas sobre algo que quizá construiría algún día.

Aquel proyecto de usar y tirar acabó convirtiéndose en [custom_top](@/projects/custom-top.md): un monitor de procesos al estilo `top` escrito en C. Sigue siendo un ejercicio de aprendizaje, nunca un producto — pero uno terminado y publicado en GitHub.

## Lo que me enseñaron diez horas de «inutilidad»

Hice un par más de estos proyectos absurdos, y me enseñaron mis límites reales mucho mejor que cientos de horas mirando la página en blanco. Se me quedaron grabadas tres lecciones:

**1. Las restricciones despiertan la creatividad.** No era poco creativo por falta de ideas — lo era porque creía tener posibilidades ilimitadas. Los lienzos en blanco dan pánico. Solo cuando me obligué a construir bajo restricciones arbitrarias y absurdas empezó mi cerebro a encontrar soluciones creativas que de verdad encajaban conmigo y con mi entorno. Orson Welles decía que el enemigo del arte es la ausencia de limitaciones. Mi gestor de tareas en terminal le dio la razón.

**2. Conoce tus herramientas llevándolas al límite.** Exprimir mis herramientas hasta sus límites me mostró dónde estaban esos límites, y esos límites me empujaron más lejos. Programar cerca del sistema operativo en C, peleándome con syscalls y tablas de procesos, me aclaró algo importante: mi sitio está en el extremo de bajo nivel del espectro. Rust y C, código de sistemas, las capas que la mayoría de la gente nunca ve. No llegué ahí razonando — llegué construyendo.

**3. Terminado gana a perfecto, siempre.** Diez horas en un proyecto «inútil» generaron más ideas reales que meses esperando la idea brillante. Cada cosa terminada, por pequeña que fuera, abarataba el coste de probar la siguiente.

## La idea de fondo

No todos los proyectos tienen que ser ambiciosos. Algunos solo necesitan terminarse. Si estás atascado como lo estuve yo — cuaderno abierto, exigencia imposible, producción a cero — elige esa cosa pequeña e inútil y constrúyela este fin de semana. Baja el listón hasta que empezar sea fácil y deja que el hecho de terminar haga el resto.

Puedes ver lo que produjo ese enfoque en [mis proyectos](@/projects/_index.md). Ninguno empezó como una buena idea. Empezaron como algo que hacer en lugar de no hacer nada.
