# 2.3 Perceptions et interface opérationnelle

Exécuter un mouvement et savoir ce qui s'est réellement passé sont deux capacités différentes. L'actionneur doit non seulement agir, mais aussi pouvoir estimer le déplacement obtenu, reconnaître une contrainte inhabituelle et informer le robot de la fiabilité de ses observations.

Par exemple, si un mouvement est interrompu par une résistance mécanique, le superviseur doit pouvoir connaître le résultat estimé et l'incertitude associée. Il lui appartient ensuite d'interpréter la situation et de décider de la suite.

## Mesures accessibles à l’enfant

L’enfant reçoit les codes bruts des voies INA240 A et B, du pont de mesure VM et du pont NTC. Le réseau utilise une mise à l’échelle entière en Q15 qui dépend de la résolution du SAR. Les codes invalides, périmés et manquants désactivent l’entrée correspondante.

Les observations ADS1115 servent à la caractérisation et à la qualification du moteur. Le parent dispose de l’angle de référence AS5600. Le Lab peut reconstruire les unités physiques pour le diagnostic et la configuration des protections.

## Les perceptions de l'actionneur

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

## Effort, douleur et fatigue

L'effort normal n'est pas nécessairement une douleur. La douleur informe d'une contrainte excessive ou inhabituelle, notamment choc, blocage ou surintensité. La fatigue est cumulative : historique énergétique, température, durée d'utilisation et récupération.

Un moteur pas à pas alimenté à courant limité peut se bloquer sans surintensité détectable ; le courant seul ne suffit pas à identifier un blocage. Le réseau doit exploiter les signatures temporelles, l'état des ponts, les codes du bus VM et des voies de courant. La nature précise d'un obstacle (pierre, objet, butée) ne peut pas être déduite automatiquement d'une perturbation électrique.

### Grandeurs physiques auxiliaires

Les pertes Joule des deux phases peuvent servir de grandeur auxiliaire : `P_J = R_A * I_A² + R_B * I_B²`. Elles ne représentent ni la consommation totale ni directement la température. Leur intégration entière est envisageable ; il faudra prendre en compte la dissipation, l'évolution des résistances et les conditions thermiques. Il n'est pas obligatoire de faire apprendre au réseau un calcul déterministe connu.

### Statut scientifique

Le parent ne possède aucun signal direct pour superviser douleur, effort ou fatigue. Une récompense mécanique peut indirectement favoriser des représentations liées aux contraintes si celles-ci influencent la performance ; elle ne garantit ni leur émergence, ni leur identification sémantique. Une perception annoncée doit être testée sur des perturbations et états thermiques contrôlés, par instrumentation de qualification distincte. I²t, NTC et références de charge peuvent servir de comparateurs, pas d'étiquettes parentales cachées ni de substituts imposés aux perceptions apprises. Autoriser un état « non identifié ».

### Qualification de la signification des perceptions

Une sortie non impliquée dans un objectif d'apprentissage peut rester arbitraire même si la commande réussit. Tester chaque perception séparément sur poids figés : déplacement contre AS5600, effort contre charge instrumentée, douleur contre perturbations contrôlées, fatigue contre historique thermique et énergétique, confiance contre erreurs observées, capacité contre réussites sous conditions variées. Ces comparateurs sont des références expérimentales, pas des étiquettes transmises à l'enfant. Définir les métriques et les seuils avant l'essai ; rapporter « non identifié » si la signification n'est pas établie.

## Réaction locale et interprétation supérieure

| Situation | Action locale | Remontée |
|---|---|---|
| Normale | Exécuter la consigne | Résultat et perceptions utiles |
| Alerte | Continuer dans l'enveloppe autorisée, sans redéfinir la tâche | Alerte et état estimé |
| Critique | Déclencher une limitation ou une mise en état sûr déterministe | Événement critique prioritaire |

La définition de l'état sûr et la primauté de la protection indépendante sur tout comportement appris relèvent de la [sécurité](../04-materiel/10-securite.md). Prévoir également le traitement de la perte de communication, de la consigne périmée et du défaut matériel.

## Interface opérationnelle candidate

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
