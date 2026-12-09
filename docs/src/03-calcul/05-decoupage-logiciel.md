# 3.5 Découpage logiciel

Le calcul d'un neurone, l'évolution de ses synapses et la commande physique d'un pont en H sont des responsabilités différentes. Les séparer permet de tester les calculs sur un ordinateur avant de les associer au moteur, puis de qualifier les interactions sur le microcontrôleur.

Le projet est développé intégralement en Rust. Le cœur neuronal et ses primitives sont compatibles `no_std`, indépendants du HAL et testables sur hôte. L'intégration ESP32-P4 est séparée ; les versions des dépendances Rust, du HAL et les options de compilation seront figées à la qualification.

Les noms ci-dessous désignent des responsabilités logiques, pas nécessairement des crates ou dépôts indépendants. Commencer par les primitives de synapse et de neurone, sans figer prématurément la topologie ni l'algorithme de plasticité.

| Brique | Responsabilité | Dépendances autorisées |
|---|---|---|
| `neural-math` | Primitives entières, référence scalaire, kernels XespV | Matériel de calcul seulement |
| `neural-core` | Topologie, états, inférence, activations | `neural-math` |
| `neural-learning` | Exploration, adaptation, plasticité, persistance | `neural-core`, récompenses |
| `actuator-core` | Acquisition, conditionnement, commande, perceptions | Moteur neuronal et périphériques |
| `actuator-safety` | Limites absolues, arrêt, défauts, enveloppes | Périphériques et politique déterministe ; indépendant du réseau |
| `development-supervisor` | Stimulation parentale, références, consignes, récompense, niveaux | Interface publique enfant et banc uniquement |
| `actuator-network` | Transport des consignes et perceptions | Contrat public uniquement |

Une séparation de la protection en brique dédiée est proposée pour rendre son indépendance vérifiable. Le graphe de dépendances est aussi l'outil du [cloisonnement sur MCU partagé](../01-architecture/02-cloisonnement.md#séparation-des-contrôleurs).

## Premier laboratoire sur hôte

Quatre composants logiques permettent de commencer sans dépendre du matériel : `neuron` (dynamique), `synapse` (transmission et traces), `network` (routage et cycle synchrone), `simulation` (corps physique et observateur). Ils ne sont pas nécessairement quatre crates. Les trois premiers restent en Rust entier no_std ; la simulation hôte peut utiliser des calculs flottants pour le corps physique uniquement.

```mermaid
flowchart TD
  N[Cœur neuronal entier] <--> B[Corps physique simulé]
  N --> O[Observateur indépendant]
  B --> O
```

L'observateur exporte les états, poids, traces, courants et angle sans injecter de connaissance privilégiée dans le réseau. Le même cœur sera utilisé sur le P4. Le laboratoire doit permettre le rejeu déterministe, les comparaisons de graines et les essais avec plasticité désactivée.

![Cœur Rust entier relié au corps simulé, observateur indépendant.](laboratoire-neuronal.svg)

*Le cœur neuronal est partagé entre la simulation et la cible. L'observateur ne transmet aucune mesure privilégiée au réseau.*

## Optimisation et dépendances externes

ESP-NN sert de référence technique et comparative pour les kernels existants. Le cœur de production reste Rust ; une optimisation en assembleur encapsulée dans Rust peut être étudiée après validation du support XespV par la chaîne de compilation. Aucun noyau C lié n'est retenu sans révision explicite de cette décision.

Commencer par Rust scalaire ; qualifier compilation, instructions, accumulateurs, alignement, équivalence et performances avant optimisation. Pas de TensorFlow Lite ni de framework générique imposé. Ne pas développer dès le départ un support Xtensa ou une portabilité universelle.
