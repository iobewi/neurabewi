# Perceptions brutes du contrôleur

Le protocole TCP local v2 transmet les codes SAR des deux voies INA240, du bus VM et du pont NTC. Le banc publie séparément les codes différentiels ADS1115 pour l’instrumentation du Lab, la caractérisation et la future qualification du moteur. L’AS5600 alimente la vue du parent. Le Lab peut inspecter cette vue pour le diagnostic.

## Publication v2

Les messages JSON sont précédés d’une longueur non nulle sur quatre octets, en ordre réseau, bornée à 2 048 octets. À la connexion, le contrôleur envoie un `Hello` contenant `version: 2` et sa graine. Le Lab exige exactement cette version et ferme la connexion en cas de version différente, avant d’attacher le contrôleur. Un client v1 et un Lab v2 sont incompatibles. Un Lab v1 refuse aussi le `Hello` v2. Le tick v1 portait un tableau de six valeurs physiques. Le décodeur v2 exige la résolution SAR et la structure décrite ci-dessous. Il rejette le tableau historique même si on lui ajoute une résolution.

| Champ du tick | Contenu |
|---|---|
| `id` | Génération et nombre de cycles PWM accomplis |
| `now` | Temps virtuel du snapshot, en nanosecondes |
| `adc_bits` | Résolution commune du SAR, de 1 à 16 bits, fournie par le banc |
| `measurements.current` | Deux observations INA240, phase A puis phase B |
| `measurements.bus` | Observation du pont VM |
| `measurements.temperature` | Observation du pont NTC |

Chaque voie porte `null` tant qu’aucune observation n’a été publiée. Une observation publiée porte `sequence`, `t_start`, `t_ready`, `t_available`, `raw`, `saturated` et `quality`. Les temps sont exprimés en nanosecondes virtuelles. Une mesure périmée ou invalide reste identifiable. Son code reste présent si le SAR en a fourni un. Une acquisition en échec porte `raw: null`. Les seules qualités publiées sont `fresh`, `stale` et `invalid`. La réponse continue d’identifier la génération et le cycle PWM qu’elle vise.

## Encodage et validité

Un code frais, publié, non saturé et compris entre 0 et `2^adc_bits − 1` est encodé en Q15 par division entière. La formule est `⌊code × 65535 / (2^adc_bits − 1)⌋ − 32768`. La disponibilité vaut 4096 pour ce code. Quand un critère échoue, la valeur et la disponibilité valent zéro. Dans les douze entrées historiques du réseau, les indices 2 et 3 ainsi que 8 et 9 restent à zéro. Les quatre voies actives occupent les indices 0, 1, 4 et 5, suivis des quatre indicateurs correspondants aux indices 6, 7, 10 et 11.

Le banc marque les rails du SAR et l’écrêtage de l’INA240. La validité NTC conserve les limites de la table et les défauts de rail. Le banc détermine l’intervalle de codes NTC admissibles lors de sa construction et compare ensuite les codes à cet intervalle. Les limites de l’INA240 sont contrôlées directement à partir du code et des paramètres du montage. La fraîcheur reste calculée depuis la fin de conversion d’après les âges maximaux du profil.

## Grandeurs physiques disponibles

| Emplacement | Conversion et usage |
|---|---|
| Simulateur et modèles de capteurs | État du moteur → tensions, courant, résistance NTC et signaux analogiques simulés → codes SAR ou ADS1115. Angle simulé → codes AS5600 pour le parent. Ces calculs produisent les mesures virtuelles et maintiennent la physique du banc. |
| Configuration du banc | Paramètres analogiques INA240 et limites de la table NTC utilisés pour statuer sur la validité des codes. La traduction des limites NTC a lieu à la construction du banc. |
| Lab et diagnostic à la demande | SAR → µV, tension INA240 → µA, pont VM → µV du bus, pont NTC → Ω puis centièmes de °C, code différentiel ADS1115 → µV sur la phase. Les horodatages et les codes d’origine sont conservés. Le Lab affiche aussi les grandeurs physiques du modèle et la position de référence du parent. |
| Pilotes et helpers `hw-*` | Conversions génériques à disposition du Lab, de la caractérisation et de la configuration de protections. Les paramètres du montage restent fournis par l’appelant. |
| Tests de la plante | Projection Q15 idéale historique à partir de l’état physique pour les tests du simulateur. La perception de l’Embryon passe par le protocole v2. |

Les essais historiques réalisés en v1 utilisent un contrat d’entrée différent. Une campagne dédiée reste nécessaire pour évaluer le comportement neuronal alimenté par les codes bruts v2.
