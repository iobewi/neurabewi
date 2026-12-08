# 5.1 Observabilité électromécanique

Lorsque le rotor se déplace, il modifie certaines grandeurs électriques du moteur. Mais toutes les situations mécaniques ne produisent pas nécessairement des signatures distinctes. Avant d'entraîner le réseau, il faut déterminer quelles informations sont effectivement accessibles à l'enfant, et dans quelles conditions.

## Limite fondamentale

Un réseau neuronal ne peut pas reconstruire une information absente des signaux disponibles. À vitesse nulle, la force électromotrice de mouvement disparaît. Il faudra étudier les informations inductives et les réponses aux excitations compatibles avec les limites imposées. Pour un moteur hybride typique de 200 pas/tour, les signatures électriques peuvent se répéter tous les 7,2° mécaniques (50 périodes par tour), voire présenter des ambiguïtés supplémentaires. Ce chiffre est à vérifier pour le moteur réel.

L'estimation d'une position absolue unique sur un tour n'est donc pas présumée possible. Le POC porte d'abord sur le déplacement relatif, la continuité temporelle et la détection des pertes de confiance. La reprise après coupure ou mouvement externe non observé est un cas ouvert.

## Point d'arrêt Q3

Une expérience de caractérisation peut comparer une observation électrique à l'angle réel pour déterminer si elle contient une information utile. Cette comparaison appartient à la qualification : elle ne fournit ni modèle moteur ni étiquette mécanique au réseau enfant.

Les essais [HW-05, HW-06 et HW-12](02-plan-materiel.md) fournissent les données de Q3.

- Mesurer et cartographier les distributions de signatures électriques selon position, direction, vitesse, charge, fréquence et mode de pont, à l'arrêt et en mouvement, avec répétitions et référence AS5600 indépendante. Conserver les traces horodatées et les conditions.
- Tester courant seul, tension seule et combinaison, avec historique disponible à l'enfant.
- Quantifier bruit, résolution effective, séparabilité sur données inédites et ambiguïtés. La signature de position ne se déduit pas de la résolution nominale ADC ([ordre de grandeur de l'ondulation](../04-materiel/05-conditionnement/01-ina240a1.md#mise-en-œuvre)).
- Un décodeur de référence hors ligne peut tester l'information disponible sans être intégré à l'enfant.
- Définir les seuils d'acceptation avant les essais et décider **par compétence** si l'instrumentation suffit.

Si l'information nécessaire à une compétence est insuffisante, ajuster l'instrumentation ou réduire explicitement la compétence visée et requalifier. Ne pas ouvrir l'apprentissage moteur de cette compétence sur la seule promesse d'un réseau plus complexe. Les primitives neuronales peuvent être développées en parallèle. Les résultats restent à produire.

Les essais énergétiques de Q3 restent soumis aux [conditions bloquantes de sécurité](../04-materiel/10-securite.md#conditions-bloquantes).

## Matrice de décision par compétence

| Compétence | Essai discriminant | Critère à préenregistrer |
|---|---|---|
| Mouvement / arrêt | Stimulation et immobilité, ponts dans plusieurs modes | Sensibilité, spécificité, délai |
| Sens et vitesse | Trajectoires opposées, vitesses inédites | Erreur de signe et de vitesse |
| Déplacement relatif | Séquences traversant plusieurs périodes électriques | Erreur cumulée, dérive, pertes de suivi |
| Position électrique à l'arrêt | Excitations bornées à différents angles | Séparabilité des signatures |
| Blocage / perte de pas | Même commande avec et sans perturbation | Faux positifs, faux négatifs, délai |
| Reprise après interruption | Mouvement non observé puis reprise | Détection de perte de confiance, récupération si possible |

La position absolue mécanique et le couple absolu ne sont pas des compétences présumées observables. Le décodeur hors ligne doit utiliser uniquement les observations autorisées à l'enfant, avec séparation par trajectoire et campagne (pas de découpage aléatoire de fenêtres chevauchantes).

```mermaid
flowchart LR
  A["Signaux électriques et actions"] --> B["Historique autorisé"]
  B --> C["Décodeur de qualification hors ligne"]
  D["AS5600 indépendant"] --> E["Comparaison sur essais inédits"]
  C --> E
  E --> F{"Compétence observable ?"}
  F -->|Oui| G["Autoriser étude d'apprentissage"]
  F -->|Non| H["Réviser instrumentation ou objectif"]
```

*Figure — protocole de qualification, pas résultat de mesure.*
