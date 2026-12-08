# 4.1 Vue d'ensemble du banc

Le banc réunit trois fonctions : permettre à l'enfant de produire un mouvement, lui donner accès aux conséquences électriques de ses actions et permettre au parent d'évaluer le résultat mécanique. Les alimentations et les protections rendent ces interactions possibles dans une enveloppe maîtrisée.

## Objectif

Construire un environnement électromécanique instrumenté permettant à un réseau neuronal embarqué (l'enfant) d'apprendre à commander un moteur, sans PID ni modèle de commande moteur imposé comme stratégie nominale. Un parent indépendant évalue les résultats à partir d'une référence angulaire réelle. La protection du matériel ne relève pas de l'apprentissage.

Cette partie fixe les briques physiques et leurs interfaces. Elle ne fixe ni la topologie neuronale, ni les règles de plasticité, ni les fréquences définitives de commande et d'acquisition. Les chapitres actionneur, étage de puissance, conditionnement, conversion et capteurs intégrés décrivent d'abord la fonction et ses exigences, puis chaque composant retenu ou envisagé en sous-chapitre.

## Nomenclature de la configuration POC

| ID | Composant | Qté | Configuration / état |
|---|---|---:|---|
| HW-MCU | Waveshare ESP32-P4-WIFI6-POE-ETH | 1 | Cible RISC-V ; révision et brochage à confirmer |
| HW-MOT | NEMA17 bipolaire, 42 × 42 × 34 mm | 1 | Nouveau moteur, 4,1 V / 1,5 A par phase ; référence commerciale exacte à relever |
| HW-DRV | Heroic Technology HR8833 | 2 | Deux ponts internes en parallèle par circuit, un circuit par bobinage ; ISEN non accessibles sur les modules |
| HW-CSA | INA240A1 | 2 | Amplificateurs de courant bidirectionnels, gain 20 V/V |
| HW-SHUNT | Résistance 50 mΩ | 4 | Deux en parallèle par phase, 25 mΩ équivalents |
| HW-ADC | ADS1115 | 1 | Réservé exclusivement aux tensions des deux phases, entrées différentielles |
| HW-RH | Résistance 47 kΩ | 4 | Bras haut des diviseurs |
| HW-RL | Résistance 10 kΩ | 4 | Bras bas des diviseurs |
| HW-CF | Condensateur 100 nF | 4 | En parallèle sur chaque résistance 10 kΩ |
| HW-ENC | AS5600 | 1 | Référence angulaire réservée au parent |
| HW-MAG | Aimant diamétral et support | 1 | Montage coaxial à qualifier |
| HW-NTC | Thermistance 10 kΩ | 1 | Température moteur ; courbe et montage à caractériser |
| HW-PSU | Alimentation de laboratoire CV/CC | 1 | Bus moteur indépendant, réglable, sortie flottante à vérifier |
| HW-LOG | Alimentation logique 3,3 V | 1 | Rail logique indépendant du bus moteur ; carte alimentée via son entrée autorisée |

Éléments complémentaires à dimensionner : découplage local, condensateur réservoir VM, protection contre les surtensions, protections des entrées analogiques, référence INA240, polarisation NTC, mesure du bus VM, arrêt de puissance, câblage et support mécanique. L'isolation USB reste à décider. La nomenclature n'est pas une confirmation du stock ou des achats.

## Architecture fonctionnelle

```mermaid
flowchart TD
  PC[PC de supervision] -->|USB, isolation à déterminer| MCU[ESP32-P4]
  LOG[Rail logique 3,3 V] --> SENS[INA240 / ADS1115 / AS5600 / NTC]
  PSU[Alimentation laboratoire CV/CC] -->|VM indépendant| DA[HR8833 A : ponts parallèles]
  PSU --> DB[HR8833 B : ponts parallèles]
  MCU -->|2 commandes| DA
  MCU -->|2 commandes| DB
  DA -->|Shunt 25 mΩ| MA[Bobinage A]
  DB -->|Shunt 25 mΩ| MB[Bobinage B]
  MA -->|Courant signé| IA[INA240 A]
  MB -->|Courant signé| IB[INA240 B]
  DA -->|2 diviseurs RC| ADC[ADS1115]
  DB -->|2 diviseurs RC| ADC
  IA --> MCU
  IB --> MCU
  ADC --> MCU
  ENC[AS5600 : angle réel] -->|Parent uniquement| MCU
  NTC[NTC : température] --> MCU
```

Les deux domaines d'alimentation partagent une référence de masse locale maîtrisée. Le diagramme est fonctionnel et ne constitue pas un schéma électrique de fabrication. La répartition des informations entre enfant, parent et protection est définie dans [cloisonnement](../01-architecture/02-cloisonnement.md#accès-aux-informations).
