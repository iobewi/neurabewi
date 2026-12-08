# 4.10 Sécurité et limites expérimentales

Au début de son éducation, le réseau peut produire des excitations inadaptées. Il doit pouvoir explorer sans que ces erreurs endommagent le moteur, le calculateur ou le montage mécanique. Une protection indépendante définit donc les limites à l'intérieur desquelles l'apprentissage est possible.

## Principes

- La sécurité est indépendante de la politique neuronale, de la récompense et de la communication.
- Aucun comportement protecteur appris, ni aucune perception apprise, ne remplace la protection déterministe indépendante.
- Les protections sont des prérequis, pas des objectifs de récompense.
- L'état sûr dépend du montage mécanique : couper le courant n'est pas nécessairement sûr pour un axe portant une charge. Il doit être défini avant les essais et l'intégration.
- La mise en service initiale est réalisée avec des excitations manuelles bornées, avant toute exploration autonome. L'exploration neuronale autonome n'est ouverte qu'après validation de l'enveloppe physique et des protections nécessaires.

## Arrêt physique

Exiger un arrêt physique accessible à l'opérateur, indépendant du MCU, coupant l'alimentation moteur et inhibant les commandes si nécessaire, en conservant la logique. Qualifier la coupure sous charge inductive, l'énergie résiduelle et l'état mécanique sûr ; couper VM seul ne garantit pas la disparition immédiate du courant. Réarmement explicite, sans redémarrage intempestif. Accessibilité de nSLEEP/nFAULT et circuit de coupure à vérifier. Les entrées à zéro désactivent les ponts mais ne suppriment pas instantanément le courant inductif.

## Surintensité, thermique et perte du MCU

Une protection individuelle de surintensité, avec temps de réaction et seuil qualifiés, est obligatoire avant toute exploration autonome ou stimulation mécanique parentale, conformément à HW-10. Les seuls essais de mise en service manuels à énergie bornée nécessaires à cette qualification suivent un protocole distinct, avec protections adaptées et arrêt physique déjà disponibles. Une solution analogique via INA240 et comparateurs à fenêtre est une option, non un choix figé. Une surveillance logicielle et une limitation PWM sont utiles mais ne constituent pas une protection matérielle indépendante. Ne pas compter sur l'OCP ou l'arrêt thermique interne du HR8833 pour protéger le moteur. Prévoir également la limitation thermique, la protection de surtension VM et la mise en sécurité en cas de perte du MCU.

## Conditions bloquantes

Avant stimulation parentale ou exploration autonome, qualifier un dispositif de maîtrise de l'énergie régénérée (réservoir et dispositif d'absorption/écrêtage dimensionné : TVS si appropriée, ou autre solution). Une TVS seule n'est pas une garantie ; vérifier seuil réel de clamp, courant, énergie, répétition, tolérances, tension admissible de l'étage de puissance et des autres composants. Mesurer VM lors des freinages, coupures, entraînement externe et défauts, y compris alimentation non réversible.

L'arrêt physique doit rester fonctionnel en cas de perte du MCU et ne pas créer de surtension dangereuse ; qualification à énergie limitée d'abord.

**HW-10 est bloquant** avant stimulation mécanique parentale ou exploration autonome. Les essais initiaux bornés nécessaires à la qualification sont distincts de l'exploration autonome ; protections adaptées et arrêt physique doivent être disponibles avant les essais énergétiques concernés.

## Limites géométriques et défauts

Distinguer la limite éducative attribuée par le parent de la limite mécanique absolue. La première est appliquée par le banc sans transmettre l'angle réel à l'enfant. La seconde doit rester garantie en cas de perte du parent, du capteur ou de communication : définir une inhibition indépendante, des marges de freinage et, si nécessaire, des butées mécaniques adaptées. Qualifier dépassement, perte de référence, délai de réaction et état sûr. Ne pas compter sur la seule consigne logicielle ou sur une coupure instantanée du mouvement.
