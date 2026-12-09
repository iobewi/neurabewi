# SIM-01 — Qualification officielle du candidat C5.1

Ce rapport fait suite à `RAPPORT.md` (référence `7c130f8`) et à
`RAPPORT-R1.md` (C4, `4759151`). Il qualifie l'intégration RK4 de la plante
couplée complète (revue R3). La campagne valide la cohérence mathématique du
modèle, pas sa fidélité au moteur réel.

## 1. Identification

| Élément | Valeur |
|---|---|
| PR / branche | iobewi/neurabewi #9, `feat/stepper-sim` |
| C5 (publié) | `24f8f103a328ca1715044592497a71753dde32a5` : **BLOCKED**, ne compile pas (§2) |
| C5.1 (candidat qualifié) | `a7367ca46a5bc9c5113312d4da0d02e88650ccb6` |
| Formatage | `5df808a` : `cargo fmt -p stepper-sim`, commit exclusivement dédié au formatage |
| Référence comparative C4 | `475915117938db777eb723a519f5da809314c00e` |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |

## 2. Historique : C5 bloqué

C5 (`24f8f10`) ne compilait pas : `unexpected closing delimiter` à
`electrical.rs:25`. Le commit `d1ee36c` avait supprimé `advance()` et
`Substep`, mais laissé un fragment de `Substep` et la fonction morte
`advance_rotating()`. `fmt`, `clippy` et les tests échouaient, et aucun test
ne s'exécutait.

Un diagnostic local non publié a retiré ces 44 lignes de code mort. Il a donné
31/31 tests PASS et fmt FAIL (16 écarts). C5.1 (`a7367ca`) applique la même
suppression.

## 3. Formatage (`5df808a`)

`cargo fmt -p stepper-sim --check` échouait sur C5.1, dans `integration.rs`
et `tests/sim01_r3.rs`. Le commit `5df808a` ne contient que la sortie de
`cargo fmt`.

Contrôle : on compare chaque fichier avant et après, en ignorant les blancs et
les virgules finales. Le contenu est identique, à une exception près : rustfmt
a placé entre accolades le corps d'une closure de `sim01_r3.rs`
(`|s| expr` devient `|s| { expr }`), ce qui est sémantiquement identique.

## 4. Résultats sur `5df808a` (C5.1 formaté)

| Commande | Résultat |
|---|---|
| `cargo fmt -p stepper-sim --check` | PASS |
| `cargo clippy -p stepper-sim --all-targets --locked -- -D warnings` | PASS (lints du workspace hérités, aucun avertissement) |
| `cargo test -p stepper-sim --locked --no-fail-fast` | **31 PASS / 0 FAIL** (24 historiques + 7 R3) |
| `cargo test -p stepper-sim --release --locked --no-fail-fast` | **31 PASS / 0 FAIL** |

- **Debug / Release** : CSV identiques octet par octet.
- **Comparaison au diagnostic local de C5** : CSV identiques octet par octet,
  en Debug et en Release. C5.1 se comporte exactement comme le diagnostic.

Tests R3 (tous PASS) :

| Test | Objet |
|---|---|
| `rejects_audit_viscous_instability` | Contre-exemple d'instabilité visqueuse rejeté à la construction (`InvalidParameters`) |
| `viscous_response_matches_closed_form_and_converges` | Réponse visqueuse égale à la solution fermée (< 1 µrad/s), convergence au moins d'ordre 3 |
| `excessive_gravity_rejects_transactionally` | Gravité excessive rejetée (`UnstableStep`), état inchangé bit à bit |
| `thermal_transient_matches_analytic_convolution` | Transitoire thermique égal à la convolution analytique (< 10⁻⁸ K) |
| `reject_unresolvable_initial_angle` | Angle initial au-delà de 10⁸ rad rejeté |
| `passive_full_plant_energy_balance` | Bilan énergétique de la plante passive complète (résidu ≤ 0,1 %) |
| `same_grid_partition_is_reproducible` | Même grille de sous-pas, quel que soit le découpage des appels |

## 5. Comparaison C4 / C5.1 (Debug)

| Points hors tolérance | C4 | C5.1 |
|---|---|---|
| MOT-01 à MOT-05 | 0 / 44 742 | 0 / 44 742 |
| MOT-06 à ω constant (±2, 8, ±20, ±10⁻³ rad/s) | 0 / 50 652 | 0 / 50 652 |
| MOT-06 inversion du sens de rotation | 0 / 28 808 | 0 / 28 808 |
| MOT-06 rotor libre | **44** / 9 608 | **0** / 9 608 |
| MOT-06 réciprocité et énergie | 0 / 22 424 | 0 / 22 424 |

**Les 44 écarts MOT-06 de C4 ont disparu.**

Convergence (erreur max à 10 / 5 / 2,5 µs) :

| Scénario | Grandeur | C4 | C5.1 |
|---|---|---|---|
| Rotor libre | courants (A) | 7,2e-5 / 1,8e-5 / 4,5e-6 (ordre 2) | 6,1e-9 / 3,8e-10 / 2,4e-11 (ordre 4,0) |
| Rotor libre | vitesse (rad/s) | 8,1e-4 / 2,0e-4 / 5,1e-5 (ordre 2) | 1,1e-7 / 7,1e-9 / 4,5e-10 (ordre 4,0) |
| Inversion | courants (A) | 5,9e-7 / 1,5e-7 / 3,7e-8 (ordre 2) | 3,7e-10 / 2,3e-11 / 1,4e-12 (ordre 4,0) |
| ω constant | courants (A) | 6,6e-7, plancher de l'oracle | 6,6e-7, plancher de l'oracle |
| Passage de ω par zéro, rotor libre | courants (A) | 1,2e-5 | 6,3e-10 |
| MOT-01 (vitesse nulle) | courant (A) | 3,1e-15 (solution exponentielle) | 1,5e-9 / 9,3e-11 / 5,8e-12 (ordre 4) |

Réciprocité :

- **Identité instantanée** eA·iA + eB·iB = T·ω : vérifiée à l'arrondi près
  (≤ 2,2·10⁻¹⁶ W). La FCEM et le couple exposés sont égaux bit à bit aux
  expressions fermées.
- **Bilan intégré** : résidu relatif de 2,2e-5 / 5,6e-6 / 1,4e-6. L'ordre 2
  vient de la quadrature par trapèzes du test, pas du modèle.

Le détail se trouve dans `r3/analyse-c4-c51.md`, et les CSV dans `r3/C5.1/`.

## 6. Performances

Temps de `Motor::step` en ns par sous-pas, moyenne des 4 moteurs, mesure
unique sur WSL2 (indicatif) :

| Candidat | Debug 10 µs | Debug 2,5 µs | Release 10 µs | Release 5 µs | Release 2,5 µs |
|---|---|---|---|---|---|
| C4 | 481 | 455 | 239 | 233 | 238 |
| C5.1 | 2 817 | 2 916 | 849 | 815 | 828 |

En Release, C5.1 est environ **3,6 fois plus coûteux** que C4 : 85 µs de
calcul par milliseconde simulée au pas par défaut de 10 µs, contre 24 µs. C'est
le coût de cinq évaluations complètes de la dérivée par sous-pas : quatre
étages RK4 et la validation de l'état final.

## 7. Oracle DOP853

**Non disponible.** Aucun oracle DOP853 n'existe dans le dépôt à `a7367ca`, ni
ailleurs dans le code. Il n'a donc pas été rejoué.

## 8. Points pour la revue

1. **L'oracle RK4 n'est pas indépendant.** Le modèle utilise maintenant la
   même méthode RK4 que l'oracle des scénarios inversion et rotor libre.
   Les équations restent écrites séparément, mais l'accord à 10⁻⁹–10⁻¹³ près
   vient en partie de la méthode commune. Les oracles analytiques (MOT-01 à
   MOT-06 à ω constant, réciprocité) restent indépendants. L'oracle DOP853
   annoncé comblerait ce point.
2. **La solution RL à vitesse nulle n'est plus exacte** (exigence R1). L'erreur
   de MOT-01 passe de 3·10⁻¹⁵ A à 1,5·10⁻⁹ A à 10 µs. Elle reste environ 10⁶
   fois sous le seuil.
3. **Nouvelle enveloppe de fonctionnement.** `UnstableStep` rejette un sous-pas
   dès que p·|ω|·h > 0,1, ce qui limite la vitesse à |ω| ≤ 200 rad/s (≈ 32 tr/s)
   pour p = 50 et h = 10 µs. Le même rejet s'applique aux raideurs magnétique
   et gravitaire.
4. **Marge la plus serrée de la campagne.** Les courants de MOT-05 atteignent
   90 % de leur tolérance, sur C4 comme sur C5.1. Cela vient du plancher de
   mesure de l'oracle, pas du modèle.

## 9. Verdicts (C5.1 formaté, `5df808a`)

| ID | Verdict |
|---|---|
| MOT-01 à MOT-05 | **PASS** |
| MOT-06 à ω constant, vitesses négatives et très faibles | **PASS** |
| MOT-06 inversion du sens de rotation | **PASS** |
| MOT-06 rotor libre | **PASS** (les 44 écarts de C4 sont résolus) |
| MOT-06 réciprocité instantanée et bilan énergétique | **PASS** |
| R3 : stabilité, viscosité, thermique, énergie, reproductibilité | **PASS** |
| Oracle DOP853 | **Non exécuté** (non disponible) |

**SIM-01 : PASS sur C5.1**, sous réserve de la revue indépendante, notamment
sur l'indépendance de l'oracle (§8, point 1). SIM-02 n'est pas commencé, et la
PR n'est pas fusionnée.
