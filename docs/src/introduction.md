# NeuraBeWI

Et si un moteur apprenait lui-même à se déplacer, plutôt que d'exécuter une séquence de commandes programmée à l'avance ?

**NeuraBeWI explore une autre manière de concevoir les actionneurs robotiques : leur apprendre à maîtriser leur propre corps électromécanique.** Un réseau neuronal embarqué découvre progressivement les relations entre ses excitations électriques, ses perceptions et les mouvements qu'il produit.

## Apprendre à bouger

Inspiré du développement sensorimoteur biologique, le projet distingue deux acteurs : l'enfant, qui apprend à commander son moteur, et le parent, qui accompagne ses premières expériences, observe leurs résultats et les récompense.

L'enfant dispose de ses propres perceptions électriques et thermiques. Le parent connaît le déplacement réel, mais ne lui transmet pas directement cette information. Au fil des expériences, l'enfant tente de construire sa propre représentation du mouvement.

```mermaid
flowchart LR
  P["Parent éducatif"] -->|Stimulation physique| B["Moteur"]
  B -->|Perceptions électriques| E["Enfant neuronal"]
  E -->|Excitations| B
  B -->|Mouvement réel| P
  P -->|Récompense| E
```

La liberté de mouvement et la puissance accessible augmentent progressivement, à mesure que l'enfant démontre de nouvelles compétences. Des protections indépendantes encadrent ses expériences.

## De l'actionneur au robot

À terme, l'actionneur doit pouvoir exécuter une consigne, estimer son déplacement et signaler les contraintes qu'il rencontre. Le système supérieur décide de ce que le robot doit accomplir ; l'actionneur apprend comment réaliser sa part du mouvement.

Le premier banc expérimental associe un moteur pas à pas à un ESP32-P4. Le réseau neuronal est développé en Rust, en arithmétique entière, avec un apprentissage réalisé localement sur le microcontrôleur.

NeuraBeWI est encore au début de cette exploration. Les résultats seront publiés à l'issue des expérimentations.

[Découvrir l'architecture de NeuraBeWI](01-architecture/01-finalite.md)

<!-- Métadonnées de maintenance : référentiel v0.7, 2026-12-08. Statut : cadrage préalable à l'implémentation, aucun essai électrique, benchmark ou entraînement qualifié. Les valeurs candidates et modèles théoriques ne sont pas des résultats expérimentaux. Registre : 06-reference/01-decisions.md ; historique : 06-reference/03-historique.md ; HW-01 à HW-13 : 05-qualification/02-plan-materiel.md ; Q0 à Q11 : 05-qualification/03-plan-realisation.md. Navigation : SUMMARY.md. Licence MIT, IOBEWI 2026. -->
