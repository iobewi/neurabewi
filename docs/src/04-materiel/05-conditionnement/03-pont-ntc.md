# 4.5.3 Pont NTC

Une thermistance NTC présente une résistance qui diminue lorsque sa température augmente. Associée à une résistance fixe, elle transforme cette variation en tension mesurable. La température de surface obtenue renseigne sur l'évolution thermique du moteur, sans mesurer directement celle du cuivre.

Thermistance NTC 10 kΩ fixée sur le corps moteur, montée en pont avec une résistance de polarisation alimentée en 3,3 V ; la tension de sortie est convertie par l'[ADC interne du P4](../06-conversion/01-adc-esp32-p4.md).

| Élément | Valeur |
|---|---|
| Thermistance | NTC 10 kΩ, courbe B et tolérance à relever |
| Polarisation | 10 kΩ proposée, à confirmer |
| Alimentation | 3,3 V (rail logique) |

À qualifier en HW-08 : courbe, tolérance, contact thermique, réponse et seuils de sécurité.
