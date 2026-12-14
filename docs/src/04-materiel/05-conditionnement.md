# 4.5 Conditionnement

Les grandeurs physiques du moteur ne sont pas directement lisibles par le calculateur. Un courant doit être traduit en tension, une tension commutée doit être ramenée dans une plage acceptable, et la température doit devenir un signal électrique. Le conditionnement réalise ces transformations avant la conversion numérique.

Cette étape fixe la sensibilité, la pleine échelle, le filtrage et la protection des entrées ; la cadence, la synchronisation et l'horodatage relèvent de la [conversion](06-conversion.md).

| Mesure | Observée par | Conditionnement retenu | Conversion |
|---|---|---|---|
| Courants de phase | Enfant, protection | [4.5.1 INA240A1 et shunt](05-conditionnement/01-ina240a1.md) | [ADC interne ESP32-P4](06-conversion/01-adc-esp32-p4.md) |
| Tensions de phase | Caractérisation et qualification | [4.5.2 Diviseurs RC](05-conditionnement/02-diviseurs-rc.md) | [ADS1115](06-conversion/02-ads1115.md) |
| Tension du bus VM | Enfant, protection | [Diviseur RC du bus VM](05-conditionnement/02-diviseurs-rc.md#tension-du-bus-vm) | [ADC interne ESP32-P4](06-conversion/01-adc-esp32-p4.md) |
| Température moteur | Enfant, protection | [4.5.3 Pont NTC](05-conditionnement/03-pont-ntc.md) | [ADC interne ESP32-P4](06-conversion/01-adc-esp32-p4.md) |

L'angle réel, réservé au parent, est fourni par un [capteur intégré](07-capteurs-integres.md). La répartition complète des informations est définie dans [cloisonnement](../01-architecture/02-cloisonnement.md#accès-aux-informations).

## Courants de phase

Même lorsque l'excitation électrique change, le courant dans un bobinage inductif ne varie pas instantanément. Son évolution renseigne sur la réponse électrique du corps de l'enfant. Il constitue sa principale source d'information rapide.

Le courant doit être mesuré en série dans chaque bobinage, et non dans le seul retour d'alimentation, pour être signé y compris pendant la recirculation : le capteur subit alors un mode commun qui commute entre 0 et VM à la fréquence PWM.

### Critères de dimensionnement

- *pleine échelle* : couvrir le courant nominal (±1,5 A pour le moteur de référence) avec une marge pour les transitoires ;
- *signal minimal* : rester mesurable aux faibles courants des premiers niveaux de maturation (10 % du courant) et face à une ondulation PWM de l'ordre de 10 mA crête à crête ;
- *dissipation et chute* : pertes et chute de tension faibles devant la résistance de phase ;
- *sortie* : centrée pour les deux sens de courant et compatible avec la plage d'entrée du convertisseur.

## Tensions de phase

La tension appliquée au bobinage explique en partie l'évolution du courant. Elle peut aussi contenir une information liée au mouvement imposé au rotor. La mesure lente et filtrée complète donc les courants rapides, sans présumer de l'information mécanique réellement observable.

Chaque borne de phase commute entre 0 et VM ; la tension de phase, différence des deux bornes, va de −VM à +VM. Pendant les transitoires inductifs, les diodes du pont écrêtent une borne vers −0,7 V ou VM + 0,7 V. On cherche la tension moyenne, pas les fronts PWM. La mesure se prend aux bornes réelles du bobinage si l'on veut exclure la chute du capteur de courant ; emplacement exact à figer sur le schéma de câblage.

### Critères de dimensionnement des tensions

- *plage absolue* : chaque entrée du convertisseur reste dans sa plage physique, y compris pendant les transitoires et au maximum absolu de l'étage de puissance ;
- *pleine échelle différentielle* : la tension de phase divisée ne sature pas en excitation franche ;
- *impédance* : faible devant l'impédance d'entrée du convertisseur, courant prélevé négligeable ;
- *appairage* : un désappairage des deux voies d'une même phase convertit le mode commun (environ VM/2) en erreur différentielle ;
- *filtrage* : compromis entre réjection du PWM, antirepliement à la cadence de conversion et retard.

### Utilité et temporalité

La valeur informative des tensions mesurées au-delà des commandes PWM est une hypothèse. Comparer les signatures avec/sans tension mesurée, notamment lors de mouvements imposés et états haute impédance, sans supposer que la FEM est directement isolée. Documenter les écarts entre phases et avec les courants rapides (essai HW-06).

## Tension du bus VM

Le code du SAR renseigne l’enfant sur le niveau du bus disponible aux ponts, notamment lorsque l’alimentation limite le courant. Le [diviseur RC du bus VM](05-conditionnement/02-diviseurs-rc.md#tension-du-bus-vm) alimente une voie ADC dédiée. Le montage et ses protections restent à qualifier lors de l'essai HW-07.

## Température moteur

Capteur fixé sur le corps moteur ; courbe, tolérance, contact thermique et seuils à qualifier (essai HW-08). Une mesure de surface ne donne pas directement la température interne des bobinages.
