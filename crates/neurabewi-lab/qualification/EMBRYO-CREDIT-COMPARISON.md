# Embryon — traces synaptiques et décalage de la récompense

Le protocole conserve la [récompense du réflexe](EMBRYO-GENTLE-REFLEX.md), les poids initiaux, le bruit tonique, les gains d’apprentissage et la règle de mise à jour des biais. La variante modifie uniquement le terme postsynaptique de l’éligibilité synaptique.

| Règle | Terme ajouté à la trace synaptique |
| --- | --- |
| Niveau, règle actuelle | Entrée de la synapse × sortie actuelle du neurone cible |
| Variation | Entrée de la synapse × différence signée entre la sortie actuelle et la précédente du neurone cible |

La différence est saturée sur i16 avant la multiplication Q15. Les deux règles laissent la récompense agir sur les traces déjà enregistrées, avant le tick qui traite la nouvelle mesure. La variante est un test de crédit local aux changements d’activité.

## Protocole

Chaque bras s’entraîne sans intervention parentale pendant 6 000 fenêtres à 0°, avec les graines de poids 0, 7 et 42 et leur bruit d’entraînement historique. Pour chaque règle et graine, on entraîne d’abord avec la récompense calculée normalement par l’enfant. On enregistre les 6 000 valeurs Q15, zéros compris. Deux autres entraînements repartent du même état et rejouent la série, décalée circulairement de 733 ou 1 999 fenêtres. Un décalage conserve les valeurs signées et leur regroupement, mais change leur position par rapport aux événements. Le calcul du score local continue pour les statistiques, tandis que seule la série rejouée module les paramètres de ce bras de contrôle.

Une seconde comparaison donne à la règle « variation » la série produite par la règle « niveau », dans l’ordre d’origine et avec les deux décalages. La série appliquée est alors identique entre règles pour chaque graine et décalage. Dans ce contrôle, l’ordre d’origine correspond à la chronologie de la règle « niveau ». Les actions de la variante peuvent déplacer ses propres événements.

On évalue chaque checkpoint dans un nouveau processus avec les paramètres figés sur cinq suites de bruit distinctes de l’entraînement (201, 203, 205, 207 et 211), aux angles −1,2° et +1,2°, sans couple parental. Chaque évaluation dure 2 000 fenêtres. Les témoins utilisent les paramètres initiaux ou les gains calibrés précédemment (×0,58, ×0,64 et ×0,86 pour les graines 0, 7 et 42). Au total, 240 évaluations portent sur les deux règles et leurs témoins, puis 90 sur le contrôle à série commune.

## Reproduire un bras

Compiler les deux exécutables :

```bash
cargo build --locked --release -p neurabewi-lab -p neurabewi-embryo
```

Relancer le Lab pour chaque entraînement, puis lancer un des clients après l’annonce du port :

```bash
target/release/neurabewi-lab --reflex-trial 0 6000 --controller 127.0.0.1:8083
```

```bash
target/release/neurabewi-embryo 0 127.0.0.1:8083 --reflex-train niveau-0.json 6000 --record-reward recompense-niveau-0.json
target/release/neurabewi-embryo 0 127.0.0.1:8083 --reflex-train variation-0.json 6000 --credit-delta --record-reward recompense-variation-0.json
```

Pour obtenir un contrôle décalé à partir d’un enregistrement, créer une copie par rotation à droite :

```python
import json
from pathlib import Path

values = json.loads(Path("recompense-niveau-0.json").read_text())
for shift in (733, 1999):
    Path(f"recompense-niveau-0-decale-{shift}.json").write_text(
        json.dumps(values[-shift:] + values[:-shift])
    )
```

Dans un nouvel entraînement, remplacer « record-reward » par « replay-reward » et fournir le fichier souhaité. Donner un nouveau nom au checkpoint. Garder « credit-delta » pour la variante. Pour la série commune, fournir à la variante la série de la règle « niveau ». Les trois options d’attribution et d’enregistrement sont réservées au mode d’entraînement.

Pour l’évaluation, lancer le Lab sur 2 000 fenêtres avec l’angle souhaité puis utiliser « --reflex-evaluate --load CHECKPOINT --noise-seed N » comme dans le protocole du [réflexe](EMBRYO-GENTLE-REFLEX.md). La règle de crédit n’intervient plus quand les paramètres sont figés.

## Série propre à chaque règle

Les colonnes donnent les moyennes sur dix essais, sauf les séquences complètes qui sont totalisées. Le PWM est la somme des amplitudes des phases A et B. Le pic est mesuré par le simulateur.

| Graine | Règle | Récompense | PWM A+B (%) | Pic (mA) | Inversions | Fenêtres stables | Séquences |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0 | Fixe ×0,58 | — | 5,27 | 181,3 | 33,5 | 149,0 | 12 |
| 0 | Niveau | En ligne | 5,54 | 217,0 | 205,9 | 10,1 | 0 |
| 0 | Niveau | +733 | 5,95 | 230,9 | 194,7 | 9,2 | 0 |
| 0 | Niveau | +1 999 | 5,76 | 221,3 | 197,8 | 11,5 | 0 |
| 0 | Variation | En ligne | 45,43 | 374,9 | 4,2 | 0,0 | 0 |
| 0 | Variation | +733 | 48,52 | 370,1 | 3,4 | 0,4 | 0 |
| 0 | Variation | +1 999 | 49,70 | 376,2 | 0,0 | 0,0 | 0 |
| 7 | Fixe ×0,64 | — | 3,73 | 149,1 | 12,3 | 373,0 | 71 |
| 7 | Niveau | En ligne | 4,09 | 160,1 | 83,4 | 71,1 | 20 |
| 7 | Niveau | +733 | 4,00 | 159,8 | 86,9 | 68,5 | 10 |
| 7 | Niveau | +1 999 | 3,96 | 157,7 | 88,1 | 66,2 | 14 |
| 7 | Variation | En ligne | 4,86 | 183,4 | 78,1 | 62,9 | 16 |
| 7 | Variation | +733 | 4,43 | 165,2 | 84,0 | 72,3 | 9 |
| 7 | Variation | +1 999 | 4,61 | 172,7 | 81,8 | 71,6 | 13 |
| 42 | Fixe ×0,86 | — | 3,41 | 159,7 | 54,7 | 168,4 | 8 |
| 42 | Niveau | En ligne | 3,58 | 167,0 | 103,6 | 59,7 | 19 |
| 42 | Niveau | +733 | 3,36 | 163,3 | 107,7 | 48,3 | 10 |
| 42 | Niveau | +1 999 | 3,37 | 163,3 | 105,4 | 51,8 | 20 |
| 42 | Variation | En ligne | 3,68 | 169,7 | 101,0 | 64,8 | 27 |
| 42 | Variation | +733 | 3,53 | 166,0 | 105,8 | 60,2 | 13 |
| 42 | Variation | +1 999 | 3,53 | 166,0 | 106,8 | 60,5 | 11 |

## Série de la règle « niveau » appliquée à la variante « variation »

| Graine | Décalage | PWM A+B (%) | Pic (mA) | Inversions | Fenêtres stables | Séquences |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 13,72 | 353,0 | 98,2 | 5,2 | 0 |
| 0 | 733 | 34,76 | 374,3 | 14,1 | 0,5 | 0 |
| 0 | 1 999 | 20,45 | 371,4 | 57,4 | 3,1 | 0 |
| 7 | 0 | 4,88 | 183,1 | 77,8 | 66,1 | 12 |
| 7 | 733 | 4,50 | 169,0 | 86,7 | 69,2 | 7 |
| 7 | 1 999 | 4,52 | 173,1 | 81,4 | 67,4 | 11 |
| 42 | 0 | 3,69 | 168,5 | 98,8 | 63,2 | 28 |
| 42 | 733 | 3,54 | 165,5 | 106,2 | 60,9 | 13 |
| 42 | 1 999 | 3,55 | 166,4 | 104,2 | 65,2 | 14 |

## Interprétation et vérifications

Pour la règle de niveau, l’excès d’inversions demeure avec les deux décalages pour les trois graines. L’alignement précis avec la récompense est donc superflu pour produire cet effet dans cette série d’essais. Le contrôle conserve la distribution des récompenses et leur modulation. Il ne teste pas la plasticité en l’absence de récompense.

Avec la graine 0, la règle de variation peut réduire les inversions en maintenant une excitation presque maximale. L’entraînement en ligne de cette variante reçoit 1 830 pénalités de pic, contre 156 pour la règle de niveau. Avec la série commune dans l’ordre d’origine, les deux règles produisent encore des comportements très différents pour cette graine (5,54 contre 13,72 % de PWM cumulé et 217 contre 353 mA). La règle et le moment de la modulation affectent la trajectoire, mais aucune variante testée ne valide un réflexe propre sur les trois graines. Sur la graine 42, la règle de variation gagne des séquences complètes en suivi en ligne par rapport aux deux décalages de sa propre série, avec 27 contre 13 et 11. Le témoin à gain réduit conserve davantage de fenêtres stables et moins d’inversions.

Pour les six combinaisons de graine et de règle, le rejeu sans décalage de la série propre reproduit le checkpoint, le CSV et les statistiques à l’octet près. Les trois entraînements historiques redonnent les checkpoints précédents. Le CSV Embryon historique retrouve son empreinte de référence. Les séquences trop courtes ou hors bornes sont refusées avant la connexion. Le formatage, Clippy strict, 222 tests Release et le contrôle RISC-V bare-metal passent. Deux essais longs restent ignorés par défaut.
