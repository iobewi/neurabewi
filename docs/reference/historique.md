# Sources et historique

## Sources internes

Ce référentiel consolide les discussions sur le contrôle neuronal sans PID, le développement embryonnaire, l'interaction parentale, le chaînage, la douleur/fatigue, les ressources ESP32 et le cloisonnement parent-enfant, ainsi que le bilan parallèle fourni le 6 décembre 2026 (`Texte collé(20261206-151121).txt`, « Bilan technique — Architecture neuronale embarquée pour actionneur autonome »).

Les décisions ultérieures de cloisonnement et de maturation priment sur les formulations antérieures contradictoires. Le passage au P4 et à l'apprentissage entier local remplace le premier scénario S3 avec optimisation des poids sur PC. L'inventaire de l'AS5600 du bilan parallèle n'autorise pas son usage comme entrée enfant. Les tensions de phase, absentes de cet inventaire, sont réintégrées car nécessaires à l'hypothèse embryonnaire.

## Sources matérielles

- Heroic Technology, *HR8833*, HR8833-S402-V1.2, mars 2020 : PDF fourni pendant les échanges, 19 pages. Pages 4–6 (limites et caractéristiques), 8–10 (commande et protections), 11 (parallélisation), 13 (implantation et découplage), 15 (broches).
- Texas Instruments, *ADS111x*, SBAS444E, §7.3.8 (ALERT/RDY) : <https://www.ti.com/lit/ds/symlink/ads1115.pdf>.
- Image de l'offre moteur fournie pendant les échanges : `image(20261207-223323).webp`. Valeurs commerciales à confirmer sur le moteur livré.
- Décisions de conception prises au cours des échanges NeuraBeWI, consolidées le 8 décembre 2026.

Les fiches techniques exactes de l'INA240A1, de l'ADS1115, de l'AS5600 et de la révision Waveshare devront être archivées localement avant établissement du schéma électrique définitif.

## Historique des révisions

Jusqu'à v0.4 / v0.3, le référentiel était constitué de deux documents versionnés séparément (architecture générale et architecture matérielle). Depuis v0.5, il forme un référentiel unique découpé en chapitres, avec un numéro de version commun.

### Référentiel

- **v0.5** (8 décembre 2026) : fusion des documents général v0.4 et matériel v0.3 en un référentiel unique découpé en chapitres ; suppression des répétitions (tableau de cloisonnement, séparation des contrôleurs, observabilité Q3, sécurité, registre des décisions, sources, statuts) ; renvois par liens. Aucun changement de fond, de périmètre ni résultat expérimental.

### Architecture générale (avant fusion)

- v0.2 : nom NeuraBeWI, Rust, développement local, séparation du matériel ; le référentiel matériel v0.1, contemporain de cette révision, remplaçait les anciennes hypothèses de câblage et de composants.
- v0.3 : corrections ARCH-01 à ARCH-12 issues de la contre-lecture du 8 décembre 2026 (`Texte collé(20261208-090344).txt`) et de notre arbitrage : contrat éducatif, critères de maturation, perceptions non garanties, auto-supervision candidate, simulation facultative, observabilité bloquante par compétence, arithmétique explicite, espace d'action, référence conventionnelle et traçabilité. Aucun résultat expérimental ni choix d'algorithme ajouté.
- v0.4 : correction de l'ordre Q4/Q4a, distinction historique matériel v0.1 / référentiel courant v0.3, prise en compte du signal ALERT/RDY pour l'âge des observations. Aucun changement de périmètre ni résultat expérimental.

### Architecture matérielle (avant fusion)

- v0.1 : architecture physique initiale retenue.
- v0.2 : corrections HW-R01 à HW-R10 issues de la contre-lecture du 8 décembre 2026 et de notre arbitrage. Résolution réelle, synchronisation, référence analogique, disponibilité HAL/GPIO, arrêt physique et énergie régénérée, montage encodeur, latences et séparation parentale. Nomenclature et valeurs retenues inchangées. Aucun essai matériel ni benchmark réalisé.
- v0.3 : ajout d'ALERT/RDY comme repère temporel de fin de conversion, budget GPIO, contrat d'horodatage et critères HW-01/HW-06/HW-12 associés. Broche réelle, tirage et performances à qualifier. Aucun essai réalisé.
