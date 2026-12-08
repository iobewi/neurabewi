# Banc parental et stimulation physique

## Actionneur parental et accouplement

Le second actionneur parental, sa commande conventionnelle (TMC2209 candidat), son accouplement désaccouplable et la maîtrise des contraintes mécaniques restent des éléments à concevoir et qualifier séparément (étape Q2).

L'accouplement ajoute de l'inertie, des frottements et éventuellement du couple de détente. Une commande parentale en boucle ouverte ne mesure pas directement le couple. Le montage doit permettre des sollicitations contrôlées puis une validation enfant seul, avec retrait physique de l'assistance. Un couplemètre ou un couplage élastique instrumenté demeure une option expérimentale.

L'hébergement du parent (MCU distinct ou partagé) est traité dans [séparation des contrôleurs](../architecture/cloisonnement.md#séparation-des-contrôleurs-hw-r10).

## Montage de l'encodeur (HW-R08)

L'arbre annoncé de 15 mm est unique ; concevoir un support d'aimant solidaire du rotor enfant, compatible avec l'accouplement désengageable et indépendant de l'arbre parental. Un arbre double ou un montage coaxial spécifique sont des options, pas des achats imposés. Vérifier maintien de la mesure après désaccouplement, centrage, entrefer, faux-rond, jeu, répétabilité et absence de collision.

Configurer et mesurer la latence du filtrage interne de l'AS5600 ; documenter le compromis bruit/retard.

Aucun essai parental avant validation mécanique et [protection régénérative](securite.md#conditions-bloquantes-hw-r0607).
