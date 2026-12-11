+++
title = "Fes allò que no vols fer"
date = "2026-07-26"
description = "Encallat esperant la idea perfecta, vaig construir un clon d'htop deliberadament inútil — i vaig aprendre més en deu hores que en mesos de donar-hi voltes."
tags = ["learning", "systems", "rust"]
source_hash = "3434e0ad03e8"
+++

*Escrit el 26 de jul. de 2026 — polit i reenfocat a l'oct. de 2026.*

Vaig passar anys esperant que m'arribés la idea perfecta. Mai no m'havia considerat algú creatiu, però anava ple de mitges idees. També era ambiciós — tan ambiciós que sentia que havia de fer alguna cosa gran. Però res no acabava d'encaixar del tot amb els meus objectius, així que m'hi asseia, llibreta oberta, bolígraf en mà, esperant la inspiració.

La veritat incòmoda és aquesta: no feia mai res. Ni gran, ni petit. Només pensar, amb la certesa silenciosa que algun dia, potser, faria alguna cosa gran.

## El bloqueig

El patró era sempre el mateix. Apareixia una idea, i tot seguit apareixien els defectes: entorn equivocat, abast equivocat, moment equivocat — o simplement la meva pròpia autoconfiança vetant-la en silenci. Cada idea havia de superar un judici abans que existís una sola línia de codi, i cap no el passava.

Llavors, l'any passat, vaig topar contra una paret. La meva ambició em demanava més a crits, però la por que «no fos prou gran» em tenia paralitzat. Així que em vaig imposar una regla, deliberadament tosca: fes alguna cosa — el que sigui — ara. Prou d'esperar la perfecció.

## Un projecte deliberadament inútil

Soc programador, per bé o per mal, així que vaig fer el que faig sempre per aprendre alguna cosa: reinventar la roda. Vaig triar el projecte més inútil que se'm va acudir — una mena d'htop, un gestor de tasques per al terminal. No el faria servir ningú. Ni tan sols jo.

Aquest era precisament el propòsit. Amb zero expectatives, no hi havia res a demostrar. Vaig obrir l'editor i simplement vaig escriure codi: processos, bucles de refresc, ordenació, la fontaneria poc glamurosa de llegir què fa el sistema operatiu i pintar-ho a la pantalla.

No era òptim. Ni tan sols era bo. Però estava acabat — i acabar-lo va ser una sensació increïble. Per primera vegada en molt de temps tenia alguna cosa que s'executava, alguna cosa que podia assenyalar, en lloc d'una altra pàgina d'apunts sobre alguna cosa que potser algun dia construiria.

Aquell projecte d'un sol ús va acabar convertint-se en [custom_top](@/projects/custom-top.md): un monitor de processos a l'estil de `top` escrit en C. Encara un experiment d'aprenentatge, mai un producte — però acabat, i públic a GitHub.

## Què em van ensenyar deu hores d'«inutilitat»

Vaig fer un parell més d'aquests projectes absurds, i em van ensenyar els meus límits reals molt millor que centenars d'hores mirant una pàgina en blanc. Em van quedar gravades tres lliçons:

**1. Les restriccions generen creativitat.** No era poc creatiu per falta d'idees — era poc creatiu perquè creia que tenia possibilitats il·limitades. Els llenços en blanc fan por. Va ser només quan em vaig obligar a construir dins de restriccions arbitràries i absurdes que el meu cervell va començar a trobar solucions creatives que realment s'adaptaven a mi i al meu entorn. Orson Welles va dir que l'enemic de l'art és l'absència de limitacions. El meu gestor de tasques de terminal li va donar la raó.

**2. Coneix les teves eines portant-les al límit.** Portar les meves eines fins als seus límits em va ensenyar on eren aquests límits, i aquells límits em van empènyer encara més lluny. Escriure prop del sistema operatiu en C, barallant-me amb crides al sistema i taules de processos, em va aclarir una cosa important: el meu lloc és a l'extrem de baix nivell de l'espectre. Rust i C, codi de sistemes, les capes que la majoria de la gent no veu mai. No hi vaig arribar raonant — hi vaig arribar construint.

**3. Fet guanya a perfecte, sempre.** Deu hores en un projecte «inútil» van generar més idees reals que mesos esperant la idea brillant. Cada cosa acabada, per petita que fos, abaratia el cost d'intentar la següent idea.

## La idea clau

No tots els projectes han de ser ambiciosos. Alguns només necessiten ser acabats. Si estàs encallat com jo — llibreta oberta, estàndards impossibles de complir, producció a zero — tria una petita cosa inútil i construeix-la aquest cap de setmana. Baixa el llistó fins que començar sigui fàcil, i deixa que acabar-ho faci la seva feina.

Pots veure què va produir en el meu cas aquest enfocament als [meus projectes](@/projects/_index.md). Cap d'ells va començar sent una bona idea. Van començar com una cosa per fer en lloc de no fer res.
