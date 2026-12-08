# 4.10 Interfaces et budget de ressources

Les capteurs et les étages de puissance doivent pouvoir fonctionner ensemble sur le microcontrôleur. Il faut donc vérifier les broches disponibles, les périphériques et leurs contraintes temporelles avant de finaliser le câblage.

## Interfaces nécessaires

| Interface | Besoin minimal | Affectation |
|---|---|---|
| Commandes moteur | 4 signaux PWM/GPIO | GPIO à déterminer |
| Courants | 2 entrées analogiques rapides | ADC P4 à qualifier |
| Tensions phases | 4 entrées ADS1115 | AIN0 à AIN3 |
| Fin de conversion ADS1115 | 1 GPIO d'entrée avec interruption / capture | ALERT/RDY, GPIO à déterminer |
| Tension bus | 1 entrée analogique | À déterminer |
| NTC | 1 entrée analogique | À déterminer |
| ADS1115 et AS5600 | I²C, partage de bus possible | Broches et adresses à confirmer |
| Arrêt / défaut | Selon accessibilité des modules | À déterminer |
| Supervision | USB ; isolation à décider | Vérifier alimentation et masses |

Aucun numéro de GPIO n'est attribué avant vérification du brochage réellement exposé par la carte. Les acquisitions courant/tension doivent être horodatées ([contraintes temporelles](../03-calcul/04-ressources-temps-reel.md#cadences-candidates)). Fréquences, déclenchements et budgets de latence à définir sur mesures.

## Qualification de la cible

HW-01 doit inclure matrice de brochage de la révision réelle (broches exposées, fonctions alternatives, ADC, réservations Ethernet/SDIO/PSRAM et autres), budget des voies et vérification de leur coexistence. Prévoir une voie supplémentaire si mesure directe de Vref INA240 retenue.

Compiler et tester sur la version épinglée de `esp-hal` les quatre commandes MCPWM ou équivalent, ADC rapides, DMA et déclenchement synchronisé/ETM si disponibles, I²C, interruption/capture GPIO ALERT/RDY et communication parentale. Ne pas présumer du support logiciel. Documenter les alternatives et leurs latences ; aucun schéma définitif avant validation du budget. La compatibilité XespV Rust est traitée dans [découpage logiciel](../03-calcul/05-decoupage-logiciel.md#optimisation-et-dépendances-externes).
