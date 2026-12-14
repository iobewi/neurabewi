# 1.2 Cloisonnement parent / enfant

Pendant l'éducation, deux systèmes coopèrent sans partager leur connaissance interne. L'enfant perçoit son propre état électrique ; le parent observe le résultat mécanique. Cette dissociation permet d'étudier si une compétence motrice peut être acquise sans transmettre à l'enfant la solution à son problème.

## Rôles et frontières de confiance

```mermaid
flowchart TD
  P[Parent éducatif] -->|Stimulation physique| B[Corps électromécanique enfant]
  B -->|Angle réel AS5600| P
  P -->|Dès enfance : consigne / récompense / niveau| E[Enfant : réseau et apprentissage local]
  E -->|Dès enfance : résultat estimé et perceptions| P
  B -->|Codes INA240 A/B, VM et NTC| E
  E -->|Excitations électriques| B
  M[Enveloppe de maturation déterministe] --> B
  P -->|Niveau autorisé| M
  S[Protection indépendante] --> B
```

Le parent est un environnement éducatif qui observe des résultats, stimule physiquement, évalue et libère des capacités. Il traite l'enfant comme une boîte noire. Il ne dispose pas d'une copie de ses perceptions électriques ni de son état neuronal. La commande électrique conventionnelle est autorisée pour le moteur parental, pas comme mécanisme de commande principal de l'enfant.

## Accès aux informations

| Information / fonction | Enfant | Parent éducatif | Protection indépendante |
|---|---|---|---|
| Codes SAR INA240, phases A et B | Oui | Non | Oui |
| Codes différentiels ADS1115, phases A et B | Non, instrumentation de caractérisation et de qualification | Non | Non prévu |
| Code SAR du bus VM | Oui | Non | Oui |
| Code SAR de la NTC | Oui | Non | Oui |
| Historique des excitations / PWM | Oui | Non | Selon besoin |
| États récurrents, poids, gradients | Oui | Non | — |
| Angle réel AS5600 et dérivées de référence | Non | Oui | Non prévu |
| Erreur angulaire réelle | Non | Oui | — |
| Consigne | Reçoit | Produit dès enfance | — |
| Déplacement estimé et confiance | Produit | Reçoit | — |
| Effort, douleur, fatigue, capacité | Produit | Reçoit | — |
| Récompense numérique | Reçoit dès enfance | Calcule dès enfance | — |
| Niveau de maturation | Reçoit dès enfance | Attribue | — |
| Autorisation de puissance | Ne peut pas la contourner | Ne peut pas la contourner | Contrôle |

Pendant la phase embryonnaire, les deux directions du canal éducatif numérique restent fermées, y compris les résultats estimés et perceptions. Le parent observe exclusivement le résultat physique ; les autorisations sont appliquées par le banc indépendant, sans message éducatif à l'embryon.

Le parent ne fournit pas de correction angulaire réelle ni d'étiquette mécanique brute à l'enfant dans le protocole nominal. Des traces électriques peuvent être collectées dans un canal d'instrumentation de qualification distinct, sans être accessibles à l'algorithme parental. Cela préserve le cloisonnement sans interdire le diagnostic technique.

Le PC sert à la supervision, au diagnostic et à la qualification, jamais à la mise à jour des poids de l'enfant.

## Séparation des contrôleurs

Un MCU parental distinct (ESP32-C3/C6 candidat) est une option privilégiée à étudier, non une décision matérielle définitive. Il possède l'AS5600 et la commande parentale ; une liaison UART candidate vers le P4 enfant ne transporte que le [contrat éducatif](03-contrat-educatif.md).

Sur MCU partagé, la possession exclusive du périphérique par le parent, le graphe de dépendances Rust sans accès enfant au pilote AS5600, les interfaces de données et les tests de non-fuite d'angle sont obligatoires. Cette séparation logicielle n'est pas une isolation matérielle contre un code arbitraire. Un bus I²C partagé peut en outre introduire contention et latence.

Le banc de qualification peut journaliser séparément les références sans les rendre accessibles au réseau enfant.

## En exploitation

Le parent éducatif disparaît ; le superviseur opérationnel demeure. Ces deux rôles ne doivent pas être confondus. L'[interface opérationnelle](../02-education/03-perceptions.md#interface-opérationnelle-candidate) transmet des consignes et des perceptions synthétiques, non les échantillons électriques. Le superviseur n'est pas dans la boucle électrique rapide.
