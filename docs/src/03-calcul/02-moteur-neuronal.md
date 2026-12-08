# 3.2 Moteur neuronal

Le moteur neuronal transforme les observations du corps en décisions locales. Il peut combiner des signaux instantanés avec la mémoire des expériences récentes pour déterminer les excitations à appliquer et les perceptions à restituer.

## Le neurone et ses synapses

Un neurone reçoit plusieurs stimulations pondérées, conserve un potentiel interne et produit une sortie graduée. Contrairement à un neurone à impulsions binaires, cette sortie peut directement représenter une intensité entière, sans décodage de fréquence d'impulsions. Ce choix est un candidat adapté aux signaux électriques du moteur, non un résultat de qualification.

```mermaid
flowchart LR
  X[Entrées signées] --> S[Synapses pondérées]
  S --> V[Potentiel avec fuite]
  B[Activité endogène] --> V
  A[Adaptation] --> V
  V --> Y[Sortie graduée]
  Y --> A
  V -. Cycle suivant .-> V
```

![Entrées pondérées, potentiel avec fuite, adaptation et sortie graduée.](neurone-dynamique.svg)

*Le neurone générique intègre les contributions synaptiques et son état précédent. L'adaptation signée ne représente pas directement la température.*

### Dynamique élémentaire

Pour un cycle t, le modèle candidat est :

- S(t) = somme des contributions synaptiques.
- V(t+1) = lambda V(t) + S(t) + biais + B(t) - A(t).
- Y(t+1) = saturation(V(t+1)).
- A(t+1) = rho A(t) + gamma Y(t+1).

Lambda et rho règlent la persistance, gamma le gain d'adaptation et B l'activité endogène. L'adaptation signée est une rétroaction interne candidate, pas une mesure de fatigue thermique. Le modèle est un intégrateur récurrent à fuite et sortie graduée, inspiré du LIF adaptatif, sans déclenchement binaire ni reset de potentiel.

Le premier jet Rust utilise des signaux et poids i16 Q1.15, des états i32 et des intermédiaires i64. Les coefficients de persistance sont des u16 bornés à 32768 (unité Q15). Le potentiel et l'adaptation sont bornés séparément. Qualifier les arrondis symétriques, la disparition des petits états, les saturations, la réponse impulsionnelle et la stabilité avant de choisir les paramètres. Aucun coefficient numérique n'est validé.

### Une synapse qui conserve une trace

La transmission directe est p(t) = w(t) x(t). Une persistance facultative donne s(t) = alpha s(t-1) + (1-alpha) p(t). Une synapse réflexe peut utiliser alpha = 0 pour ne pas ajouter de retard.

La trace d'éligibilité est distincte de cette transmission : elle conserve temporairement la participation de la connexion à une expérience, même quand sa contribution instantanée disparaît. Voir [plasticité locale](03-apprentissage.md). Le neurone additionne les contributions déjà pondérées, sans multiplier une deuxième fois par les poids.

## Organisation fonctionnelle du réseau

Les trois strates fonctionnelles ne sont pas les quatre phases de développement. Elles coexistent et peuvent utiliser le même modèle de neurone.

| Strate | Fonction | Population candidate |
|---|---|---:|
| Vitale | Activité spontanée, homéostasie neuronale, modulation | 8 |
| Réflexe | Courants, tonus, réponse rapide aux perturbations | 16 |
| Exécution | Initiative, associations, objectifs internes puis consignes externes | 8 |

Les réflexes doivent rester actifs lorsque la strate d'exécution demande un changement d'état ; la stabilité ne signifie pas maintenir éternellement le même courant. La strate vitale ne commande pas nécessairement directement la puissance. Les frontières et connexions sont des hypothèses à comparer, non une hiérarchie rigide.

```mermaid
flowchart TD
  C[Consigne parentale dès enfance] --> E[Exécution]
  V[Activité vitale] <--> R[Réflexes]
  V <--> E
  E <--> R
  P[Perceptions physiques] --> R
  P --> V
  R --> M[Excitations motrices]
  M --> B[Corps physique]
  B --> P
```

![Trois populations récurrentes, 8 neurones vitaux, 16 réflexes, 8 d'exécution.](strates-neuronales.svg)

*Configuration comparative de 32 neurones. Les connexions illustrées ne définissent pas la topologie réelle.*

### Taille et exécution

Première configuration comparative : 32 neurones, 8 connexions entrantes par neurone, soit 256 synapses. Les quatre sorties PWM sont incluses dans la population réflexe candidate. Les capteurs sont des sources externes. Commencer par un neurone, deux neurones récurrents, puis un réseau réduit à six neurones sur une phase ; comparer ensuite 16, 32 et davantage si nécessaire.

Les sources synaptiques identifient un capteur, un autre neurone, une consigne autorisée ou une stimulation endogène. Le cycle synchrone lit un instantané des sorties précédentes et des observations, calcule les contributions, met à jour les neurones, puis publie les nouvelles sorties. La plasticité est séparée de la transmission. Cela évite de dépendre de l'ordre de parcours des neurones.

### Entrées et sorties

Courants, tensions, alimentation, température NTC, historique des actions effectivement appliquées et états internes constituent les perceptions candidates. Une référence intrinsèque de courant et un modulateur local sont possibles dès l'embryon. La consigne parentale n'existe qu'à partir de l'enfance : son absence ne signifie pas zéro. L'angle réel n'est jamais une entrée de l'enfant.

Comparer quatre sorties graduées AIN1/AIN2/BIN1/BIN2 (candidat privilégié) à deux excitations signées de phase. Le mapping vers les rapports cycliques et les modes sûrs reste à spécifier ; aucune séquence de pas n'est intégrée dans ce mapping.

## Espace d'action

Pour chaque phase, l'interface physique offre excitation positive, négative, roue libre et freinage/recirculation lente (voir [modes par phase](../04-materiel/04-puissance.md#modes-par-phase)). Le réseau peut à terme exploiter ces quatre états, avec amplitude/durée autorisées ; la représentation des sorties (état discret et rapport cyclique, ou autre encodage) reste à comparer.

La couche d'exécution traduit les actions en commandes électriques synchronisées, sans séquence de commutation conventionnelle cachée. Elle impose les bornes, transitions sûres et arrêt indépendant. Tester d'abord les actions manuellement, puis les ouvrir progressivement. L'enfant ne peut ni modifier directement les registres de puissance hors interface ni contourner les protections.

## Temporalités

Distinguer commutation, réponse électrique, mouvement, récompense et thermique. Les observations portent un horodatage et une validité ; ne pas assimiler une valeur répétée à une nouvelle acquisition. Comparer mémoire rapide/lente, constantes de temps distinctes et plasticité à cadence séparée, sans figer la structure. Mesurer coût et conservation d'information à chaque échelle. Les cadences candidates sont dans [ressources temps réel](04-ressources-temps-reel.md#cadences-candidates).

## Contrat d'exécution et fraîcheur des observations

Spécifier pour chaque action le mode actif, le mode de recirculation pendant le PWM, le rapport cyclique, la durée, la granularité, les transitions autorisées et le comportement en cas de saturation ou d'inhibition. Journaliser l'action effectivement appliquée pour l'enfant (et non seulement sa demande), sans transmettre les mesures électriques au parent. Aucun séquenceur de pas n'est ajouté.

Pour chaque observation, fournir valeur, validité, âge et indicateur de renouvellement ou séquence. La représentation entière de ces métadonnées et le traitement des données périmées doivent être testés ; une mesure réutilisée ne constitue pas une nouvelle acquisition.
