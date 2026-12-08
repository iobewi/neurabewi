# 2.1 Strates S1 à S4

L'enfant n'a pas besoin de maîtriser tous ses mouvements dès ses premières expériences. Il commence par découvrir que ses actions ont des conséquences physiques, apprend ensuite à produire un déplacement voulu, puis à exploiter une puissance croissante. L'intégration de plusieurs actionneurs prolonge ce développement individuel.

Les trois premières strates forment le développement individuel. S4 est une phase d'intégration ultérieure. Les strates définissent les objectifs éducatifs ; les [niveaux](02-maturation-recompenses.md#niveaux-candidats) définissent les capacités temporairement accessibles. Les poids et compétences acquises sont conservés entre les strates. Il faut vérifier leur rétention et limiter l'oubli catastrophique.

| Strate | Liberté géométrique | Courant | Rôle parental | Finalité |
|---|---|---|---|---|
| S1 — Embryon | Très restreinte, progressive | Faible | Stimulation, observation, récompense | Réciprocité sensorimotrice |
| S2 — Enfance | Libérée progressivement | Toujours limité | Consigne, stimulation et récompense | Maîtrise géométrique volontaire |
| S3 — Maturité | Enveloppe nominale | Libéré progressivement | Consignes, perturbations et récompense | Maîtrise dynamique et énergétique |
| S4 — Intégration | Enveloppe du système assemblé | Nominal admissible | Évaluation individuelle et collective | Adaptation aux couplages mécaniques |

## S1 — Embryon : découverte libre, accompagnée et récompensée

Aucune consigne angulaire explicite. Le choix des actions est libre dans une enveloppe géométrique et énergétique fortement limitée. Le parent intervient dès cette strate : il ne se contente pas d'observer.

Le moteur parental déplace légèrement l'axe de l'enfant. Celui-ci reçoit une réponse électrique induite et découvre qu'il peut à son tour produire une excitation et une conséquence mécanique. Le dialogue est d'abord physique, non linguistique ou numérique.

### Expériences proposées

1. Exploration spontanée à faible énergie.
2. Déplacements externes dans les deux sens, à différentes vitesses.
3. Alternance stimulation, attente, réaction spontanée et récompense.
4. Sollicitation pendant excitation, résistance et relâchement contrôlés.
5. Accompagnement physique d'un mouvement initié par l'enfant.
6. Retrait de l'assistance et reproduction autonome.

### Ce que le parent évalue

Le parent récompense les découvertes utiles, les réponses mécaniques pertinentes, la reproductibilité, les transformations inverses et la réduction de la dépendance à l'assistance. Une nouveauté aléatoire ou un mouvement produit uniquement par le parent ne suffit pas à démontrer une compétence.

Le réseau peut exploiter des régularités prédictives entre actions et perceptions (voir [auto-supervision](../03-calcul/03-apprentissage.md#auto-supervision)). Le parent ne fournit pas la géométrie réelle au réseau. Une représentation interne cyclique ou continue est une hypothèse à vérifier, et non une propriété garantie.

Critères de sortie proposés : réponses reproductibles à une stimulation, mouvement autonome observable, discrimination de transformations opposées, comportement stable et capacité à reproduire une expérience sans assistance.

### Critères mesurables S1

Avant chaque campagne, fixer le nombre d'essais et les seuils à partir de Q3 : amplitude minimale détectable au-dessus de l'incertitude angulaire, proportion de mouvements autonomes, taux de distinction des directions opposées, erreur de répétition et taux de réussite sans assistance. Comparer à une politique aléatoire sous la même enveloppe et à un essai sans action enfant. Évaluer sur des stimuli non utilisés pendant l'entraînement, avec poids figés. Une découverte n'est retenue que si son effet est reproductible et attribuable à l'enfant. Aucune valeur de seuil n'est validée à ce stade.

### Unité expérimentale S1

Une expérience identifie l'état initial, la stimulation éventuelle, une fenêtre d'action enfant, une fenêtre d'observation et la récompense associée. Le parent définit à l'avance le critère de découverte utile (par exemple mouvement autonome détectable après retrait de l'assistance), sans transmettre de consigne angulaire. Le résultat doit dépasser le témoin sans action et être reproductible sur des essais distincts. La récompense instantanée ne constitue pas à elle seule une validation de compétence.

```mermaid
sequenceDiagram
  participant P as Parent
  participant B as Banc physique
  participant E as Enfant
  P->>E: Début expérience, sans consigne
  opt Stimulation autorisée
    P->>B: Sollicitation physique
    B->>E: Observations électriques
  end
  E->>B: Excitation exploratoire
  B->>P: Référence mécanique
  E->>P: Résultat estimé
  P->>E: Récompense corrélée
  Note over P,E: Validation séparée sur essais inédits
```

## S2 — Enfance : introduction de la consigne

Le parent introduit une intention explicite, tout en conservant une faible puissance. Il augmente progressivement l'amplitude accessible. Le réseau apprend à associer la consigne à ses propres actions et à évaluer le résultat perçu.

### Progression candidate

Reproduire un mouvement, revenir vers un état antérieur, respecter une direction, réaliser une amplitude, composer des déplacements, généraliser à une consigne inédite, exécuter malgré une perturbation admissible.

La consigne doit disposer d'une convention externe commune (signe, unité, origine relative, tolérance) sans imposer au réseau sa représentation interne. Les degrés peuvent rester une unité d'interface ou de qualification ; ils ne sont pas nécessaires aux calculs internes.

### Critères de sortie S2

Respect de consignes variées, justesse du déplacement estimé, répétabilité dans les deux sens, exécution sans assistance mécanique et maintien des acquis S1.

## S3 — Maturité : libération énergétique

Une fois la maîtrise géométrique acquise, le parent libère progressivement le courant admissible. L'enfant apprend les conséquences de la puissance supplémentaire : vitesse, accélération, inertie, dépassement, oscillations, échauffement, variations de charge et récupération.

### Maîtriser l'énergie disponible

Le courant disponible n'est pas un courant à consommer systématiquement. Le réseau apprend à exploiter la capacité nécessaire à la consigne. Il doit continuer à rapporter les contraintes et la confiance de ses perceptions, sans transformer la douleur en objectif autonome d'évitement.

### Critères de sortie S3

Exécution dans l'enveloppe nominale, perceptions suffisamment fiables, tenue aux perturbations admissibles, intégrité préservée et fonctionnement sans parent.

## S4 — Intégration : chaînage

Plusieurs actionneurs déjà développés sont assemblés, par exemple dans un bras à trois ou quatre articulations. Les charges, l'inertie, la gravité et les mouvements des voisins modifient les contraintes locales ; le couplage mécanique est bidirectionnel.

### Des compétences locales dans un système collectif

Chaque actionneur conserve son périmètre : exécuter sa propre consigne et transmettre ses propres perceptions. Il peut relayer les informations synthétiques de ses enfants directs, sans interpréter leur signification globale ni choisir leurs objectifs. La topologie de communication peut suivre la chaîne mécanique, mais le routage des consignes et la coordination appartiennent au superviseur.

### Hypothèse d'intégration

Une compétence individuelle peut être réutilisée lors de l'intégration, avec adaptation complémentaire plutôt que réapprentissage complet. La stabilité collective, l'absence de compensations oscillantes et la généralisation à une nouvelle charge devront être qualifiées.
