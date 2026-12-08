# 3.2 Moteur neuronal

Le moteur neuronal transforme les observations du corps en décisions locales. Il peut combiner des signaux instantanés avec la mémoire des expériences récentes pour déterminer les excitations à appliquer et les perceptions à restituer.

## Le neurone et ses synapses

Chaque entrée est associée à un poids synaptique. Un poids positif ou négatif modifie la contribution de l'entrée au calcul ; sa valeur évolue pendant l'apprentissage. Le neurone additionne ces contributions et applique une fonction d'activation pour produire une sortie. Plusieurs neurones peuvent ensuite échanger leurs résultats.

```mermaid
flowchart LR
  X1[Courant] --> W1[Poids 1]
  X2[Tension] --> W2[Poids 2]
  X3[Autre observation] --> W3[Poids n]
  W1 --> S[Somme]
  W2 --> S
  W3 --> S
  B[Biais] --> S
  S --> F[Activation]
  F --> Y[Sortie]
```

Une sortie peut contribuer à une excitation motrice, à une perception ou à l'état interne du réseau. Les entrées et connexions représentées ici sont illustratives, non une topologie retenue.

## Modèle de calcul

Le neurone élémentaire réalise `y = f(b + Σ x_i w_i)`, où `x_i` désigne une entrée, `w_i` le poids associé, `b` le biais et `f` la fonction d'activation.

### La mémoire du réseau

Une même observation peut avoir une signification différente selon les actions qui l'ont précédée. Un réseau récurrent peut conserver une partie de cette histoire dans son état interne, qu'il réutilise lors du calcul suivant.

```mermaid
flowchart LR
  X[Observation actuelle] --> H[Calcul neuronal]
  P[État précédent] --> H
  H --> N[Nouvel état]
  H --> Y[Sorties]
  N -. Cycle suivant .-> P
```

Une récurrence candidate est `h_t = f(W_x x_t + W_h h_(t-1) + b)`. Une GRU est une option comparative, non une exigence. Le moteur doit pouvoir expérimenter des réseaux compacts, récurrents, clairsemés ou modulaires, sans devenir un framework universel.

### Entrées et sorties

Entrées candidates : courants, tensions, alimentation, température moteur (NTC), historique des actions, temps ou caractéristiques temporelles, consigne lorsqu'elle existe. Sorties : excitations signées des phases, état estimé, perceptions et confiance. La consigne absente de S1 doit être représentable sans ambiguïté. Les mesures parentales ne font jamais partie des entrées enfant.

### Organisation des fonctions

Des groupes fonctionnels à temporalités distinctes pourraient limiter le coût : boucle sensorimotrice rapide, mémoire du mouvement, perceptions lentes de fatigue et de récupération. Une architecture partagée à sorties multiples est également candidate. Ne pas fixer le nombre de neurones avant les benchmarks et les essais d'apprentissage.

## Espace d'action

Pour chaque phase, l'interface physique offre excitation positive, négative, roue libre et freinage/recirculation lente (voir [modes par phase](../04-materiel/04-puissance.md#modes-par-phase)). Le réseau peut à terme exploiter ces quatre états, avec amplitude/durée autorisées ; la représentation des sorties (état discret et rapport cyclique, ou autre encodage) reste à comparer.

La couche d'exécution traduit les actions en commandes électriques synchronisées, sans séquence de commutation conventionnelle cachée. Elle impose les bornes, transitions sûres et arrêt indépendant. Tester d'abord les actions manuellement, puis les ouvrir progressivement. L'enfant ne peut ni modifier directement les registres de puissance hors interface ni contourner les protections.

## Temporalités

Distinguer commutation, réponse électrique, mouvement, récompense et thermique. Les observations portent un horodatage et une validité ; ne pas assimiler une valeur répétée à une nouvelle acquisition. Comparer mémoire rapide/lente, constantes de temps distinctes et plasticité à cadence séparée, sans figer la structure. Mesurer coût et conservation d'information à chaque échelle. Les cadences candidates sont dans [ressources temps réel](04-ressources-temps-reel.md#cadences-candidates).

## Contrat d'exécution et fraîcheur des observations

Spécifier pour chaque action le mode actif, le mode de recirculation pendant le PWM, le rapport cyclique, la durée, la granularité, les transitions autorisées et le comportement en cas de saturation ou d'inhibition. Journaliser l'action effectivement appliquée pour l'enfant (et non seulement sa demande), sans transmettre les mesures électriques au parent. Aucun séquenceur de pas n'est ajouté.

Pour chaque observation, fournir valeur, validité, âge et indicateur de renouvellement ou séquence. La représentation entière de ces métadonnées et le traitement des données périmées doivent être testés ; une mesure réutilisée ne constitue pas une nouvelle acquisition.
