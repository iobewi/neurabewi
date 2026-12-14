# Pilote Embryon — excitation faible puis repos

Ce pilote évalue un réflexe électrique avant de réintroduire l’interaction parentale. Le client choisit la phase, le sens et le rapport cyclique. Le Lab applique un couple parental nul pendant l’entraînement et l’évaluation.

## Récompense interne

Une excitation est stable quand au moins une phase commandée reste entre 20 et 90 mA, que les deux courants frais restent en dessous de 90 mA en valeur absolue et que leur variation ne dépasse pas 12 mA entre fenêtres. Quatre fenêtres stables consécutives valent une récompense de 4 096 codes Q15.

L’embryon obtient ensuite 8 192 codes en revenant au repos au plus tard à la 24ᵉ fenêtre suivante, repos confirmé sur sa troisième fenêtre. Le repos exige les deux ponts en roue libre et les deux courants inférieurs ou égaux à 6 mA durant trois fenêtres. La roue libre initiale ne donne aucun point. Un pic mesuré au-dessus de 150 mA annule le crédit de retour et donne −8 192 codes. Une inversion avant trois fenêtres de repos sur la phase concernée, ou un retour tardif alors que les courants sont disponibles, vaut −4 096 codes. Si un courant manque à l’échéance, le retard est évalué à la première fenêtre où les deux courants sont disponibles. La pénalité de retard n’est appliquée qu’une fois par séquence. Ces valeurs sont des seuils expérimentaux de récompense dans le simulateur.

La récompense module les poids et les biais par leurs traces locales, avec un gain de 128 codes Q15. L’export contient la graine, la version, les poids et les biais. Chaque évaluation repart avec un état récurrent et des traces vierges, avec les paramètres figés pour toute la durée de l’essai.

## Reproduction

Compiler les deux exécutables :

```bash
cargo build --locked --release -p neurabewi-lab -p neurabewi-embryo
```

Dans un premier terminal, démarrer le Lab d’entraînement :

```bash
target/release/neurabewi-lab --reflex-trial 42 6000 --controller 127.0.0.1:8083 > train-42.csv
```

Après l’annonce du port, démarrer le client dans un deuxième terminal. Donner un nom de checkpoint libre :

```bash
target/release/neurabewi-embryo 42 127.0.0.1:8083 --reflex-train params-42.json 6000
```

Relancer ensuite le Lab d’évaluation deux fois avec les mêmes arguments, une fois pour chaque client. Choisir un fichier CSV distinct à chaque lancement. Le profil de contrôle démarre à 0°. Le profil d’épreuve démarre à +1,2°, un angle absent de l’entraînement :

```bash
target/release/neurabewi-lab --reflex-trial 42 2000 --initial-angle-mdeg 1200 --controller 127.0.0.1:8083 > eval-42.csv
```

Lancer le témoin initial à la première exécution, puis les paramètres appris à la suivante :

```bash
target/release/neurabewi-embryo 42 127.0.0.1:8083 --reflex-evaluate
target/release/neurabewi-embryo 42 127.0.0.1:8083 --reflex-evaluate --load params-42.json
```

Répéter avec les graines 0 et 7. Le client d’entraînement vérifie le nombre de fenêtres prévu à la fermeture de la connexion avant de créer le checkpoint. Un chemin de sortie déjà occupé est refusé avant la connexion. À l’import, le format versionné vérifie la graine et les dimensions.

## Résultats

Chaque entraînement dure 5,7 s simulées. Chaque évaluation dure 1,9 s. Les flèches vont du témoin à paramètres initiaux vers les paramètres appris, les deux à plasticité figée. Les pics répertoriés sont ceux du simulateur, relevés par l’observateur aux extrémités des segments électriques.

| Graine | Angle initial | Fenêtres stables | Séquences complètes | Pic du simulateur (mA) | Inversions |
| --- | ---: | ---: | ---: | ---: | ---: |
| 42 | 0° | 141 → 65 | 0 → 2 | 173,9 → 172,5 | 88 → 86 |
| 42 | +1,2° | 114 → 58 | 1 → 4 | 159,7 → 150,8 | 88 → 86 |
| 0 | 0° | 9 → 9 | 0 → 0 | 372,4 → 193,9 | 92 → 205 |
| 0 | +1,2° | 5 → 14 | 0 → 0 | 372,1 → 199,7 | 90 → 203 |
| 7 | 0° | 86 → 43 | 0 → 1 | 219,3 → 135,9 | 69 → 101 |
| 7 | +1,2° | 81 → 75 | 0 → 1 | 215,6 → 178,9 | 65 → 97 |

La graine 42 complète plus de séquences et inverse légèrement moins souvent. Ses périodes stables prises isolément sont toutefois moins nombreuses et plus courtes. La graine 0 réduit fortement les pics, mais inverse plus souvent et ne complète aucune séquence. La graine 7 acquiert une séquence complète avec le même compromis sur les inversions. Le réglage réduit les pics dans les six comparaisons.

Un essai avec une pénalité d’inversion doublée à −8 192 a été écarté. Au démarrage à +1,2°, la graine 42 y perd ses quatre séquences complètes et passe à 89 inversions, contre 86 avec le réglage retenu. Les inversions restent également élevées pour les graines 0 et 7.

La répétition de la graine 42 reproduit le checkpoint et les traces à l’octet près. Le mode Embryon figé de référence retrouve le SHA‑256 2e95f28d841c3c54372352a28e082312709ec506df6102dcebf29db4aa990da4. Cette comparaison établit un effet qui persiste après remise à zéro sur certains critères. Une réponse à un contact et le contrôle de position restent à qualifier.

## Revue croisée des paramètres

Sur la graine 0 à +1,2°, quatre configurations ont été évaluées à froid avec la même suite de bruit. Les checkpoints hybrides associent les poids initiaux déterminés par la graine ou les poids appris aux biais initiaux nuls ou aux biais appris. La comparaison entre un checkpoint intégralement initial et le démarrage sans checkpoint donne le même CSV.

| Poids | Biais | Fenêtres stables | Séquences complètes | Pic du simulateur (mA) | Inversions |
| --- | --- | ---: | ---: | ---: | ---: |
| Initiaux | Initiaux | 5 | 0 | 372,1 | 90 |
| Appris | Initiaux | 8 | 0 | 191,0 | 208 |
| Initiaux | Appris | 1 | 0 | 376,9 | 101 |
| Appris | Appris | 14 | 0 | 199,7 | 203 |

Les poids appris expliquent l’essentiel de la baisse de pic et de la hausse des inversions dans cet essai. Les biais seuls reproduisent une part plus faible de cette hausse. L’évaluation utilise une seule suite de bruit par graine, identique à celle du début de l’entraînement. Un témoin supplémentaire préparé lors de la revue ramène simplement les poids de sortie initiaux de la graine 0 à 50 %. À +1,2°, ce témoin atteint 177,5 mA, 22 inversions et cinq séquences complètes. Son amplitude PWM moyenne est plus faible que celle du réseau appris. Ces résultats appellent une comparaison à amplitude comparable, avec des suites de bruit distinctes et plusieurs conditions initiales, avant de qualifier le réflexe.

## Évaluation sous bruit indépendant et à gain comparable

L’option `--noise-seed N` du client initialise uniquement le bruit tonique. La graine de l’expérience continue de sélectionner les poids initiaux et le checkpoint. Chaque reset redémarre la suite du bruit à partir de la graine choisie. Sans option, le client reprend exactement la suite historique.

La graine de poids 0 a été réentraînée pendant 6 000 fenêtres à 0°, avec la suite de bruit historique. L’évaluation utilise toujours des paramètres figés et aucun couple parental. Le témoin à gain réduit conserve les poids et biais initiaux, avec seulement les douze poids des neurones de sortie multipliés par un facteur commun et tronqués vers zéro. Le choix du facteur repose uniquement sur deux essais de calibrage de 2 000 fenêtres à 0°, avec les graines de bruit 101 et 103. Parmi les gains de ×0,50 à ×0,70 par pas de ×0,02, ×0,58 est le plus proche de l’amplitude des paramètres appris (5,62 contre 5,55). L’amplitude est la moyenne, par fenêtre, de la somme des valeurs absolues des deux rapports cycliques.

Pour reproduire la comparaison, utiliser le [checkpoint témoin ×0,58](fixtures/embryo-seed0-gain058.json). Lancer le Lab comme dans le protocole précédent avec la graine 0, sur 2 000 fenêtres, à −1,2° puis à +1,2°. Pour chaque angle, relancer le Lab pour chaque combinaison des graines de bruit 201, 203, 205, 207 et 211 et des checkpoints témoin ou appris. Exemple de client pour la première graine de bruit :

~~~bash
target/release/neurabewi-embryo 0 127.0.0.1:8083 --noise-seed 201 --reflex-evaluate --load crates/neurabewi-lab/qualification/fixtures/embryo-seed0-gain058.json
~~~

| Paramètres | PWM moyen, somme A+B (%) | Pic observé par essai (mA) | Inversions par essai | Fenêtres stables par essai | Séquences complètes, total |
| --- | ---: | ---: | ---: | ---: | ---: |
| Initiaux | 14,43 | 355,4 [336,5–368,4] | 94,7 [70–116] | 6,4 [4–9] | 0 |
| Appris | 5,54 | 217,0 [186,5–243,6] | 205,9 [184–240] | 10,1 [5–13] | 0 |
| Témoin ×0,58 | 5,27 | 181,3 [158,7–216,0] | 33,5 [28–40] | 149 [118–199] | 12 |

Le témoin produit moins d’inversions, des pics plus bas et davantage de fenêtres stables dans les dix paires d’essais. Son amplitude moyenne est inférieure de 4,9 % à celle des paramètres appris. Par paire, l’écart d’amplitude varie de −20,9 % à +15,8 %. Le résultat tient aussi dans les quatre paires où le témoin commande davantage de PWM. Les douze séquences complètes du témoin se répartissent sur cinq essais. Cette expérience isole le cas de la graine de poids 0 et ne permet pas de généraliser aux autres réseaux.

La répétition de l’évaluation apprise à +1,2° avec le bruit 201 reproduit la trace et les statistiques à l’identique. Passer au bruit 203 modifie la trace à paramètres identiques. Le checkpoint d’entraînement retrouve l’empreinte historique de la graine 0 (préfixe SHA‑256 `9709eed6`), et le CSV Embryon figé sans graine explicite conserve son empreinte de référence.

## Extension aux graines de poids 42 et 7

Même protocole que pour la graine 0. Entraînement à 0° pendant 6 000 fenêtres, calibrage à 0° avec les bruits 101 et 103, puis évaluation figée de 2 000 fenêtres par essai aux angles −1,2° et +1,2° avec les bruits réservés 201, 203, 205, 207 et 211. Aucun couple parental. Pour ces deux graines, la plage de calibrage est étendue de ×0,50 à ×1,00 par pas de ×0,02. Le plus proche en moyenne au calibrage est [×0,86 pour la graine 42](fixtures/embryo-seed42-gain086.json) (3,24 contre 3,27 % de PWM cumulé) et [×0,64 pour la graine 7](fixtures/embryo-seed7-gain064.json) (3,91 contre 3,99 %). Ces gains sont ensuite gardés pour les dix paires d’évaluation par graine.

| Graine | Paramètres | PWM moyen, somme A+B (%) | Pic observé par essai (mA) | Inversions par essai | Fenêtres stables par essai | Séquences complètes, total |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 42 | Initiaux | 4,21 | 175,0 [147,9–202,6] | 91,8 [78–101] | 111,5 | 4 |
| 42 | Appris | 3,58 | 167,0 [131,8–189,8] | 103,6 [79–129] | 59,7 | 19 |
| 42 | Témoin ×0,86 | 3,41 | 159,7 [130,9–178,8] | 54,7 [48–63] | 168,4 | 8 |
| 7 | Initiaux | 7,51 | 213,2 [189,1–232,2] | 55,0 [40–67] | 62,8 | 8 |
| 7 | Appris | 4,09 | 160,1 [142,0–188,6] | 83,4 [68–95] | 71,1 | 20 |
| 7 | Témoin ×0,64 | 3,73 | 149,1 [133,8–159,9] | 12,3 [8–14] | 373,0 | 71 |

Les deux témoins ont moins d’inversions et davantage de fenêtres stables dans chacune des vingt paires. Le pic est inférieur au témoin dans deux paires pour les paramètres appris de la graine 42 et dans trois paires pour ceux de la graine 7. Le résultat sur les séquences dépend de la graine. Les paramètres appris gagnent cinq paires, en perdent une et font égalité dans quatre paires pour la graine 42. Le témoin gagne les dix paires pour la graine 7. Les témoins commandent en moyenne 4,6 % et 8,7 % moins de PWM que les modèles appris, respectivement.

Les gains voisins qui sont juste au-dessus du PWM appris au calibrage ont aussi été évalués. Pour la graine 42, [×0,88](fixtures/embryo-seed42-gain088.json) donne 3,53 % de PWM moyen, 59,1 inversions par essai et 6 séquences complètes au total. Pour la graine 7, [×0,66](fixtures/embryo-seed7-gain066.json) donne 3,93 %, 14,0 inversions et 65 séquences. Ces témoins inversent encore moins dans les vingt paires, dont dix où leur PWM moyen est au moins aussi élevé que celui des paramètres appris. Les résultats sur les séquences gardent le même sens.

Sur l’ensemble des trois graines, l’augmentation des inversions avec les paramètres appris se reproduit à amplitude voisine. L’effet sur les séquences complètes dépend de la graine. L’expérience mesure l’effet des paramètres obtenus avec la récompense et la règle synaptique actuelles. Elle ne permet pas de départager la contribution de ces deux choix.

L’[essai de deux traces synaptiques et d’une récompense décalée](EMBRYO-CREDIT-COMPARISON.md) prolonge ce protocole avec les mêmes témoins.
