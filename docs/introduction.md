# NeuraBeWI

Actionneur sensorimoteur autonome : un moteur pas à pas piloté par un réseau neuronal embarqué en **arithmétique entière**, qui apprend localement à exécuter une consigne de déplacement et à rapporter ce qu'il perçoit de son exécution.

| Champ | Valeur |
|---|---|
| Référentiel | v0.6 — 8 décembre 2026 (voir [historique](06-reference/03-historique.md)) |
| Statut | Document de cadrage préalable à l'implémentation, non qualifié expérimentalement |
| Périmètre | Actionneur individuel, apprentissage développemental supervisé, puis intégration mécanique distribuée |
| Diffusion | Développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation |

## Conventions de lecture

- **Aucun essai électrique, benchmark ou entraînement n'a été réalisé** pour établir ce référentiel. Aucun résultat PASS n'est revendiqué.
- Les valeurs chiffrées, formats, niveaux, cadences, critères, noms de modules et procédures présentés comme **candidats** ne sont pas des décisions irréversibles. Les calculs d'ingénierie sont des modèles idéaux ou typiques, non des mesures.
- Les caractéristiques matérielles et les références scientifiques doivent être confirmées à leur étape de qualification.
- L'état de chaque sujet (retenu, candidat, ouvert, différé) est centralisé dans l'[état des décisions](06-reference/01-decisions.md).
- `HW-01` à `HW-13` désignent les essais du [plan de qualification matérielle](05-qualification/02-plan-materiel.md) ; `Q0` à `Q11` les étapes du [plan de réalisation](05-qualification/03-plan-realisation.md).

## Organisation du référentiel

Le référentiel est numéroté en parties (1, 2…) et chapitres (1.1, 1.2…). La même numérotation est utilisée dans le sommaire, les titres et les noms de fichiers.

| Partie | Chapitres |
|---|---|
| [1. Architecture](01-architecture/) | 1.1 Finalité et invariants · 1.2 Cloisonnement parent / enfant · 1.3 Contrat éducatif |
| [2. Éducation de l'actionneur](02-education/) | 2.1 Strates S1 à S4 · 2.2 Maturation et récompenses · 2.3 Perceptions et interface opérationnelle |
| [3. Calcul neuronal](03-calcul/) | 3.1 Arithmétique entière · 3.2 Moteur neuronal · 3.3 Apprentissage · 3.4 Ressources et temps réel · 3.5 Découpage logiciel |
| [4. Banc matériel](04-materiel/) | 4.1 Vue d'ensemble · 4.2 Actionneur · 4.3 Puissance · 4.4 Alimentations · 4.5 Courants · 4.6 Tensions · 4.7 Autres capteurs · 4.8 Banc parental · 4.9 Sécurité · 4.10 Interfaces |
| [5. Qualification](05-qualification/) | 5.1 Observabilité · 5.2 Plan matériel · 5.3 Plan de réalisation · 5.4 Campagnes · 5.5 Traçabilité |
| [6. Référence](06-reference/) | 6.1 État des décisions · 6.2 Bibliographie · 6.3 Sources et historique · 6.4 Construire la documentation |

## Licence

MIT — © 2026 IOBEWI
