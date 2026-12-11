# Rotation continue — qualification logicielle

Référence `feat/stepper-sim` à `0da29e29d6955f3894ed7938f4f518f0a910b0e4`.
Essais sur Linux x86-64, Rust 1.100.1, SciPy 1.17.0 et Chromium 131.

## Cause et correction

C5.3 avait borné l’angle déroulé à ±1 000 rad après l’abandon d’une garde
qui rejetait aussi des équilibres stables. La borne s’appliquait à la
construction et à chacune des évaluations de l’état du RK4. Les fonctions
électriques réduisaient déjà la phase modulo 2π, mais cette opération ne
pouvait pas récupérer le déplacement perdu lorsque le RK4 calculait
`angle + h × vitesse` à partir d’un angle cumulé très grand. La gravité
évaluait directement le sinus de l’angle déroulé.

Le solveur intègre maintenant un angle mécanique local dans `[-π, π)`.
Ses états intermédiaires partagent le même repère. Le déplacement d’un
sous-pas accepté vaut au plus 0,1 rad grâce à la garde
`p × |ω| × h ≤ 0,1` avec `p ≥ 1`. Une seule correction de période
suffit donc à chaque extrémité de segment. Elle décale l’angle de ±2π et
modifie le compteur signé de tours, sans toucher à la vitesse ou aux autres
grandeurs de l’état. Le compteur appartient au même état transactionnel que
le moteur. Les recherches d’événement diode évaluent leurs candidats à partir
du même état de départ et retiennent le compteur du segment choisi.

Le facteur entier de cycles électriques par tour préserve la périodicité
du flux, des FCEM, du couple électromagnétique et du couple de détente.
L’excursion de l’angle local pendant les stages préserve également la
continuité du couple gravitationnel. Les gardes de stabilité, de pas,
de taux électriques, mécaniques et thermiques, de finitude et de validité
des paramètres restent actives.

L’AS5600, le rotor SVG et la consigne périodique du superviseur utilisent
l’angle local. Le suivi AS5600 continue de déterminer sa position cumulée
à partir de ses propres échantillons, avec les mêmes limites de cadence et
de déplacement. L’affichage cumulé et l’oscilloscope physique utilisent
toujours `State::angle_rad` en radians. Le seul ajout au JSON de l’observateur
est `rotor_angle_rad` dans `GET /api/state`. Les schémas de perception
enfant et parent conservent leurs champs.

## Résultats

| Essai | Résultat observé |
|---|---|
| Q1 — Représentation | Zéro, signe, ±π, ±2π, reconstruction et entrée de grande amplitude. 10 000 allers-retours d’amplitude ~1,86 × 10⁻⁹ rad de part et d’autre de π, à zéro tour et près des deux bornes de `i64`. Rejet transactionnel du débordement. Projection cumulée monotone vérifiée aux seuils ±2^53 et près des bornes de `i64`. |
| Q2 — Ancienne limite | Le moteur moyenné franchit ±1 000 rad. Le moteur alimenté atteint ±3 200 rad en partant de zéro. |
| Q3 — Endurance de rotation | 322 s virtuelles, vitesses asymptotiques de +40, 0, −40, 0 puis +40 rad/s. Écarts à la solution analytique sous 10⁻⁷ rad et 10⁻⁸ rad/s. Les phases restent ouvertes sous le seuil de conduction. |
| Q4 — Comparaison | Les 63 CSV SIM-01 hors chronométrage sont identiques octet par octet à la référence et aux empreintes C5.3. Les seuils de qualification historiques sont conservés. Le test du pont commuté vérifie l’identité bit à bit de l’état physique et du bilan électrique à zéro et à ±2^45 tours, sous excitation, roue libre et freinage. |
| Q5 — Capteurs | Le banc suit les passages 4095/0 et 0/4095 dans les deux sens et recalcule sa position par accumulation des deltas. Les trames enfant et parent sont identiques à zéro et après translation de ±2^45 tours. Les tests de demi-tour ambigu, de perte de référence et de débordement du compteur AS5600 passent. |
| Q6 — Non-régression | 195 tests du workspace en Debug et Release, dont SIM-01 (MOT-01 à MOT-06), SIM-02 (pont idéal, roue libre, bus dynamique), SIM-03 (mécanique/thermique), SIM-04 (mesures), SIM-05 (cadences), SIM-06 (banc), SIM-07 (profils R/L, supervision des broches et endurance) et SIM-08 (Lab et observation). |
| Q7 — Performances | Mesures ci-dessous sur l’ancien et le nouveau simulateur, avec deux charges identiques. |
| Q8 — Chromium | Depuis ±995 rad avec le profil nominal et une consigne de couple ±50 mN·m, les relevés atteignent +1 058,64 et −1 061,10 rad, à +53,82 et −55,12 rad/s. Rotation SVG et angle cumulé cohérents, historiques physiques continus, oscilloscopes parent de position et de déplacement alimentés. Passage en maintien à 0°, arrêt puis réinitialisation à l’angle du profil validés. |

### Comparaison DOP853

L’oracle historique C5.1 est signalé indisponible dans le dépôt. Le nouveau
contrôle indépendant utilise SciPy DOP853 avec un pas maximal de 250 µs,
`rtol=2e-13` et `atol=1e-14`. Il résout les cinq équations couplées du moteur
moyenné à partir de ±3,1 rad, avec gravité, détente, couple appliqué et deux
tensions de signe opposé. Chaque trajectoire franchit sa frontière ±π.
Le tableau donne les maxima absolus sur 3 000 points, à la cadence de 1 ms.
L’énergie stockée inclut les énergies cinétique, magnétique, de pesanteur,
de détente et thermique au-dessus de l’ambiante.

| Grandeur | Candidat − ancien | Candidat − DOP853 |
|---|---:|---:|
| Position (rad) | 5,33 × 10⁻¹⁵ | 4,39 × 10⁻¹² |
| Vitesse (rad/s) | 1,19 × 10⁻¹² | 5,45 × 10⁻⁹ |
| Courants de phase, max. (A) | 3,72 × 10⁻¹⁴ | 1,79 × 10⁻¹⁰ |
| Tensions de phase (V) | 0 | 0 |
| FCEM, max. (V) | 2,12 × 10⁻¹³ | 9,47 × 10⁻¹⁰ |
| Couple électromagnétique (N·m) | 7,57 × 10⁻¹⁵ | 3,62 × 10⁻¹¹ |
| Couple de détente (N·m) | 9,09 × 10⁻¹⁵ | 5,07 × 10⁻¹² |
| Couple gravitationnel (N·m) | 1,60 × 10⁻¹⁷ | 1,32 × 10⁻¹⁴ |
| Température (°C) | 0 | 5,29 × 10⁻¹³ |
| Énergie stockée (J) | 2,78 × 10⁻¹⁷ | 1,32 × 10⁻¹¹ |

### Performances et mémoire

| Mesure en Release | Référence | Candidat |
|---|---:|---:|
| Moteur moyenné, médiane de 9 séries de 100 000 appels, µs/appel de 100 µs | 5,38 | 5,56 |
| Moteur moyenné, étendue observée, µs/appel | 5,12–5,87 | 5,06–6,03 |
| Endurance SIM-07C, deux bancs de 1,2 million de cycles chacun, temps mural | 100,23 s | 100,33 s |
| Endurance SIM-07C, temps processeur par cycle de banc | 41,59 µs | 41,51 µs |
| Endurance SIM-07C, pic RSS du processus | 9 216 Kio | 9 216 Kio |
| Taille de `Motor` / `PoweredMotor` / `Bench` (x86-64) | 192 / 352 / 2 056 octets | 200 / 360 / 2 064 octets |

Le surcoût du moteur moyenné dans cette série est de 3,3 %, dans la
dispersion des mesures. L’essai du banc complet est stable à 0,1 % près
en temps mural. La normalisation fait au plus deux comparaisons par
extrémité de segment, puis une addition flottante et une mise à jour
entière vérifiée lorsqu’une frontière est franchie. Son coût est compris
dans ces mesures. Le compteur ajoute 8 octets par état moteur persistant
et le changement ne crée aucune allocation sur le tas. Les buffers
d’acquisition et leurs allocations existantes suivent les mêmes chemins.

### Revue indépendante

La revue a détecté un recul possible de la projection cumulée lorsque deux
tours adjacents se convertissent vers le même `f64`. Le correctif et le test
de monotonie ont été revus, puis vérifiés sur 108 254 franchissements
supplémentaires. La revue a également vérifié la quantification AS5600
immédiatement de part et d’autre de zéro. Aucun constat ouvert.

### Reproduction

```sh
cargo test --locked --workspace --no-fail-fast
cargo test --locked --release --workspace --no-fail-fast
cargo test --locked --release -p stepper-sim --test sim_rotation -- --ignored --nocapture
cargo test --locked --release -p stepper-sim --test sim07_endurance -- endurance_60_virtual_seconds --exact --ignored
```

Compiler `probe.rs` en Release dans un paquet Cargo temporaire dont l’unique
dépendance est `stepper-sim` par chemin. Compiler une fois contre `0da29e2` et
une fois contre le candidat. Exécuter les deux binaires sans argument, puis
appeler `python oracle.py ancien.csv candidat.csv` sur leurs sorties. L’argument
`perf` mesure une séquence de 100 000 appels de 100 µs, soit un million de
sous-pas, et affiche la taille des principaux objets.

## Limites résiduelles

- À l’initialisation, l’entrée cumulée est un `f64` fini de magnitude
  strictement inférieure à 2^50 tours. L’espacement de l’entrée est au
  maximum de 1 rad à cette borne. Cette contrainte concerne le chargement
  d’une position de départ.
- La résolution locale est indépendante du nombre de tours. À proximité de
  π, l’espacement est d’environ 4,4 × 10⁻¹⁶ rad. Les erreurs d’intégration
  et d’arrondi peuvent s’accumuler avec le temps. La période est représentée
  par la constante `f64` `TAU`.
- La projection cumulée perd progressivement les petits déplacements. Au-delà
  de 2^53 tours, la projection utilise le compteur seul et peut présenter
  des plateaux. Un débordement du compteur `i64` fait échouer le pas avant
  publication. Les horloges et les protections du solveur ont leurs propres
  limites. L’AS5600 conserve sa résolution de 4 096 codes par tour.
