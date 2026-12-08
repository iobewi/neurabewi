# 4.5 Acquisition des courants

Le courant qui circule dans un bobinage renseigne l'enfant sur son état électrique. Une petite résistance de mesure et un amplificateur permettent d'observer ce courant dans les deux sens, y compris pendant sa décroissance.

## Chaîne de mesure INA240

Un shunt de 25 mΩ en série dans chaque bobinage (et non dans le seul retour d'alimentation) permet de mesurer le courant bidirectionnel, y compris pendant la recirculation. Chaque shunt est constitué de deux résistances 50 mΩ en parallèle. Connexions Kelvin recommandées ; vérifier les tolérances, la puissance et le partage thermique de l'empilement.

INA240A1 : alimentation 3,3 V, gain 20 V/V, référence médiane 1,65 V proposée. La référence doit être stable et validée selon le câblage du module.

Vout = 1,65 V + 0,5 V/A × Iphase.

| Courant | Sortie idéale | Tension shunt |
|---:|---:|---:|
| −1,5 A | 0,900 V | −37,5 mV |
| 0 A | 1,650 V | 0 mV |
| +1,5 A | 2,400 V | +37,5 mV |

Puissance totale par shunt à 1,5 A : 56,25 mW, soit 28,125 mW par résistance si partage idéal. La sortie INA240 sera acquise sur les ADC rapides du P4 si leurs canaux accessibles, leur plage et leur cadence le permettent. Attention : les ADC du P4 ne sont pas supposés couvrir idéalement 0–3,3 V ; vérifier atténuation, calibration, saturation et bande passante. Le choix final de l'interface d'acquisition courant reste ouvert si les broches disponibles sont insuffisantes.

## Résolution et référence

Avec 0,5 V/A et un ADC idéal 12 bits sur 3,3 V, le pas théorique est 1,61 mA/LSB ; ce n'est pas la résolution effective. Mesurer bruit RMS et crête à crête, offset, dérive, gain, saturation, bande passante et répétabilité, moteur arrêté puis sous PWM.

La référence médiane issue du rail 3,3 V n'est pas nécessairement ratiométrique avec l'ADC : mesurer Vref sur une voie dédiée ou qualifier une référence stable indépendante. Vérifier le câblage REF de chaque module et son impédance.

## Synchronisation PWM

Qualifier l'échantillonnage à phase PWM connue (déclenchement matériel si disponible, sinon solution temporelle mesurée), la latence et le jitter ; éviter les fronts et mesurer les deux courants avec leur décalage temporel. Comparer fréquences PWM et excitations exploratoires bornées.

À titre d'ordre de grandeur, 3,8 V, L=4,7 mH et PWM 20 kHz à 50 % en recirculation lente idéale donnent environ 10 mA crête à crête ; la signature liée au rotor est inconnue et peut être bien plus faible. Mesurer avant de modifier le matériel. Si nécessaire, comparer suréchantillonnage, gain/shunt alternatif et ADC externe rapide, en vérifiant bande passante, plage et pertes. Aucune modification du shunt retenu n'est imposée.

À 150 mA, la sortie idéale ne s'écarte de la référence que de 75 mV, soit environ 93 codes ADC idéaux sur 3,3 V/12 bits. Ce chiffre ne représente pas l'amplitude de la signature rotorique. HW-05 et Q3 doivent comparer bruit et signature mécanique discriminante à chaque enveloppe de maturation, avant tout changement du gain ou du shunt.
