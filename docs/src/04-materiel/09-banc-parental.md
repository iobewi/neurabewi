# 4.9 Banc parental

Le parent intervient physiquement sur le corps de l'enfant. Il peut lui faire subir un déplacement, accompagner une action ou opposer une résistance admissible. Le banc doit ensuite permettre de retirer cette assistance pour vérifier que la compétence acquise appartient bien à l'enfant.

## Actionneur parental et accouplement

Le second actionneur parental, sa commande conventionnelle (TMC2209 candidat), son accouplement désaccouplable et la maîtrise des contraintes mécaniques restent des éléments à concevoir et qualifier séparément (étape Q2).

L'accouplement ajoute de l'inertie, des frottements et éventuellement du couple de détente. Une commande parentale en boucle ouverte ne mesure pas directement le couple. Le montage doit permettre des sollicitations contrôlées puis une validation enfant seul, avec retrait physique de l'assistance. Un couplemètre ou un couplage élastique instrumenté demeure une option expérimentale.

L'hébergement du parent (MCU distinct ou partagé) est traité dans [séparation des contrôleurs](../01-architecture/02-cloisonnement.md#séparation-des-contrôleurs). Le montage de la référence angulaire sur le rotor enfant est traité dans [référence angulaire parentale](07-capteurs-integres.md#montage-sur-le-rotor-enfant).

Aucun essai parental avant validation mécanique et [protection régénérative](10-securite.md#conditions-bloquantes).
