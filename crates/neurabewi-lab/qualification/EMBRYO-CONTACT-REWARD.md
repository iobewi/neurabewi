# Pilote Embryon — récompense interne et plasticité

Ce pilote vérifie que des conséquences électriques peuvent produire, dans le client, un signal signé qui module à la fois les poids synaptiques et les biais des neurones. Le superviseur intervient uniquement par le couple mécanique du banc. Le client conserve la même interface et ne reçoit ni les instants des impulsions ni l’angle du rotor.

## Signal et plasticité

Le client compare deux mesures fraîches consécutives d’une voie quand le PWM de sa phase est resté identique pendant trois fenêtres. Ce prédicteur suppose que la mesure persiste sous commande stable. Les références exploratoires sont 16 mA pour un courant, 25 mV pour une tension de phase en roue libre et 80 mV sous PWM. Un écart suffisant déclenche une récompense positive de découverte, graduée et bornée à 8 192 codes Q15.

Pendant les huit fenêtres suivantes, le client cherche une nouvelle comparaison fraîche sur la même voie, après une modification de son PWM et sa stabilisation. La récompense de réponse est positive si l’écart a diminué et négative s’il a augmenté. La comparaison conserve la même échelle physique qu’au déclenchement. Ce score décrit la variation qui suit la réponse. Il peut aussi refléter la décroissance spontanée du transitoire ou le relâchement du parent. L’absence de mesures comparables apporte une récompense neutre.

Avant de traiter les nouvelles mesures dans le réseau, le client applique la récompense aux traces des ticks déjà terminés. Le noyau utilise une trace de corrélation pré/post pour chaque synapse et une trace signée d’activité pour chaque biais. La même récompense module les deux. Les gains sont de 64 codes Q15 pour les poids et les biais, et chaque biais est borné à ±1 024 codes de commande interne. La récompense neutre laisse les paramètres en place. Le reset régénère les poids de départ et remet à zéro les biais, les traces et le prédicteur.

## Reproduction

Compiler les deux exécutables :

```bash
cargo build --locked --release -p neurabewi-lab -p neurabewi-embryo
```

Dans un terminal, lancer le banc headless avec l’impulsion nominale de +12 mNm entre 76 et 104,5 ms :

```bash
target/release/neurabewi-lab --embryo-trial 42 --controller 127.0.0.1:8083 > mesure.csv
```

Une fois le port annoncé, lancer le client dans un deuxième terminal :

```bash
target/release/neurabewi-embryo 42 127.0.0.1:8083 --probe-contact 2> recompenses.csv
```

Pour l’essai adaptatif, relancer le banc et remplacer `--probe-contact` par `--learn-contact`. Le premier mode calcule les scores avec poids et biais figés. Le second active la plasticité. Sans option, le client conserve le mode figé de référence. Les générations 1 et 3 correspondent respectivement à l’exploration libre et à l’exploration sous impulsion. Le journal de récompense indique le cycle, les scores de découverte et de réponse ainsi que le nombre de paramètres modifiés et leur écart maximum à l’initialisation. Pour reproduire la seconde paire, utiliser la graine 0 côté banc et côté client.

## Résultats

Les deux répétitions de chaque essai adaptatif reproduisent le CSV et le journal de récompense octet pour octet. En mode `--probe-contact`, le CSV reste identique au témoin à poids figés pour les deux graines. La graine 42 retrouve l’empreinte de référence `2e95f28d841c3c54372352a28e082312709ec506df6102dcebf29db4aa990da4`.

| Graine | Essai avec plasticité | Déclenchements de découverte sur 300 fenêtres | Paramètres modifiés au dernier événement |
| --- | --- | ---: | --- |
| 42 | Sans impulsion | 13 | 80 poids (écart max. 15 codes), 8 biais (15 codes) |
| 42 | Avec impulsion | 11 | 81 poids (13 codes), 8 biais (14 codes) |
| 0 | Sans impulsion | 7 | 80 poids (31 codes), 8 biais (18 codes) |
| 0 | Avec impulsion | 5 | 62 poids (8 codes), 8 biais (8 codes) |

La graine 42 produit un déclenchement supplémentaire 2,85 ms après le début de l’impulsion (fenêtre 83) par rapport à l’exploration sans impulsion. La graine 0 déclenche plus tard sous impulsion que dans son témoin. Les deux graines déclenchent aussi en exploration libre. Le prédicteur rudimentaire confond encore des conséquences des commandes propres du réseau avec des variations induites par le contact. Le pilote démontre la modulation des deux familles de paramètres. Un détecteur de contact généralisable et une amélioration conservée après entraînement restent à mesurer.
