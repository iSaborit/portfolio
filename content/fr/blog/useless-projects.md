+++
title = "Faites ce que vous ne voulez pas faire"
date = "2026-07-26"
description = "Bloqué à attendre l'idée parfaite, j'ai plutôt codé un clone de htop volontairement inutile — et j'ai plus appris en dix heures qu'en des mois de réflexion."
tags = ["learning", "systems", "rust"]
source_hash = "3434e0ad03e8"
+++

*Écrit le 26 juil. 2026 — repris et reformulé en oct. 2026.*

J'ai passé des années à attendre que l'idée parfaite me frappe. Je ne me suis jamais considéré comme quelqu'un de créatif, et pourtant je débordais d'ébauches d'idées. Ambitieux aussi — tellement ambitieux que j'avais le sentiment de devoir accomplir quelque chose de grand. Mais rien ne s'alignait jamais parfaitement avec mes objectifs, alors je restais assis là, carnet ouvert, stylo en main, à attendre l'inspiration.

Voici la vérité un peu gênante : je n'ai jamais rien fait. Ni grand, ni petit. Juste des réflexions, avec la certitude tranquille qu'un jour, peut-être, je ferais quelque chose de grand.

## Le blocage

Le scénario était toujours le même. Une idée surgissait, et aussitôt ses défauts surgissaient avec elle : mauvais environnement, mauvais périmètre, mauvais moment — ou simplement mon propre manque de confiance qui posait son veto en silence. Chaque idée devait survivre à un procès avant même qu'une seule ligne de code n'existe, et aucune n'y parvenait.

Puis, l'an dernier, j'ai heurté un mur. Mon ambition réclamait toujours plus, mais ma peur du « pas assez grand » me gardait figé. J'ai donc fixé une règle, délibérément brute : faire quelque chose — n'importe quoi — maintenant. Fini d'attendre la perfection.

## Un projet volontairement inutile

Je suis programmeur, pour le meilleur et pour le pire, alors j'ai fait ce que je fais toujours pour apprendre : réinventer la roue. J'ai choisi le projet le plus inutile auquel je puisse penser — une sorte de htop, un gestionnaire de tâches en terminal. Personne ne l'utiliserait jamais. Pas même moi.

C'était justement le but. Avec zéro attente, il n'y avait aucune pression à la hauteur. J'ai ouvert mon éditeur et j'ai simplement écrit du code : processus, boucles de rafraîchissement, tri, toute la plomberie peu glamour qui consiste à lire ce que fait l'OS et à l'afficher à l'écran.

Ce n'était pas optimal. Ce n'était même pas bon. Mais c'était fini — et le terminer m'a fait un bien fou. Pour la première fois depuis des lustres, j'avais quelque chose qui tournait, quelque chose de concret à montrer, plutôt qu'une énième page de notes sur ce que je pourrais construire un jour.

Ce projet jetable a grandi pour devenir [custom_top](@/projects/custom-top.md) : un moniteur de processus façon `top` écrit en C. Toujours un prototype d'apprentissage, jamais un produit — mais un projet achevé, et public sur GitHub.

## Ce que dix heures d'« inutile » m'ont appris

J'ai enchaîné quelques autres projets absurdes de ce genre, et ils m'ont appris mes véritables limites bien mieux que des centaines d'heures passées devant une page blanche. Trois leçons me sont restées :

**1. Les contraintes nourrissent la créativité.** Je n'étais pas dénué de créativité par manque d'idées — je l'étais parce que je croyais disposer de possibilités illimitées. Les pages blanches sont paralysantes. Ce n'est qu'en m'imposant de construire sous des contraintes arbitraires et absurdes que mon cerveau a commencé à trouver des solutions créatives réellement adaptées à moi et à mon environnement. Orson Welles disait que l'ennemi de l'art est l'absence de limites. Mon gestionnaire de tâches en terminal lui a donné raison.

**2. Connaître ses outils en les poussant à bout.** Pousser mon outillage dans ses retranchements m'a montré où se situaient ses limites, et ces limites m'ont poussé plus loin. Écrire au plus près de l'OS en C, me battre avec les appels système et les tables de processus, a clarifié quelque chose d'essentiel : ma place est tout en bas de la pile. Rust et C, le code système, les couches que la plupart des gens ne voient jamais. Je n'y suis pas arrivé par le raisonnement — j'y suis arrivé en construisant.

**3. Fini vaut mieux que parfait, à chaque fois.** Dix heures sur un projet « inutile » ont généré plus d'idées concrètes que des mois à attendre l'idée géniale. Chaque chose terminée, si modeste soit-elle, rendait l'idée suivante plus facile à tenter.

## L'essentiel

Tous les projets n'ont pas besoin d'être ambitieux. Certains ont juste besoin d'être terminés. Si vous êtes bloqué comme je l'étais — carnet ouvert, exigences impossibles, production nulle — choisissez un petit truc inutile et codez-le ce week-end. Baissez les enjeux jusqu'à ce que commencer devienne facile, puis laissez le fait de finir faire son travail.

Vous pouvez voir ce que cette approche a donné pour moi dans [mes projets](@/projects/_index.md). Aucun n'a commencé comme une bonne idée. Ils ont tous commencé comme quelque chose à faire plutôt que rien.
