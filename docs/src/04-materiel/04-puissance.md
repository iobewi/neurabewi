# 4.4 Étage de puissance

Le calculateur ne peut pas alimenter directement les bobinages. Un étage de puissance traduit ses signaux logiques en excitations électriques. Le pont en H permet d'inverser la tension appliquée à une phase, mais aussi de modifier la manière dont le courant décroît après l'excitation.

L'étage de puissance alimente chaque bobinage par un pont en H commandé directement par le calculateur. Il ne contient aucune séquence de commutation ni régulation de courant qui commanderait le moteur à la place de l'enfant.

## Modes par phase

Une phase inductive conserve son courant au moment où les transistors changent d'état. Le pont ne commande donc pas seulement le sens de l'excitation : il détermine aussi le chemin de recirculation du courant et sa décroissance. Les quatre modes suivants constituent les possibilités physiques offertes à l'enfant.

Chaque phase doit offrir quatre modes, commandés par deux signaux indépendants (quatre commandes physiques pour les deux phases) :

| Mode | Effet |
|---|---|
| Excitation directe | Tension positive sur le bobinage |
| Excitation inverse | Tension négative sur le bobinage |
| Roue libre / haute impédance | Décroissance rapide du courant |
| Freinage | Décroissance lente, recirculation |

L'usage de ces modes par le réseau est décrit dans [espace d'action](../03-calcul/02-moteur-neuronal.md#espace-daction).

## Exigences

- Entrées logiques compatibles avec le niveau du calculateur (3,3 V).
- États sûrs au démarrage et à l'arrêt imposés hors du réseau neuronal.
- Les protections internes du composant (surintensité, thermique) ne protègent pas le moteur : la protection individuelle relève de la [sécurité](10-securite.md).
- Dimensionnement vérifié pour le courant de phase visé et le VM retenu, avec marges documentées ; découplage selon la fiche du composant (voir [alimentations](08-alimentations.md)).

## Implémentations

- [4.4.1 HR8833 en ponts parallèles](04-puissance/01-hr8833.md) — retenue
