# 5.2 Plan de qualification matérielle HW-01 à HW-13

Le banc est qualifié progressivement, depuis l'identification des composants jusqu'à leur fonctionnement conjoint. Chaque essai vérifie une propriété physique ou une protection avant d'ouvrir les expériences suivantes.

## Essais et critères de clôture

Tous les essais ci-dessous sont à réaliser ; aucun résultat PASS n'est revendiqué. Les seuils quantitatifs finaux seront définis lors de la qualification, sans inventer de résultats.

| ID | Essai | Critère de clôture | Détails |
|---|---|---|---|
| HW-01 | Inventaire carte et modules | Brochage, boîtiers, continuités et rails documentés ; matrice GPIO et essais HAL validés | [Interfaces](../04-materiel/10-interfaces.md) |
| HW-02 | Caractérisation moteur | R et L des deux bobinages mesurées ; référence et limites relevées | [Actionneur](../04-materiel/02-actionneur.md) |
| HW-03 | Alimentations et masses | Absence de réinjection dangereuse ; séquences marche/arrêt validées | [Alimentations](../04-materiel/04-alimentations.md) |
| HW-04 | Ponts parallèles | Correspondance des commandes, quatre états et arrêt vérifiés à faible énergie | [Puissance](../04-materiel/03-puissance-hr8833.md) |
| HW-05 | Courants | Offset, signe, gain, référence, bruit, résolution effective, dynamique et synchronisation PWM qualifiés | [Courants](../04-materiel/05-courants.md) |
| HW-06 | Tensions | Rapport, signe, réponse RC, saturation, transitoires, signal ALERT/RDY et cadence mesurés | [Tensions](../04-materiel/06-tensions.md) |
| HW-07 | Bus VM | Mesure calibrée ; comportement CV/CC et surtensions documentés | [Capteurs](../04-materiel/07-capteurs.md) |
| HW-08 | NTC | Polarisation, réponse et seuil de sécurité documentés | [Capteurs](../04-materiel/07-capteurs.md) |
| HW-09 | AS5600 | Montage solidaire de l'enfant, mesure après désaccouplement, sens, répétabilité, filtre, latence et franchissement de tour validés | [Banc parental](../04-materiel/08-banc-parental.md) |
| HW-10 | Protections | Arrêt physique indépendant, réarmement, courant individuel, thermique, énergie régénérée et perte MCU qualifiés — **bloquant** | [Sécurité](../04-materiel/09-securite.md) |
| HW-11 | Thermique puissance | Températures modules et moteur stables dans l'enveloppe retenue | [Puissance](../04-materiel/03-puissance-hr8833.md) |
| HW-12 | Acquisition intégrée | Horodatage de fin de conversion ALERT/RDY, jitter, âge par phase, latence I²C, débit, bruit et intégrité des données mesurés | [Tensions](../04-materiel/06-tensions.md), [ressources](../03-calcul/04-ressources-temps-reel.md) |
| HW-13 | Banc complet | Excitations bornées reproductibles, arrêt sûr, supervision conservée | [Vue d'ensemble](../04-materiel/01-vue-ensemble.md) |

HW-05, HW-06 et HW-12 alimentent le [point d'arrêt d'observabilité Q3](01-observabilite.md).
