# 4.1 Vue d'ensemble du banc

Le banc réunit trois fonctions : permettre à l'enfant de produire un mouvement, lui donner accès aux conséquences électriques de ses actions et permettre au parent d'évaluer le résultat mécanique. Les alimentations et les protections rendent ces interactions possibles dans une enveloppe maîtrisée.

L'objectif est de réunir ces fonctions sans imposer de PID ni de modèle de commande moteur à l'enfant. Le banc fixe les interfaces physiques nécessaires à l'expérience, sans figer la topologie neuronale, la plasticité ou les cadences de commande et d'acquisition.

## Architecture fonctionnelle

```mermaid
flowchart TD
  PC[PC de supervision] -->|USB, isolation à déterminer| MCU[ESP32-P4]
  LOG[Rail logique 3,3 V] --> SENS[INA240 / ADS1115 / AS5600 / NTC]
  PSU[Alimentation laboratoire CV/CC] --> VM[Bus moteur VM]
  VM --> DA[HR8833 A : ponts parallèles]
  VM --> DB[HR8833 B : ponts parallèles]
  VM -->|Diviseur RC dédié| MCU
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

## Nomenclature de la configuration POC

| ID | Composant | Qté | Configuration / état |
|---|---|---:|---|
| HW-MCU | Waveshare ESP32-P4-WIFI6-POE-ETH | 1 | Cible RISC-V ; révision et brochage à confirmer |
| HW-MOT | [17HS3401, NEMA17 bipolaire](03-actionneur/01-nema17.md), 42 × 42 × 34 mm | 1 | 4,1 V / 1,5 A par phase, également référencé 17H2A3413 |
| HW-DRV | Heroic Technology HR8833 | 2 | Deux ponts internes en parallèle par circuit, un circuit par bobinage ; ISEN non accessibles sur les modules |
| HW-CSA | INA240A1 | 2 | Amplificateurs de courant bidirectionnels, gain 20 V/V |
| HW-SHUNT | Résistance 50 mΩ | 4 | Deux en parallèle par phase, 25 mΩ équivalents |
| HW-ADC | ADS1115 | 1 | Réservé exclusivement aux tensions des deux phases, entrées différentielles |
| HW-RH | Résistance 47 kΩ | 4 | Bras haut des diviseurs |
| HW-RL | Résistance 10 kΩ | 4 | Bras bas des diviseurs |
| HW-CF | Condensateur 100 nF | 4 | En parallèle sur chaque résistance 10 kΩ |
| HW-VM | [Diviseur RC du bus VM](05-conditionnement/02-diviseurs-rc.md#tension-du-bus-vm) | 1 | 33 kΩ / 10 kΩ (±1 %) et 100 nF, vers l'ADC interne du P4 à 12 dB |
| HW-ENC | AS5600 | 1 | Référence angulaire réservée au parent |
| HW-MAG | Aimant diamétral et support | 1 | Montage coaxial à qualifier |
| HW-NTC | Thermistance 10 kΩ | 1 | Température moteur ; courbe et montage à caractériser |
| HW-PSU | Alimentation de laboratoire CV/CC | 1 | Bus moteur indépendant, réglable, sortie flottante à vérifier |
| HW-LOG | Alimentation logique 3,3 V | 1 | Rail logique indépendant du bus moteur ; carte alimentée via son entrée autorisée |

Éléments complémentaires à dimensionner : découplage local, condensateur réservoir VM, protection contre les surtensions, protections des entrées analogiques, référence INA240, polarisation NTC, arrêt de puissance, câblage et support mécanique. L'isolation USB reste à décider. La nomenclature n'est pas une confirmation du stock ou des achats.
