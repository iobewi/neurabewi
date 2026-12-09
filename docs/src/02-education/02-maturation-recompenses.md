# 2.2 Maturation et récompenses

Une expérience permet à l'enfant d'explorer ; la récompense lui donne une indication sur sa réussite. Lorsque les compétences deviennent suffisamment fiables, le parent peut ouvrir de nouvelles possibilités d'action. Récompense et maturation jouent donc deux rôles distincts.

## Principe de récompense

Pendant la [phase embryonnaire](01-strates.md#embryon), la reconnaissance parentale passe exclusivement par une interaction physique. Sa valorisation par le réseau est une hypothèse à vérifier. La récompense numérique et la consigne apparaissent à partir de l'enfance.

### Respect de la consigne et qualité de réalisation

**À partir de l'enfance : 80 % de la récompense est réservée au respect de la consigne individuelle ; 20 % reste disponible pour la qualité de réalisation et la contribution globale.** Ce ratio ne s'applique pas à l'embryon.

```text
R = 0,8 × R_local + 0,2 × R_global
```

### Représentation numérique

Les composantes sont normalisables en entier. Exemple candidat : chacune dans [0, 10000], puis `R = (80 * R_local + 20 * R_global) / 100`, avec intermédiaire suffisamment large et règle d'arrondi définie. Les bornes, la cadence et l'association temporelle à une expérience restent à fixer.

| Phase | Composante principale | Composante complémentaire |
|---|---|---|
| Enfance | Respect de la consigne | Qualité de trajectoire et perception rapportée |
| Adolescence | Respect de la consigne | Stabilité, rapidité, sobriété, robustesse |
| Adulte (intégration) | Respect de la consigne individuelle | Contribution au résultat collectif |

La justesse des perceptions rapportées doit être évaluée. La répartition détaillée des 20 % n'est pas arrêtée. Un bonus qualitatif peut être conditionné à un résultat minimal pour éviter qu'un agent immobile soit récompensé pour sa seule sobriété.

### Ce que le parent peut évaluer

Le parent ne voit pas le courant, la tension ni la consommation interne. Il ne peut donc pas récompenser directement une énergie mesurée sans disposer d'une mesure externe indépendante explicitement autorisée. Le rapport d'effort de l'enfant ne constitue pas à lui seul une vérité terrain. Le couple parental ou une instrumentation mécanique externe peuvent contribuer à la qualification. Les critères non observables restent à définir plutôt qu'à supposer disponibles.

Les protections absolues ne font pas partie d'un compromis de récompense : aucun gain ne doit autoriser une violation de sécurité.

## Niveaux candidats

La liberté de mouvement et la puissance disponible ne progressent pas nécessairement au même rythme. L'enfant peut d'abord étendre son espace d'exploration à courant limité, puis accéder à des excitations plus énergétiques lorsque sa maîtrise géométrique est démontrée.

| Niveau | Phase | Géométrie accessible | Courant accessible |
|---:|---|---:|---:|
| 0 | Embryon | 1 % | 10 % |
| 1 | Embryon | 2 % | 10 % |
| 2 | Embryon | 5 % | 10 % |
| 3 | Enfance | 10 % | 10 % |
| 4 | Enfance | 25 % | 10 % |
| 5 | Enfance | 50 % | 10 % |
| 6 | Enfance | 100 % | 10 % |
| 7 | Adolescence | 100 % | 25 % |
| 8 | Adolescence | 100 % | 50 % |
| 9 | Adolescence | 100 % | 75 % |
| 10 | Adolescence | 100 % | 100 % |
| 11+ | Adulte (intégration) | Selon assemblage | Selon assemblage |

### Traduire un niveau en limites physiques

Ces chiffres sont uniquement illustratifs. 100 % désigne l'enveloppe qualifiée du système, pas les limites destructives du composant. Le courant minimal doit permettre un mouvement observable et vaincre les frottements. Les 10 % (150 mA si la référence qualifiée vaut 1,5 A) ne sont pas un préalable imposé. Déterminer le minimum viable sous charge et après désaccouplement ; si nécessaire augmenter le courant dans l'enveloppe protégée sans promouvoir la géométrie. Les deux autorisations sont indépendantes ; conserver les objectifs propres aux phases de développement individuel. Les limites géométriques doivent être définies en termes d'amplitude réelle sur le banc, notamment si l'axe peut tourner librement.

## Promotion et validation

La reconnaissance accompagne les découvertes sans cadence imposée ; la promotion reconnaît une compétence durable. Une réussite ponctuelle ne suffit donc pas à ouvrir un niveau supplémentaire.

Un niveau est acquis par démonstration de compétences, non par durée ou récompense cumulée. À partir de l'enfance, le parent peut calculer une moyenne normalisée sur un ensemble d'expériences diversifiées et vérifie les critères de passage. Un exemple discuté est 90 % sur 100 expériences ; ces deux valeurs ne sont pas des exigences validées.

### Critères de promotion

Conditions candidates : seuil global atteint, maîtrise minimale de la composante principale, couverture de scénarios variés et inédits, absence de violation critique, rétention des acquis, reproduction sans aide. La promotion doit être explicite ; en cas d'échec, rester au niveau courant. Une politique de retour à un niveau inférieur ou de requalification est à définir. Les récompenses d'entraînement et les résultats de qualification doivent rester distinguables pour éviter de confondre mémorisation et généralisation.

```mermaid
flowchart TD
  A[Attribuer niveau] --> B[Expériences et récompenses]
  B --> C[Évaluation indépendante]
  C --> D{Compétences démontrées ?}
  D -->|Non| B
  D -->|Oui| E[Libérer niveau suivant]
  E --> A
```

Le parent attribue le niveau ; la couche déterministe de maturation impose les limites. La contrainte angulaire réelle est appliquée par le banc parental instrumenté, sans fournir l'angle réel à l'enfant. Une limitation du courant doit être indépendante des sorties du réseau et qualifiée avant exploration.

Pour chaque promotion, enregistrer une fiche préalable avec scénarios, taille d'échantillon, seuils et règles de décision : récompense moyenne et dispersion lorsqu'elle existe, réussite sur essais inédits, rétention des acquis, robustesse et respect des limites. Les seuils d'enfance et d'adolescence portent notamment sur erreur angulaire, réussite, temps, confiance et perturbations admissibles ; l'intégration adulte reste différée. Évaluer hors entraînement, sans modification des poids. Un défaut critique interdit la promotion indépendamment du score.

## Maturation sensorielle, motrice et communication

Le canal éducatif numérique reste fermé durant la phase embryonnaire et s'ouvre à l'enfance. Les changements d'enveloppe sont appliqués par le banc et la protection, sans transmettre de niveau éducatif au réseau embryonnaire.

Les autorisations d'action (amplitude, durée, courant, modes de pont, géométrie) et les ressources d'observation (historique, cadence, résolution, mémoire) sont deux axes distincts. Une phase d'observation passive sous stimulation parentale, action enfant inhibée, est candidate. La sécurité observe toujours les mesures nécessaires, indépendamment des restrictions sensorielles de l'enfant. Une augmentation des ressources n'est pas supposée améliorer l'apprentissage : la comparer à ressources constantes.

```mermaid
flowchart TD
  N["Niveau éducatif"] --> G["Enveloppe géométrique"]
  N --> I["Enveloppe de courant et durée"]
  N --> O["Ressources sensorielles"]
  G --> E["Expérience autorisée"]
  I --> E
  O --> E
  E --> V["Validation hors entraînement"]
  V --> N
  S["Limites physiques absolues"] --> E
```

*Figure — axes de maturation indépendants, sous protection permanente.*
