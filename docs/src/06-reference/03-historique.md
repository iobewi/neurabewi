# 6.3 Sources et historique

## Sources internes

Ce référentiel consolide les discussions sur le contrôle neuronal sans PID, le développement embryonnaire, l'interaction parentale, le chaînage, la douleur/fatigue, les ressources ESP32 et le cloisonnement parent-enfant, ainsi que le bilan parallèle fourni le 6 décembre 2026 (`Texte collé(20261206-151121).txt`, « Bilan technique — Architecture neuronale embarquée pour actionneur autonome »).

Les décisions ultérieures de cloisonnement et de maturation priment sur les formulations antérieures contradictoires. Le passage au P4 et à l'apprentissage entier local remplace le premier scénario S3 avec optimisation des poids sur PC. L'inventaire de l'AS5600 du bilan parallèle n'autorise pas son usage comme entrée enfant. Les tensions de phase, absentes de cet inventaire, avaient été réintégrées dans la première hypothèse embryonnaire. Le contrat de perceptions brutes v2 réserve les voies ADS1115 à la caractérisation et à la qualification du moteur.

## Sources matérielles

- Heroic Technology, *HR8833*, HR8833-S402-V1.2, mars 2020 : PDF fourni pendant les échanges, 19 pages. Pages 4–6 (limites et caractéristiques), 8–10 (commande et protections), 11 (parallélisation), 13 (implantation et découplage), 15 (broches).
- Texas Instruments, *ADS111x*, SBAS444E, §7.3.8 (ALERT/RDY) : <https://www.ti.com/lit/ds/symlink/ads1115.pdf>.
- Image de l'offre moteur fournie pendant les échanges : `image(20261207-223323).webp`. Valeurs commerciales à confirmer sur le moteur livré.
- Décisions de conception prises au cours des échanges NeuraBeWI, consolidées le 8 décembre 2026.

Les fiches techniques exactes de l'INA240A1, de l'ADS1115, de l'AS5600 et de la révision Waveshare devront être archivées localement avant établissement du schéma électrique définitif.

## Historique des révisions

Jusqu'à v0.4 / v0.3, le référentiel était constitué de deux documents versionnés séparément (architecture générale et architecture matérielle). Depuis v0.5, il forme un référentiel unique découpé en chapitres, avec un numéro de version commun.

### Référentiel

- **v0.7** (8 décembre 2026) : partie 4 resserrée ; actionneur, étage de puissance et chaîne d'acquisition décrivent la fonction puis chaque composant en sous-chapitre ; acquisition découpée en conditionnement, conversion et capteurs intégrés ; pages composants structurées en présentation puis mise en œuvre justifiée ; introduction et pages de partie résumées. Aucun changement de fond.
- **v0.6** (8 décembre 2026) : numérotation parties/chapitres (1 à 6, 1.1…) dans le sommaire, les titres et les noms de fichiers ; partie « Développement » renommée « Éducation de l'actionneur » ; identifiants de revue ARCH/HW-R retirés des titres et regroupés dans la table de correspondance ci-dessous. Aucun changement de fond.
- **v0.5** (8 décembre 2026) : fusion des documents général v0.4 et matériel v0.3 en un référentiel unique découpé en chapitres ; suppression des répétitions (tableau de cloisonnement, séparation des contrôleurs, observabilité Q3, sécurité, registre des décisions, sources, statuts) ; renvois par liens. Aucun changement de fond, de périmètre ni résultat expérimental.

### Architecture générale (avant fusion)

- v0.2 : nom NeuraBeWI, Rust, développement local, séparation du matériel ; le référentiel matériel v0.1, contemporain de cette révision, remplaçait les anciennes hypothèses de câblage et de composants.
- v0.3 : corrections ARCH-01 à ARCH-12 issues de la contre-lecture du 8 décembre 2026 (`Texte collé(20261208-090344).txt`) et de notre arbitrage : contrat éducatif, critères de maturation, perceptions non garanties, auto-supervision candidate, simulation facultative, observabilité bloquante par compétence, arithmétique explicite, espace d'action, référence conventionnelle et traçabilité. Aucun résultat expérimental ni choix d'algorithme ajouté.
- v0.4 : correction de l'ordre Q4/Q4a, distinction historique matériel v0.1 / référentiel courant v0.3, prise en compte du signal ALERT/RDY pour l'âge des observations. Aucun changement de périmètre ni résultat expérimental.

### Architecture matérielle (avant fusion)

- v0.1 : architecture physique initiale retenue.
- v0.2 : corrections HW-R01 à HW-R10 issues de la contre-lecture du 8 décembre 2026 et de notre arbitrage. Résolution réelle, synchronisation, référence analogique, disponibilité HAL/GPIO, arrêt physique et énergie régénérée, montage encodeur, latences et séparation parentale. Nomenclature et valeurs retenues inchangées. Aucun essai matériel ni benchmark réalisé.
- v0.3 : ajout d'ALERT/RDY comme repère temporel de fin de conversion, budget GPIO, contrat d'horodatage et critères HW-01/HW-06/HW-12 associés. Broche réelle, tirage et performances à qualifier. Aucun essai réalisé.

## Correspondance des corrections de revue

Corrections issues de la contre-lecture du 8 décembre 2026 (architecture générale v0.3, matérielle v0.2), avec le chapitre qui les porte désormais.

| Identifiant | Sujet | Chapitre |
|---|---|---|
| ARCH-01/02 | Contrat numérique, débordements debug/release | [3.1 Arithmétique entière](../03-calcul/01-arithmetique-entiere.md#contrat-numérique) |
| ARCH-03 | Auto-supervision prédictive | [3.3 Apprentissage](../03-calcul/03-apprentissage.md#auto-supervision) |
| ARCH-04 | Statut scientifique de douleur, effort, fatigue | [2.3 Perceptions](../02-education/03-perceptions.md#statut-scientifique) |
| ARCH-05 | Temporalités | [3.2 Moteur neuronal](../03-calcul/02-moteur-neuronal.md#temporalités) |
| ARCH-06 | Critères mesurables S1 | [2.1 Strates](../02-education/01-strates.md#critères-mesurables-s1) |
| ARCH-07 | Contrat éducatif | [1.3 Contrat éducatif](../01-architecture/03-contrat-educatif.md) |
| ARCH-08/09 | Traçabilité expérimentale | [5.5 Traçabilité](../05-qualification/05-tracabilite.md) |
| ARCH-10 | Simulation facultative | [3.3 Apprentissage](../03-calcul/03-apprentissage.md#simulation) |
| ARCH-11 | Espace d'action | [3.2 Moteur neuronal](../03-calcul/02-moteur-neuronal.md#espace-daction) |
| ARCH-12 | Point d'arrêt d'observabilité Q3 | [5.1 Observabilité](../05-qualification/01-observabilite.md#point-darrêt-q3) |
| HW-R01/02 | Résolution effective, référence INA240 | [4.6 Conversion](../04-materiel/06-conversion.md#résolution-effective) |
| HW-R03 | Synchronisation PWM | [4.6 Conversion](../04-materiel/06-conversion.md#synchronisation-pwm) |
| HW-R04/05 | Brochage, support `esp-hal` | [4.2 Calculateur](../04-materiel/02-calculateur.md#qualification-de-la-carte) |
| HW-R06/07 | Arrêt physique, énergie régénérée | [4.10 Sécurité](../04-materiel/10-securite.md#conditions-bloquantes) |
| HW-R08 | Montage de l'encodeur | [4.7 Capteurs intégrés](../04-materiel/07-capteurs-integres.md#montage-sur-le-rotor-enfant) |
| HW-R09 | Utilité et temporalité des tensions | [4.5 Conditionnement](../04-materiel/05-conditionnement.md#utilité-et-temporalité) |
| HW-R10 | Séparation des contrôleurs | [1.2 Cloisonnement](../01-architecture/02-cloisonnement.md#séparation-des-contrôleurs) |

## Correspondance de la revue v0.6

| Observation | Chapitre de traitement |
|---|---|
| R1 | [5.1 Observabilité](../05-qualification/01-observabilite.md) |
| R2 | [2.2 Maturation](../02-education/02-maturation-recompenses.md) |
| R3 | [2.1 Strates](../02-education/01-strates.md) |
| R4 | [2.3 Perceptions](../02-education/03-perceptions.md) |
| R5 | [3.1 Arithmétique](../03-calcul/01-arithmetique-entiere.md) |
| R6 | [3.3 Apprentissage](../03-calcul/03-apprentissage.md) |
| R7/R9 | [3.2 Moteur neuronal](../03-calcul/02-moteur-neuronal.md), [4.6.2 ADS1115](../04-materiel/06-conversion/02-ads1115.md) |
| R8 | [4.5.1 INA240A1](../04-materiel/05-conditionnement/01-ina240a1.md) |
| R10/R11 | [4.10 Sécurité](../04-materiel/10-securite.md) |
| R12 | [3.4 Temps réel](../03-calcul/04-ressources-temps-reel.md) |
| R13–R15 | [5.4 Campagnes](../05-qualification/04-campagnes.md) |

Traitement documentaire uniquement ; la qualification physique, logicielle et scientifique reste à réaliser.
