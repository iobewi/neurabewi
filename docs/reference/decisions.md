# État des décisions

Registre unique de l'état des sujets. Le détail et la justification sont dans le chapitre lié.

## Système et développement

| Sujet | État | Chapitre |
|---|---|---|
| Exécution locale, perception locale, décision supérieure | Retenu | [Finalité](../architecture/finalite.md) |
| Absence de PID comme mécanisme principal enfant | Retenu | [Finalité](../architecture/finalite.md) |
| Parent boîte noire, aucune donnée électrique ni synapse accessible | Retenu | [Cloisonnement](../architecture/cloisonnement.md) |
| AS5600 réservé au parent | Retenu | [Cloisonnement](../architecture/cloisonnement.md) |
| MCU parental distinct / UART | Option privilégiée à étudier, non figée | [Cloisonnement](../architecture/cloisonnement.md#séparation-des-contrôleurs-hw-r10) |
| Contrat éducatif | À spécifier selon exigences minimales | [Contrat éducatif](../architecture/contrat-educatif.md) |
| Stimulation physique parentale et récompense dès S1 | Retenu | [Strates](../developpement/strates.md) |
| S1/S2/S3 puis intégration S4 | Retenu comme cadre développemental | [Strates](../developpement/strates.md) |
| Récompense 80 % consigne / 20 % réalisation globale | Retenu à partir de S2 ; adaptation S1 à préciser | [Maturation](../developpement/maturation-recompenses.md) |
| Promotion selon compétences et pourcentage de récompense | Retenu comme principe ; seuils non arrêtés | [Maturation](../developpement/maturation-recompenses.md) |
| Échelles de consigne, récompense et perceptions | À définir | [Perceptions](../developpement/perceptions.md) |
| Protection indépendante | Retenu | [Sécurité](../materiel/securite.md) |
| Développement local puis publication des résultats | Retenu | [Introduction](../introduction.md) |
| Apprentissage continu en exploitation | Non retenu pour POC initial | [Apprentissage](../calcul/apprentissage.md) |

## Calcul et logiciel

| Sujet | État | Chapitre |
|---|---|---|
| Rust et cœur neuronal `no_std` | Retenu | [Découpage logiciel](../calcul/decoupage-logiciel.md) |
| P4/RISC-V/XespV, abandon Xtensa | Retenu | [Ressources](../calcul/ressources-temps-reel.md) |
| Chaîne neuronale entière, apprentissage local | Retenu comme orientation ; faisabilité à démontrer | [Arithmétique](../calcul/arithmetique-entiere.md) |
| INT16 actif, poids maîtres de précision supérieure | Candidats privilégiés | [Arithmétique](../calcul/arithmetique-entiere.md) |
| Q1.15, Q1.31 et règles d'arrondi | À qualifier | [Arithmétique](../calcul/arithmetique-entiere.md) |
| Topologie, nombre de neurones et algorithme de plasticité | Ouverts | [Moteur neuronal](../calcul/moteur-neuronal.md), [apprentissage](../calcul/apprentissage.md) |
| Auto-supervision et temporalités multiples | Hypothèses comparatives | [Apprentissage](../calcul/apprentissage.md) |
| Préentraînement moteur simulé | Facultatif, branche séparée | [Apprentissage](../calcul/apprentissage.md#simulation-arch-10) |
| Noyaux C liés | Non retenus sans révision explicite | [Découpage logiciel](../calcul/decoupage-logiciel.md) |
| Fréquences, latences et budget mémoire | À mesurer | [Ressources](../calcul/ressources-temps-reel.md) |
| Communication et chaînage | À spécifier | [Perceptions](../developpement/perceptions.md#interface-opérationnelle-candidate) |

## Matériel

**Figé :** ESP32-P4 ; nouveau NEMA17 4,1 V/1,5 A ; deux HR8833 avec ponts parallèles ; shunts 25 mΩ ; INA240A1 ×2 ; ADS1115 réservé aux tensions différentielles ; quatre diviseurs 47 kΩ/10 kΩ avec 100 nF ; AS5600 réservé au parent ; NTC 10 kΩ (observation enfant) ; rail logique 3,3 V et alimentation moteur de laboratoire indépendante ; horodatage ADS1115 via ALERT/RDY.

| Sujet | État |
|---|---|
| Limites effectives NEMA17, HR8833, shunts, alimentations | À qualifier |
| Mesure de tension et observabilité électrique | Architecture retenue ; [observabilité à démontrer](../qualification/observabilite.md) |
| Calibration NTC | À qualifier |
| Couplage parental | À concevoir et qualifier ; encodeur solidaire de l'enfant même désaccouplé |
| Référence exacte du moteur, brochage réel | À relever |
| VM et limite CC définitives, découplage, isolation USB | À décider |
| Acquisition du bus VM, ADC courant, référence analogique INA240 | À décider et qualifier |
| Méthode de synchronisation ADC/PWM, paramètres PWM, cadences, seuils | À qualifier |
| Arrêt physique, dispositif régénératif, protections individuelles | À concevoir et qualifier (bloquant) |
| Montage mécanique | À concevoir |

## Qualification

| Sujet | État |
|---|---|
| Référence conventionnelle et traçabilité | Exigences de qualification ([campagnes](../qualification/campagnes.md), [traçabilité](../qualification/tracabilite.md)) |

## Différés

| Sujet | État |
|---|---|
| ESP32-S31 et LA8318 BLDC | Différés |
