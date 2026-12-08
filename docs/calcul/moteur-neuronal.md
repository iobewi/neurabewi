# Moteur neuronal

## Modèle de calcul

Le moteur doit pouvoir expérimenter des réseaux compacts, récurrents, clairsemés ou modulaires, sans devenir un framework universel. Le neurone élémentaire réalise `y = f(b + Σ x_i w_i)`. Une récurrence candidate est `h_t = f(W_x x_t + W_h h_(t-1) + b)`. Une GRU est une option comparative, non une exigence.

Entrées candidates : courants, tensions, alimentation, température moteur (NTC), historique des actions, temps ou caractéristiques temporelles, consigne lorsqu'elle existe. Sorties : excitations signées des phases, état estimé, perceptions et confiance. La consigne absente de S1 doit être représentable sans ambiguïté. Les mesures parentales ne font jamais partie des entrées enfant.

Des groupes fonctionnels à temporalités distinctes pourraient limiter le coût : boucle sensorimotrice rapide, mémoire du mouvement, perceptions lentes de fatigue et de récupération. Une architecture partagée à sorties multiples est également candidate. Ne pas fixer le nombre de neurones avant les benchmarks et les essais d'apprentissage.

## Espace d'action (ARCH-11)

Pour chaque phase, l'interface physique offre excitation positive, négative, roue libre et freinage/recirculation lente (voir [table des modes HR8833](../materiel/puissance-hr8833.md#montage-parallèle-par-module)). Le réseau peut à terme exploiter ces quatre états, avec amplitude/durée autorisées ; la représentation des sorties (état discret et rapport cyclique, ou autre encodage) reste à comparer.

La couche d'exécution traduit les actions en commandes électriques synchronisées, sans séquence de commutation conventionnelle cachée. Elle impose les bornes, transitions sûres et arrêt indépendant. Tester d'abord les actions manuellement, puis les ouvrir progressivement. L'enfant ne peut ni modifier directement les registres de puissance hors interface ni contourner les protections.

## Temporalités (ARCH-05)

Distinguer commutation, réponse électrique, mouvement, récompense et thermique. Les observations portent un horodatage et une validité ; ne pas assimiler une valeur répétée à une nouvelle acquisition. Comparer mémoire rapide/lente, constantes de temps distinctes et plasticité à cadence séparée, sans figer la structure. Mesurer coût et conservation d'information à chaque échelle. Les cadences candidates sont dans [ressources temps réel](ressources-temps-reel.md#cadences-candidates).
