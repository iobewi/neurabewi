# 1.1 Finalité et invariants

NeuraBeWI explore une organisation dans laquelle le robot choisit le mouvement à accomplir, tandis que l'actionneur apprend à le réaliser. Cette séparation doit permettre à chaque actionneur de maîtriser ses propres contraintes physiques et d'informer le système supérieur de son exécution.

## Finalité

Développer un actionneur capable d'exécuter de manière autonome une consigne physique, de construire une perception de sa propre exécution et de restituer cette perception à un système supérieur. La commande motrice et les perceptions sont acquises par apprentissage neuronal local, dans un environnement éducatif supervisé.

L'objectif n'est pas de construire un moteur intelligent qui choisit ses propres objectifs. L'actionneur possède une connaissance fonctionnelle de ses capacités et de ses limites, sans conscience subjective ni responsabilité décisionnelle globale. Le superviseur opérationnel décide de la finalité du mouvement et interprète les perceptions dans le contexte du robot.

La réussite du premier POC ne sera pas un nombre de neurones, mais la démonstration reproductible qu'un enfant, stimulé et récompensé par un parent qui ne voit que ses résultats, acquiert une maîtrise sensorimotrice exploitable sans référence mécanique externe.

## Invariants fonctionnels

- L'actionneur reçoit une consigne, l'exécute et rapporte ce qu'il perçoit de son exécution.
- Il détermine localement les excitations électriques nécessaires, sans PID ni séquence conventionnelle de commutation comme mécanisme principal de commande de l'enfant.
- Il ne redéfinit pas la consigne et ne déduit pas la nature ou la signification globale d'un obstacle.
- Il peut ajuster sa commande pour respecter la consigne dans son enveloppe autorisée. Une intervention protectrice locale est admise en situation critique.
- Les protections absolues sont indépendantes du réseau, de la récompense et de la communication (voir [sécurité](../04-materiel/09-securite.md)).
- La plasticité synaptique est locale pendant l'apprentissage ; le parent ne calcule ni ne transmet les poids de l'enfant.
- L'apprentissage est temporairement supervisé ; en exploitation initiale, les poids sont figés, sauf décision ultérieure explicitement qualifiée.
- L'AS5600 est une référence parentale temporaire, jamais une entrée sensorielle du réseau enfant.
- Le premier objectif expérimental est un déplacement angulaire relatif ; la géométrie interne doit autant que possible émerger des expériences, sans imposer une représentation sin/cos ni un modèle moteur au réseau.

## Inspiration biologique, sans extrapolation

Les réflexes spinaux et les générateurs de motifs moteurs illustrent la possibilité de produire des comportements moteurs organisés sans commande cérébrale permanente. Les contractions post-mortem peuvent aussi être de simples phénomènes d'excitabilité résiduelle : elles ne démontrent pas toutes un contrôle autonome. Notre analogie est fonctionnelle : dissocier exécution, perception et décision. Un CPG, adapté aux mouvements rythmiques, n'est pas imposé à ce POC de déplacement angulaire.
