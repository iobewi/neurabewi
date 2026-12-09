# SIM-01 — Qualification analytique du modèle électrique et magnétique

> **Référence expérimentale** (candidat `7c130f8`, MOT-06 FAIL), conservée
> telle quelle à la demande de la revue. Suite : `RAPPORT-R1.md`.

Campagne sur hôte de `crates/stepper-sim`. Elle vérifie la **cohérence
mathématique** du modèle, pas sa fidélité au moteur réel.

## 1. Identification

| Élément | Valeur |
|---|---|
| Dépôt / PR | iobewi/neurabewi, PR #9, branche `feat/stepper-sim` |
| Candidat qualifié | `f240c11e353552e44b02bfbe424a2696cb65ce3c` |
| Commits de la campagne | trois commits sur `feat/stepper-sim` au-dessus de f240c11 : formatage et Cargo.lock, correction A4, tests et rapport |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |
| Périmètre modifié | `crates/stepper-sim` et `Cargo.lock` uniquement ; aucune crate `hw-*` ni `neural-core` touchée |

## 2. Étape 1 — état initial du candidat

| Commande | Résultat sur f240c11 |
|---|---|
| `cargo fmt -p stepper-sim --check` | **FAIL** : 38 écarts dans `hardware.rs`, `lib.rs`, `mechanical.rs`, `sensors.rs`, `tests/hardware.rs` et `tests/plant.rs` |
| `cargo clippy -p stepper-sim --all-targets -- -D warnings` | PASS, avec l'avertissement cargo `missing [lints] to inherit [workspace.lints]` (voir A2) |
| `cargo test -p stepper-sim` | PASS 11/11 (hardware 3, plant 8) |
| `cargo test -p stepper-sim --release` | PASS 11/11 |

## 3. Méthode

- **Boîte noire.** Seuls `Motor::new`, `Motor::step` et `Motor::observe` sont
  appelés. Les valeurs attendues sont calculées dans les tests à partir des
  équations physiques. Le seul élément repris du contrat est la conversion
  Q15 → tension, `cmd/32768 × Vs`, qui définit l'entrée.
- **Moteurs.** Quatre descriptions `hw_stepper::StepperMotor` (bipolaire,
  2 phases, 200 pas/tour, donc p = 50 cycles électriques par tour) :

  | Cas | R (Ω) | L (mH) | τ (ms) | I nominal (A) | Kt (N·m/A) | Vs = R·I (V) |
  |---|---|---|---|---|---|---|
  | nema17-annonce | 2,7 | 4,7 | 1,741 | 1,5 | 0,18 | 4,05 |
  | basse-impedance | 1,1 | 2,2 | 2,000 | 2,5 | 0,12 | 2,75 |
  | haute-impedance | 8,0 | 15 | 1,875 | 0,6 | 0,35 | 4,80 |
  | tau-court | 0,9 | 0,45 | 0,500 | 3,0 | 0,08 | 2,70 |

- **Environnement.** Couple de détente nul, frottement visqueux nul,
  coefficient thermique du cuivre nul (R constante). Le modèle thermique est
  hors périmètre de SIM-01.
- **Commandes.** Q15 de ±1000 à 32767, positives et négatives.
- **Angles.** 24 points par tour électrique, plus 5 valeurs non remarquables.
- **Pas d'intégration.** `max_substep_s` ∈ {10 ; 5 ; 2,5} µs, avec des appels
  `step` de 100 µs, ce qui donne des sous-pas exacts de 10, 20 et 40 par appel.
- **Critère par point.** |obtenu − attendu| ≤ 0,1 % × |attendu| + tolérance
  absolue :
  - **courant : 1 µA**, soit 1/1600 du LSB de la chaîne INA240A1 + ADC 12 bits
    (≈ 1,6 mA) et plus de 10⁶ fois sous les courants testés ;
  - **couple : 1 µN·m**, soit ≈ 3·10⁻⁶ du plus petit couple crête testé ;
  - **instant de passage par zéro (MOT-04)** : Δt²/(8τ), la borne d'erreur de
    l'interpolation linéaire d'une exponentielle sur la grille de 100 µs.

  Ces tolérances ont été fixées avant exécution et n'ont pas été modifiées
  après les échecs.
- **Mesure du couple.** T = J·Δω/Δt sur 1 ms, avec une inertie additionnelle
  de 10³ kg·m² (rotor quasi bloqué). La dérive angulaire reste < 3·10⁻⁵ rad
  électrique et elle est mesurée (`phi_drift`). Le couple attendu est évalué à
  l'angle observé.

## 4. Expériences et équations de référence

| ID | Test (`tests/`) | Référence analytique |
|---|---|---|
| MOT-01 | `sim01_mot01_rl_step.rs` | Rotor immobile à φ = 0 (FCEM nulle) : i(t) = (V/R)(1 − e^(−t/τ)) ; iB = 0 ; ω = 0 |
| MOT-02 | `sim01_mot02_zero_voltage_decay.rs` | Commande nulle = court-circuit idéal (freinage, **pas** la roue libre, qui relève de SIM-02) : i(t) = I0·e^(−t/τ) |
| MOT-03 | `sim01_mot03_phase_symmetry.rs` | Électrique : la phase B à φ = π/2 donne la même réponse RL que la phase A à φ = 0. Magnétique : T_B(φ + π/2) = T_A(φ) = −Kt·I·sin φ |
| MOT-04 | `sim01_mot04_polarity.rs` | i(−V) = −i(V) ; inversion sous courant : i(t) = V'/R + (I0 − V'/R)e^(−t/τ), avec un zéro à t0 = τ·ln(1 − I0·R/V') ; T(−I) = −T(I) |
| MOT-05 | `sim01_mot05_torque_angle.rs` | T = Kt(−iA·sin φ + iB·cos φ), φ = pθ, avec les courants établis I = V/R |
| MOT-06 | `sim01_mot06_back_emf.rs` | Enroulements court-circuités, ω quasi constant, ωe = pω, Z = R + jωe·L, α = arg Z : iA = (Ktω/\|Z\|)sin(φ − α), iB = −(Ktω/\|Z\|)cos(φ − α) ; T = −Kt²ωR/\|Z\|² ; réciprocité T·ω = −R(iA² + iB²) |

Les vitesses MOT-06 sont ω ∈ {2 ; 8 ; 20} rad/s, soit ωe = 100, 400 et
1000 rad/s (16 à 159 Hz électriques, 0,3 à 3,2 tr/s).

## 5. Résultats

### 5.1 Exécutions finales (après corrections)

| Commande | Résultat |
|---|---|
| `cargo fmt -p stepper-sim --check` | PASS |
| `cargo clippy -p stepper-sim --all-targets -- -D warnings` | PASS (l'avertissement de manifeste A2 subsiste) |
| `cargo test -p stepper-sim` (Debug) | **19 PASS / 1 FAIL** sur 20 : hardware 3/3, plant 8/8, MOT-01 1/1, MOT-02 1/1, MOT-03 2/2, MOT-04 3/3, MOT-05 1/1, MOT-06 0/1 |
| `cargo test -p stepper-sim --release` | **19 PASS / 1 FAIL**, même répartition |

Les CSV produits en Debug et en Release sont identiques octet par octet.

### 5.2 Synthèse par expérience (les trois pas confondus)

| ID | Points comparés | FAIL | Erreur abs. max | Erreur rel. max* | Verdict |
|---|---|---|---|---|---|
| MOT-01 | 11 100 | 0 | 5,8·10⁻¹⁵ A | 2,5·10⁻¹⁵ | **PASS** |
| MOT-02 | 8 820 | 0 | 1,9·10⁻¹⁵ A | 8,4·10⁻¹⁵ | **PASS** |
| MOT-03 | 7 668 | 0 | 5,8·10⁻¹⁵ A ; 2,5·10⁻⁷ N·m | 1,2·10⁻⁶ | **PASS** |
| MOT-04 | 11 934 | 0 | 6,2·10⁻¹⁵ A ; 1,2·10⁻⁷ N·m ; 2,5 µs sur t0 | 9,6·10⁻⁷ (couple) | **PASS** |
| MOT-05 | 5 220 | 0 | 1,8·10⁻⁶ A ; 2,5·10⁻⁷ N·m | 1,2·10⁻⁶ | **PASS** |
| MOT-06 | 21 708 | 9 | 2,8·10⁻⁵ A ; 4,7·10⁻⁷ N·m | 1,4·10⁻³ (courants instantanés) | **FAIL** (PASS à 2,5 µs, FAIL à 10 et 5 µs) |

\* Relative, sur les points où |attendu| ≥ 1 % de la crête de la série.

Lecture :

- **Solutions exactes à l'arrondi près.** MOT-01, MOT-02, MOT-04 (courant)
  et MOT-03 (électrique) sont exacts à l'arrondi flottant (≤ 10⁻¹⁴), quel que
  soit le pas : l'intégrateur exponentiel est exact à FCEM constante.
- **Symétrie des phases.** Elle est exacte : iB − iA = 0 bit à bit, et
  T_B − T_A ≤ 5,4·10⁻¹⁴ N·m.
- **Antisymétrie en polarité.** Elle est exacte : i(+V) + i(−V) = 0 bit à bit.
- **Erreurs couple et courant de MOT-05 (~10⁻⁶ relatif).** Elles viennent de
  la mesure, pas du modèle : le terme résiduel e^(−30) des transitoires, et la
  dérive du rotor quasi bloqué pendant la mesure. Ce plancher est indépendant
  de h.

Le détail par grandeur et par pas est dans `traces/*-worst.csv`. Les CSV
complets (7,6 Mo) se régénèrent avec `cargo test -p stepper-sim` dans
`target/tmp/sim01/`.

### 5.3 Convergence (étape 3)

Erreur max sur les courants instantanés et sur le couple de freinage de
MOT-06 (pire des quatre moteurs) :

| Version | ω (rad/s) | Grandeur | 10 µs | 5 µs | 2,5 µs | Ordre 10→5 | Ordre 5→2,5 |
|---|---|---|---|---|---|---|---|
| f240c11 | 2 | i (A) | 1,07e-4 | 5,37e-5 | 2,70e-5 | 1,00 | 0,99 |
| f240c11 | 8 | i (A) | 1,40e-3 | 6,99e-4 | 3,49e-4 | 1,00 | 1,00 |
| f240c11 | 20 | i (A) | 7,98e-3 | 3,98e-3 | 1,99e-3 | 1,00 | 1,00 |
| f240c11 | 20 | T (N·m) | 6,37e-4 | 3,18e-4 | 1,59e-4 | 1,00 | 1,00 |
| corrigé | 2 | i (A) | 5,67e-7 | 5,29e-7 | 5,21e-7 | plancher | plancher |
| corrigé | 8 | i (A) | 4,78e-6 | 1,29e-6 | 7,39e-7 | 1,89 | 0,81 (plancher) |
| corrigé | 20 | i (A) | 2,77e-5 | 7,16e-6 | 2,05e-6 | 1,95 | 1,81 |
| corrigé | 20 | T (N·m) | 4,66e-7 | 1,11e-7 | 3,84e-8 | 2,07 | 1,53 |

Pour les autres expériences, l'erreur est indépendante de h, à l'arrondi
près (MOT-01 à MOT-04), ou dominée par le plancher de mesure (MOT-05) : il n'y
a pas d'ordre à estimer.

Sur f240c11, MOT-06 échouait sur **6 832 / 21 708 points** à tous les pas, et
le couple de freinage à 20 rad/s était faux de 0,2 à 1 %. Après correction,
il reste **9 points**, tous à 10 µs ou 5 µs.

Ces 9 points tombent près des passages par zéro d'un courant sinusoïdal. La
tolérance relative y est presque nulle, et l'écart (2,7·10⁻⁵ A au pire, cas
`tau-court`, ωe = 1000 rad/s, h = 10 µs) dépasse le seuil absolu de 1 µA :

| Cas | h (µs) | Point | Attendu (A) | Obtenu (A) | \|e\| (A) |
|---|---|---|---|---|---|
| nema17-annonce | 10 | iB, ω = 20, k = 46 | 1,4456e-3 | 1,4424e-3 | 3,2e-6 |
| haute-impedance | 10 | iA, ω = 20, k = 9 | 1,4323e-4 | 1,4511e-4 | 1,9e-6 |
| tau-court | 10 | iA, ω = 8, k = 19 | −1,3271e-3 | −1,3318e-3 | 4,7e-6 |
| tau-court | 10 | iA, ω = 8, k = 176 | −3,6648e-3 | −3,6696e-3 | 4,7e-6 |
| tau-court | 10 | iB, ω = 20, k = 3 | 6,4455e-3 | 6,4723e-3 | 2,7e-5 |
| tau-court | 10 | iB, ω = 20, k = 66 | −2,0098e-2 | −2,0071e-2 | 2,7e-5 |
| tau-court | 10 | iA, ω = 20, k = 113 | −2,3190e-4 | −2,0511e-4 | 2,7e-5 |
| tau-court | 10 | iB, ω = 20, k = 160 | −1,9654e-2 | −1,9681e-2 | 2,7e-5 |
| tau-court | 5 | iA, ω = 20, k = 113 | 3,7434e-3 | 3,7503e-3 | 6,9e-6 |

Rapportée à l'amplitude du courant, l'erreur reste ≤ 1,7·10⁻⁵, et le couple
moyen comme la réciprocité passent partout. Le critère par point n'a
cependant pas été modifié, d'où le verdict FAIL.

Traces : `traces/mot0*-trace-*.csv` (attendu, obtenu et erreur dans le
temps), et `traces/avant-correction/` (MOT-06 sur f240c11).

## 6. Anomalies et corrections

| # | Anomalie | Gravité | Action |
|---|---|---|---|
| A1 | `cargo fmt --check` échoue (38 écarts) | Mineure | **Corrigé** par `cargo fmt -p stepper-sim`, sans changement de logique |
| A2 | `stepper-sim` n'hérite pas de `[workspace.lints]` (avertissement cargo `missing_lints_inheritance`). Clippy `-D warnings` passe donc sans `missing_docs` ni `clippy::pedantic`. Un essai avec `[lints] workspace = true` donne 77 erreurs dans la bibliothèque : 52 `missing_docs`, 5 sections `# Errors` manquantes, le reste pedantic (casts, `#[must_use]`, noms de variables), aucune numérique | Mineure (qualité) | **Non corrigé**, hors périmètre SIM-01. Recommandé avant fusion : ajouter `[lints] workspace = true` et documenter l'API |
| A3 | `Cargo.lock` du candidat ne contient pas `stepper-sim` : `cargo metadata --locked` échoue | Mineure (reproductibilité CI) | **Corrigé** : `Cargo.lock` régénéré (ajout de l'entrée `stepper-sim` seulement, aucune version de dépendance changée) |
| A4 | **FCEM gelée à l'angle du début de sous-pas** : le courant induit est déphasé de −ωe·h/2 (mesuré : −5,005·10⁻³ rad pour −5,000·10⁻³ prédit à ωe = 1000 rad/s, h = 10 µs). Erreur d'ordre 1, et couple de freinage faux jusqu'à 1 % au pas par défaut de 10 µs | **Majeure** pour MOT-06 | **Corrigé** dans `src/lib.rs` : FCEM évaluée à l'angle du milieu du sous-pas, φ + ½·h·ω·p. Ordre 1 → ordre 2 ; erreur divisée par 290 (courant) et 1370 (couple) à 20 rad/s et 10 µs. Les 11 tests d'origine passent toujours |
| A5 | Erreur résiduelle d'ordre 2 de MOT-06 au-dessus du seuil de 1 µA aux passages par zéro, pour h ≥ 5 µs et ωe ≥ 400 rad/s | Mineure | **Ouverte** (verdict FAIL). Options pour la revue : (a) intégrer exactement la FCEM sinusoïdale sur le sous-pas, la solution étant fermée à ω constant ; (b) borner `max_substep_s` en fonction de ωe dans `valid()` ; (c) fixer par décision de revue un critère de courant rapporté à l'amplitude crête. Aucune n'a été appliquée |
| O1 | Commande Q15 asymétrique : +32767 donne +0,99997·Vs, alors que −32768 donne −Vs (3,05·10⁻⁵ relatif). `hardware::averaged_slow_decay` produit +32767 en avant et −32768 en arrière | Observation | Aucune. Les tests utilisent des commandes exactement opposées (±cmd). À retenir pour SIM-02 |

Diff de la correction A4, avant `cargo fmt` :

```diff
-            let emf_a = -p.torque_constant * s.velocity_rad_s * sin;
-            let emf_b = p.torque_constant * s.velocity_rad_s * cos;
+            let phi_mid = phi + 0.5 * h * s.velocity_rad_s * f64::from(p.electrical_cycles_per_rev);
+            let (sin_mid, cos_mid) = phi_mid.sin_cos();
+            let emf_a = -p.torque_constant * s.velocity_rad_s * sin_mid;
+            let emf_b = p.torque_constant * s.velocity_rad_s * cos_mid;
```

Le couple reste évalué à l'angle et aux courants du début de sous-pas. La
réciprocité mesurée (T·ω + R·i²) est ≤ 1,3·10⁻⁵ relatif à 10 µs.

## 7. Limites résiduelles du modèle

- Cohérence mathématique uniquement : aucune comparaison au moteur physique,
  puisque Kt, R, L et la détente sont des paramètres d'entrée.
- Machine diphasée sinusoïdale idéale : pas de saturation, pas d'harmoniques
  de FCEM ou de couple, pas de couplage mutuel entre phases, L indépendante
  de l'angle et du courant.
- Tension nulle = court-circuit idéal. La roue libre et la décroissance rapide
  du HR8833 (SIM-02) ne sont pas modélisées : `averaged_slow_decay` rend `None`
  dans ces cas.
- Commande moyennée : pas d'ondulation PWM, pas de temps mort, pas de chute
  de tension dans le pont.
- Couple calculé de façon explicite au début de sous-pas, et mécanique en
  Euler semi-implicite : non qualifiés ici en dynamique libre (hors SIM-01).
- Modèle thermique (R(T)) neutralisé pendant la campagne : non qualifié.
- Couple de détente (`−Td·sin 4φ`) neutralisé : non qualifié.

## 8. Verdicts

| ID | Expérience | Verdict |
|---|---|---|
| MOT-01 | Réponse RL à un échelon de tension | **PASS** |
| MOT-02 | Décroissance sous tension nulle (freinage idéal) | **PASS** |
| MOT-03 | Symétrie électrique et magnétique des phases | **PASS** |
| MOT-04 | Inversion de polarité | **PASS** |
| MOT-05 | Couple électromagnétique en fonction de l'angle | **PASS** |
| MOT-06 | FCEM et réciprocité électromécanique | **FAIL** : 9 / 21 708 points à h ∈ {10 ; 5} µs après correction A4 ; PASS à 2,5 µs. Sur f240c11, FAIL massif (6 832 points, erreur d'ordre 1) |

La campagne SIM-01 n'est pas close : il faut une décision de revue sur A5
avant SIM-02. La PR n'a pas été fusionnée.
