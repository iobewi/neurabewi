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
