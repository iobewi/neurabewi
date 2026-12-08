# Autres observations physiques

## Tension du bus VM

Mesure indépendante prévue pour informer l'enfant des variations de l'alimentation, notamment en mode CC. L'ADS1115 étant entièrement réservé aux deux phases, utiliser une autre entrée analogique ou une interface dédiée. Diviseur, protections, cadence et broche à déterminer.

## Température moteur

NTC 10 kΩ fixée sur le corps moteur, pont de polarisation alimenté en 3,3 V. Valeur de résistance de polarisation proposée : 10 kΩ, à confirmer. Courbe B, tolérance, contact thermique et seuils à qualifier. Une mesure de surface ne donne pas directement la température interne des bobinages.

## Position réelle (référence parentale)

AS5600, I²C, 12 bits sur un tour : 4096 codes, résolution nominale 0,08789°/LSB. Un pas mécanique de 1,8° correspond à 20,48 codes. La résolution n'est pas la précision réelle. Qualifier centrage, entrefer, aimant, latence, bruit et franchissement 0/4095. Le montage de l'aimant est traité dans [banc parental](banc-parental.md#montage-de-lencodeur-hw-r08).
