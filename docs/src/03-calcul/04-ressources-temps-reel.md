# 3.4 Ressources et contraintes temps réel

Le réseau neuronal doit agir pendant que le moteur évolue physiquement. Une décision pertinente mais trop tardive peut perdre son utilité. Le nombre d'opérations, la mémoire et le rythme des acquisitions déterminent ensemble les architectures neuronales réalisables sur le calculateur.

## Cible ESP32-P4

Le P4 offre deux cœurs principaux RISC-V et des extensions vectorielles entières de type XespV. Les caractéristiques indicatives de la famille sont de 768 Kio de SRAM et une fréquence pouvant aller jusqu'à 400 MHz selon révision ; les caractéristiques exactes de la carte et les ressources effectivement disponibles devront être vérifiées sur documentation et matériel. Le P4 ne dispose pas de Wi-Fi intégré ; la carte Waveshare utilise une solution compagnon, dont la communication n'est pas nécessaire à la première boucle motrice.

Les chiffres idéalisés de 3,2 GMAC/s INT16 par cœur à 400 MHz (8 MAC supposés par cycle), 6,4 GMAC/s bicœur, ou 12,8 GMAC/s INT8 bicœur ne sont **pas des performances mesurées** ni des débits garantis par XespV. La largeur de registre ne suffit pas à démontrer ce débit. Vérifier instructions, accumulateurs, cadence, accès mémoire et gains effectifs.

## Exemple de dimensionnement, sans engagement architectural

Le coût d'un réseau dépend de ses connexions actives et des opérations nécessaires à chaque cycle. La mémoire doit également accueillir les états internes et les informations utilisées pour l'apprentissage, au-delà des seuls poids synaptiques.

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
| Acquisition rapide des courants | Cadence à qualifier ; hypothèse agrégée de 80–160 kéch./s non validée |
| Tensions de phase en instrumentation | ADS1115 : au plus 430 conversions/s par phase en alternance idéale (voir [tensions](../04-materiel/05-conditionnement.md#tensions-de-phase)) |
| Inférence sensorimotrice | 1–5 kHz |
| Perception rapide / douleur | 1–5 kHz ou selon observabilité |
| Fatigue / capacité lente | 10–100 Hz |
| Communication | Événementielle et/ou périodique lente |
| Protection critique | Indépendante et adaptée au délai physique maximal admissible |

Ces cadences sont des hypothèses de dimensionnement, non des performances validées du P4. Les tensions filtrées et multiplexées sont acquises plus lentement que les courants et ne sont pas synchrones avec eux ; une boucle neuronale rapide ne dispose donc pas nécessairement d'une nouvelle mesure de tension à chaque cycle. Les horodatages et l'âge des observations doivent être pris en compte ; pour les tensions, voir l'[horodatage et âge des mesures](../04-materiel/06-conversion.md#horodatage-et-âge-des-mesures).

Un premier benchmark à 1 kHz est envisageable. Mesurer latences maximale et moyenne, jitter, mémoire, charge d'acquisition, synchronisation ADC/PWM, coût de plasticité, publication des poids et coexistence avec la communication. L'ordonnancement multicœur et les priorités doivent être définis après ces mesures ; l'apprentissage ne doit pas bloquer la boucle de commande.

## Budget de bout en bout

Mesurer séparément acquisition, inférence, plasticité, publication, communication et boucle complète sous concurrence, y compris les échéances manquées, les maxima observés et la marge disponible. Distinguer ces maxima d'une borne temporelle démontrée. Quantifier les états récurrents, traces d'éligibilité et buffers en plus des poids. XespV demeure facultatif tant que la référence scalaire respecte le budget.
