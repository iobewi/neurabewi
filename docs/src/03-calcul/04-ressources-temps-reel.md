# 3.4 Ressources et contraintes temps réel

La commande d'un moteur impose de traiter les observations et de produire les excitations dans des délais compatibles avec la physique. La puissance de calcul disponible, la mémoire et l'organisation des tâches déterminent les réseaux que le microcontrôleur pourra réellement exécuter.

## Cible ESP32-P4

Le P4 offre deux cœurs principaux RISC-V et des extensions vectorielles entières de type XespV. Le bilan parallèle mentionne 768 Kio de SRAM et des fréquences pouvant aller jusqu'à 400 MHz selon révision ; les caractéristiques exactes de la carte et les ressources effectivement disponibles devront être vérifiées sur documentation et matériel. Le P4 ne dispose pas de Wi-Fi intégré ; la carte Waveshare utilise une solution compagnon, dont la communication n'est pas nécessaire à la première boucle motrice.

Les chiffres idéalisés de 3,2 GMAC/s INT16 par cœur à 400 MHz (8 MAC supposés par cycle), 6,4 GMAC/s bicœur, ou 12,8 GMAC/s INT8 bicœur ne sont **pas des performances mesurées** ni des débits garantis par XespV. La largeur de registre ne suffit pas à démontrer ce débit. Vérifier instructions, accumulateurs, cadence, accès mémoire et gains effectifs.

## Exemple de dimensionnement, sans engagement architectural

Réseau de 8 entrées, couches cachées 32 et 16, 4 sorties, récurrence dense sur la seconde couche :

- Connexions : 8×32 + 32×16 + 16×16 + 16×4 = 1 088.
- Neurones calculés : 52 ; biais : 52.
- Poids et biais INT16 homogènes : 2 280 octets (2,23 Kio), hors état et alignement. Avec biais INT32 : 2 384 octets (2,33 Kio).
- Poids maîtres INT32 des seules connexions : 4 352 octets (4,25 Kio), hors biais et autres états d'apprentissage.
- À 1 kHz : 1,088 MMAC/s pour les connexions, hors activations et apprentissage.

Un réseau GRU dense de 16 entrées, 64 états et 10 sorties nécessite approximativement 16 000 MAC par pas, soit 16 MMAC/s à 1 kHz. Une architecture clairsemée peut réduire ce coût, sous réserve de l'efficacité des kernels et du coût des index. Le nombre de neurones seul ne dimensionne pas le système.

## Cadences candidates

| Fonction | Cadence initiale à mesurer |
|---|---|
| PWM | Fréquence ouverte ; 20–40 kHz ancienne hypothèse, comparer aussi des fréquences inférieures dans une enveloppe sûre |
| Acquisition rapide des courants | Cadence à qualifier ; ancien objectif agrégé de 80–160 kéch./s non validé |
| Tensions de phase | ADS1115 : au plus 430 conversions/s par phase en alternance idéale (voir [tensions](../04-materiel/06-tensions.md)) |
| Inférence sensorimotrice | 1–5 kHz |
| Perception rapide / douleur | 1–5 kHz ou selon observabilité |
| Fatigue / capacité lente | 10–100 Hz |
| Communication | Événementielle et/ou périodique lente |
| Protection critique | Indépendante et adaptée au délai physique maximal admissible |

Ces chiffres, initialement discutés sur S3, restent des hypothèses pour le P4. Les tensions filtrées et multiplexées sont acquises plus lentement que les courants et ne sont pas synchrones avec eux ; une boucle neuronale rapide ne dispose donc pas nécessairement d'une nouvelle mesure de tension à chaque cycle. Les horodatages et l'âge des observations doivent être pris en compte ; pour les tensions, voir l'[horodatage ALERT/RDY](../04-materiel/06-tensions.md#horodatage-de-fin-de-conversion-par-alertrdy).

Un premier benchmark à 1 kHz est envisageable. Mesurer latences maximale et moyenne, jitter, mémoire, charge d'acquisition, synchronisation ADC/PWM, coût de plasticité, publication des poids et coexistence avec la communication. L'ordonnancement multicœur et les priorités doivent être définis après ces mesures ; l'apprentissage ne doit pas bloquer la boucle de commande.

## Budget de bout en bout

Mesurer séparément acquisition, inférence, plasticité, publication, communication et boucle complète sous concurrence, y compris les échéances manquées, les maxima observés et la marge disponible. Distinguer ces maxima d'une borne temporelle démontrée. Quantifier les états récurrents, traces d'éligibilité et buffers en plus des poids. XespV demeure facultatif tant que la référence scalaire respecte le budget.
