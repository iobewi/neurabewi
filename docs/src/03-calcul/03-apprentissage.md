# 3.3 Apprentissage et plasticité locale

Au départ, l'enfant ne possède pas de connaissance du moteur. Il doit modifier progressivement ses synapses à partir de ses observations et des conséquences de ses actions. La difficulté consiste à attribuer une récompense à des actions parfois anciennes, sans que le parent indique quels poids modifier.

## Principe

L'enfant effectue localement les mises à jour de ses synapses à partir de ses propres observations, de ses actions et des récompenses reçues. Le parent ignore les paramètres, gradients et historique des excitations. La récompense doit être associée à une expérience identifiable, notamment lorsque sa réception est différée (voir [contrat éducatif](../01-architecture/03-contrat-educatif.md)).

### Comment attribuer le résultat à une action ?

Une récompense reçue à la fin d'un mouvement renseigne sur son résultat global, mais ne précise pas quelles excitations ou synapses y ont contribué. Le réseau doit conserver suffisamment d'information sur l'expérience pour exploiter ce retour.

Le choix de l'algorithme reste ouvert : apprentissage par renforcement, prédiction auto-supervisée auxiliaire, règles locales de plasticité, méthodes à traces d'éligibilité ou autres approches compatibles avec les contraintes embarquées. Il ne faut pas présumer qu'un simple signal de récompense suffit à entraîner un réseau récurrent quelconque. Attribution temporelle du crédit, exploration, stabilité, convergence, mémoire nécessaire et conservation des acquis constituent les principaux sujets de recherche.

Les architectures à critique asymétrique constituent une piste de comparaison : un critique disposant de l'angle réel pourrait évaluer une action. Leur forme classique ne respecte cependant pas nécessairement le cloisonnement de NeuraBeWI si elle exige l'accès aux états ou aux actions internes de l'enfant. Ne pas adopter cette architecture sans démontrer sa conformité au cloisonnement. Aucun critic parental ne doit calculer les gradients ou les nouveaux poids enfant.

## Mode éducatif et persistance

L'apprentissage doit être activable uniquement en mode éducatif. Prévoir sauvegarde versionnée des poids et de l'état d'apprentissage, reprise contrôlée, intégrité, compatibilité de format et possibilité de restaurer un état qualifié. Les règles de sauvegarde et de retour arrière sont à définir, sans écriture flash à chaque cycle.

## Auto-supervision

L'enfant peut également apprendre de ses propres observations, entre deux récompenses. Une prédiction du signal suivant, confrontée à la mesure effectivement reçue, constitue un retour local qui ne révèle aucune information parentale.

Comparer récompense seule et récompense avec objectif prédictif local : prédire une observation future (p. ex. courant) depuis observations, état et action, puis utiliser l'erreur lorsque la mesure réelle devient disponible. Cette erreur ne nécessite ni angle réel ni intervention du parent. Ne pas imposer une loi de plasticité ou la prédiction comme objectif principal ; mesurer son apport et vérifier qu'une bonne prédiction électrique implique ou non une compétence mécanique.

## Première expérience de plasticité

Avant de généraliser le moteur, sélectionner une tâche élémentaire sur hôte, avec observations locales, actions discrètes bornées et récompense différée identifiable. Comparer à une politique sans adaptation, sur plusieurs initialisations. Mesurer réussite, corrections sous le LSB, saturation, stabilité et coût mémoire. Une règle à trois facteurs (variation du poids proportionnelle au taux d'apprentissage, au signal modulateur et à une trace d'éligibilité locale) est un candidat, non une décision. Définir signe, échelles, décroissance, exploration et association temporelle avant implémentation.

```mermaid
flowchart LR
  O["Observation et état"] --> N["Inférence"]
  N --> A["Action"]
  A --> F["Observation future"]
  N --> T["Trace d'éligibilité candidate"]
  R["Récompense corrélée"] --> U["Plasticité locale"]
  T --> U
  U --> N
  O --> P["Prédiction auxiliaire facultative"]
  F --> C["Erreur prédictive locale"]
  P --> C
  C --> U
```

## Simulation

La simulation sur hôte est autorisée pour tester les primitives, les interfaces et la plasticité sur tâches élémentaires. Le scénario de référence reste l'enfant initialisé sans connaissance moteur, apprenant sur le banc. Un préentraînement sur modèle moteur est une branche comparative facultative, clairement identifiée, avec poids et données de départ distincts ; il ne constitue pas un préalable au POC physique. Aucun transfert silencieux de poids simulés vers la campagne native.
