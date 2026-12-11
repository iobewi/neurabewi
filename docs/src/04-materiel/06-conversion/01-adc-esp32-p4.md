# 4.6.1 ADC interne ESP32-P4

Le convertisseur interne du microcontrôleur permet de rapprocher la mesure de courant du moment où le pont applique une excitation. Cette proximité temporelle est importante pour distinguer les variations électriques liées au PWM de celles qui peuvent renseigner sur le mouvement.

## Présentation

Convertisseur SAR intégré à l'ESP32-P4 du [calculateur](../02-calculateur.md). Résolution de 12 bits, voies, atténuations, plage d'entrée effective, cadence maximale, modes continu/DMA et déclenchement matériel sont à relever sur la documentation de la révision réelle et à qualifier : ils ne sont pas présumés.

## Mise en œuvre

**Pourquoi l'ADC interne pour les courants.** Les courants sont la mesure rapide de l'enfant : ils exigent une cadence élevée et un échantillonnage à phase PWM connue, que seul un convertisseur interne déclenché par le périphérique PWM (ou un ADC externe rapide) peut offrir. Le bus VM et la température, lents, utilisent les voies restantes.

**Plage et résolution.** Sur 0–3,3 V idéaux, le pas est de 0,806 mV, soit 1,61 mA avec la [sensibilité de 0,5 V/A de l'INA240A1](../05-conditionnement/01-ina240a1.md). L'ADC du P4 n'est pas supposé couvrir idéalement 0–3,3 V : vérifier atténuation, calibration, saturation et bande passante, puis recalculer la pleine échelle des courants.

**Synchronisation.** Qualifier le déclenchement des conversions par le PWM (MCPWM, ETM si disponibles dans la version épinglée d'`esp-hal`), le DMA et le décalage entre les deux voies de courant.

**Configuration.**

| Voie | Mesure | Exigence |
|---|---|---|
| 2 voies rapides | Courants de phase A et B | Synchronisées au PWM |
| 1 voie | [Tension du bus VM](../05-conditionnement/02-diviseurs-rc.md#tension-du-bus-vm) | Lente, atténuation 12 dB (ATTEN3) |
| 1 voie | Température (pont NTC) | Lente |
| 1 voie optionnelle | Vref INA240 | Si mesure directe retenue |

Broches et canaux à affecter après la matrice de brochage de HW-01 (voir [calculateur](../02-calculateur.md#qualification-de-la-carte)). Le choix final de l'interface d'acquisition des courants reste ouvert si les voies disponibles sont insuffisantes.
