# 4.8 Banc parental et stimulation physique

Le parent peut déplacer physiquement le rotor de l'enfant pour lui faire découvrir les effets électriques du mouvement. Le banc doit ensuite permettre de retirer cette assistance pour vérifier que l'enfant sait reproduire seul une expérience.

## Actionneur parental et accouplement

Le second actionneur parental, sa commande conventionnelle (TMC2209 candidat), son accouplement désaccouplable et la maîtrise des contraintes mécaniques restent des éléments à concevoir et qualifier séparément (étape Q2).

L'accouplement ajoute de l'inertie, des frottements et éventuellement du couple de détente. Une commande parentale en boucle ouverte ne mesure pas directement le couple. Le montage doit permettre des sollicitations contrôlées puis une validation enfant seul, avec retrait physique de l'assistance. Un couplemètre ou un couplage élastique instrumenté demeure une option expérimentale.

L'hébergement du parent (MCU distinct ou partagé) est traité dans [séparation des contrôleurs](../01-architecture/02-cloisonnement.md#séparation-des-contrôleurs).

## Montage de l'encodeur

L'arbre annoncé de 15 mm est unique ; concevoir un support d'aimant solidaire du rotor enfant, compatible avec l'accouplement désengageable et indépendant de l'arbre parental. Un arbre double ou un montage coaxial spécifique sont des options, pas des achats imposés. Vérifier maintien de la mesure après désaccouplement, centrage, entrefer, faux-rond, jeu, répétabilité et absence de collision.

Configurer et mesurer la latence du filtrage interne de l'AS5600 ; documenter le compromis bruit/retard.

Aucun essai parental avant validation mécanique et [protection régénérative](09-securite.md#conditions-bloquantes).
