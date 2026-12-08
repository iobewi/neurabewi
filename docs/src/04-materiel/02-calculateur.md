# 4.2 Calculateur embarqué

Le calculateur relie le réseau neuronal au monde physique. Il acquiert les mesures, conserve l'état du réseau et applique les excitations calculées aux bobinages. Les différentes interfaces doivent pouvoir fonctionner ensemble sans compromettre la temporalité des observations.

Carte retenue : Waveshare ESP32-P4-WIFI6-POE-ETH (ESP32-P4, RISC-V, extensions XespV) ; révision et brochage à confirmer. Le calculateur héberge l'enfant et, sur MCU partagé, la logique parentale sous [cloisonnement strict](../01-architecture/02-cloisonnement.md#séparation-des-contrôleurs). Capacités de calcul et cadences : voir [ressources et temps réel](../03-calcul/04-ressources-temps-reel.md).

## Interfaces et budget

| Interface | Besoin minimal | Affectation |
|---|---|---|
| Commandes moteur | 4 signaux PWM/GPIO | GPIO à déterminer (MCPWM ou équivalent) |
| Courants | 2 entrées analogiques rapides | ADC P4 à qualifier |
| Tensions phases | 4 entrées ADS1115 | AIN0 à AIN3 |
| Fin de conversion ADS1115 | 1 GPIO d'entrée avec interruption / capture | ALERT/RDY, GPIO à déterminer |
| Tension bus | 1 entrée analogique | À déterminer |
| NTC | 1 entrée analogique | À déterminer |
| ADS1115 et AS5600 | I²C, partage de bus possible | Broches et adresses à confirmer |
| Arrêt / défaut | Selon accessibilité des modules | À déterminer |
| Supervision | USB ; isolation à décider | Vérifier alimentation et masses |

Aucun numéro de GPIO n'est attribué avant vérification du brochage réellement exposé par la carte. Les acquisitions sont horodatées ([contraintes temporelles](../03-calcul/04-ressources-temps-reel.md#cadences-candidates)). Fréquences, déclenchements et budgets de latence à définir sur mesures.

## Qualification de la carte

HW-01 doit inclure la matrice de brochage de la révision réelle (broches exposées, fonctions alternatives, ADC, réservations Ethernet/SDIO/PSRAM et autres), le budget des voies et la vérification de leur coexistence. Prévoir une voie supplémentaire si la mesure directe de Vref INA240 est retenue.

Compiler et tester sur la version épinglée de `esp-hal` les quatre commandes MCPWM ou équivalent, ADC rapides, DMA et déclenchement synchronisé/ETM si disponibles, I²C, interruption/capture GPIO ALERT/RDY et communication parentale. Ne pas présumer du support logiciel. Documenter les alternatives et leurs latences ; aucun schéma définitif avant validation du budget. La compatibilité XespV Rust est traitée dans [découpage logiciel](../03-calcul/05-decoupage-logiciel.md#optimisation-et-dépendances-externes).
