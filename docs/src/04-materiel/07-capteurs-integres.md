# 4.7 Capteurs intégrés

Certaines grandeurs sont mesurées par des capteurs qui intègrent déjà leur propre électronique de conversion. Sur le banc, la mesure magnétique de l'angle permet de comparer le déplacement annoncé par l'enfant au déplacement effectivement réalisé, sans donner cette information au réseau.

Un capteur intégré assure lui-même conditionnement et conversion et livre directement une valeur numérique. Sur le banc, il fournit l'angle réel, référence réservée au parent et jamais entrée du réseau enfant (voir [cloisonnement](../01-architecture/02-cloisonnement.md#accès-aux-informations)).

| Mesure | Observée par | Capteur retenu |
|---|---|---|
| Angle réel | Parent uniquement | [4.7.1 AS5600](07-capteurs-integres/01-as5600.md) |

## Angle réel

- Résolution, précision réelle, bruit, latence et sens à qualifier (essai HW-09) ; la résolution nominale n'est pas la précision.
- Traitement explicite du franchissement de tour ; filtrage interne éventuel configuré et sa latence mesurée.
- Aucune revendication de précision de l'enfant inférieure à l'incertitude de cette référence sans instrumentation ou calibration adéquate.

### Montage sur le rotor enfant

Le capteur doit rester solidaire du rotor enfant, compatible avec l'accouplement désengageable et indépendant de l'arbre parental : la mesure doit être maintenue après désaccouplement. Avec un arbre unique, concevoir un support spécifique ; un arbre double ou un montage coaxial dédié sont des options, pas des achats imposés. Vérifier centrage, entrefer, faux-rond, jeu, répétabilité et absence de collision.
