# 6.1 État des décisions

Registre unique de l'état des sujets. Le détail et la justification sont dans le chapitre lié.

## Système et éducation

| Sujet | État | Chapitre |
|---|---|---|
| Exécution locale, perception locale, décision supérieure | Retenu | [Finalité](../01-architecture/01-finalite.md) |
| Absence de PID comme mécanisme principal enfant | Retenu | [Finalité](../01-architecture/01-finalite.md) |
| Parent boîte noire, aucune donnée électrique ni synapse accessible | Retenu | [Cloisonnement](../01-architecture/02-cloisonnement.md) |
| AS5600 réservé au parent | Retenu | [Cloisonnement](../01-architecture/02-cloisonnement.md) |
| MCU parental distinct / UART | Option privilégiée à étudier, non figée | [Cloisonnement](../01-architecture/02-cloisonnement.md#séparation-des-contrôleurs) |
| Contrat éducatif | À spécifier selon exigences minimales | [Contrat éducatif](../01-architecture/03-contrat-educatif.md) |
| Dialogue physique exclusif pendant la phase embryonnaire ; récompense par interaction à éprouver | Retenu comme protocole ; effet à démontrer | [Phases](../02-education/01-strates.md) |
| Embryon, enfance, adolescence, adulte | Retenu comme cadre développemental | [Phases](../02-education/01-strates.md) |
| Récompense 80 % consigne / 20 % réalisation globale | Retenu à partir de l'enfance ; exclu pendant la phase embryonnaire | [Maturation](../02-education/02-maturation-recompenses.md) |
| Promotion selon compétences et pourcentage de récompense | Retenu comme principe ; score numérique seulement dès l'enfance ; seuils non arrêtés | [Maturation](../02-education/02-maturation-recompenses.md) |
| Échelles de consigne, récompense et perceptions | À définir | [Perceptions](../02-education/03-perceptions.md) |
| Protection indépendante | Retenu | [4.10 Sécurité](../04-materiel/10-securite.md) |
| Développement local puis publication des résultats | Retenu | [Introduction](../introduction.md) |
| Apprentissage continu en exploitation | Non retenu pour POC initial | [Apprentissage](../03-calcul/03-apprentissage.md) |

| Activité spontanée interne, repos moteur autorisé | Retenu comme exigence embryonnaire ; mécanisme à définir | [Phases](../02-education/01-strates.md#embryon) |
| Première campagne physique centrée sur l'embryon | Retenu | [Campagnes](../05-qualification/04-campagnes.md) |

## Calcul et logiciel

| Sujet | État | Chapitre |
|---|---|---|
| Rust et cœur neuronal `no_std` | Retenu | [Découpage logiciel](../03-calcul/05-decoupage-logiciel.md) |
| P4/RISC-V/XespV, abandon Xtensa | Retenu | [Ressources](../03-calcul/04-ressources-temps-reel.md) |
| Chaîne neuronale entière, apprentissage local | Retenu comme orientation ; faisabilité à démontrer | [Arithmétique](../03-calcul/01-arithmetique-entiere.md) |
| INT16 actif, poids maîtres de précision supérieure | Candidats privilégiés | [Arithmétique](../03-calcul/01-arithmetique-entiere.md) |
| Q1.15, Q1.31 et règles d'arrondi | À qualifier | [Arithmétique](../03-calcul/01-arithmetique-entiere.md) |
| Strates fonctionnelles vitale, réflexe, exécution | Orientation retenue ; frontières et connexions à expérimenter | [Moteur neuronal](../03-calcul/02-moteur-neuronal.md) |
| Neurone dynamique gradué, synapse à trace d'éligibilité et transmission facultativement persistante | Premiers candidats non qualifiés | [Moteur neuronal](../03-calcul/02-moteur-neuronal.md), [apprentissage](../03-calcul/03-apprentissage.md) |
| Réflexes de courant, motivation homéostatique et charge gravitaire progressive | Orientation expérimentale embryonnaire ; observabilité et récompense à qualifier | [Phases](../02-education/01-strates.md#embryon) |
| Laboratoire Rust sur hôte, cœur entier commun au P4 | Retenu pour le développement ; simulation physique à construire | [Découpage](../03-calcul/05-decoupage-logiciel.md) |
| Topologie, nombre de neurones et algorithme de plasticité | Ouverts ; 32 neurones et 256 synapses comme configuration comparative | [Moteur neuronal](../03-calcul/02-moteur-neuronal.md), [apprentissage](../03-calcul/03-apprentissage.md) |
| Auto-supervision et temporalités multiples | Hypothèses comparatives | [Apprentissage](../03-calcul/03-apprentissage.md) |
| Préentraînement moteur simulé | Facultatif, branche séparée | [Apprentissage](../03-calcul/03-apprentissage.md#simulation) |
| Noyaux C liés | Non retenus sans révision explicite | [Découpage logiciel](../03-calcul/05-decoupage-logiciel.md) |
| Fréquences, latences et budget mémoire | À mesurer | [Ressources](../03-calcul/04-ressources-temps-reel.md) |
| Communication et chaînage | À spécifier | [Perceptions](../02-education/03-perceptions.md#interface-opérationnelle-candidate) |

## Matériel

**Figé :** ESP32-P4 ; [17HS3401 (également référencé 17H2A3413), NEMA17 4,1 V/1,5 A](../04-materiel/03-actionneur/01-nema17.md) ; deux HR8833 avec ponts parallèles ; shunts 25 mΩ ; INA240A1 ×2 ; ADS1115 réservé aux tensions différentielles ; quatre diviseurs 47 kΩ/10 kΩ avec 100 nF ; AS5600 réservé au parent ; NTC 10 kΩ (observation enfant) ; rail logique 3,3 V et alimentation moteur de laboratoire indépendante ; horodatage ADS1115 via ALERT/RDY.

| Sujet | État |
|---|---|
| Limites effectives NEMA17, HR8833, shunts, alimentations | À qualifier |
| Mesure de tension et observabilité électrique | Architecture retenue ; [observabilité à démontrer](../05-qualification/01-observabilite.md) |
| Calibration NTC | À qualifier |
| Couplage parental | À concevoir et qualifier ; encodeur solidaire de l'enfant même désaccouplé |
| Brochage réel du moteur | À relever |
| VM et limite CC définitives, découplage, isolation USB | À décider |
| Acquisition du bus VM par l’ADC interne du P4 | Diviseur RC et atténuation retenus, voie et étalonnage à qualifier en HW-07 |
| ADC courant, référence analogique INA240 | À décider et qualifier |
| Méthode de synchronisation ADC/PWM, paramètres PWM, cadences, seuils | À qualifier |
| Arrêt physique, dispositif régénératif, protections individuelles | À concevoir et qualifier (bloquant) |
| Montage mécanique | À concevoir |

## Qualification

| Sujet | État |
|---|---|
| Référence conventionnelle et traçabilité | Exigences de qualification ([campagnes](../05-qualification/04-campagnes.md), [traçabilité](../05-qualification/05-tracabilite.md)) |

## Différés

| Sujet | État |
|---|---|
| ESP32-S31 et LA8318 BLDC | Différés |
