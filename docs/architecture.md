# NeuraBeWI — Architecture générale de l’actionneur sensorimoteur autonome

**Version :** 0.4 — 8 décembre 2026  
**Statut :** document de cadrage préalable à l'implémentation, non qualifié expérimentalement  
**Périmètre :** actionneur individuel, apprentissage développemental supervisé, puis intégration mécanique distribuée.

**Diffusion :** développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation.

## 1. Finalité et limites du projet

Développer un actionneur capable d'exécuter de manière autonome une consigne physique, de construire une perception de sa propre exécution et de restituer cette perception à un système supérieur. La commande motrice et les perceptions sont acquises par apprentissage neuronal local, dans un environnement éducatif supervisé.

L'objectif n'est pas de construire un moteur intelligent qui choisit ses propres objectifs. L'actionneur possède une connaissance fonctionnelle de ses capacités et de ses limites, sans conscience subjective ni responsabilité décisionnelle globale. Le superviseur opérationnel décide de la finalité du mouvement et interprète les perceptions dans le contexte du robot.

### 1.1 Invariants fonctionnels

- L'actionneur reçoit une consigne, l'exécute et rapporte ce qu'il perçoit de son exécution.
- Il détermine localement les excitations électriques nécessaires, sans PID ni séquence conventionnelle de commutation comme mécanisme principal de commande de l'enfant.
- Il ne redéfinit pas la consigne et ne déduit pas la nature ou la signification globale d'un obstacle.
- Il peut ajuster sa commande pour respecter la consigne dans son enveloppe autorisée. Une intervention protectrice locale est admise en situation critique.
- Les protections absolues sont indépendantes du réseau, de la récompense et de la communication.
- La plasticité synaptique est locale pendant l'apprentissage ; le parent ne calcule ni ne transmet les poids de l'enfant.
- L'apprentissage est temporairement supervisé ; en exploitation initiale, les poids sont figés, sauf décision ultérieure explicitement qualifiée.
- L'AS5600 est une référence parentale temporaire, jamais une entrée sensorielle du réseau enfant.
- Le premier objectif expérimental est un déplacement angulaire relatif ; la géométrie interne doit autant que possible émerger des expériences, sans imposer une représentation sin/cos ni un modèle moteur au réseau.

### 1.2 Inspiration biologique, sans extrapolation

Les réflexes spinaux et les générateurs de motifs moteurs illustrent la possibilité de produire des comportements moteurs organisés sans commande cérébrale permanente. Les contractions post-mortem peuvent aussi être de simples phénomènes d'excitabilité résiduelle : elles ne démontrent pas toutes un contrôle autonome. Notre analogie est fonctionnelle : dissocier exécution, perception et décision. Un CPG, adapté aux mouvements rythmiques, n'est pas imposé à ce POC de déplacement angulaire.

## 2. Architecture et frontières de confiance

```mermaid
flowchart TD
  P[Parent éducatif] -->|Stimulation physique| B[Corps électromécanique enfant]
  B -->|Angle réel AS5600| P
  P -->|Consigne si applicable / récompense / niveau| E[Enfant : réseau et apprentissage local]
  E -->|Résultat estimé et perceptions| P
  B -->|Courants et tensions| E
  E -->|Excitations électriques| B
  M[Enveloppe de maturation déterministe] --> B
  P -->|Niveau autorisé| M
  S[Protection indépendante] --> B
```

Le parent est un environnement éducatif qui observe des résultats, stimule physiquement, évalue et libère des capacités. Il traite l'enfant comme une boîte noire. Il ne dispose pas d'une copie de ses perceptions électriques ni de son état neuronal. La commande électrique conventionnelle est autorisée pour le moteur parental, pas comme mécanisme de commande principal de l'enfant.

| Information | Enfant | Parent éducatif |
|---|---|---|
| Courants phase A et B | Oui | Non |
| Tensions phase A et B | Oui | Non |
| Tension d'alimentation | Oui | Non |
| Historique des excitations / PWM | Oui | Non |
| États récurrents, poids, gradients | Oui | Non |
| Angle réel AS5600 et dérivées de référence | Non | Oui |
| Erreur angulaire réelle | Non | Oui |
| Déplacement estimé et confiance | Produit | Reçoit |
| Effort, douleur, fatigue, capacité | Produit | Reçoit |
| Consigne | Reçoit | Produit dès S2 |
| Récompense | Reçoit | Calcule |
| Niveau de maturation | Reçoit | Attribue |
| Température moteur | Oui | Non dans le protocole nominal |

Le parent ne fournit pas de correction angulaire réelle ni d'étiquette mécanique brute à l'enfant dans le protocole nominal. Des traces électriques peuvent être collectées dans un canal d'instrumentation de qualification distinct, sans être accessibles à l'algorithme parental. Cela préserve le cloisonnement sans interdire le diagnostic technique.

Un MCU parental distinct (ESP32-C3/C6 candidat) est une option privilégiée à étudier, non une décision matérielle définitive. Il possède l'AS5600 et la commande parentale ; une liaison UART candidate ne transporte que le contrat public. Sur MCU partagé, la possession exclusive du périphérique par le parent, le graphe de dépendances sans accès enfant au pilote AS5600, les interfaces de données et les tests de non-fuite sont obligatoires. Cette séparation logicielle n'est pas une isolation matérielle contre un code arbitraire.

### 2.0 Contrat éducatif à spécifier (ARCH-07)

| Sens | Messages minimaux | Contraintes |
|---|---|---|
| Parent → enfant | Début/fin d'expérience, consigne optionnelle, récompense, niveau autorisé | Identifiant d'expérience, numéro de séquence, validité temporelle, échelle entière documentée |
| Enfant → parent | Résultat estimé, état d'exécution, perceptions et confiance | Identifiant corrélé, indicateur de validité, aucune mesure électrique brute |
| Protection → banc | Inhibition / défaut | Canal prioritaire indépendant de la récompense |

Spécifier unités, bornes, version de protocole, délais, doublons, perte de liaison, redémarrage, récompenses différées et rejet des messages périmés. Une récompense dupliquée ne doit pas provoquer une seconde mise à jour. La consigne absente de S1 n'est pas une consigne nulle. L'angle réel, les poids et les gradients restent interdits sur le canal éducatif ; les journaux de qualification sont séparés et inaccessibles aux algorithmes pendant l'expérience. Tester ces invariants, y compris les erreurs de protocole.

### 2.1 En exploitation

Le parent éducatif disparaît ; le superviseur opérationnel demeure. Ces deux rôles ne doivent pas être confondus. L'interface opérationnelle transmet des consignes et des perceptions synthétiques, non les échantillons électriques. Le superviseur n'est pas dans la boucle électrique rapide.

## 3. Développement en quatre strates

Les trois premières strates forment le développement individuel. S4 est une phase d'intégration ultérieure. Les strates définissent les objectifs éducatifs ; les niveaux définissent les capacités temporairement accessibles. Les poids et compétences acquises sont conservés entre les strates. Il faut vérifier leur rétention et limiter l'oubli catastrophique.

| Strate | Liberté géométrique | Courant | Rôle parental | Finalité |
|---|---|---|---|---|
| S1 — Embryon | Très restreinte, progressive | Faible | Stimulation, observation, récompense | Réciprocité sensorimotrice |
| S2 — Enfance | Libérée progressivement | Toujours limité | Consigne, stimulation et récompense | Maîtrise géométrique volontaire |
| S3 — Maturité | Enveloppe nominale | Libéré progressivement | Consignes, perturbations et récompense | Maîtrise dynamique et énergétique |
| S4 — Intégration | Enveloppe du système assemblé | Nominal admissible | Évaluation individuelle et collective | Adaptation aux couplages mécaniques |

### 3.1 S1 — Embryon : découverte libre, accompagnée et récompensée

Aucune consigne angulaire explicite. Le choix des actions est libre dans une enveloppe géométrique et énergétique fortement limitée. Le parent intervient dès cette strate : il ne se contente pas d'observer.

Le moteur parental déplace légèrement l'axe de l'enfant. Celui-ci reçoit une réponse électrique induite et découvre qu'il peut à son tour produire une excitation et une conséquence mécanique. Le dialogue est d'abord physique, non linguistique ou numérique.

Expériences proposées :

1. Exploration spontanée à faible énergie.
2. Déplacements externes dans les deux sens, à différentes vitesses.
3. Alternance stimulation, attente, réaction spontanée et récompense.
4. Sollicitation pendant excitation, résistance et relâchement contrôlés.
5. Accompagnement physique d'un mouvement initié par l'enfant.
6. Retrait de l'assistance et reproduction autonome.

Le parent récompense les découvertes utiles, les réponses mécaniques pertinentes, la reproductibilité, les transformations inverses et la réduction de la dépendance à l'assistance. Une nouveauté aléatoire ou un mouvement produit uniquement par le parent ne suffit pas à démontrer une compétence.

Le réseau peut exploiter des régularités prédictives entre actions et perceptions ; un objectif auxiliaire de prédiction est une piste, pas une topologie ou une loi d'apprentissage déjà choisie. Le parent ne fournit pas la géométrie réelle au réseau. Une représentation interne cyclique ou continue est une hypothèse à vérifier, et non une propriété garantie.

Critères de sortie proposés : réponses reproductibles à une stimulation, mouvement autonome observable, discrimination de transformations opposées, comportement stable et capacité à reproduire une expérience sans assistance.

**Critères mesurables S1 (ARCH-06).** Avant chaque campagne, fixer le nombre d'essais et les seuils à partir de Q3 : amplitude minimale détectable au-dessus de l'incertitude angulaire, proportion de mouvements autonomes, taux de distinction des directions opposées, erreur de répétition et taux de réussite sans assistance. Comparer à une politique aléatoire sous la même enveloppe et à un essai sans action enfant. Évaluer sur des stimuli non utilisés pendant l'entraînement, avec poids figés. Une découverte n'est retenue que si son effet est reproductible et attribuable à l'enfant. Aucune valeur de seuil n'est validée à ce stade.

### 3.2 S2 — Enfance : introduction de la consigne

Le parent introduit une intention explicite, tout en conservant une faible puissance. Il augmente progressivement l'amplitude accessible. Le réseau apprend à associer la consigne à ses propres actions et à évaluer le résultat perçu.

Progression candidate : reproduire un mouvement, revenir vers un état antérieur, respecter une direction, réaliser une amplitude, composer des déplacements, généraliser à une consigne inédite, exécuter malgré une perturbation admissible.

La consigne doit disposer d'une convention externe commune (signe, unité, origine relative, tolérance) sans imposer au réseau sa représentation interne. Les degrés peuvent rester une unité d'interface ou de qualification ; ils ne sont pas nécessaires aux calculs internes.

Critères de sortie : respect de consignes variées, justesse du déplacement estimé, répétabilité dans les deux sens, exécution sans assistance mécanique et maintien des acquis S1.

### 3.3 S3 — Maturité : libération énergétique

Une fois la maîtrise géométrique acquise, le parent libère progressivement le courant admissible. L'enfant apprend les conséquences de la puissance supplémentaire : vitesse, accélération, inertie, dépassement, oscillations, échauffement, variations de charge et récupération.

Le courant disponible n'est pas un courant à consommer systématiquement. Le réseau apprend à exploiter la capacité nécessaire à la consigne. Il doit continuer à rapporter les contraintes et la confiance de ses perceptions, sans transformer la douleur en objectif autonome d'évitement.

Critères de sortie : exécution dans l'enveloppe nominale, perceptions suffisamment fiables, tenue aux perturbations admissibles, intégrité préservée et fonctionnement sans parent.

### 3.4 S4 — Intégration : chaînage

Plusieurs actionneurs déjà développés sont assemblés, par exemple dans un bras à trois ou quatre articulations. Les charges, l'inertie, la gravité et les mouvements des voisins modifient les contraintes locales ; le couplage mécanique est bidirectionnel.

Chaque actionneur conserve son périmètre : exécuter sa propre consigne et transmettre ses propres perceptions. Il peut relayer les informations synthétiques de ses enfants directs, sans interpréter leur signification globale ni choisir leurs objectifs. La topologie de communication peut suivre la chaîne mécanique, mais le routage des consignes et la coordination appartiennent au superviseur.

Hypothèse : une compétence individuelle peut être réutilisée lors de l'intégration, avec adaptation complémentaire plutôt que réapprentissage complet. La stabilité collective, l'absence de compensations oscillantes et la généralisation à une nouvelle charge devront être qualifiées.

## 4. Maturation par niveaux et récompenses

### 4.1 Principe de récompense

La récompense parentale est présente dans toutes les strates, y compris S1. Elle oriente l'enfant vers l'autonomie plutôt que vers la répétition indéfinie de compétences déjà acquises.

**À partir de S2 : 80 % de la récompense est réservée au respect de la consigne individuelle ; 20 % reste disponible pour la qualité de réalisation et la contribution globale.** En S1, sans consigne explicite, la composante principale évalue l'objectif développemental de découverte utile. Cette transposition du ratio à S1 est une proposition à confirmer.

```text
R = 0,8 × R_local + 0,2 × R_global
```

Les composantes sont normalisables en entier. Exemple candidat : chacune dans [0, 10000], puis `R = (80 * R_local + 20 * R_global) / 100`, avec intermédiaire suffisamment large et règle d'arrondi définie. Les bornes, la cadence et l'association temporelle à une expérience restent à fixer.

| Strate | Composante principale | Composante complémentaire |
|---|---|---|
| S1 | Découverte sensorimotrice pertinente | Reproductibilité, autonomie, coût si observable |
| S2 | Respect de la consigne | Qualité de trajectoire et perception rapportée |
| S3 | Respect de la consigne | Stabilité, rapidité, sobriété, robustesse |
| S4 | Respect de la consigne individuelle | Contribution au résultat collectif |

La justesse des perceptions rapportées doit être évaluée. La répartition détaillée des 20 % n'est pas arrêtée. Un bonus qualitatif peut être conditionné à un résultat minimal pour éviter qu'un agent immobile soit récompensé pour sa seule sobriété.

**Cloisonnement :** le parent ne voit pas le courant, la tension ni la consommation interne. Il ne peut donc pas récompenser directement une énergie mesurée sans disposer d'une mesure externe indépendante explicitement autorisée. Le rapport d'effort de l'enfant ne constitue pas à lui seul une vérité terrain. Le couple parental ou une instrumentation mécanique externe peuvent contribuer à la qualification. Les critères non observables restent à définir plutôt qu'à supposer disponibles.

Les protections absolues ne font pas partie d'un compromis de récompense : aucun gain ne doit autoriser une violation de sécurité.

### 4.2 Niveaux candidats

| Niveau | Strate | Géométrie accessible | Courant accessible |
|---:|---|---:|---:|
| 0 | S1 | 1 % | 10 % |
| 1 | S1 | 2 % | 10 % |
| 2 | S1 | 5 % | 10 % |
| 3 | S2 | 10 % | 10 % |
| 4 | S2 | 25 % | 10 % |
| 5 | S2 | 50 % | 10 % |
| 6 | S2 | 100 % | 10 % |
| 7 | S3 | 100 % | 25 % |
| 8 | S3 | 100 % | 50 % |
| 9 | S3 | 100 % | 75 % |
| 10 | S3 | 100 % | 100 % |
| 11+ | S4 | Selon assemblage | Selon assemblage |

Ces chiffres sont uniquement illustratifs. 100 % désigne l'enveloppe qualifiée du système, pas les limites destructives du composant. Le courant minimal doit permettre un mouvement observable et vaincre les frottements. Les limites géométriques doivent être définies en termes d'amplitude réelle sur le banc, notamment si l'axe peut tourner librement.

### 4.3 Promotion et validation

Un niveau est acquis par démonstration de compétences, non par durée ou récompense cumulée. Le parent calcule une moyenne normalisée sur un ensemble d'expériences diversifiées et vérifie les critères de passage. Un exemple discuté est 90 % sur 100 expériences ; ces deux valeurs ne sont pas des exigences validées.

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

Le parent attribue le niveau ; la couche déterministe de maturation impose les limites. La contrainte angulaire réelle est appliquée par le banc parental instrumenté, sans fournir l'angle réel à l'enfant. Une limitation du courant doit être indépendante des sorties du réseau. Les mécanismes de limitation doivent être qualifiés avant exploration.

### 4.4 Maturation sensorielle et motrice indépendante

Les autorisations d'action (amplitude, durée, courant, modes de pont, géométrie) et les ressources d'observation (historique, cadence, résolution, mémoire) sont deux axes distincts. Une phase d'observation passive sous stimulation parentale, action enfant inhibée, est candidate. La sécurité observe toujours les mesures nécessaires, indépendamment des restrictions sensorielles de l'enfant. Une augmentation des ressources n'est pas supposée améliorer l'apprentissage : la comparer à ressources constantes.

Pour chaque promotion, enregistrer une fiche préalable avec scénarios, taille d'échantillon, seuils et règles de décision : récompense moyenne et dispersion, réussite sur essais inédits, rétention des acquis, robustesse et respect des limites. Les seuils S2/S3 portent notamment sur erreur angulaire, réussite, temps, confiance et perturbations admissibles ; S4 reste différé. Évaluer hors entraînement, sans modification des poids. Un défaut critique interdit la promotion indépendamment du score.

## 5. Perceptions et contrat opérationnel

Les perceptions sont des estimations fonctionnelles, non des sentiments ou des décisions. Elles doivent être qualifiées par rapport à des observations indépendantes. Une valeur inconnue ou peu fiable doit pouvoir être signalée comme telle.

| Perception | Signification | Temporalité indicative |
|---|---|---|
| Déplacement | Variation mécanique estimée depuis une origine relative | Rapide |
| Vitesse | Évolution du déplacement | Rapide |
| Effort | Sollicitation physique estimée, pas nécessairement proportionnelle au courant | Rapide |
| Douleur | Indice de contrainte potentiellement dommageable (nociception fonctionnelle) | Rapide ou persistante |
| Fatigue | Dégradation temporaire des capacités, notamment thermique | Lente |
| Récupération | Retour vers l'état nominal | Lente |
| Capacité | Enveloppe fonctionnelle encore disponible | Selon état |
| Confiance | Fiabilité estimée et validée des perceptions | Selon état |
| État d'exécution | En cours, terminé, non atteint, interrompu, indéterminé | Événementiel |

### 5.1 Effort, douleur et fatigue

L'effort normal n'est pas nécessairement une douleur. La douleur informe d'une contrainte excessive ou inhabituelle, notamment choc, blocage ou surintensité. La fatigue est cumulative : historique énergétique, température, durée d'utilisation et récupération.

Un moteur pas à pas alimenté à courant limité peut se bloquer sans surintensité détectable ; le courant seul ne suffit pas à identifier un blocage. Le réseau doit exploiter les signatures temporelles, l'état des ponts, la tension et les courants. La nature précise d'un obstacle (pierre, objet, butée) ne peut pas être déduite automatiquement d'une perturbation électrique.

Les pertes Joule des deux phases peuvent servir de grandeur auxiliaire : `P_J = R_A * I_A² + R_B * I_B²`. Elles ne représentent ni la consommation totale ni directement la température. Leur intégration entière est envisageable ; il faudra prendre en compte la dissipation, l'évolution des résistances et les conditions thermiques. Il n'est pas obligatoire de faire apprendre au réseau un calcul déterministe connu.

**Statut scientifique (ARCH-04).** Le parent ne possède aucun signal direct pour superviser douleur, effort ou fatigue. Une récompense mécanique peut indirectement favoriser des représentations liées aux contraintes si celles-ci influencent la performance ; elle ne garantit ni leur émergence, ni leur identification sémantique. Une perception annoncée doit être testée sur des perturbations et états thermiques contrôlés, par instrumentation de qualification distincte. I²t, NTC et références de charge peuvent servir de comparateurs, pas d'étiquettes parentales cachées ni de substituts imposés aux perceptions apprises. Autoriser un état « non identifié » ; aucune perception apprise ne remplace la protection déterministe.

### 5.2 Réaction locale et interprétation supérieure

| Situation | Action locale | Remontée |
|---|---|---|
| Normale | Exécuter la consigne | Résultat et perceptions utiles |
| Alerte | Continuer dans l'enveloppe autorisée, sans redéfinir la tâche | Alerte et état estimé |
| Critique | Déclencher une limitation ou une mise en état sûr déterministe | Événement critique prioritaire |

L'état sûr dépend du montage mécanique : couper le courant n'est pas nécessairement sûr pour un axe portant une charge. Il devra être défini avant les essais et l'intégration. Prévoir également le traitement de la perte de communication, de la consigne périmée et du défaut matériel. Aucun comportement protecteur appris ne remplace la protection indépendante.

### 5.3 Interface logique candidate

En exploitation, une consigne contient au minimum un identifiant et un déplacement relatif signé. Le retour contient l'identifiant correspondant, le déplacement estimé, l'état d'exécution et les perceptions pertinentes. Les unités, échelles entières, délais, validités, événements et règles de reprise devront être spécifiés séparément.

Exemple illustratif (pas un schéma de protocole validé) :

```json
{
  "command_id": 42,
  "requested_displacement": 3000,
  "estimated_displacement": 2450,
  "execution_state": "incomplete",
  "pain": 7000,
  "fatigue": 1800,
  "confidence": 9200
}
```

Les nombres illustrent un encodage entier ; ils ne constituent ni des mesures ni des échelles définitivement retenues. Une perception de confiance ne doit pas être interprétée comme une probabilité calibrée avant qualification.

Le réseau de communication est événementiel pour les changements significatifs et alertes, complété si nécessaire par une télémétrie périodique lente. Les données électriques brutes restent privées. Le chaînage pourra être étudié avec TWAI/CAN classique ou une autre liaison appropriée ; le bus et sa topologie ne sont pas figés.

## 6. Environnement physique du POC — synthèse

Le référentiel matériel autonome est [Architecture matérielle du POC NeuraBeWI v0.3](hardware/architecture.md). Il constitue la source de référence pour la nomenclature, les circuits, les calculs électriques, les alimentations, les protections et la qualification HW-01 à HW-13. Dans le dépôt local, ce document général occupe `docs/architecture.md` et le référentiel matériel `docs/hardware/architecture.md`.

| Domaine | Synthèse de l'architecture retenue |
|---|---|
| Calcul | ESP32-P4, RISC-V et XespV ; Xtensa hors périmètre initial |
| Actionneur enfant | NEMA17 bipolaire, deux HR8833 avec ponts internes parallèles, un circuit par phase |
| Perceptions enfant | Courants et tensions signés des deux phases, tension du bus, température moteur et historique des excitations |
| Instrumentation | INA240A1 pour les courants ; ADS1115 différentiel réservé aux tensions de phase ; NTC pour la température |
| Référence parentale | AS5600, inaccessible au réseau enfant |
| Énergie | Logique 3,3 V et alimentation moteur de laboratoire indépendante CV/CC ; masse commune maîtrisée |
| Protection | Enveloppe déterministe indépendante du réseau et de la récompense |

Le banc reste à qualifier. Les tensions moteur, cadences, limites thermiques et protections effectives ne sont pas présumées validées. La température est désormais une observation de l'enfant ; le parent ne reçoit que ses perceptions synthétiques. Le canal de diagnostic indépendant peut enregistrer les mesures nécessaires à la qualification.

### 6.1 Banc éducatif et stimulation physique

Le second actionneur parental, sa commande conventionnelle (TMC2209 candidat), son accouplement désaccouplable et la maîtrise des contraintes mécaniques restent des éléments à concevoir et qualifier séparément. Le référentiel matériel v0.3 fixe essentiellement le banc enfant et ses capteurs ; il ne valide pas encore cette mécanique parentale.

L'accouplement ajoute de l'inertie, des frottements et éventuellement du couple de détente. Une commande parentale en boucle ouverte ne mesure pas directement le couple. Le montage doit permettre des sollicitations contrôlées puis une validation enfant seul, avec retrait physique de l'assistance. Un couplemètre ou un couplage élastique instrumenté demeure une option expérimentale. Le PC sert à la supervision, au diagnostic et à la qualification, jamais à la mise à jour des poids de l'enfant.

### 6.2 Limite fondamentale d'observabilité

Un réseau neuronal ne peut pas reconstruire une information absente des signaux disponibles. À vitesse nulle, la force électromotrice de mouvement disparaît. Il faudra étudier les informations inductives et les réponses aux excitations compatibles avec les limites imposées. Pour un moteur hybride typique de 200 pas/tour, les signatures électriques peuvent se répéter tous les 7,2° mécaniques (50 périodes par tour), voire présenter des ambiguïtés supplémentaires. Ce chiffre est à vérifier pour le moteur réel.

L'estimation d'une position absolue unique sur un tour n'est donc pas présumée possible. Le POC porte d'abord sur le déplacement relatif, la continuité temporelle et la détection des pertes de confiance. La reprise après coupure ou mouvement externe non observé est un cas ouvert.

**Point d'arrêt Q3 (ARCH-12).** Mesurer les distributions de signatures électriques selon position, direction, vitesse, charge et excitation, avec répétitions et référence AS5600 indépendante. Tester courant seul, tension seule et combinaison, avec historique disponible à l'enfant. Quantifier bruit, résolution effective, séparabilité sur données inédites et ambiguïtés ; un décodeur de référence hors ligne peut tester l'information disponible sans être intégré à l'enfant. Définir les seuils avant les essais. Si l'information nécessaire à une compétence est insuffisante, ajuster l'instrumentation ou réduire explicitement la compétence visée et requalifier. Ne pas ouvrir l'apprentissage moteur de cette compétence sur la seule promesse d'un réseau plus complexe. Les primitives neuronales peuvent être développées en parallèle.

## 7. Architecture numérique : arithmétique entière native

### 7.1 Décision

Les perceptions, activations, synapses, états, récompenses, commandes et mécanismes de plasticité sont conçus en arithmétique entière. Aucun flottant n'est imposé à la chaîne embarquée. L'apprentissage entier n'est pas en soi une garantie de convergence ; il faut spécifier les échelles et les mises à jour. Le flottant n'est pas intrinsèquement nécessaire et ne crée aucune information supplémentaire. Une référence numérique sur PC peut servir à la qualification, sans participer à l'éducation opérationnelle ni imposer du FP32 à l'enfant.

### 7.2 Formats candidats

| Grandeur | Format initial à qualifier |
|---|---|
| ADC / référence angle | Entiers bruts, généralement 12 bits selon périphérique et configuration |
| Courant et tension centrés | INT16 après calibration et mise à l'échelle |
| Synapses actives | INT16, Q1.15 candidat |
| Activations | INT16 avec échelle adaptée |
| État neuronal | INT16 ou INT32 |
| Produit INT16 × INT16 | INT32 |
| Somme de produits | INT64 de référence ou accumulateur matériel dimensionné |
| Biais | Échelle compatible avec l'accumulation |
| Poids maîtres | INT32, éventuellement INT64 si nécessaire |
| Gradients / corrections / résidus | INT32 ou INT64 selon algorithme |
| Récompense | Entier normalisé |
| Horodatage | UINT64 ou compteur adapté |
| Commande | Entier signé vers PWM et état de pont |

Q1.15 couvre [-1, 1-2^-15] avec un pas de 2^-15 ≈ 3,052e-5. Q1.31 a un pas de 2^-31 ≈ 4,657e-10, mais la même plage normalisée. Les poids ne sont pas présumés tous bornés à cette plage ; choisir les formats, échelles et limites en fonction des besoins. L'avantage du FP32 est notamment sa plage dynamique et son échelle variable, pas une supériorité intrinsèque de précision pour des valeurs bornées. Les mesures entières peuvent être conservées sans conversion flottante mais exigent toujours calibration, centrage et conditionnement.

Une mise à jour de 0,00001 serait perdue par arrondi direct en Q1.15. Un poids maître à haute précision ou un résidu de mise à jour peut l'accumuler jusqu'à modifier la synapse active. L'inférence reste INT16 vectorisée ; la plasticité utilise une précision distincte. Prévoir un mécanisme cohérent de publication des poids actifs entre cycles pour éviter une inférence sur des poids partiellement modifiés.

### 7.3 Primitives à qualifier

- Addition, multiplication, produit scalaire, opérations matricielles, MAC.
- Accumulation, changement d'échelle, décalages, arrondis signés et saturation explicite.
- Biais, activations (linéaire saturée et autres candidates), dérivées si nécessaires.
- Accumulation des corrections synaptiques, conversion poids maître/actif.
- Gestion des limites, alignement, blocs vectoriels et reste scalaire.
- Comportement bit à bit déterministe entre référence scalaire et kernels optimisés, selon la spécification retenue.

Deux produits maximaux `(-32768) * (-32768)` suffisent à dépasser `INT32_MAX` lorsqu'ils sont additionnés. Il faut donc borner la longueur des blocs d'accumulation ou employer une précision suffisante. En Rust, définir explicitement les règles d’accumulation et de débordement ; ne pas dépendre du profil de compilation ni d’une hypothèse non vérifiée concernant l’accumulateur XespV.

Exemple de référence scalaire, non noyau final :

```rust
// Q1.15 inputs and weights, Q30 bias. Truncation toward zero.
// None means invalid dimensions or accumulator overflow.
fn neuron_q15(inputs: &[i16], weights: &[i16], bias_q30: i32) -> Option<i16> {
    if inputs.len() != weights.len() {
        return None;
    }
    let mut acc = i64::from(bias_q30);
    for (&x, &w) in inputs.iter().zip(weights.iter()) {
        let product = i64::from(x) * i64::from(w);
        acc = acc.checked_add(product)?;
    }
    let scaled = acc / 32768;
    Some(scaled.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16)
}
```

La politique d'arrondi de référence n'est pas encore arrêtée. Un changement vers l'arrondi au plus proche devra être reproduit dans les kernels vectoriels et les tests. Les extrêmes, les signes, les égalités à mi-pas et les saturations doivent être testés.

**Contrat numérique (ARCH-01/02).** Toute primitive précise ses échelles, bornes, largeur des intermédiaires, arrondi, saturation et comportement sur erreur. La référence ci-dessus choisit la troncature vers zéro et rejette un débordement d'accumulation ; ce choix est celui de l'exemple, non un format global imposé. Interdire les conversions tronquantes non justifiées et les débordements dépendant du profil debug/release. Tester les deux profils, longueurs incohérentes, vecteurs vides, signes, extrêmes et accumulation des corrections sous le LSB. Les kernels optimisés doivent reproduire le contrat scalaire. Le code illustratif reste à intégrer et tester.

## 8. Moteur neuronal et plasticité locale

### 8.1 Modèle de calcul

Le moteur doit pouvoir expérimenter des réseaux compacts, récurrents, clairsemés ou modulaires, sans devenir un framework universel. Le neurone élémentaire réalise `y = f(b + Σ x_i w_i)`. Une récurrence candidate est `h_t = f(W_x x_t + W_h h_(t-1) + b)`. Une GRU est une option comparative, non une exigence.

Entrées candidates : courants, tensions, alimentation, historique des actions, temps ou caractéristiques temporelles, consigne lorsqu'elle existe. Sorties : excitations signées des phases, état estimé, perceptions et confiance. La consigne absente de S1 doit être représentable sans ambiguïté. La température moteur mesurée par la NTC fait partie des observations de l’enfant. Les mesures parentales ne font jamais partie des entrées enfant.

Des groupes fonctionnels à temporalités distinctes pourraient limiter le coût : boucle sensorimotrice rapide, mémoire du mouvement, perceptions lentes de fatigue et de récupération. Une architecture partagée à sorties multiples est également candidate. Ne pas fixer le nombre de neurones avant les benchmarks et les essais d'apprentissage.

### 8.1.1 Espace d'action (ARCH-11)

Pour chaque phase, l'interface physique offre excitation positive, négative, roue libre et freinage/recirculation lente (voir hardware). Le réseau peut à terme exploiter ces quatre états, avec amplitude/durée autorisées ; la représentation des sorties (état discret et rapport cyclique, ou autre encodage) reste à comparer. La couche d'exécution traduit les actions en commandes électriques synchronisées, sans séquence de commutation conventionnelle cachée. Elle impose les bornes, transitions sûres et arrêt indépendant. Tester d'abord les actions manuellement, puis les ouvrir progressivement. L'enfant ne peut ni modifier directement les registres de puissance hors interface ni contourner les protections.

### 8.1.2 Temporalités (ARCH-05)

Distinguer commutation, réponse électrique, mouvement, récompense et thermique. Les observations portent un horodatage et une validité ; ne pas assimiler une valeur répétée à une nouvelle acquisition. Comparer mémoire rapide/lente, constantes de temps distinctes et plasticité à cadence séparée, sans figer la structure. Mesurer coût et conservation d'information à chaque échelle.

### 8.2 Apprentissage

L'enfant effectue localement les mises à jour de ses synapses à partir de ses propres observations, de ses actions et des récompenses reçues. Le parent ignore les paramètres, gradients et historique des excitations. La récompense doit être associée à une expérience identifiable, notamment lorsque sa réception est différée.

Le choix de l'algorithme reste ouvert : apprentissage par renforcement, prédiction auto-supervisée auxiliaire, règles locales de plasticité, méthodes à traces d'éligibilité ou autres approches compatibles avec les contraintes embarquées. Il ne faut pas présumer qu'un simple signal de récompense suffit à entraîner un réseau récurrent quelconque. Attribution temporelle du crédit, exploration, stabilité, convergence, mémoire nécessaire et conservation des acquis constituent les principaux sujets de recherche.

Un critic asymétrique disposant de l'angle réel a été évoqué auparavant comme inspiration ; sa version classique ne respecte pas nécessairement notre frontière actuelle si elle exige l'accès aux états/actions internes de l'enfant. Ne pas adopter cette architecture sans démontrer sa conformité au cloisonnement. Aucun critic parental ne doit calculer les gradients ou les nouveaux poids enfant.

L'apprentissage doit être activable uniquement en mode éducatif. Prévoir sauvegarde versionnée des poids et de l'état d'apprentissage, reprise contrôlée, intégrité, compatibilité de format et possibilité de restaurer un état qualifié. Les règles de sauvegarde et de retour arrière sont à définir, sans écriture flash à chaque cycle.

### 8.3 Auto-supervision et simulation (ARCH-03/10)

Comparer récompense seule et récompense avec objectif prédictif local : prédire une observation future (p. ex. courant) depuis observations, état et action, puis utiliser l'erreur lorsque la mesure réelle devient disponible. Cette erreur ne nécessite ni angle réel ni intervention du parent. Ne pas imposer une loi de plasticité ou la prédiction comme objectif principal ; mesurer son apport et vérifier qu'une bonne prédiction électrique implique ou non une compétence mécanique.

La simulation sur hôte est autorisée pour tester les primitives, les interfaces et la plasticité sur tâches élémentaires. Le scénario de référence reste l'enfant initialisé sans connaissance moteur, apprenant sur le banc. Un préentraînement sur modèle moteur est une branche comparative facultative, clairement identifiée, avec poids et données de départ distincts ; il ne constitue pas un préalable au POC physique. Aucun transfert silencieux de poids simulés vers la campagne native.

## 9. Ressources et contraintes temps réel

Le P4 offre deux cœurs principaux RISC-V et des extensions vectorielles entières de type XespV. Le bilan parallèle mentionne 768 Kio de SRAM et des fréquences pouvant aller jusqu'à 400 MHz selon révision ; les caractéristiques exactes de la carte et les ressources effectivement disponibles devront être vérifiées sur documentation et matériel. Le P4 ne dispose pas de Wi-Fi intégré ; la carte Waveshare utilise une solution compagnon, dont la communication n'est pas nécessaire à la première boucle motrice.

Les chiffres idéalisés de 3,2 GMAC/s INT16 par cœur à 400 MHz (8 MAC supposés par cycle), 6,4 GMAC/s bicœur, ou 12,8 GMAC/s INT8 bicœur ne sont **pas des performances mesurées** ni des débits garantis par XespV. La largeur de registre ne suffit pas à démontrer ce débit. Vérifier instructions, accumulateurs, cadence, accès mémoire et gains effectifs. ESP-NN peut servir de référence pour les kernels existants.

### 9.1 Exemple de dimensionnement, sans engagement architectural

Réseau de 8 entrées, couches cachées 32 et 16, 4 sorties, récurrence dense sur la seconde couche :

- Connexions : 8×32 + 32×16 + 16×16 + 16×4 = 1 088.
- Neurones calculés : 52 ; biais : 52.
- Poids et biais INT16 homogènes : 2 280 octets (2,23 Kio), hors état et alignement. Avec biais INT32 : 2 384 octets (2,33 Kio).
- Poids maîtres INT32 des seules connexions : 4 352 octets (4,25 Kio), hors biais et autres états d'apprentissage.
- À 1 kHz : 1,088 MMAC/s pour les connexions, hors activations et apprentissage.

Un réseau GRU dense de 16 entrées, 64 états et 10 sorties nécessite approximativement 16 000 MAC par pas, soit 16 MMAC/s à 1 kHz. Une architecture clairsemée peut réduire ce coût, sous réserve de l'efficacité des kernels et du coût des index. Le nombre de neurones seul ne dimensionne pas le système.

### 9.2 Cadences candidates issues des échanges

| Fonction | Cadence initiale à mesurer |
|---|---|
| PWM | Fréquence ouverte ; 20–40 kHz ancienne hypothèse, comparer aussi des fréquences inférieures dans une enveloppe sûre |
| Acquisition rapide des courants | Cadence à qualifier ; ancien objectif agrégé de 80–160 kéch./s non validé |
| Tensions de phase | ADS1115 : cadence distincte, au plus 430 conversions/s par phase en alternance idéale ; voir référentiel matériel |
| Inférence sensorimotrice | 1–5 kHz |
| Perception rapide / douleur | 1–5 kHz ou selon observabilité |
| Fatigue / capacité lente | 10–100 Hz |
| Communication | Événementielle et/ou périodique lente |
| Protection critique | Indépendante et adaptée au délai physique maximal admissible |

Ces chiffres, initialement discutés sur S3, restent des hypothèses pour le P4. Les tensions filtrées sont acquises plus lentement que les courants ; une boucle neuronale rapide ne dispose donc pas nécessairement d’une nouvelle mesure de tension à chaque cycle. Les horodatages et l’âge des observations doivent être pris en compte. Pour les tensions, le front ALERT/RDY de l’ADS1115 fournit le repère de fin de conversion ; distinguer cet horodatage de la disponibilité après lecture I²C et des retards physiques du filtre et du convertisseur. Voir §8.1 du référentiel matériel. Un premier benchmark à 1 kHz est envisageable. Mesurer latences maximale et moyenne, jitter, mémoire, charge d'acquisition, synchronisation ADC/PWM, coût de plasticité, publication des poids et coexistence avec la communication. L'ordonnancement multicœur et les priorités doivent être définis après ces mesures ; l'apprentissage ne doit pas bloquer la boucle de commande.

## 10. Découpage logiciel proposé

Le projet est développé intégralement en Rust. Le cœur neuronal et ses primitives sont compatibles `no_std`, indépendants du HAL et testables sur hôte. L’intégration ESP32-P4 est séparée ; les versions des dépendances Rust, du HAL et les options de compilation seront figées à la qualification. Les noms ci-dessous désignent des responsabilités logiques, pas nécessairement des crates ou dépôts indépendants. Commencer par les primitives de synapse et de neurone, sans figer prématurément la topologie ni l’algorithme de plasticité.

| Brique | Responsabilité | Dépendances autorisées |
|---|---|---|
| `neural-math` | Primitives entières, référence scalaire, kernels XespV | Matériel de calcul seulement |
| `neural-core` | Topologie, états, inférence, activations | `neural-math` |
| `neural-learning` | Exploration, adaptation, plasticité, persistance | `neural-core`, récompenses |
| `actuator-core` | Acquisition, conditionnement, commande, perceptions | Moteur neuronal et périphériques |
| `actuator-safety` | Limites absolues, arrêt, défauts, enveloppes | Périphériques et politique déterministe ; indépendant du réseau |
| `development-supervisor` | Stimulation parentale, références, consignes, récompense, niveaux | Interface publique enfant et banc uniquement |
| `actuator-network` | Transport des consignes et perceptions | Contrat public uniquement |

Une séparation de la protection en brique dédiée est proposée pour rendre son indépendance vérifiable. ESP-NN sert de référence technique et comparative. Le cœur de production reste Rust ; une optimisation en assembleur encapsulée dans Rust peut être étudiée après validation du support XespV par la chaîne de compilation. Aucun noyau C lié n’est retenu sans révision explicite de cette décision. Commencer par Rust scalaire ; qualifier compilation, instructions, accumulateurs, alignement, équivalence et performances avant optimisation. Pas de TensorFlow Lite ni de framework générique imposé. Ne pas développer dès le départ un support Xtensa ou une portabilité universelle.

## 11. Plan de réalisation et qualification

Chaque étape a une sortie vérifiable. Les étapes matérielles et mathématiques peuvent avancer indépendamment. Aucun seuil de performance ci-dessous n'est réputé acquis.

| Étape | Travail | Critère de sortie |
|---|---|---|
| Q0 | Exécuter l’inventaire et les contrôles matériels du référentiel dédié | Inventaire vérifié, limites électriques documentées |
| Q1 | Qualifier le banc enfant selon HW-01 à HW-13 du référentiel matériel | Calibration, bruit, latence, synchronisation, protections et incertitudes mesurés |
| Q2 | Qualifier moteur parental, couplage, limites et désaccouplement | Stimulation répétable et sûre, contrôle indépendant de l'angle |
| Q3 | Caractériser observabilité à l'arrêt, faible vitesse, mouvement imposé, mouvement propre et blocage | Point d'arrêt : critères de séparabilité et incertitude mesurés ; décision documentée par compétence |
| Q4 | Référence entière Rust scalaire ; tests hôte des primitives et de la plasticité élémentaire | Contrat numérique, tests d’extrêmes en debug/release, absence de débordements non maîtrisés, résultats déterministes et tâches élémentaires reproductibles |
| Q4a | Après Q4 : optimisation XespV sur ESP32-P4 et benchmarks comparatifs | Équivalence bit à bit au contrat scalaire, compilation et performances mesurées ; conserver la référence scalaire si optimisation indisponible |
| Q5 | Moteur neuronal compact, états et boucle d'inférence | Exécution temps réel mesurée avec acquisitions et protections |
| Q6 | Plasticité entière locale et interface parent-enfant | Corrections faibles conservées, apprentissage reproductible sur tâches simples, cloisonnement démontré |
| Q7 | S1 : exploration et interaction précoce | Compétences sensorimotrices et reproduction autonome démontrées |
| Q8 | S2 : consignes et géométrie progressive | Précision, généralisation, justesse des perceptions, rétention |
| Q9 | S3 : puissance progressive | Robustesse, fatigue, douleur, intégrité et autonomie qualifiées |
| Q10 | Exploitation autonome sans capteur parental | Poids figés, exécution et perceptions validées, comportements dégradés sûrs |
| Q11 | S4 : actionneurs couplés | Stabilité collective, chaînage et contribution globale qualifiés |

La simulation moteur comparative facultative relève d’une campagne distincte (§8.3), après qualification des primitives nécessaires ; elle ne conditionne ni Q4a ni le scénario physique natif.

### 11.1 Campagnes discriminantes

- Comparer S1 sans stimulation parentale, S1 avec récompense, S1 avec récompense et stimulation mécanique ; isoler les facteurs autant que possible.
- Comparer maturation progressive à un apprentissage disposant dès le départ de l'enveloppe physique complète autorisée ; conserver les protections identiques.
- Évaluer sur des séquences différentes de celles d'entraînement ; séparer les résultats par direction, amplitude, vitesse, charge, perturbation et état thermique.
- Vérifier l'enfant désaccouplé du parent et avec la référence angulaire inaccessible à son réseau. La référence peut rester présente pour la mesure de qualification avant retrait opérationnel.
- Mesurer une référence conventionnelle (TMC2209 candidat et comptage des pas commandés) sur des consignes, charges et perturbations comparables, avec AS5600 indépendant. Documenter les différences de driver et d’enveloppe énergétique. Comparer aussi la détection de perte de pas si disponible et qualifiée. Le succès scientifique n’exige pas de dépasser la référence industrielle.
- Comparer récompense seule/auto-supervision, courant seul/courant et tension, maturation sensorielle/motrice et, si réalisée, branche native/préentraînée ; isoler les facteurs et conserver les protections.
- Tester explicitement saturation, blocage contrôlé, déplacement externe, perte de communication, perte de confiance, redémarrage, surcharge et défaut d'un capteur dans des conditions sûres.

### 11.2 Indicateurs à mesurer

Erreur de déplacement réelle et estimée, répétabilité, réussite de consigne, temps d'exécution, dépassement, qualité de trajectoire, énergie et température si mesurées par instrumentation autorisée, détection de contraintes (faux positifs/faux négatifs, délai), calibration de la confiance, taux de protection, progression des récompenses, nombre d'expériences nécessaires, rétention des acquis, mémoire, latence maximale et consommation CPU.

Les seuils d'acceptation restent à fixer après caractérisation. Ne pas revendiquer une précision inférieure à l'incertitude de la référence AS5600 sans instrumentation ou calibration adéquate.

### 11.3 Traçabilité expérimentale (ARCH-08/09)

Pour chaque campagne archiver localement : identifiant, hypothèse, protocole et seuils préenregistrés, révision firmware et dépendances, configuration matérielle et calibration, VM/CC, paramètres PWM/ADC, état mécanique et thermique initial, graines aléatoires, version et empreinte des poids initiaux/finaux, chronologie des actions/récompenses, événements de sécurité et résultats bruts. Horodatage monotone et corrélation parent/enfant avec incertitude de synchronisation ; séparer les canaux privés des messages publics. Définir un format de journal versionné, avec unités et validités. Les données de qualification et d'entraînement sont séparées ; conserver aussi les échecs et les arrêts. Comparer plusieurs initialisations lorsque possible et publier dispersion et incertitudes, pas seulement le meilleur essai.

## 12. État des décisions

| Sujet | État |
|---|---|
| Exécution locale, perception locale, décision supérieure | Retenu |
| Absence de PID comme mécanisme principal enfant | Retenu |
| Parent boîte noire, aucune donnée électrique ni synapse accessible | Retenu |
| Stimulation physique parentale et récompense dès S1 | Retenu |
| S1/S2/S3 puis intégration S4 | Retenu comme cadre développemental |
| Récompense 80 % consigne / 20 % réalisation globale | Retenu à partir de S2 ; adaptation S1 à préciser |
| Promotion selon compétences et pourcentage de récompense | Retenu comme principe ; seuils non arrêtés |
| Protection indépendante | Retenu |
| AS5600 réservé au parent | Retenu |
| P4/RISC-V/XespV, abandon Xtensa | Retenu |
| Chaîne neuronale entière, apprentissage local | Retenu comme orientation ; faisabilité à démontrer |
| INT16 actif, poids maîtres de précision supérieure | Candidats privilégiés |
| Q1.15, Q1.31 et règles d'arrondi | À qualifier |
| Topologie, nombre de neurones et algorithme de plasticité | Ouverts |
| Mesure de tension et observabilité électrique | Architecture matérielle retenue ; observabilité à démontrer |
| NTC | Observation enfant retenue ; calibration à qualifier |
| NEMA17, HR8833, shunts, alimentations | Architecture retenue dans le référentiel matériel ; limites effectives à qualifier |
| Couplage parental | À concevoir et qualifier ; encodeur solidaire de l’enfant même désaccouplé |
| MCU parental distinct / UART | Option privilégiée à étudier, non figée |
| Auto-supervision et temporalités multiples | Hypothèses comparatives |
| Préentraînement moteur simulé | Facultatif, branche séparée |
| Référence conventionnelle et traçabilité | Exigences de qualification |
| Rust et cœur neuronal `no_std` | Retenu |
| Développement local puis publication des résultats | Retenu |
| Échelles de consigne, récompense et perceptions | À définir |
| Fréquences, latences et budget mémoire | À mesurer |
| Communication et chaînage | À spécifier |
| Apprentissage continu en exploitation | Non retenu pour POC initial |
| ESP32-S31 et LA8318 BLDC | Différés |

## 13. Inspirations scientifiques et techniques

Les échanges ont identifié les pistes suivantes. Il s'agit d'une bibliographie de travail issue des discussions, non d'une revue systématique ou d'une vérification bibliographique nouvelle. Aucune publication citée ne suffit à démontrer la faisabilité ni la nouveauté de l'architecture complète.

- Robotique développementale et maturation artificielle : équipe Flowers de l'INRIA, Pierre-Yves Oudeyer, Adrien Baranes ; motivation intrinsèque, progression des compétences, SAGG-RIAC et SGIM-ACTS. https://flowers.inria.fr/active-learning/index.html ; https://arxiv.org/abs/1804.06819
- Développement prénatal et interactions corporelles : Hiroki Mori et Yasuo Kuniyoshi, travaux sur les comportements réflexes fœtaux et plateforme EMFANT. https://www.jstage.jst.go.jp/article/jrsj/28/8/28_8_1014/_article/-char/en ; https://www.isi.imi.i.u-tokyo.ac.jp/public/emfant/
- Découverte géométrique et contingences sensorimotrices : Alban Laflaquière et collaborateurs. https://pubmed.ncbi.nlm.nih.gov/29940487/ ; https://arxiv.org/abs/1810.01870
- Développement infantile et perception/action : *Sensorimotor Contingencies as a Key Drive of Development: From Babies to Robots*. https://doi.org/10.3389/fnbot.2019.00098
- Autonomie motrice distribuée et CPG : A. J. Ijspeert, revue de 2008. https://pubmed.ncbi.nlm.nih.gov/18555958/ ; contrôleur distribué de robot salamandre https://doi.org/10.3389/fnbot.2020.604426
- Apprentissage avec information privilégiée : *Asymmetric Actor Critic for Image-Based Robot Learning*. https://arxiv.org/abs/1710.06542 (inspiration seulement, voir §8.2).
- Arithmétique d'apprentissage entière : WAGE https://arxiv.org/abs/1802.04680 ; NITI https://arxiv.org/abs/2009.13108 (résultats sur tâches différentes du contrôle moteur récurrent par récompense).
- Estimation sensorless de moteurs pas à pas hybrides : https://doi.org/10.1049/iet-pel.2019.1128 (référence comparative, pas un algorithme imposé).
- Primitives Espressif : https://github.com/espressif/esp-nn ; https://github.com/espressif/esp-dl
- Chaînage et interactions : *Virtual Decomposition Control*, commande décentralisée de manipulateurs, apprentissage multi-agent et composition de compétences ; approfondissement bibliographique à réaliser avant S4.

## 14. Sources internes et portée du document

Ce référentiel consolide les discussions sur le contrôle neuronal sans PID, le développement embryonnaire, l'interaction parentale, le chaînage, la douleur/fatigue, les ressources ESP32 et le cloisonnement parent-enfant, ainsi que le bilan parallèle fourni le 6 décembre 2026 (`Texte collé(20261206-151121).txt`, « Bilan technique — Architecture neuronale embarquée pour actionneur autonome »).

Les décisions ultérieures de cloisonnement et de maturation priment sur les formulations antérieures contradictoires. Le passage au P4 et à l'apprentissage entier local remplace le premier scénario S3 avec optimisation des poids sur PC. L'inventaire de l'AS5600 du bilan parallèle n'autorise pas son usage comme entrée enfant. Les tensions de phase, absentes de cet inventaire, sont réintégrées car nécessaires à l'hypothèse embryonnaire.

La version 0.2 intègre le nom NeuraBeWI, le choix Rust, le développement local et la séparation documentaire du matériel décidés les 7 et 8 décembre 2026. Le référentiel matériel v0.1, contemporain de cette révision, remplaçait les anciennes hypothèses de câblage et de composants. Le [référentiel matériel courant v0.3](hardware/architecture.md) en constitue la suite actualisée.

Les valeurs chiffrées, formats, niveaux, cadences, critères, noms de modules et procédures présentés comme candidats ne sont pas des décisions irréversibles. Aucun essai électrique, benchmark ou entraînement n'a été réalisé pour établir ce document. Les caractéristiques matérielles et les références scientifiques devront être confirmées à leur étape de qualification.

## 15. Prochaine décision d'implémentation

Commencer par deux fondations indépendantes : (1) qualification de l'observabilité électromécanique et du banc parental, (2) qualification d'un moteur mathématique entier minimal, d’abord Rust scalaire sur hôte (Q4), puis optimisation RISC-V/XespV sur cible (Q4a). Construire ensuite une première boucle d'inférence et de plasticité locale, sans définir prématurément un grand réseau ou un framework universel.

La réussite du premier POC ne sera pas un nombre de neurones, mais la démonstration reproductible qu'un enfant, stimulé et récompensé par un parent qui ne voit que ses résultats, acquiert une maîtrise sensorimotrice exploitable sans référence mécanique externe.


## 16. Historique des révisions

- v0.2 : nom NeuraBeWI, Rust, développement local, séparation du matériel.
- v0.3 : corrections ARCH-01 à ARCH-12 issues de la contre-lecture du 8 décembre 2026 (`Texte collé(20261208-090344).txt`) et de notre arbitrage : contrat éducatif, critères de maturation, perceptions non garanties, auto-supervision candidate, simulation facultative, observabilité bloquante par compétence, arithmétique explicite, espace d'action, référence conventionnelle et traçabilité. Voir hardware v0.2 pour les exigences physiques. Aucun résultat expérimental ni choix d'algorithme ajouté.

- v0.4 : correction de l’ordre Q4/Q4a, distinction historique matériel v0.1 / référentiel courant v0.3, prise en compte du signal ALERT/RDY pour l’âge des observations. Aucun changement de périmètre ni résultat expérimental.
