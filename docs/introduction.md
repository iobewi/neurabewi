# NeuraBeWI

Actionneur sensorimoteur autonome : un moteur pas à pas piloté par un réseau neuronal embarqué en **arithmétique entière**, qui apprend localement à exécuter une consigne de déplacement et à rapporter ce qu'il perçoit de son exécution.

| Champ | Valeur |
|---|---|
| Référentiel | v0.5 — 8 décembre 2026 (voir [historique](reference/historique.md)) |
| Statut | Document de cadrage préalable à l'implémentation, non qualifié expérimentalement |
| Périmètre | Actionneur individuel, apprentissage développemental supervisé, puis intégration mécanique distribuée |
| Diffusion | Développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation |

## Conventions de lecture

- **Aucun essai électrique, benchmark ou entraînement n'a été réalisé** pour établir ce référentiel. Aucun résultat PASS n'est revendiqué.
- Les valeurs chiffrées, formats, niveaux, cadences, critères, noms de modules et procédures présentés comme **candidats** ne sont pas des décisions irréversibles. Les calculs d'ingénierie sont des modèles idéaux ou typiques, non des mesures.
- Les caractéristiques matérielles et les références scientifiques doivent être confirmées à leur étape de qualification.
- L'état de chaque sujet (retenu, candidat, ouvert, différé) est centralisé dans l'[état des décisions](reference/decisions.md).
- Les identifiants `ARCH-xx` et `HW-Rxx` renvoient aux corrections issues de la contre-lecture du 8 décembre 2026 ; `HW-01` à `HW-13` aux essais du [plan de qualification matérielle](qualification/plan-materiel.md) ; `Q0` à `Q11` aux étapes du [plan de réalisation](qualification/plan-realisation.md).

## Organisation du référentiel

| Partie | Contenu |
|---|---|
| **Architecture** | [Finalité et invariants](architecture/finalite.md), [cloisonnement parent/enfant](architecture/cloisonnement.md), [contrat éducatif](architecture/contrat-educatif.md) |
| **Développement** | [Strates S1–S4](developpement/strates.md), [maturation et récompenses](developpement/maturation-recompenses.md), [perceptions et interface opérationnelle](developpement/perceptions.md) |
| **Calcul neuronal** | [Arithmétique entière](calcul/arithmetique-entiere.md), [moteur neuronal](calcul/moteur-neuronal.md), [apprentissage](calcul/apprentissage.md), [ressources temps réel](calcul/ressources-temps-reel.md), [découpage logiciel](calcul/decoupage-logiciel.md) |
| **Matériel** | [Vue d'ensemble](materiel/vue-ensemble.md), [actionneur](materiel/actionneur.md), [puissance](materiel/puissance-hr8833.md), [alimentations](materiel/alimentations.md), [courants](materiel/courants.md), [tensions](materiel/tensions.md), [autres capteurs](materiel/capteurs.md), [banc parental](materiel/banc-parental.md), [sécurité](materiel/securite.md), [interfaces](materiel/interfaces.md) |
| **Qualification** | [Observabilité (point d'arrêt Q3)](qualification/observabilite.md), [plan matériel HW-01–HW-13](qualification/plan-materiel.md), [plan de réalisation Q0–Q11](qualification/plan-realisation.md), [campagnes et indicateurs](qualification/campagnes.md), [traçabilité](qualification/tracabilite.md) |
| **Référence** | [État des décisions](reference/decisions.md), [bibliographie](reference/bibliographie.md), [sources et historique](reference/historique.md) |

## Licence

MIT — © 2026 Lionel Orcil.
