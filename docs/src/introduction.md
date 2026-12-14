# NeuraBeWI

*Et si un moteur apprenait lui-même à se déplacer ?*

Un actionneur conventionnel reçoit des instructions qui déterminent comment alimenter ses bobinages. NeuraBeWI explore une autre approche : lui permettre de découvrir lui-même comment son corps réagit et comment produire le mouvement attendu.

![Le parent observe le mouvement, l'enfant perçoit son corps et le robot fixe les objectifs.](illustrations/architecture.svg)

## Apprendre avant de maîtriser

L’enfant neuronal observe son moteur à partir des codes bruts des voies de courant, du bus d’alimentation et de la thermistance. Il explore ses possibilités d'action, tandis qu'un parent éducatif peut interagir physiquement avec lui. Durant la phase embryonnaire, aucune récompense numérique n'est transmise ; elle n'apparaît qu'à partir de l'enfance. Le parent connaît l'angle réel ; l'enfant ne reçoit jamais cette mesure. Une protection déterministe indépendante limite les expériences.

![Les quatre étapes du développement de l'actionneur.](illustrations/education.svg)

La première campagne se concentre sur la découverte sensorimotrice embryonnaire : une première initiative motrice, même un seul pas, puis sa reproduction. Viennent ensuite les consignes de déplacement, la maîtrise de la puissance et, à terme, l'intégration de plusieurs actionneurs dans un robot.

## Une intelligence embarquée

Le premier prototype repose sur un moteur pas à pas NEMA17, un ESP32-P4 et un réseau neuronal en arithmétique entière développé en Rust `no_std`. L'objectif est de démontrer qu'un actionneur peut acquérir localement ses compétences, sans PID ni référence mécanique externe en exploitation.

Cette capacité reste une hypothèse à vérifier expérimentalement.

[Découvrir l'architecture de NeuraBeWI →](01-architecture/README.md)

| Champ | Valeur |
|---|---|
| Référentiel | v0.7 — 8 décembre 2026 (voir [historique](06-reference/03-historique.md)) |
| Statut | Document de cadrage préalable à l'implémentation, non qualifié expérimentalement ; valeurs candidates à qualifier (voir [état des décisions](06-reference/01-decisions.md)) |
| Périmètre | Actionneur individuel, apprentissage développemental supervisé, puis intégration mécanique distribuée |
| Diffusion | Développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation |
| Licence | MIT — © 2026 IOBEWI |
