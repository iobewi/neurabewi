# Embryon — crédit du bruit interne sur la commande

Cette variante mesure l’effet immédiat du bruit interne sur chaque sortie. Le noyau calcule, depuis le même état antérieur et les mêmes entrées, la sortie du neurone avec et sans le bruit du tick. Seule la trajectoire avec bruit fait avancer l’état. Le calcul de référence ne fait évoluer ni le réseau ni le moteur.

Pour les neurones récurrents, la différence signée des deux sorties sert au calcul de la trace. Pour les deux neurones de sortie, le client utilise la différence de PWM après zone morte, quantification et saturation. Un point de PWM vaut 512 codes de trace. Une perturbation qui laisse le PWM identique apporte zéro crédit à la sortie pour ce tick. Les traces synaptiques associent ce terme à l’entrée de la liaison. Les biais utilisent le même terme pour leur trace locale. La récompense centrée module les traces antérieures avec les mêmes gains.

L’option « --action-noise » conserve les traces historiques de niveau et ajoute un bruit indépendant de ±1 024 codes Q15 aux deux sorties. « --credit-noise » applique le même bruit et utilise le crédit de perturbation. Les deux modes conservent le bruit tonique historique des neurones récurrents. Ces options sont réservées à l’entraînement. Les évaluations se font à paramètres figés, avec le bruit tonique et sans le bruit additionnel des sorties.

## Protocole préliminaire

Entraîner à 0° pendant 6 000 fenêtres sans couple parental. Pour les graines de poids 0, 7 et 42, comparer trois bras. Le premier utilise la trace de niveau avec le bruit aux sorties et la récompense centrée. Le second utilise le crédit par perturbation avec la même récompense calculée en ligne. Le troisième utilise le crédit par perturbation et rejoue exactement la modulation enregistrée dans le premier bras, ce qui égalise la série appliquée entre les deux règles. Dans ce troisième bras, les actions peuvent faire évoluer la trajectoire et décaler les événements mesurés.

Lancer le Lab dans un terminal pour chaque entraînement, sur un port libre :

```bash
cargo build --locked --release -p neurabewi-lab -p neurabewi-embryo
target/release/neurabewi-lab --reflex-trial 0 6000 --controller 127.0.0.1:8096 > train-0.csv
```

Après l’annonce du port, lancer un client par session du Lab. Choisir un CSV distinct pour chaque bras :

```bash
target/release/neurabewi-embryo 0 127.0.0.1:8096 --reflex-train niveau-0.json 6000 --action-noise --center-reward --record-reward modulation-niveau-0.json
target/release/neurabewi-embryo 0 127.0.0.1:8096 --reflex-train perturbation-0.json 6000 --credit-noise --center-reward --record-reward modulation-perturbation-0.json
target/release/neurabewi-embryo 0 127.0.0.1:8096 --reflex-train commun-0.json 6000 --credit-noise --replay-reward modulation-niveau-0.json
```

Évaluer chacun des trois checkpoints et le témoin à gain réduit sur cinq graines de bruit réservées (201, 203, 205, 207 et 211) et deux angles (−1,2° et +1,2°), sur 2 000 fenêtres. Le protocole du [réflexe](EMBRYO-GENTLE-REFLEX.md) donne les commandes du Lab et les checkpoints témoins. Par exemple, une fois le Lab lancé avec « --reflex-trial 0 2000 --initial-angle-mdeg 1200 », le client figé est :

```bash
target/release/neurabewi-embryo 0 127.0.0.1:8096 --reflex-evaluate --load perturbation-0.json --noise-seed 201
```

## Résultats locaux

Moyennes sur dix essais, sauf les séquences qui sont totalisées. Le pic est mesuré par l’observateur du Lab.

| Graine | Bras | PWM A+B (%) | Pic (mA) | Inversions | Fenêtres stables | Séquences |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0 | Fixe ×0,58 | 5,27 | 181,3 | 33,5 | 149,0 | 12 |
| 0 | Niveau avec bruit | 5,98 | 218,3 | 191,9 | 10,6 | 0 |
| 0 | Perturbation | 9,31 | 281,8 | 139,9 | 7,1 | 0 |
| 0 | Perturbation, série commune | 12,93 | 339,8 | 100,5 | 3,6 | 0 |
| 7 | Fixe ×0,64 | 3,73 | 149,1 | 12,3 | 373,0 | 71 |
| 7 | Niveau avec bruit | 8,06 | 207,5 | 45,9 | 72,8 | 1 |
| 7 | Perturbation | 6,40 | 195,7 | 65,4 | 76,1 | 4 |
| 7 | Perturbation, série commune | 7,19 | 205,9 | 56,1 | 62,5 | 10 |
| 42 | Fixe ×0,86 | 3,41 | 159,7 | 54,7 | 168,4 | 8 |
| 42 | Niveau avec bruit | 5,68 | 187,8 | 58,7 | 84,9 | 6 |
| 42 | Perturbation | 4,21 | 175,1 | 90,3 | 109,9 | 2 |
| 42 | Perturbation, série commune | 4,24 | 174,2 | 86,0 | 107,7 | 2 |

Le bruit modifie au moins une des deux commandes PWM pendant 5 546 à 5 656 fenêtres par entraînement en ligne avec la variante. La baisse d’inversions de la graine 0 s’accompagne d’une hausse de PWM et des pics, y compris avec la série commune. Le témoin à gain réduit conserve moins d’inversions, plus de fenêtres stables et plus de séquences complètes dans les trois comparaisons agrégées. Le pilote ne qualifie pas le réflexe. Il teste le remplacement conjoint des traces synaptiques et des traces de biais, sans mesurer séparément leurs contributions.

Le rejeu sans décalage de la modulation de la graine 42 avec la même règle reproduit son checkpoint et son CSV d’entraînement à l’octet près. Le CSV Embryon historique retrouve son empreinte inchangée. Les 120 évaluations se terminent avec des paramètres figés.

## Mandat de revue sur le banc pour Claude

Utilise un worktree séparé sur la tête de la PR #17. Fais tous les essais interactifs dans le Lab habituel sur `http://127.0.0.1:8080` pour que Lionel puisse les suivre dans son onglet. Si le binaire du Lab doit changer, annonce le redémarrage puis relance le service sur le même port avec sa configuration habituelle. Les essais headless de mesure peuvent tourner sur un port contrôleur libre, en parallèle. Travaille en revue seule et laisse la PR en brouillon.

1. Vérifie que le calcul sans bruit part du même état avant le tick et n’applique aucune seconde commande au moteur. Teste le signe du crédit, la zone morte et la saturation PWM. Vérifie que la récompense du tick modifie les traces des ticks précédents.
2. Rejoue les trois bras et le témoin pour les graines 0, 7 et 42. Compare les traces, les poids et biais figés, les fenêtres avec un effet PWM, les pics observés, les inversions et les séquences complètes. Refais le rejeu sans décalage de la graine 42. Pour juger la graine 0, examine le PWM moyen avec les inversions.
3. Sur le Lab `8080`, montre au minimum le témoin et le checkpoint issu de la perturbation, enchaînés dans la même interface. Mets le Lab en pause entre les deux et raccorde successivement les clients en « --reflex-evaluate --load » au port contrôleur déjà configuré sur cette instance. Garde le couple parental nul et repars du même état pour chaque essai. Annonce le checkpoint et la graine avant de lancer chaque essai pour que Lionel puisse suivre les commandes et les courants en direct. Laisse le Lab en pause sur `8080` à la fin, avec les dernières courbes consultables. Utilise les essais headless pour la comparaison quantitative reproductible.
4. Exécute fmt, Clippy strict, les tests Release du workspace et le contrôle RISC-V bare-metal.

Donne deux verdicts, un sur la validité du crédit mesuré et un sur le réflexe obtenu. Pour toute divergence avec ce rapport, fournis la graine, les arguments et le premier cycle différent.
