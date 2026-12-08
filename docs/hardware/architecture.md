# NeuraBeWI — Architecture matérielle du POC

| Champ | Valeur |
|---|---|
| Version | 0.3 |
| Date | 2026-12-08 |
| Statut | Architecture de référence retenue ; qualification matérielle à réaliser |
| Périmètre | Banc expérimental de contrôle neuronal d'un moteur pas à pas |
| Diffusion | Développement local ; publication des résultats après expérimentation |

## 1. Objectif

Construire un environnement électromécanique instrumenté permettant à un réseau neuronal embarqué (l'enfant) d'apprendre à commander un moteur, sans PID ni modèle de commande moteur imposé comme stratégie nominale. Un parent indépendant évalue les résultats à partir d'une référence angulaire réelle. La protection du matériel ne relève pas de l'apprentissage.

Ce document fixe les briques physiques et leurs interfaces. Il ne fixe ni la topologie neuronale, ni les règles de plasticité, ni les fréquences définitives de commande et d'acquisition.

## 2. Nomenclature de référence

| ID | Composant | Qté | Configuration / état |
|---|---|---:|---|
| HW-MCU | Waveshare ESP32-P4-WIFI6-POE-ETH | 1 | Cible RISC-V ; révision et brochage à confirmer |
| HW-MOT | NEMA17 bipolaire, 42 × 42 × 34 mm | 1 | Nouveau moteur, 4,1 V / 1,5 A par phase ; référence commerciale exacte à relever |
| HW-DRV | Heroic Technology HR8833 | 2 | Deux ponts internes en parallèle par circuit, un circuit par bobinage ; ISEN non accessibles sur les modules |
| HW-CSA | INA240A1 | 2 | Amplificateurs de courant bidirectionnels, gain 20 V/V |
| HW-SHUNT | Résistance 50 mΩ | 4 | Deux en parallèle par phase, 25 mΩ équivalents |
| HW-ADC | ADS1115 | 1 | Réservé exclusivement aux tensions des deux phases, entrées différentielles |
| HW-RH | Résistance 47 kΩ | 4 | Bras haut des diviseurs |
| HW-RL | Résistance 10 kΩ | 4 | Bras bas des diviseurs |
| HW-CF | Condensateur 100 nF | 4 | En parallèle sur chaque résistance 10 kΩ |
| HW-ENC | AS5600 | 1 | Référence angulaire réservée au parent |
| HW-MAG | Aimant diamétral et support | 1 | Montage coaxial à qualifier |
| HW-NTC | Thermistance 10 kΩ | 1 | Température moteur ; courbe et montage à caractériser |
| HW-PSU | Alimentation de laboratoire CV/CC | 1 | Bus moteur indépendant, réglable, sortie flottante à vérifier |
| HW-LOG | Alimentation logique 3,3 V | 1 | Rail logique indépendant du bus moteur ; carte alimentée via son entrée autorisée |

Éléments complémentaires à dimensionner : découplage local, condensateur réservoir VM, protection contre les surtensions, protections des entrées analogiques, référence INA240, polarisation NTC, mesure du bus VM, arrêt de puissance, câblage et support mécanique. L'isolation USB reste à décider. La nomenclature n'est pas une confirmation du stock ou des achats.

## 3. Architecture fonctionnelle

```mermaid
flowchart TD
  PC[PC de supervision] -->|USB, isolation à déterminer| MCU[ESP32-P4]
  LOG[Rail logique 3,3 V] --> SENS[INA240 / ADS1115 / AS5600 / NTC]
  PSU[Alimentation laboratoire CV/CC] -->|VM indépendant| DA[HR8833 A : ponts parallèles]
  PSU --> DB[HR8833 B : ponts parallèles]
  MCU -->|2 commandes| DA
  MCU -->|2 commandes| DB
  DA -->|Shunt 25 mΩ| MA[Bobinage A]
  DB -->|Shunt 25 mΩ| MB[Bobinage B]
  MA -->|Courant signé| IA[INA240 A]
  MB -->|Courant signé| IB[INA240 B]
  DA -->|2 diviseurs RC| ADC[ADS1115]
  DB -->|2 diviseurs RC| ADC
  IA --> MCU
  IB --> MCU
  ADC --> MCU
  ENC[AS5600 : angle réel] -->|Parent uniquement| MCU
  NTC[NTC : température] --> MCU
```

Les deux domaines partagent une référence de masse locale maîtrisée. Le diagramme est fonctionnel et ne constitue pas un schéma électrique de fabrication.

## 4. Actionneur

Caractéristiques annoncées dans l'image de l'offre sélectionnée (non encore confirmées par mesure) :

| Paramètre | Valeur |
|---|---:|
| Format | NEMA17, bipolaire, 2 phases / 4 fils |
| Dimensions | 42 × 42 × 34 mm |
| Angle de pas | 1,8° (200 pas/tour) |
| Tension nominale par phase | 4,1 V |
| Courant nominal par phase | 1,5 A |
| Résistance par phase | 2,7 Ω |
| Inductance par phase | 4,7 mH |
| Couple de maintien annoncé | ≥ 0,29 N·m |
| Couple de détente annoncé | 0,020 N·m |
| Longueur d'arbre | 15 mm |

La référence 17HS4401 discutée précédemment n'est pas attribuée automatiquement à ce nouveau moteur. La référence exacte, le diamètre d'arbre, les tolérances, la température admissible et les conditions de mesure doivent être confirmés. Le moteur Anet 42SHDC3025-24B reste un matériel alternatif, pas le moteur de référence de cette architecture.

## 5. Étage de puissance HR8833

Source : fiche constructeur Heroic, HR8833-S402-V1.2, mars 2020, pages 4–6 et 8–11.

- VM recommandé : 2,7 à 12 V (application pas à pas) ; maximum absolu 12,8 V.
- Courant continu recommandé : 1 A par pont ; limite de courant continu indiquée : 1,5 A par pont. Le constructeur annonce 3 A en parallèle, mais le fonctionnement permanent des modules à ce courant n'est pas garanti.
- Résistance de conduction typique HS + LS : 450 mΩ par pont, spécifiée à VM = 5 V ; estimation parallèle idéale : 225 mΩ.
- Entrées logiques compatibles 3,3 V : VIH minimum 2 V sur xIN, 2,2 V sur nSLEEP.
- Protection OCP indépendante des broches ISEN, seuil 2,5 A minimum / 2,7 A typique par FET, redémarrage automatique typique 1,1 ms. Seul le pont concerné peut être arrêté : ce mécanisme ne protège pas individuellement le moteur à 1,5 A.

### 5.1 Montage parallèle (par module)

| Signal commun | Connexions HR8833 |
|---|---|
| IN1 | AIN1 + BIN1 |
| IN2 | AIN2 + BIN2 |
| OUT1 | AOUT1 + BOUT1 |
| OUT2 | AOUT2 + BOUT2 |

Le montage correspond au mode parallèle décrit page 11. Vérifier la continuité et la concordance des entrées/sorties avant mise sous tension. Les broches AISEN et BISEN ne sont pas exposées ; leur raccordement effectif à la masse doit être confirmé. Aucun circuit de régulation ISEN n'est prévu dans cette version.

| IN1 | IN2 | Mode |
|---:|---:|---|
| 0 | 0 | Haute impédance / roue libre, décroissance rapide |
| 0 | 1 | Excitation inverse |
| 1 | 0 | Excitation directe |
| 1 | 1 | Freinage, décroissance lente |

Quatre commandes physiques indépendantes pour les deux phases. Les deux ponts d'un même circuit reçoivent les mêmes signaux. Les états sûrs au démarrage et à l'arrêt seront imposés hors du réseau neuronal.

### 5.2 Dimensionnement statique indicatif

À rotor immobile, en utilisant Rtotal = 2,7 + 0,225 + 0,025 = 2,95 Ω :

| VM | Courant / phase | Courant / pont idéal | Courant total deux phases |
|---:|---:|---:|---:|
| 3,3 V | 1,12 A | 0,56 A | 2,24 A |
| 3,8 V | 1,29 A | 0,64 A | 2,58 A |
| 4,1 V | 1,39 A | 0,69 A | 2,78 A |
| 5 V | 1,69 A | 0,85 A | 3,39 A |

À 1,5 A par phase, pertes de conduction estimées par circuit : 0,506 W. Constante de temps RL indicative : 4,7 mH / 2,95 Ω = 1,59 ms. Ces calculs ne constituent pas une garantie : résistance de conduction variable avec VM et la température, partage non idéal, tolérances du moteur, commutations et force contre-électromotrice.

## 6. Alimentations et masses

**Décision : deux domaines d'alimentation distincts.** Le rail positif moteur n'est pas relié au rail logique. La carte est alimentée par son entrée autorisée (USB 5 V ou autre entrée validée) et les capteurs par le rail logique 3,3 V. Ne pas injecter directement du 3,3 V dans un rail de la carte sans validation de son schéma.

Le bus moteur VM est alimenté par l'alimentation de laboratoire. Réglage initial proposé : 3,3 V pour mise en service prudente, puis 3,8 V après vérification des résistances et des courants ; limitation globale CV/CC jusqu'à 3 A proposée pour les deux phases. La consigne VM n'est pas figée. Ne pas autoriser 5 V à pleine excitation permanente sans protection individuelle qualifiée.

La limite de courant du laboratoire ne limite pas chaque bobinage : recirculation PWM, énergie stockée et condensateurs permettent des courants locaux supérieurs au courant du bus. Le passage en CC peut aussi faire chuter VM sous le seuil de fonctionnement du HR8833.

- Vérifier que la sortie moteur est flottante ; conserver les terres de protection.
- Réunir les références de masse par un point local maîtrisé ; séparer les chemins de retour de puissance et d'acquisition.
- Ne pas faire circuler le courant moteur dans le câble USB ni dans les pistes de masse analogiques.
- Vérifier les chemins de retour via USB, oscilloscope et Ethernet ; ne jamais déconnecter une terre de protection.
- Éviter la réalimentation parasite par les E/S lorsque l'un des domaines est éteint. Séquencement et protections à valider.
- Prévoir le découplage VM au plus près de chaque HR8833 (minimum 10 µF selon la fiche, page 13), ainsi qu'un réservoir et une protection contre l'énergie régénérée adaptés aux mesures. Une alimentation de laboratoire ordinaire n'absorbe pas nécessairement cette énergie.

Cette séparation des rails ne constitue pas une isolation galvanique. La logique doit rester opérationnelle lorsque la puissance est arrêtée.

## 7. Acquisition des courants

Un shunt de 25 mΩ en série dans chaque bobinage (et non dans le seul retour d'alimentation) permet de mesurer le courant bidirectionnel, y compris pendant la recirculation. Chaque shunt est constitué de deux résistances 50 mΩ en parallèle. Connexions Kelvin recommandées ; vérifier les tolérances, la puissance et le partage thermique de l'empilement.

INA240A1 : alimentation 3,3 V, gain 20 V/V, référence médiane 1,65 V proposée. La référence doit être stable et validée selon le câblage du module.

Vout = 1,65 V + 0,5 V/A × Iphase.

| Courant | Sortie idéale | Tension shunt |
|---:|---:|---:|
| −1,5 A | 0,900 V | −37,5 mV |
| 0 A | 1,650 V | 0 mV |
| +1,5 A | 2,400 V | +37,5 mV |

Puissance totale par shunt à 1,5 A : 56,25 mW, soit 28,125 mW par résistance si partage idéal. La sortie INA240 sera acquise sur les ADC rapides du P4 si leurs canaux accessibles, leur plage et leur cadence le permettent. Attention : les ADC du P4 ne sont pas supposés couvrir idéalement 0–3,3 V ; vérifier atténuation, calibration, saturation et bande passante. Le choix final de l'interface d'acquisition courant reste ouvert si les broches disponibles sont insuffisantes.

### 7.1 Qualification de la résolution et synchronisation (HW-R01/02/03)

Avec 0,5 V/A et un ADC idéal 12 bits sur 3,3 V, le pas théorique est 1,61 mA/LSB ; ce n'est pas la résolution effective. Mesurer bruit RMS et crête à crête, offset, dérive, gain, saturation, bande passante et répétabilité, moteur arrêté puis sous PWM. La référence médiane issue du rail 3,3 V n'est pas nécessairement ratiométrique avec l'ADC : mesurer Vref sur une voie dédiée ou qualifier une référence stable indépendante. Vérifier le câblage REF de chaque module et son impédance.

Qualifier l'échantillonnage à phase PWM connue (déclenchement matériel si disponible, sinon solution temporelle mesurée), la latence et le jitter ; éviter les fronts et mesurer les deux courants avec leur décalage temporel. Comparer fréquences PWM et excitations exploratoires bornées. À titre d'ordre de grandeur, 3,8 V, L=4,7 mH et PWM 20 kHz à 50 % en recirculation lente idéale donnent environ 10 mA crête à crête ; la signature liée au rotor est inconnue et peut être bien plus faible. Mesurer avant de modifier le matériel. Si nécessaire, comparer suréchantillonnage, gain/shunt alternatif et ADC externe rapide, en vérifiant bande passante, plage et pertes. Aucune modification du shunt retenu n'est imposée.

## 8. Acquisition des tensions des phases

Un ADS1115 dédié, alimenté en 3,3 V, interface I²C. Quatre réseaux identiques, un par borne de phase :

```text
Borne phase ── 47 kΩ ──┬── AINx
                       ├── 10 kΩ ── GND analogique
                       └── 100 nF ─ GND analogique
```

| Canal | Mesure |
|---|---|
| AIN0 − AIN1 | Tension signée phase A |
| AIN2 − AIN3 | Tension signée phase B |

Les points de mesure doivent être pris aux bornes réelles du bobinage si l'on veut exclure la chute du shunt ; leur emplacement exact est à figer sur le schéma de câblage. Les entrées ADC doivent rester dans leur plage physique même en mode différentiel et pendant les transitoires.

- Rapport de division : 10/57 = 0,1754386 ; facteur de reconstruction nominal 5,7.
- Résistance de Thévenin : 8,246 kΩ ; constante RC : 824,6 µs ; fréquence de coupure : 193 Hz ; stabilisation à 99 % : 3,80 ms.
- À 20 kHz (PWM illustratif, non fixé), atténuation relative d'environ 40,3 dB.
- PGA initial proposé : ±1,024 V pour VM jusqu'à 5 V en régime nominal ; ±2,048 V si une marge supplémentaire est nécessaire. À 5 V, tension divisée nominale 0,877 V.
- Résolution théorique ramenée côté moteur à ±1,024 V : 178,125 µV/LSB.
- Débit maximal nominal 860 conversions/s total ; alternance deux phases ≈ 430 conversions/s/phase avant surcoûts, non simultanées.

Les valeurs ADC sont des entiers signés. Le filtre vise les tensions moyennes et non la reconstruction des fronts PWM. À 215 Hz (Nyquist théorique par phase), l'atténuation RC n'est que d'environ 3,5 dB : l'antirepliement n'est pas garanti. Mesurer les effets de charge d'entrée, le désappairage RC, le bruit et la latence. Résistances 0,1 % et condensateurs appairés recommandés, non exigés à ce stade.

### 8.1 Utilité et temporalité (HW-R09)

Conserver l'ADS1115 : sa valeur informative au-delà des commandes PWM est une hypothèse. Comparer les signatures avec/sans tension mesurée, notamment lors de mouvements imposés et états haute impédance, sans supposer que la FEM est directement isolée. Qualifier délai RC, temps de conversion, multiplexage, latence I²C et âge des données ; documenter les écarts entre phases et avec les courants rapides. Le filtre ne permet pas de reconstruire les fronts PWM.

**Horodatage de fin de conversion par ALERT/RDY (retenu).** Réserver une GPIO d’entrée du P4 pour la sortie open-drain ALERT/RDY, avec tirage vers 3,3 V (4,7–10 kΩ proposé, à vérifier sur le module). Configurer le mode conversion-ready : `Hi_thresh = 0x8000`, `Lo_thresh = 0x0000`, `COMP_POL = 0`, `COMP_QUE = 0b00`. En mode single-shot, sélectionner la phase et déclencher la conversion par I²C, attendre le front descendant ALERT/RDY, capturer `t_ready` avec une horloge monotone dans l’interruption GPIO (ou capture matérielle si disponible), puis lire le registre de conversion en tâche. Associer explicitement le résultat à la phase et au numéro de conversion ; ne déclencher la suivante qu’après récupération de la précédente. Prévoir un délai maximal, la détection des événements manquants et l’invalidation des données en défaut ; pas de polling I²C nominal.

Publier au minimum `{phase, sequence, value, t_ready, t_available, valid}`. L’âge à l’utilisation est `t_now - t_ready` ; la latence de publication est `t_available - t_ready`. Le timestamp GPIO reste affecté par la latence et le jitter de capture ; il ne représente pas un instant physique ponctuel de mesure (retard RC et intégration delta-sigma). Qualifier ces retards séparément, vérifier l’alternance et la cadence effective, et mesurer le jitter au moyen d’un instrument externe. Source : Texas Instruments, ADS111x, SBAS444E, §7.3.8, https://www.ti.com/lit/ds/symlink/ads1115.pdf.

## 9. Autres observations physiques

### 9.1 Tension du bus VM

Mesure indépendante prévue pour informer l'enfant des variations de l'alimentation, notamment en mode CC. L'ADS1115 étant entièrement réservé aux deux phases, utiliser une autre entrée analogique ou une interface dédiée. Diviseur, protections, cadence et broche à déterminer.

### 9.2 Température moteur

NTC 10 kΩ fixée sur le corps moteur, pont de polarisation alimenté en 3,3 V. Valeur de résistance de polarisation proposée : 10 kΩ, à confirmer. Courbe B, tolérance, contact thermique et seuils à qualifier. Une mesure de surface ne donne pas directement la température interne des bobinages.

### 9.3 Position réelle

AS5600, I²C, 12 bits sur un tour : 4096 codes, résolution nominale 0,08789°/LSB. Un pas mécanique de 1,8° correspond à 20,48 codes. La résolution n'est pas la précision réelle. Qualifier centrage, entrefer, aimant, latence, bruit et franchissement 0/4095. Cette information est réservée au parent pour l'apprentissage ; l'enfant n'y accède pas directement.

### 9.4 Montage mécanique parental (HW-R08)

L'arbre annoncé de 15 mm est unique ; concevoir un support d'aimant solidaire du rotor enfant, compatible avec l'accouplement désengageable et indépendant de l'arbre parental. Un arbre double ou un montage coaxial spécifique sont des options, pas des achats imposés. Vérifier maintien de la mesure après désaccouplement, centrage, entrefer, faux-rond, jeu, répétabilité et absence de collision. Configurer et mesurer la latence du filtrage interne de l'AS5600 ; documenter le compromis bruit/retard. Aucun essai parental avant validation mécanique et protection régénérative.

## 10. Cloisonnement fonctionnel

| Information / fonction | Enfant | Parent | Protection indépendante |
|---|---|---|---|
| Courants phase A/B | Oui | Non | Oui |
| Tensions phase A/B | Oui | Non | Selon besoin |
| Tension bus VM | Oui | Non | Oui |
| Température moteur | Oui | Non | Oui |
| Historique des excitations | Oui | Non | Selon besoin |
| Angle réel AS5600 | Non | Oui | Non prévu |
| Objectif de déplacement | Reçoit | Définit/transmet | — |
| Déplacement estimé | Produit | Reçoit | — |
| Récompense | Reçoit | Calcule | — |
| Autorisation de puissance | Ne peut pas la contourner | Ne peut pas la contourner | Contrôle |

Le parent évalue les résultats sans lire les courants, tensions ou poids internes de l'enfant. Le mécanisme de récompense et la progression des capacités seront définis séparément. Le cœur neuronal sera développé en Rust, en calcul entier et compatible `no_std` ; ce sont des orientations logicielles, non des choix de topologie.

### 10.1 Séparation des contrôleurs (HW-R10)

Étudier un MCU parent séparé (C3/C6 candidat) avec AS5600 et commande parentale, UART candidate vers le P4 enfant. Sur MCU partagé, séparer possession des périphériques, dépendances Rust et interfaces, et vérifier l'absence de fuite d'angle. Le choix reste ouvert ; le bus I²C partagé peut introduire contention et latence. Le banc de qualification peut journaliser séparément les références sans les rendre accessibles au réseau enfant.

## 11. Sécurité et limites expérimentales

La sécurité doit être indépendante de la politique neuronale. La mise en service initiale est réalisée avec des excitations manuelles bornées, avant toute exploration autonome. Exiger un arrêt physique accessible à l’opérateur, indépendant du MCU, coupant l’alimentation moteur et inhibant les commandes si nécessaire, en conservant la logique. Qualifier la coupure sous charge inductive, l’énergie résiduelle et l’état mécanique sûr ; couper VM seul ne garantit pas la disparition immédiate du courant. Réarmement explicite, sans redémarrage intempestif. Accessibilité de nSLEEP/nFAULT et circuit de coupure à vérifier. Les entrées à zéro désactivent les ponts mais ne suppriment pas instantanément le courant inductif.

Une protection individuelle de surintensité, avec temps de réaction et seuil qualifiés, est nécessaire avant une exploration autonome hors enveloppe statique sûre. Une solution analogique via INA240 et comparateurs à fenêtre est une option, non un choix figé. Une surveillance logicielle et une limitation PWM sont utiles mais ne constituent pas une protection matérielle indépendante. Ne pas compter sur l'OCP ou l'arrêt thermique interne pour protéger le moteur. Prévoir également la limitation thermique, la protection de surtension VM et la mise en sécurité en cas de perte du MCU.

### 11.1 Conditions bloquantes (HW-R06/07)

Avant stimulation parentale ou exploration autonome, qualifier un dispositif de maîtrise de l'énergie régénérée (réservoir et dispositif d'absorption/écrêtage dimensionné : TVS si appropriée, ou autre solution). Une TVS seule n'est pas une garantie ; vérifier seuil réel de clamp, courant, énergie, répétition, tolérances, tension admissible HR8833 et autres composants. Mesurer VM lors des freinages, coupures, entraînement externe et défauts, y compris alimentation non réversible. L'arrêt physique doit rester fonctionnel en cas de perte du MCU et ne pas créer de surtension dangereuse ; qualification à énergie limitée d'abord. Les protections sont des prérequis, pas des objectifs de récompense.

## 12. Interfaces et budget de ressources

| Interface | Besoin minimal | Affectation |
|---|---|---|
| Commandes moteur | 4 signaux PWM/GPIO | GPIO à déterminer |
| Courants | 2 entrées analogiques rapides | ADC P4 à qualifier |
| Tensions phases | 4 entrées ADS1115 | AIN0 à AIN3 |
| Fin de conversion ADS1115 | 1 GPIO d’entrée avec interruption / capture | ALERT/RDY, GPIO à déterminer |
| Tension bus | 1 entrée analogique | À déterminer |
| NTC | 1 entrée analogique | À déterminer |
| ADS1115 et AS5600 | I²C, partage de bus possible | Broches et adresses à confirmer |
| Arrêt / défaut | Selon accessibilité des modules | À déterminer |
| Supervision | USB ; isolation à décider | Vérifier alimentation et masses |

Aucun numéro de GPIO n'est attribué avant vérification du brochage réellement exposé par la carte. Les acquisitions courant/tension doivent être horodatées ; les tensions RC filtrées et multiplexées ne sont pas des mesures instantanées synchrones avec les courants. Fréquences, déclenchements et budgets de latence à définir sur mesures.

### 12.1 Qualification de la cible (HW-R04/05)

HW-01 doit inclure matrice de brochage de la révision réelle (broches exposées, fonctions alternatives, ADC, réservations Ethernet/SDIO/PSRAM et autres), budget des voies et vérification de leur coexistence. Compiler et tester sur la version épinglée de `esp-hal` les quatre commandes MCPWM ou équivalent, ADC rapides, DMA et déclenchement synchronisé/ETM si disponibles, I²C, interruption/capture GPIO ALERT/RDY et communication parentale. Ne pas présumer du support logiciel. Documenter les alternatives et leurs latences ; aucun schéma définitif avant validation du budget. Prévoir une voie supplémentaire si mesure directe de Vref INA240 retenue. La compatibilité XespV Rust est traitée au référentiel général.

## 13. Plan de qualification

Tous les essais ci-dessous sont à réaliser ; aucun résultat PASS n'est revendiqué.

| ID | Essai | Critère de clôture |
|---|---|---|
| HW-01 | Inventaire carte et modules | Brochage, boîtiers, continuités et rails documentés ; matrice GPIO et essais HAL validés |
| HW-02 | Caractérisation moteur | R et L des deux bobinages mesurées ; référence et limites relevées |
| HW-03 | Alimentations et masses | Absence de réinjection dangereuse ; séquences marche/arrêt validées |
| HW-04 | Ponts parallèles | Correspondance des commandes, quatre états et arrêt vérifiés à faible énergie |
| HW-05 | Courants | Offset, signe, gain, référence, bruit, résolution effective, dynamique et synchronisation PWM qualifiés |
| HW-06 | Tensions | Rapport, signe, réponse RC, saturation, transitoires, signal ALERT/RDY et cadence mesurés |
| HW-07 | Bus VM | Mesure calibrée ; comportement CV/CC et surtensions documentés |
| HW-08 | NTC | Polarisation, réponse et seuil de sécurité documentés |
| HW-09 | AS5600 | Montage solidaire de l’enfant, mesure après désaccouplement, sens, répétabilité, filtre, latence et franchissement de tour validés |
| HW-10 | Protections | Arrêt physique indépendant, réarmement, courant individuel, thermique, énergie régénérée et perte MCU qualifiés |
| HW-11 | Thermique puissance | Températures modules et moteur stables dans l'enveloppe retenue |
| HW-12 | Acquisition intégrée | Horodatage de fin de conversion ALERT/RDY, jitter, âge par phase, latence I²C, débit, bruit et intégrité des données mesurés |
| HW-13 | Banc complet | Excitations bornées reproductibles, arrêt sûr, supervision conservée |

Les seuils quantitatifs finaux seront définis lors de la qualification, sans inventer de résultats. L'exploration neuronale autonome n'est ouverte qu'après validation de l'enveloppe physique et des protections nécessaires.

### 13.1 Observabilité et ordre des validations

HW-05/HW-06/HW-12 fournissent les données de Q3 du [référentiel général](../architecture.md). Cartographier les réponses électriques à des positions et déplacements réels connus, sur essais répétés, à l'arrêt et en mouvement. Évaluer bruit, séparabilité, ambiguïtés, signatures selon fréquence et mode de pont ; conserver les traces horodatées et les conditions. La signature de position ne se déduit pas de la résolution nominale ADC. Fixer critères d'acceptation avant campagne et décider par compétence si l'instrumentation suffit. Les essais initiaux bornés nécessaires à la qualification sont distincts de l'exploration autonome ; protections adaptées et arrêt physique doivent être disponibles avant les essais énergétiques concernés. HW-10 est bloquant avant stimulation mécanique parentale ou exploration autonome. Les résultats restent à produire.

## 14. Décisions et points ouverts

**Figé :** ESP32-P4 ; nouveau NEMA17 4,1 V/1,5 A ; deux HR8833 avec ponts parallèles ; shunts 25 mΩ ; INA240A1 ×2 ; ADS1115 réservé aux tensions différentielles ; quatre diviseurs 47 kΩ/10 kΩ avec 100 nF ; AS5600 réservé au parent ; NTC 10 kΩ ; rail logique 3,3 V et alimentation moteur de laboratoire indépendante ; développement local ; horodatage ADS1115 via ALERT/RDY.

**À qualifier / décider :** référence exacte du moteur, brochage réel, VM et limite CC définitives, acquisition du bus, ADC courant, référence analogique, protections, isolation USB, découplage, paramètres PWM, cadences, seuils et montage mécanique ; choix MCU parental distinct, méthode de synchronisation ADC/PWM, référence INA240, arrêt physique et dispositif régénératif à concevoir et qualifier.

## 15. Sources et traçabilité

- Heroic Technology, *HR8833*, HR8833-S402-V1.2, mars 2020 : PDF fourni pendant les échanges, 19 pages. Pages 4–6 (limites et caractéristiques), 8–10 (commande et protections), 11 (parallélisation), 13 (implantation et découplage), 15 (broches).
- Image de l'offre moteur fournie pendant les échanges : `image(20261207-223323).webp`. Valeurs commerciales à confirmer sur le moteur livré.
- Décisions de conception prises au cours des échanges NeuraBeWI, consolidées le 8 décembre 2026.
- Calculs d'ingénierie du présent document : modèles idéaux ou typiques, explicitement non assimilés à des mesures.

Les fiches techniques exactes de l'INA240A1, de l'ADS1115, de l'AS5600 et de la révision Waveshare devront être archivées localement avant établissement du schéma électrique définitif.


## 16. Historique des révisions

- v0.1 : architecture physique initiale retenue.
- v0.2 : corrections HW-R01 à HW-R10 issues de la contre-lecture du 8 décembre 2026 et de notre arbitrage. Résolution réelle, synchronisation, référence analogique, disponibilité HAL/GPIO, arrêt physique et énergie régénérée, montage encodeur, latences et séparation parentale. Nomenclature et valeurs retenues inchangées. Aucun essai matériel ni benchmark réalisé pour cette révision.

- v0.3 : ajout d’ALERT/RDY comme repère temporel de fin de conversion, budget GPIO, contrat d’horodatage et critères HW-01/HW-06/HW-12 associés. Broche réelle, tirage et performances à qualifier. Aucun essai réalisé.
