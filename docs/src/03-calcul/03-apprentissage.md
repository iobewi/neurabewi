# 3.3 Apprentissage et plasticité locale

Au départ, l'enfant ne possède pas de connaissance du moteur. Il doit modifier progressivement ses synapses à partir de ses observations et des conséquences de ses actions. Le premier défi est de construire un apprentissage intrinsèque à partir des observations et des conséquences physiques, sans récompense numérique parentale. L'attribution d'une récompense explicite devient un problème supplémentaire à partir de l'enfance.

## Principe

L'enfant effectue localement les mises à jour de ses synapses à partir de ses propres observations, de ses actions et, à partir de l'enfance, des récompenses reçues. Le parent ignore les paramètres, gradients et historique des excitations. À partir de l'enfance, la récompense numérique doit être associée à une expérience identifiable, notamment lorsque sa réception est différée (voir [contrat éducatif](../01-architecture/03-contrat-educatif.md)).

### Le premier modèle neuronal à concevoir

La phase embryonnaire impose une activité interne spontanée non absorbante, des actions exploratoires bornées, une mémoire sensorimotrice, une plasticité locale et une capacité candidate à valoriser les interactions physiques. Elle doit autoriser le repos moteur et la reprise spontanée. Aucun score calculé par le parent, angle réel ou étiquette de succès n'est accessible. Un signal modulateur, s'il est retenu, doit être produit localement à partir des observations et états de l'enfant.

Le choix du modèle de neurone, de l'état temporel, du mécanisme de curiosité, de la règle de plasticité et de la prévention de la saturation est la prochaine étape de conception. Aucune règle d'apprentissage n'est encore validée. Les premières tâches sur hôte devront permettre d'éprouver ces fonctions avant l'intégration physique.

### Comment attribuer le résultat à une action ?

Une récompense reçue à la fin d'un mouvement renseigne sur son résultat global, mais ne précise pas quelles excitations ou synapses y ont contribué. Le réseau doit conserver suffisamment d'information sur l'expérience pour exploiter ce retour.

Le choix de l'algorithme reste ouvert : apprentissage par renforcement, prédiction auto-supervisée auxiliaire, règles locales de plasticité, méthodes à traces d'éligibilité ou autres approches compatibles avec les contraintes embarquées. Il ne faut pas présumer qu'un simple signal de récompense suffit à entraîner un réseau récurrent quelconque. Attribution temporelle du crédit, exploration, stabilité, convergence, mémoire nécessaire et conservation des acquis constituent les principaux sujets de recherche.

Les architectures à critique asymétrique constituent une piste de comparaison : un critique disposant de l'angle réel pourrait évaluer une action. Leur forme classique ne respecte cependant pas nécessairement le cloisonnement de NeuraBeWI si elle exige l'accès aux états ou aux actions internes de l'enfant. Ne pas adopter cette architecture sans démontrer sa conformité au cloisonnement. Aucun critic parental ne doit calculer les gradients ou les nouveaux poids enfant.

## Mode éducatif et persistance

L'apprentissage doit être activable uniquement en mode éducatif. Prévoir sauvegarde versionnée des poids et de l'état d'apprentissage, reprise contrôlée, intégrité, compatibilité de format et possibilité de restaurer un état qualifié. Les règles de sauvegarde et de retour arrière sont à définir, sans écriture flash à chaque cycle.

## Auto-supervision

L'enfant peut également apprendre de ses propres observations, entre deux récompenses. Une prédiction du signal suivant, confrontée à la mesure effectivement reçue, constitue un retour local qui ne révèle aucune information parentale.

Pour l'enfance, comparer récompense seule et récompense avec objectif prédictif local : prédire une observation future (p. ex. courant) depuis observations, état et action, puis utiliser l'erreur lorsque la mesure réelle devient disponible. Cette erreur ne nécessite ni angle réel ni intervention du parent. Ne pas imposer une loi de plasticité ou la prédiction comme objectif principal ; mesurer son apport et vérifier qu'une bonne prédiction électrique implique ou non une compétence mécanique.

## Première expérience de plasticité

Avant de généraliser le moteur, sélectionner une tâche élémentaire sur hôte, avec observations locales, actions discrètes bornées et conséquences observables, sans récompense parentale numérique. Un signal intrinsèque candidat peut être évalué ; la récompense différée explicite relève d'une tâche ultérieure. Comparer à une politique sans adaptation, sur plusieurs initialisations. Mesurer réussite, corrections sous le LSB, saturation, stabilité et coût mémoire. Une règle à trois facteurs (variation du poids proportionnelle au taux d'apprentissage, au signal modulateur et à une trace d'éligibilité locale) est un candidat, non une décision. Définir signe, échelles, décroissance, exploration et association temporelle avant implémentation.

```mermaid
flowchart LR
  O["Observation et état"] --> N["Inférence"]
  N --> A["Action"]
  A --> F["Observation future"]
  N --> T["Trace d'éligibilité candidate"]
  R["Modulation intrinsèque candidate / récompense dès enfance"] --> U["Plasticité locale"]
  T --> U
  U --> N
  O --> P["Prédiction auxiliaire facultative"]
  F --> C["Erreur prédictive locale"]
  P --> C
  C --> U
```

## Simulation

La simulation sur hôte est autorisée pour tester les primitives, les interfaces et la plasticité sur tâches élémentaires. Le scénario de référence reste l'enfant initialisé sans connaissance moteur, apprenant sur le banc. Un préentraînement sur modèle moteur est une branche comparative facultative, clairement identifiée, avec poids et données de départ distincts ; il ne constitue pas un préalable au POC physique. Aucun transfert silencieux de poids simulés vers la campagne native.
