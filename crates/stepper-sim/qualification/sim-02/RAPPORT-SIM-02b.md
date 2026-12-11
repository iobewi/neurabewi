# SIM-02b — Qualification de la roue libre HR8833 (diodes, extinction, régénération)

## 1. Identification

| Élément | Valeur |
|---|---|
| PR / branche | iobewi/neurabewi #9, `feat/stepper-sim` |
| Candidat | `fd515926b73f12b4558e06a931b05fd6ebf722fd` (commits `743d388` et `fd51592`) |
| Formatage | `aa7423c` : `cargo fmt -p stepper-sim`, commit exclusivement dédié au formatage |
| Référence SIM-02a | `b9013420fc5b8d9a36a7869a6d058978427a850e` |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |

Le candidat ajoute :

- **`bridge/coast.rs`** : un modèle hybride de diodes idéales à chute
  constante. Quand le courant n'est pas nul, la tension aux bornes vaut
  −signe(i)·(VM + 2·Vd). Quand le courant est nul et que |e| ≤ VM + 2·Vd,
  l'enroulement est ouvert (v = e). Les événements « courant nul » et « seuil
  franchi » sont encadrés par un échantillonnage à mi-pas et en fin de pas,
  puis localisés par 40 bissections.
- **`integration::advance_boundaries`** : les conditions aux limites
  (tension imposée ou enroulement ouvert) passent par la même plante RK4.
- **Deux fonctions publiques** : `step_static_with_diodes` et
  `step_period_with_diodes`. Les API de SIM-02a gardent leur contrat de rejet
  de la roue libre.
- **Sept tests** dans `tests/sim02b_coast.rs`.

Les crates `hw-*` et `neural-core` sont inchangées : leur diff depuis
`b901342` est vide.

## 2. Contrôles

| Commande | `fd51592` (candidat) | `aa7423c` (candidat formaté) |
|---|---|---|
| `cargo fmt -p stepper-sim --check` | **FAIL** : 6 écarts (`bridge/coast.rs`, `integration.rs`, `tests/sim02b_coast.rs`) | PASS |
| `cargo clippy -p stepper-sim --all-targets --locked -- -D warnings` | PASS | PASS, 0 avertissement |
| `cargo test -p stepper-sim --locked --no-fail-fast` (Debug) | 48 PASS / 0 FAIL | **48 PASS / 0 FAIL** |
| `cargo test -p stepper-sim --release --locked --no-fail-fast` | 48 PASS / 0 FAIL | **48 PASS / 0 FAIL** |

Le commit `aa7423c` ne contient que la sortie de `cargo fmt`. Contrôle : en
ignorant les blancs et les virgules finales, le contenu des trois fichiers est
identique avant et après.

## 3. Critères d'acceptation

| Critère | Test(s) | Mesure indépendante (diagnostic, §4) | Résultat |
|---|---|---|---|
| 48 tests PASS en Debug et Release | suite complète | — | **PASS** |
| Non-régression des 41 tests historiques | 35 SIM-01 + 6 SIM-02a | — | **PASS** |
| Identité des 63 CSV historiques | comparaison octet par octet | Empreintes SHA-256 identiques à C5.3 (`b/sha256-csv-debug.txt`) ; Debug = Release | **PASS** (63/63) |
| Concordance avec la décroissance RL analytique | `diode_decay_matches_rl_and_stops_at_zero` | Erreur max de 4,0e-11 A à 10 µs | **PASS** |
| Extinction sans inversion parasite | idem : i ≥ 0, puis exactement 0 et v = e | Aucun courant négatif ; extinction encadrée entre 400 et 450 µs pour t_ext analytique = 430,8 µs ; aucun échantillon non nul au-delà | **PASS** |
| Continuité aux fronts MLI | `commutation_preserves_current_and_reverse_symmetry` | Écart sur 1 ps : 2,2e-9 A (excitation → roue libre) et 9,1e-10 A (roue libre → excitation), soit exactement di/dt × 1 ps : aucun saut | **PASS** |
| Conduction en génératrice au-delà du seuil | `open_winding_regenerates_only_above_clamp` | La conduction démarre quand \|e\| franchit 5,100 V (5,0975 V avant, 5,1083 V après, à la résolution de 1 µs) ; vB = +5,1 V, iB < 0 | **PASS** |
| Bilan énergétique (cuivre, diodes, bus) | `diode_decay_returns_energy_and_dissipates_copper_and_diode_losses` | Répartition de E0 = 1,2066 mJ : bus 61,4 %, cuivre 23,7 %, diodes 15,0 % ; résidu relatif de −3,0e-5 / −8,0e-6 / −1,7e-6 / −5,0e-7 pour une quadrature de 4 / 2 / 1 / 0,5 µs (ordre 2, limité par la quadrature) | **PASS** |
| Convergence à 10, 5 et 2,5 µs pour la décroissance | `diode_decay_matches_rl_and_stops_at_zero` (tolérance 1e-8 A à chaque pas) | 4,05e-11 / 2,52e-12 / 1,57e-13 A, **ordre 4,0** | **PASS** |

## 4. Diagnostic de mesure

Le diagnostic a été exécuté dans une copie jetable de `aa7423c`. Il n'appelle
que l'API publique et n'est pas commité dans `tests/`. Sources :
`b/diagnostic_mesures.rs.txt` et `b/diagnostic_convergence.rs.txt`. Sortie :
`b/logs/diagnostic.log`.

MLI à décroissance rapide en **conduction continue**, sur 400 périodes de
50 µs, comparée à la récurrence analytique par morceaux :

| Rapport cyclique | 10 µs | 5 µs | 2,5 µs | Courant établi |
|---|---|---|---|---|
| 75 % | 2,6e-11 A | 1,0e-12 A | 9,8e-14 A | 0,644 A |
| 90 % | 2,2e-11 A | 2,1e-12 A | 1,3e-13 A | 1,156 A |
| 95 % | 2,7e-11 A | 1,6e-12 A | 1,2e-13 A | 1,328 A |

## 5. Observations pour la revue (sans effet sur le verdict)

1. **Le test `fast_pwm_matches_piecewise_analytic_response` est vide.** Avec
   un rapport cyclique de 25 %, le courant s'éteint à chaque période (montée
   d'environ 17 mA, puis décroissance de 1 700 A/s pendant 37,5 µs). Le test
   ne compare la valeur qu'en fin de période : l'attendu et le modèle y valent
   tous deux 0, et l'erreur mesurée est exactement 0. Il valide l'extinction
   dans une MLI, pas la valeur du courant. La conduction continue est exacte
   (§4), mais il est recommandé de renforcer ce test avec un rapport cyclique
   d'au moins 75 % ou un échantillonnage en cours de période.
2. **Convergence non affirmée par les tests.** Elle n'est vérifiée que par une
   tolérance de 10⁻⁸ A à chaque pas. L'ordre 4 est mesuré par le diagnostic,
   pas affirmé par un test.
3. **Événements rasants.** Un passage par zéro qui n'est pas encadré dans un
   sous-pas n'est pas garanti détecté ; c'est documenté dans le code et dans
   `PLAN.md`.
4. **Projection à zéro.** À chaque événement, le courant est ramené
   exactement à zéro, du côté franchi de l'encadrement (résolution relative de
   2⁻⁴⁰). La discontinuité d'énergie qui en résulte est négligeable.
5. **Modèle idéal non calibré.** Bus absorbant idéal, chute de diode
   constante (0,5 V dans les tests) : ni R_on, ni dynamique d'alimentation,
   ni temps mort. Ces points relèvent de SIM-02c (`PLAN.md`).

## 6. Verdict

**SIM-02b (`fd51592`, formaté en `aa7423c`) : PASS.** Tous les critères
d'acceptation sont satisfaits.

Le candidat brut échouait seulement sur `fmt --check`, corrigé dans un commit
dédié au formatage. Ni le modèle ni les critères n'ont été modifiés.
L'observation 1 est à transmettre à l'auteur. SIM-02c n'est pas commencé et
la PR n'est pas fusionnée.

Journaux : `b/logs/`, pour le candidat brut, le candidat formaté et le
diagnostic.
