# 2.1 Phases d'apprentissage

## Embryon

Dans le développement prénatal, une activité nerveuse spontanée et des mouvements précoces participent à la formation des relations sensorimotrices. Le corps se développe dans un environnement qui limite et accompagne ses mouvements. Cette inspiration biologique ne suppose pas de reproduire le développement du système nerveux vivant ni de démontrer une conscience subjective.

### De l'activité à la découverte de soi

Dans NeuraBeWI, l'enfant commence sans modèle préétabli du moteur ni consigne angulaire. Une activité interne spontanée, alimentée initialement par un bruit de faible amplitude, lui fournit une dynamique à partir de laquelle des variations peuvent apparaître.

Le blanc, entendu comme une extinction durable de toute activité neuronale, ne doit pas devenir un état absorbant pendant l'apprentissage. Cela n'interdit ni le silence d'un neurone individuel, ni le repos mécanique, ni la coupure de sécurité. Le bruit est interne au réseau : il ne constitue pas une commande permanente de puissance. Son amplitude, sa distribution et sa cadence restent à expérimenter en arithmétique entière.

Lorsque le parent déplace légèrement l'axe, les observations électriques peuvent changer. L'enfant peut alors rencontrer une variation différente de son activité habituelle. En explorant ses propres excitations, il peut tenter de reproduire cette variation et découvrir qu'une partie de ses actions a une conséquence physique.

La curiosité désigne ici cette capacité fonctionnelle à explorer et à reproduire une expérience. Elle suppose une mémoire des états et des conséquences ainsi qu'un mécanisme de comparaison et de plasticité ; le bruit seul ne garantit pas son émergence. La possibilité d'un apprentissage intrinsèque sans récompense parentale immédiate constitue une hypothèse à éprouver, en complément de la récompense du parent.

### Les conditions des premières expériences

Le banc constitue un environnement analogue, par sa fonction protectrice, au milieu intra-utérin. La liberté géométrique est initialement restreinte et la puissance limitée à une enveloppe qualifiée. Une contrainte mécanique compliante est une piste expérimentale, sans présumer du dispositif définitif.

Avant toute excitation, les protections indépendantes du réseau doivent être qualifiées. Le courant minimal doit permettre une expérience observable sans dépasser les limites sûres. Les ressources sensorielles et motrices peuvent être ouvertes séparément. Le parent conserve la référence mécanique ; l'enfant ne reçoit ni l'angle réel AS5600 ni une description imposée du mouvement. Le parent ne reçoit pas les grandeurs électriques privées de l'enfant.

### Stimuler, observer, reproduire

Les premières expériences peuvent alterner :

1. Observation de l'activité interne et exploration spontanée à faible énergie.
2. Déplacements externes dans les deux sens, à différentes vitesses.
3. Alternance stimulation, attente, réaction spontanée et récompense.
4. Sollicitation pendant excitation, résistance et relâchement contrôlés.
5. Accompagnement physique d'un mouvement initié par l'enfant.
6. Retrait de l'assistance et reproduction autonome.

### Reconnaître les acquis

La première validation cherche à distinguer activité interne, réaction à une stimulation et effet physique attribuable à l'enfant. Comparer des essais avec et sans bruit, avec et sans stimulation parentale, puis tester la reproduction sans assistance. Une activité persistante n'est pas à elle seule une preuve d'apprentissage ; la reproduction doit dépasser un témoin aléatoire sous les mêmes limites. Les seuils restent à fixer avant les campagnes.

Le parent récompense les découvertes utiles, les réponses mécaniques pertinentes, la reproductibilité, les transformations inverses et la réduction de la dépendance à l'assistance. Une nouveauté aléatoire ou un mouvement produit uniquement par le parent ne suffit pas à démontrer une compétence.

Le réseau peut exploiter des régularités prédictives entre actions et perceptions (voir [auto-supervision](../03-calcul/03-apprentissage.md#auto-supervision)). Le parent ne fournit pas la géométrie réelle au réseau. Une représentation interne cyclique ou continue est une hypothèse à vérifier, et non une propriété garantie.

Acquis recherchés : réponses reproductibles à une stimulation, mouvement autonome observable, discrimination de transformations opposées, comportement stable et capacité à reproduire une expérience sans assistance.

#### Validation expérimentale

Avant chaque campagne, fixer le nombre d'essais et les seuils à partir de Q3 : amplitude minimale détectable au-dessus de l'incertitude angulaire, proportion de mouvements autonomes, taux de distinction des directions opposées, erreur de répétition et taux de réussite sans assistance. Comparer à une politique aléatoire sous la même enveloppe et à un essai sans action enfant. Évaluer sur des stimuli non utilisés pendant l'entraînement, avec poids figés. Une découverte n'est retenue que si son effet est reproductible et attribuable à l'enfant. Aucune valeur de seuil n'est validée à ce stade.

#### Organisation d'une expérience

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

## Enfance

Chez l'enfant, l'exploration et la répétition des gestes permettent d'enrichir les compétences motrices. Dans NeuraBeWI, la curiosité déjà expérimentée pendant la phase embryonnaire se poursuit tandis que l'espace accessible s'élargit.

Le parent introduit une intention explicite, tout en conservant une faible puissance. Il augmente progressivement l'amplitude accessible. Le réseau apprend à associer la consigne à ses propres actions et à évaluer le résultat perçu.

### Progression candidate

Reproduire un mouvement, revenir vers un état antérieur, respecter une direction, réaliser une amplitude, composer des déplacements, généraliser à une consigne inédite, exécuter malgré une perturbation admissible.

La consigne doit disposer d'une convention externe commune (signe, unité, origine relative, tolérance) sans imposer au réseau sa représentation interne. Les degrés peuvent rester une unité d'interface ou de qualification ; ils ne sont pas nécessaires aux calculs internes.

### Validation des acquis

Respect de consignes variées, justesse du déplacement estimé, répétabilité dans les deux sens, exécution sans assistance mécanique et maintien des acquis de la phase embryonnaire.

## Adolescence

La croissance modifie les capacités physiques et exige une adaptation des gestes acquis. Dans NeuraBeWI, cette analogie inspire l'ouverture progressive de l'enveloppe énergétique, après validation de la maîtrise géométrique.

Une fois la maîtrise géométrique acquise, le parent libère progressivement le courant admissible. L'enfant apprend les conséquences de la puissance supplémentaire : vitesse, accélération, inertie, dépassement, oscillations, échauffement, variations de charge et récupération.

### Maîtriser l'énergie disponible

Le courant disponible n'est pas un courant à consommer systématiquement. Le réseau apprend à exploiter la capacité nécessaire à la consigne. Il doit continuer à rapporter les contraintes et la confiance de ses perceptions, sans transformer la douleur en objectif autonome d'évitement.

### Validation des acquis

Exécution dans l'enveloppe nominale, perceptions suffisamment fiables, tenue aux perturbations admissibles, intégrité préservée et fonctionnement sans parent.

## Adulte

L'autonomie n'implique pas la fin de l'apprentissage. L'actionneur adulte exploite les compétences validées sans assistance parentale permanente ; son intégration dans un corps robotique constitue une extension de cet apprentissage, à qualifier séparément.

Plusieurs actionneurs déjà développés sont assemblés, par exemple dans un bras à trois ou quatre articulations. Les charges, l'inertie, la gravité et les mouvements des voisins modifient les contraintes locales ; le couplage mécanique est bidirectionnel.

### Des compétences locales dans un système collectif

Chaque actionneur conserve son périmètre : exécuter sa propre consigne et transmettre ses propres perceptions. Il peut relayer les informations synthétiques de ses enfants directs, sans interpréter leur signification globale ni choisir leurs objectifs. La topologie de communication peut suivre la chaîne mécanique, mais le routage des consignes et la coordination appartiennent au superviseur.

### Hypothèse d'intégration

Une compétence individuelle peut être réutilisée lors de l'intégration, avec adaptation complémentaire plutôt que réapprentissage complet. La stabilité collective, l'absence de compensations oscillantes et la généralisation à une nouvelle charge devront être qualifiées.

<!-- Correspondance historique : S1 = embryon ; S2 = enfance ; S3 = adolescence ; S4 = intégration en phase adulte. Les identifiants historiques sont conservés dans les références de qualification pendant la transition. -->
