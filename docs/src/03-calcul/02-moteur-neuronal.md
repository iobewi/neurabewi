# 3.2 Moteur neuronal

Le moteur neuronal transforme les observations de l'enfant en actions électriques et en perceptions estimées. Il peut aussi conserver une mémoire des événements précédents, indispensable lorsque la signification d'une mesure dépend de son histoire.

## Modèle de calcul

Le moteur doit pouvoir expérimenter des réseaux compacts, récurrents, clairsemés ou modulaires, sans devenir un framework universel. Le neurone élémentaire réalise `y = f(b + Σ x_i w_i)`. Une récurrence candidate est `h_t = f(W_x x_t + W_h h_(t-1) + b)`. Une GRU est une option comparative, non une exigence.

Entrées candidates : courants, tensions, alimentation, température moteur (NTC), historique des actions, temps ou caractéristiques temporelles, consigne lorsqu'elle existe. Sorties : excitations signées des phases, état estimé, perceptions et confiance. La consigne absente de S1 doit être représentable sans ambiguïté. Les mesures parentales ne font jamais partie des entrées enfant.

Des groupes fonctionnels à temporalités distinctes pourraient limiter le coût : boucle sensorimotrice rapide, mémoire du mouvement, perceptions lentes de fatigue et de récupération. Une architecture partagée à sorties multiples est également candidate. Ne pas fixer le nombre de neurones avant les benchmarks et les essais d'apprentissage.

## Espace d'action

Pour chaque phase, l'interface physique offre excitation positive, négative, roue libre et freinage/recirculation lente (voir [table des modes HR8833](../04-materiel/03-puissance-hr8833.md#montage-parallèle-par-module)). Le réseau peut à terme exploiter ces quatre états, avec amplitude/durée autorisées ; la représentation des sorties (état discret et rapport cyclique, ou autre encodage) reste à comparer.

La couche d'exécution traduit les actions en commandes électriques synchronisées, sans séquence de commutation conventionnelle cachée. Elle impose les bornes, transitions sûres et arrêt indépendant. Tester d'abord les actions manuellement, puis les ouvrir progressivement. L'enfant ne peut ni modifier directement les registres de puissance hors interface ni contourner les protections.

## Temporalités

Distinguer commutation, réponse électrique, mouvement, récompense et thermique. Les observations portent un horodatage et une validité ; ne pas assimiler une valeur répétée à une nouvelle acquisition. Comparer mémoire rapide/lente, constantes de temps distinctes et plasticité à cadence séparée, sans figer la structure. Mesurer coût et conservation d'information à chaque échelle. Les cadences candidates sont dans [ressources temps réel](04-ressources-temps-reel.md#cadences-candidates).

## Contrat d'exécution et fraîcheur des observations

Spécifier pour chaque action le mode actif, le mode de recirculation pendant le PWM, le rapport cyclique, la durée, la granularité, les transitions autorisées et le comportement en cas de saturation ou d'inhibition. Journaliser l'action effectivement appliquée pour l'enfant (et non seulement sa demande), sans transmettre les mesures électriques au parent. Aucun séquenceur de pas n'est ajouté.

Pour chaque observation, fournir valeur, validité, âge et indicateur de renouvellement ou séquence. La représentation entière de ces métadonnées et le traitement des données périmées doivent être testés ; une mesure réutilisée ne constitue pas une nouvelle acquisition.
