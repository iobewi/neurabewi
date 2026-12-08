# 4.4 Alimentations et masses

Le moteur et les circuits de mesure ont des besoins électriques différents. Deux domaines d'alimentation permettent de couper la puissance tout en conservant le calcul et l'observation. Leur raccordement doit aussi maîtriser les retours de courant et l'énergie restituée par le moteur.

## Séparation des domaines

**Décision : deux domaines d'alimentation distincts.** Le rail positif moteur n'est pas relié au rail logique. La carte est alimentée par son entrée autorisée (USB 5 V ou autre entrée validée) et les capteurs par le rail logique 3,3 V. Ne pas injecter directement du 3,3 V dans un rail de la carte sans validation de son schéma.

## Bus moteur VM

Le bus moteur VM est alimenté par l'alimentation de laboratoire. Réglage initial proposé : 3,3 V pour mise en service prudente, puis 3,8 V après vérification des résistances et des courants ; limitation globale CV/CC jusqu'à 3 A proposée pour les deux phases. La consigne VM n'est pas figée. Ne pas autoriser 5 V à pleine excitation permanente sans protection individuelle qualifiée.

La limite de courant du laboratoire ne limite pas chaque bobinage : recirculation PWM, énergie stockée et condensateurs permettent des courants locaux supérieurs au courant du bus. Le passage en CC peut aussi faire chuter VM sous le seuil de fonctionnement du HR8833.

## Masses et chemins de retour

- Vérifier que la sortie moteur est flottante ; conserver les terres de protection.
- Réunir les références de masse par un point local maîtrisé ; séparer les chemins de retour de puissance et d'acquisition.
- Ne pas faire circuler le courant moteur dans le câble USB ni dans les pistes de masse analogiques.
- Vérifier les chemins de retour via USB, oscilloscope et Ethernet ; ne jamais déconnecter une terre de protection.
- Éviter la réalimentation parasite par les E/S lorsque l'un des domaines est éteint. Séquencement et protections à valider.
- Prévoir le découplage VM au plus près de chaque HR8833 (minimum 10 µF selon la fiche, page 13), ainsi qu'un réservoir et une protection contre l'énergie régénérée adaptés aux mesures (voir [conditions bloquantes](09-securite.md#conditions-bloquantes)). Une alimentation de laboratoire ordinaire n'absorbe pas nécessairement cette énergie.

Cette séparation des rails ne constitue pas une isolation galvanique. La logique doit rester opérationnelle lorsque la puissance est arrêtée.
