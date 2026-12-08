# NeuraBeWI

Actionneur sensorimoteur autonome : un moteur pas à pas piloté par un réseau neuronal embarqué en **arithmétique entière**, qui apprend localement à exécuter une consigne de déplacement et à rapporter ce qu'il perçoit de son exécution.

> **Statut : phase de cadrage.** Aucun essai électrique, benchmark ou entraînement n'a encore été réalisé. Les valeurs, formats et noms de modules des documents sont des candidats à qualifier, pas des résultats.
>
> **Diffusion :** développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation.

## Principe

L'actionneur (« l'enfant ») reçoit une consigne, détermine lui-même les excitations électriques nécessaires, et rapporte ses perceptions (déplacement, vitesse, effort, douleur, fatigue, confiance…) à un superviseur. Il ne choisit pas ses objectifs et ne déduit pas la signification d'un obstacle.

- **Pas de PID** ni de séquence de commutation conventionnelle comme mécanisme principal de commande de l'enfant.
- **Apprentissage local** : la plasticité synaptique est calculée par l'enfant ; le parent ne voit ni les poids, ni les courants, ni les tensions.
- **Parent éducatif** : stimule physiquement l'axe, mesure l'angle réel (AS5600, inaccessible au réseau enfant), calcule la récompense et attribue le niveau de maturation.
- **Protection indépendante** : limites absolues déterministes, hors réseau, hors récompense, hors communication.
- **Maturation par strates** : S1 Embryon → S2 Enfance → S3 Maturité → S4 Intégration (actionneurs chaînés).
- **Calcul entier natif** : INT16 actif, poids maîtres de précision supérieure, aucun flottant imposé à la chaîne embarquée.

## Cible et pile logicielle

| Élément | Choix |
|---|---|
| Langage | Rust, intégralement |
| Mode | `no_std` pour le cœur neuronal, indépendant du HAL et testable sur hôte |
| MCU | ESP32-P4 (RISC-V, extensions XespV) — carte Waveshare ESP32-P4-WIFI6-POE-ETH |
| Cible Rust | `riscv32imafc-unknown-none-elf` |
| Xtensa | Hors périmètre initial |

Découpage logique proposé (responsabilités, pas nécessairement des crates) : `neural-math`, `neural-core`, `neural-learning`, `actuator-core`, `actuator-safety`, `development-supervisor`, `actuator-network`. Voir [découpage logiciel](docs/src/03-calcul/05-decoupage-logiciel.md).

## Banc expérimental

NEMA17 bipolaire (4,1 V / 1,5 A par phase), deux HR8833 à ponts parallèles, shunts 25 mΩ + INA240A1 pour les courants, ADS1115 pour les tensions de phase, NTC 10 kΩ pour la température, AS5600 réservé au parent, alimentation moteur de laboratoire CV/CC indépendante du rail logique 3,3 V. Détails, calculs et plan de qualification HW-01 à HW-13 dans le référentiel matériel.

## Documentation

Le référentiel d'architecture (v0.6) est un livre [mdBook](https://rust-lang.github.io/mdBook/) découpé en chapitres dans `docs/src/` : `mdbook serve docs --open` pour le consulter localement (diagrammes Mermaid rendus, recherche).

| Partie | Contenu |
|---|---|
| [Introduction](docs/src/introduction.md) | Statut, conventions de lecture, organisation |
| Architecture | Finalité et invariants, cloisonnement parent/enfant, contrat éducatif |
| Éducation de l'actionneur | Strates S1–S4, maturation et récompenses, perceptions |
| Calcul neuronal | Arithmétique entière, moteur neuronal, apprentissage, temps réel, découpage logiciel |
| Banc matériel | Banc, actionneur, puissance, alimentations, acquisitions, sécurité, interfaces |
| Qualification | Observabilité Q3, plan HW-01–HW-13, plan Q0–Q11, campagnes, traçabilité |
| Référence | [État des décisions](docs/src/06-reference/01-decisions.md), bibliographie, historique |

Sommaire complet : [docs/src/SUMMARY.md](docs/src/SUMMARY.md). Outils, ajout de pages et publication GitHub Pages (automatique sur `main`) : [docs/src/06-reference/04-construire-la-doc.md](docs/src/06-reference/04-construire-la-doc.md).

## Plan de réalisation

Deux fondations indépendantes pour commencer : (1) qualification de l’observabilité électromécanique et du banc parental, (2) moteur mathématique entier minimal, d’abord Rust scalaire sur hôte (Q4), puis optimisation XespV sur cible (Q4a). Puis première boucle d'inférence et de plasticité locale, sans définir prématurément un grand réseau ni un framework universel. Étapes Q0 à Q11 : [plan de réalisation](docs/src/05-qualification/03-plan-realisation.md).

## Environnement de développement

Un devcontainer est fourni (`.devcontainer/`) : toolchain Rust stable, composants `rust-src`, `rustfmt`, `clippy`, cible `riscv32imafc-unknown-none-elf` et `esptool`.

## Sécurité

La mise en service se fait par excitations manuelles bornées, avant toute exploration autonome. L'exploration neuronale n'est ouverte qu'après qualification de l'enveloppe physique et des protections matérielles. Aucune protection apprise ne remplace la protection indépendante.

## Licence

[MIT](LICENSE) — © 2026 IOBEWI
