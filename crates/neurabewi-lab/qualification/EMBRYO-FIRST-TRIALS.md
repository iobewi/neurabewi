# Premiers essais Embryon dans NeuraBeWI Lab

> Ce rapport décrit la campagne historique menée avec le protocole v1 et des entrées en unités physiques. Le [protocole v2 des perceptions brutes](../../neurabewi-link/RAW-PERCEPTIONS.md) requiert une nouvelle campagne pour qualifier les comportements neuronaux.

Le client Embryon exécute un réseau récurrent à poids figés relié au Lab sur le profil nominal. Les premiers essais portent sur la circulation des perceptions jusqu’aux deux ponts H, le mouvement spontané et la réponse à une sollicitation physique. Ils utilisent le modèle et les acquisitions des qualifications précédentes.

## Du capteur aux ponts H

| Couche | Fonction |
| --- | --- |
| Entrée | Six mesures publiées dans `ChildFrame`, chacune accompagnée d’un code de disponibilité |
| Récurrente | Six neurones à fuite, entièrement interconnectés, qui conservent leur état et reçoivent chacun du bruit interne borné |
| Sortie | Deux neurones de lecture sans rétention, un par pont. Ils lisent l’état récurrent du tick précédent, selon le contrat de `Network::tick`. |

Le tick a lieu à la frontière des cycles PWM 0, 19, 38, etc. pour une session démarrée à zéro. Un client connecté sur un banc déjà en pause initialise sa cadence au cycle courant. La période nominale est de 950 µs pour un PWM de 50 µs. Avec un autre profil, elle vaut 19 fois sa période PWM. Le cycle 0 démarre avec des perceptions manquantes. Aux ticks suivants, le réseau lit les publications disponibles après le dernier cycle terminé, puis la sortie est appliquée au cycle qui démarre et maintenue durant 19 cycles. La cadence de 19 cycles parcourt les différentes phases des cadences nominales VM (2 cycles) et NTC (4 cycles). À 20 cycles, le tick retombait systématiquement après leur échéance nominale.

### Codage des perceptions

L’ordre est `I_A, I_B, V_A, V_B, VM, T`, suivi des six codes de disponibilité dans le même ordre. Le code de valeur vaut `(mesure − zéro) × 32768 / échelle` en arithmétique entière élargie, avec troncature vers zéro et saturation sur l’intervalle signé i16. Les échelles règlent l’encodage pour l’essai, indépendamment des seuils physiques.

| Publication | Unité native | Zéro | Échelle |
| --- | --- | ---: | ---: |
| Courants INA240 A et B | µA | 0 | 900 000 |
| Tensions différentielles ADS1115 A et B | µV | 0 | 5 000 000 |
| Tension de bus VM | µV | 4 100 000 | 5 000 000 |
| Température de surface NTC | centième de °C | 2 500 | 2 500 |

Une observation publiée, valide et fraîche d’après le banc porte le code de disponibilité 4096. Le code de valeur et celui de disponibilité valent tous deux zéro pour une mesure manquante, périmée ou invalide, y compris une NTC hors table. Le réseau peut donc distinguer un zéro mesuré d’une absence. Le banc décide de la fraîcheur à partir du temps de fin de conversion et des âges maximaux du profil. L’adaptateur vérifie aussi que la publication est déjà disponible. Il n’extrapole aucune mesure. Les différents motifs d’indisponibilité restent consultables dans les observations du Lab.

Le Lab transmet au client les six valeurs fraîches issues de `ChildFrame`, leur disponibilité et le temps du snapshot. `ParentFrame`, l’angle AS5600, les états physiques et le couple parental restent côté Lab. Pendant que le client possède les ponts, l’API refuse les excitations électriques manuelles. Le superviseur peut appliquer un couple direct ou déplacer l’axe avec la main virtuelle, dans la borne existante de ±50 mNm.

### Sorties, limites et réinitialisation

Pour chaque sortie signée `y`, le rapport cyclique en pourcentage entier vaut `min(25, max(0, |y| − 256) × 100 / 32768)`. Zéro donne la roue libre. Dans les autres cas, le signe choisit le sens et le pont utilise le PWM à décroissance lente, avec freinage pendant la partie inactive. Le couple de sorties passe par la conversion `Phase::excitation` utilisée en mode manuel, puis par `ChildCommand` et le PWM du banc. La borne expérimentale de 25 % s’applique à chaque phase. Les validations de configuration et l’arrêt sur erreur du simulateur restent indépendants du réseau. Le bras gravitaire et le couple de détente font partie du profil nominal. Ce candidat ne met en œuvre ni butée qualifiée ni coupure matérielle sur seuil de courant ou de température. En particulier, 900 mA est l’échelle de l’entrée courant.

`SplitMix64` initialise les poids avec la graine fournie. Un second flux déterministe, initialisé par XOR de cette graine avec une constante, injecte dans chaque neurone récurrent un bruit compris entre −1024 et +1024 codes, en remplaçant le tirage zéro par +1. Le bruit ne va directement à aucune sortie. Le tick appelle le noyau sans modulation et les configurations synaptiques ont des taux d’apprentissage nuls. Une pause conserve l’état. Le reset et l’application d’un profil reconstruisent le banc, les poids, les états internes et le générateur de bruit avec la même graine. Le noyau existant reste en Rust entier, `no_std` et sans `unsafe`. Le client encode les perceptions et calcule les sorties. Le Lab conserve le modèle physique, les capteurs et les actionneurs.

Le protocole TCP local utilise des messages JSON précédés d’une longueur bornée. Le client annonce sa version et sa graine à la connexion. Le Lab attend une réponse identifiée par la génération et le cycle PWM avant d’avancer. Les commandes HTTP du superviseur restent disponibles pendant l’attente. Une réponse de la génération précédente, reçue après un reset, est écartée. Une perte de connexion, une réponse hors protocole ou une absence de réponse pendant cinq secondes rend la main au mode manuel, en pause avec les ponts en roue libre à la reprise.

## Reproduire les essais

Depuis la racine du dépôt, sur hôte Linux x86-64. La campagne de référence a utilisé Rust 1.100.1.

Compiler les deux exécutables :

```bash
cargo build --locked --release -p neurabewi-lab -p neurabewi-embryo
```

Dans un terminal, lancer le banc d’essai, sur un port distinct du Lab interactif :

```bash
target/release/neurabewi-lab --embryo-trial 42 --controller 127.0.0.1:8083 > embryo-42.csv 2> embryo-42-profile.txt
```

Quand le journal indique le port d’écoute, démarrer le client dans un second terminal :

```bash
target/release/neurabewi-embryo 42 127.0.0.1:8083
```

Les deux processus terminent après les quatre essais. Répéter avec les mêmes arguments et un nouveau nom de fichier, puis comparer les deux CSV avec `cmp`. Pour la graine 0, remplacer 42 par 0 dans les deux commandes.

Le profil nominal complet et la graine sont écrits sur stderr, après les messages éventuels de Cargo. Le CSV expérimental contient quatre essais de 300 fenêtres chacun, soit 285 ms virtuelles par essai. Les deux essais parentaux appliquent +12 mNm sur `[76,0 ms, 104,5 ms[`. Les témoins utilisent les deux phases en roue libre. Chaque ligne décrit la commande tenue sur la fenêtre et les courants de fin et pics absolus relevés aux extrémités des segments électriques. Les extrema angulaires sont relevés aux frontières PWM. Ces valeurs d’observation ne rentrent pas dans le réseau. Le masque `fresh_mask` suit l’ordre des six voies, I_A au bit de poids faible. Dans les témoins, les champs neuronaux valent zéro.

Pour observer en direct, suivre le [démarrage du Lab et du client](../README.md#client-embryon-séparé). L’objet `embryo` de `GET /api/state` expose le dernier tick reçu, les entrées encodées, l’état récurrent et les sorties. Les commandes de supervision interactives arrivent toujours au fil des requêtes HTTP. Le journal des commandes appliquées, nécessaire à leur rejeu déterministe, relève de SIM-08D.

## Résultats

Les deux traces de la graine 42 produites avec le client séparé sont identiques octet pour octet. Leur empreinte correspond à celle du CSV de référence du réseau embarqué `2e95f28d841c3c54372352a28e082312709ec506df6102dcebf29db4aa990da4`.

| Graine | Essai | PWM A / B (%) | Pics absolus A / B (mA) | Angle min à max (°) |
| --- | --- | --- | --- | --- |
| 42 | Roue libre | 0 / 0 | 0 / 0 | 0 à 0 |
| 42 | Exploration | −10 à +6 / −9 à +5 | 126,70 / 109,92 | −0,2855 à +0,1615 |
| 42 | Parent, roue libre | 0 / 0 | 0 / 0 | −0,3281 à +0,3976 |
| 42 | Parent, exploration | −10 à +6 / −9 à +5 | 126,70 / 143,67 | −0,2855 à +0,4521 |
| 0 | Roue libre | 0 / 0 | 0 / 0 | 0 à 0 |
| 0 | Exploration | −7 à +15 / −2 à +21 | 241,74 / 285,84 | 0 à +1,9434 |
| 0 | Parent, roue libre | 0 / 0 | 0 / 0 | −0,3281 à +0,3976 |
| 0 | Parent, exploration | −7 à +15 / −2 à +21 | 241,74 / 285,83 | 0 à +2,1477 |

Extrait de la graine 42. Les temps repèrent le début de la fenêtre. Les courants et l’angle sont relevés en fin de fenêtre.

| Essai | Temps (ms) | Couple (mNm) | PWM A / B (%) | Courants A / B (mA) | Angle (°) |
| --- | ---: | ---: | --- | --- | ---: |
| Exploration | 0,95 | 0 | −1 / 0 | −6,39 / 0 | 0 |
| Exploration | 75,05 | 0 | +2 / −5 | +40,34 / −91,33 | −0,2657 |
| Exploration | 76,00 | 0 | 0 / −7 | 0 / −99,03 | −0,2592 |
| Parent, exploration | 76,00 | 12 | 0 / −7 | 0 / −128,20 | −0,2051 |
| Exploration | 82,65 | 0 | −2 / 0 | −19,48 / 0 | +0,0456 |
| Parent, exploration | 82,65 | 12 | −3 / 0 | −7,22 / 0 | +0,2682 |
| Parent, exploration | 104,50 | 0 | −2 / −1 | −15,75 / +21,43 | +0,0917 |

- **Initiative sans parent.** Le témoin reste immobile. Avec la graine 42, la première commande produit un courant sans déplacement mesurable dans la trace. Les sorties produisent ensuite des excursions angulaires. La graine 0 dépasse momentanément 1,8° de déplacement, la valeur géométrique d’un pas nominal. La campagne n’établit ni franchissement durable d’un pas ni maîtrise de la direction.
- **Réponse à la perturbation.** Pour la graine 42, la trajectoire et les commandes des deux essais neuronaux coïncident avant l’impulsion. La première fenêtre perturbée change le courant B alors que le PWM est identique. Par la suite, les sorties signées divergent dès 77,90 ms et le PWM diverge sur cinq fenêtres, dont deux après le relâchement. Le témoin parental bouge avec les deux ponts en roue libre. La différence entre ses angles et ceux de l’essai combiné inclut l’interaction entre charge, état du rotor et excitation. Une soustraction des trajectoires ne fournit pas une décomposition des causes.
- **Disponibilité et repos.** Pour la graine 42 en exploration, les six voies fournissent respectivement 299, 299, 298, 297, 150 et 75 entrées fraîches sur 300 ticks. L’exploration présente 28 fenêtres avec les deux ponts en roue libre et une activité interne non nulle à chaque tick. Les données d’entrée seules ne qualifient ni la précision du banc ni une compétence de calme électrique.
- **Apprentissage.** Les poids sont figés pour toute la campagne. Les traces montrent des variations de commande, du courant et des déplacements. La répétition à graine identique vérifie la reproductibilité, tandis qu’une démonstration d’apprentissage nécessitera une autre expérience.

Pour SIM-08D, ces essais motivent un enregistrement de l’état initial et de la graine, de la fenêtre du couple appliqué, des timestamps et qualités des perceptions utilisées, des sorties et du PWM effectif, ainsi que des références électriques et mécaniques de l’observateur. Les témoins et la distinction entre fenêtres avant, pendant et après l’intervention doivent pouvoir être retrouvés dans les traces.

## Vérifications

```bash
cargo test --locked -p neural-core -p stepper-sim -p neurabewi-lab
cargo test --locked --release -p neural-core -p stepper-sim -p neurabewi-lab
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo check --locked -p neural-core --target riscv32imafc-unknown-none-elf
```

Les suites standard totalisent 150 tests réussis en Debug et 150 en Release, avec deux essais longs exclus par défaut. La compilation du noyau pour la cible RISC-V bare-metal a réussi. Clippy passe avec `-D warnings` sur tous les targets du workspace.

Les tests ciblés couvrent la fraîcheur et la publication, la saturation d’entrée, les 65 536 codes de sortie, le rapport cyclique observé sur les segments PWM, la cadence, le reset à graine constante et l’isolation de l’angle initial et des commandes parentales. Les parcours HTTP manuel et Embryon ont été exercés de la configuration de la commande au reset. La capacité à exécuter ce réseau sur P4 et les limites matérielles restent à mesurer.
