# 5.3 Plan de réalisation Q0 à Q11

Deux travaux peuvent commencer indépendamment : construire un banc dont les observations sont fiables et développer les opérations élémentaires du calcul neuronal. Leur convergence permet ensuite de mener les premières expériences d'éducation, puis d'évaluer l'autonomie de l'actionneur.

Chaque étape a une sortie vérifiable. Les étapes matérielles et mathématiques peuvent avancer indépendamment. Aucun seuil de performance ci-dessous n'est réputé acquis.

## Les fondations physiques et numériques

Les essais matériels déterminent les possibilités du banc. En parallèle, la référence entière établit un calcul neuronal dont le comportement peut être testé avant l'intégration.

| Étape | Travail | Critère de sortie |
|---|---|---|
| Q0 | Exécuter l'inventaire et les contrôles matériels | Inventaire vérifié, limites électriques documentées |
| Q1 | Qualifier le banc enfant selon [HW-01 à HW-13](02-plan-materiel.md) | Calibration, bruit, latence, synchronisation, protections et incertitudes mesurés |
| Q2 | Qualifier moteur parental, couplage, limites et désaccouplement ([banc parental](../04-materiel/09-banc-parental.md)) | Stimulation répétable et sûre, contrôle indépendant de l'angle |
| Q3 | Caractériser observabilité à l'arrêt, faible vitesse, mouvement imposé, mouvement propre et blocage | **Point d'arrêt** ([observabilité](01-observabilite.md)) : critères de séparabilité et incertitude mesurés ; décision documentée par compétence |
| Q4 | Référence entière Rust scalaire ; tests hôte des primitives et de la plasticité élémentaire | [Contrat numérique](../03-calcul/01-arithmetique-entiere.md#contrat-numérique), tests d'extrêmes en debug/release, absence de débordements non maîtrisés, résultats déterministes et tâches élémentaires reproductibles |
| Q4a | Après Q4 : optimisation XespV sur ESP32-P4 et benchmarks comparatifs | Équivalence bit à bit au contrat scalaire, compilation et performances mesurées ; conserver la référence scalaire si optimisation indisponible |

## De l'inférence à l'éducation

Une fois les fondations nécessaires qualifiées, les opérations neuronales sont réunies dans une boucle embarquée. L'apprentissage peut alors être évalué en suivant les phases de développement, avec priorité à la phase embryonnaire.

| Étape | Travail | Critère de sortie |
|---|---|---|
| Q5 | Moteur neuronal compact, états et boucle d'inférence | Exécution temps réel mesurée avec acquisitions et protections |
| Q6 | Plasticité entière locale et apprentissage intrinsèque | Corrections faibles conservées, apprentissage reproductible sur tâches simples sans récompense parentale numérique, cloisonnement démontré |
| Q7 | Embryon : réflexes électriques, tonus sous charge, puis exploration et dialogue physique | Stabilité du courant, adaptation aux perturbations, premières initiatives et reproduction évaluées séparément |
| Q8 | Enfance : consignes et géométrie progressive | Précision, généralisation, justesse des perceptions, rétention |
| Q9 | Adolescence : puissance progressive | Robustesse, fatigue, douleur, intégrité et autonomie qualifiées |

Q7 constitue la cible de la première campagne physique neuronale. Q8 à Q11 restent des perspectives et ne conditionnent pas la réalisation de ce premier test.

## Autonomie et intégration

L'évaluation finale du POC vérifie l'autonomie de l'enfant avant d'aborder le couplage de plusieurs actionneurs.

| Étape | Travail | Critère de sortie |
|---|---|---|
| Q10 | Exploitation autonome sans capteur parental | Poids figés, exécution et perceptions validées, comportements dégradés sûrs |
| Q11 | Adulte : actionneurs couplés | Stabilité collective, chaînage et contribution globale qualifiés |

Le [laboratoire de simulation sur hôte](../03-calcul/03-apprentissage.md#simulation) accompagne Q4 à Q6 : valider une phase électrique, puis les interactions mécaniques et thermiques. Un préentraînement transféré au moteur reste une campagne comparative distincte ; le scénario physique natif conserve une initialisation sans connaissance moteur.

## Prochaine décision d'implémentation

Commencer par deux fondations indépendantes :

1. qualification de l'observabilité électromécanique et du banc parental ;
2. qualification d'un moteur mathématique entier minimal, d'abord Rust scalaire sur hôte (Q4), puis optimisation RISC-V/XespV sur cible (Q4a).

Construire ensuite une première boucle d'inférence et de plasticité locale dans le laboratoire hôte : neurone, synapse, réseau récurrent minimal, puis six neurones sur une phase. La population de 32 neurones est une configuration comparative, non une exigence de qualification.

## Dépendances du POC individuel

```mermaid
flowchart TD
  Q0["Q0 Inventaire"] --> Q1["Q1 Banc enfant"]
  Q1 --> Q2["Q2 Banc parental"]
  Q2 --> Q3["Q3 Observabilité par compétence"]
  Q4["Q4 Rust scalaire"] --> Q4a["Q4a XespV facultatif"]
  Q4 --> Q5["Q5 Inférence"]
  Q4a -.-> Q5
  Q1 --> Q5
  Q5 --> Q6["Q6 Plasticité et contrat"]
  Q3 --> Q7["Q7 Embryon"]
  Q6 --> Q7
  Q7 --> Q8["Q8 Enfance"]
  Q8 --> Q9["Q9 Adolescence"]
  Q9 --> Q10["Q10 Autonomie"]
  Q10 --> Q11["Q11 Adulte"]
```

*Figure — dépendances fonctionnelles ; Q6 peut être qualifié sur tâches élémentaires sans attendre Q3. Les essais physiques restent soumis à HW-10.*
