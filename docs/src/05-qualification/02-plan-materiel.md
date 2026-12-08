# 5.2 Plan de qualification matérielle HW-01 à HW-13

La qualité des observations dépend autant de l'électronique que du réseau qui les exploite. Les essais matériels vérifient donc les composants, les mesures et les protections avant de les réunir dans une boucle sensorimotrice.

Tous les essais ci-dessous sont à réaliser ; aucun résultat PASS n'est revendiqué. Les seuils quantitatifs finaux seront définis lors de la qualification, sans inventer de résultats.

| ID | Essai | Critère de clôture | Détails |
|---|---|---|---|
| HW-01 | Inventaire carte et modules | Brochage, boîtiers, continuités et rails documentés ; matrice GPIO et essais HAL validés | [4.2 Calculateur](../04-materiel/02-calculateur.md) |
| HW-02 | Caractérisation moteur | R et L des deux bobinages mesurées ; référence et limites relevées | [4.3 Actionneur](../04-materiel/03-actionneur.md) |
| HW-03 | Alimentations et masses | Absence de réinjection dangereuse ; séquences marche/arrêt validées | [4.8 Alimentations](../04-materiel/08-alimentations.md) |
| HW-04 | Ponts parallèles | Correspondance des commandes, quatre états et arrêt vérifiés à faible énergie | [4.4 Puissance](../04-materiel/04-puissance.md) |
| HW-05 | Courants | Offset, signe, gain, référence, bruit, résolution effective, dynamique et synchronisation PWM qualifiés | [4.5 Conditionnement](../04-materiel/05-conditionnement.md#courants-de-phase), [4.6 Conversion](../04-materiel/06-conversion.md) |
| HW-06 | Tensions | Rapport, signe, réponse RC, saturation, transitoires, signal ALERT/RDY et cadence mesurés | [4.5 Conditionnement](../04-materiel/05-conditionnement.md#tensions-de-phase), [4.6 Conversion](../04-materiel/06-conversion.md) |
| HW-07 | Bus VM | Mesure calibrée ; comportement CV/CC et surtensions documentés | [4.5 Conditionnement](../04-materiel/05-conditionnement.md) |
| HW-08 | NTC | Polarisation, réponse et seuil de sécurité documentés | [4.5 Conditionnement](../04-materiel/05-conditionnement.md) |
| HW-09 | AS5600 | Montage solidaire de l'enfant, mesure après désaccouplement, sens, répétabilité, filtre, latence et franchissement de tour validés | [4.7 Capteurs intégrés](../04-materiel/07-capteurs-integres.md#angle-réel) |
| HW-10 | Protections | Arrêt physique indépendant, réarmement, courant individuel, thermique, énergie régénérée et perte MCU qualifiés — **bloquant** | [4.10 Sécurité](../04-materiel/10-securite.md) |
| HW-11 | Thermique puissance | Températures modules et moteur stables dans l'enveloppe retenue | [4.4 Puissance](../04-materiel/04-puissance.md) |
| HW-12 | Acquisition intégrée | Horodatage de fin de conversion ALERT/RDY, jitter, âge par phase, latence I²C, débit, bruit et intégrité des données mesurés | [4.5 Conditionnement](../04-materiel/05-conditionnement.md#tensions-de-phase), [3.4 Ressources](../03-calcul/04-ressources-temps-reel.md) |
| HW-13 | Banc complet | Excitations bornées reproductibles, arrêt sûr, supervision conservée | [4.1 Vue d'ensemble](../04-materiel/01-vue-ensemble.md) |

HW-05, HW-06 et HW-12 alimentent le [point d'arrêt d'observabilité Q3](01-observabilite.md).
