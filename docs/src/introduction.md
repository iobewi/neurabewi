# NeuraBeWI

Un moteur sait-il apprendre à se déplacer ? NeuraBeWI explore cette question en construisant un actionneur capable de découvrir ses propres possibilités de mouvement, de les maîtriser et de rendre compte de ce qu'il perçoit.

Au lieu de lui imposer une loi de commande, le projet place un réseau neuronal au cœur de l'actionneur. Ce réseau observe les courants, les tensions et la température du moteur, agit sur ses bobinages et apprend des conséquences de ses actions.

## Un apprentissage par interaction

L'actionneur — l'**enfant** — est accompagné par un **parent** éducatif qui peut le stimuler physiquement, observer ses mouvements et lui attribuer une récompense. Le parent connaît l'angle réel ; l'enfant ne le reçoit jamais. Une protection déterministe indépendante limite les expériences, même lorsque le réseau ne maîtrise pas encore ses actions.

L'éducation commence par la découverte sensorimotrice, se poursuit par l'exécution de consignes puis par la maîtrise progressive de la puissance. À terme, plusieurs actionneurs pourront être assemblés dans un système robotique.

## Du concept au banc expérimental

Le premier POC cherche à démontrer qu'un moteur pas à pas peut acquérir une maîtrise sensorimotrice exploitable sans référence mécanique externe, avec un apprentissage local guidé par des récompenses et une commande sans PID. Le calcul neuronal repose sur l'arithmétique entière, en Rust `no_std` sur ESP32-P4 (RISC-V), avec un NEMA17 bipolaire.

Il s'agit d'une hypothèse expérimentale : la capacité réelle de perception et d'apprentissage reste à démontrer.

| Champ | Valeur |
|---|---|
| Référentiel | v0.7 — 8 décembre 2026 (voir [historique](06-reference/03-historique.md)) |
| Statut | Document de cadrage préalable à l'implémentation, non qualifié expérimentalement ; valeurs candidates à qualifier (voir [état des décisions](06-reference/01-decisions.md)) |
| Périmètre | Actionneur individuel, apprentissage développemental supervisé, puis intégration mécanique distribuée |
| Diffusion | Développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation |
| Licence | MIT — © 2026 IOBEWI |
