# SIM-02a — Qualification du pont HR8833 idéal commuté

## 1. Identification

| Élément | Valeur |
|---|---|
| PR / branche | iobewi/neurabewi #9, `feat/stepper-sim` |
| Candidat | `a1c6839a0043607ba08e13221a5ccd4af90cec19` |
| Formatage | `6fc2192` : `cargo fmt -p stepper-sim`, commit exclusivement dédié au formatage |
| Référence SIM-01 | `c975dfa35a9b5ecc00c93ce621b3f780a636d6dc` (C5.3) |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |

Le candidat ajoute :

- le module `bridge` : `decode`, `step_static` et `step_period` ;
- une fonction privée `Motor::step_voltages`, à laquelle `Motor::step` délègue
  désormais sans changer de comportement ;
- six tests dans `tests/sim02a_bridge.rs` ;
- le plan `qualification/sim-02/PLAN.md`.

Il ne modifie ni les crates `hw-*` ni `neural-core` : leur diff depuis `c975dfa`
est vide.

## 2. Contrôles

| Commande | `a1c6839` (candidat) | `6fc2192` (candidat formaté) |
|---|---|---|
| `cargo fmt -p stepper-sim --check` | **FAIL** : 4 écarts dans `tests/sim02a_bridge.rs` | PASS |
| `cargo clippy -p stepper-sim --all-targets --locked -- -D warnings` | PASS | PASS, 0 avertissement |
| `cargo test -p stepper-sim --locked --no-fail-fast` (Debug) | 41 PASS / 0 FAIL | **41 PASS / 0 FAIL** |
| `cargo test -p stepper-sim --release --locked --no-fail-fast` | 41 PASS / 0 FAIL | **41 PASS / 0 FAIL** |

Le commit `6fc2192` ne contient que la sortie de `cargo fmt`. Contrôle : en
ignorant les blancs et les virgules finales, le contenu de `sim02a_bridge.rs`
est identique avant et après.

## 3. Critères

| Critère | Résultat |
|---|---|
| 41 tests PASS en Debug et Release | **PASS** |
| Non-régression des 35 tests SIM-01 | **PASS** : 35/35 dans les deux profils |
| Identité des 63 CSV historiques hors chronométrage | **PASS** : 63/63 identiques octet par octet à C5.3, en Debug et en Release ; les empreintes SHA-256 (`a/sha256-csv-debug.txt`) sont identiques à celles de C5.3 ; Debug et Release sont identiques entre eux |
| Six nouveaux tests du pont | **PASS** (§4) |
| Contrats `hw-hr8833` | **PASS** (§5), avec les hypothèses de modélisation du §6 |

## 4. Nouveaux tests

| Test | Ce qu'il vérifie | Nature de l'oracle |
|---|---|---|
| `truth_table_matches_hardware` | `decode(levels(m)) = m` pour les 4 modes | Table de vérité de `hw-hr8833` (`Drive::levels`) |
| `driven_rails_are_symmetric` | ±VM exacts (bit à bit) ; i(t) = VM/R·(1 − e^(−t/τ)), à 10⁻⁸ A près, symétrique en avant et en arrière | Solution RL analytique |
| `slow_pwm_matches_piecewise_rl` | 100 périodes de MLI à décroissance lente (d = 50 %, 50 µs) égales à la récurrence RL par morceaux (freinage puis excitation), à 10⁻⁸ A près ; horloge exacte | Récurrence analytique indépendante |
| `full_and_zero_duty_match_static_modes` | d = 0 donne Brake et d = 100 % donne Forward ou Reverse, bit à bit | Modes statiques |
| `fast_pwm_failure_rolls_back_active_interval` | En décroissance rapide, la roue libre est rejetée (`UnsupportedBridgeMode`) ; l'intervalle excité déjà intégré est annulé (temps, courant et température inchangés bit à bit) | Transactionnalité |
| `independent_duties_match_manual_edges` | Deux phases avec des rapports cycliques différents (2/3 et 1/3) : ordre des fronts égal à la séquence manuelle | Cohérence interne : l'oracle réutilise `step_static`, il est donc non indépendant |

## 5. Contrats `hw-hr8833`

Vérifiés par lecture du code de `hw-hr8833` (inchangé) et par les tests :

| Contrat `hw-hr8833` | Implémentation SIM-02a | Conforme |
|---|---|---|
| Table de vérité IN1/IN2 : 00 Coast, 10 Forward, 01 Reverse, 11 Brake (`Drive::levels`) | `bridge::decode` en est l'inverse exact | Oui (test 1) |
| `Duty` : fraction de `u16::MAX`, avec `ZERO` jamais excité et `FULL` toujours excité | Durées `period × Δduty / u16::MAX` ; aux extrémités, un seul mode est intégré | Oui (test 4) |
| `Excitation::duties()` : décroissance lente en avant = (`FULL`, `complement(d)`), en arrière = (`complement(d)`, `FULL`) | Réutilisation directe de `duties()` : Brake pendant (1 − d), puis excitation pendant d | Oui (tests 3 et 6) |
| Décroissance rapide = (d, 0), Coast = (0, 0) : haute impédance | Tout intervalle de roue libre de durée non nulle est rejeté, sans approximation par Brake | Oui (test 5) ; la modélisation de la roue libre relève de SIM-02b |
| Le mode Brake met la phase en court-circuit (décroissance lente) | 0 V aux bornes de l'enroulement | Oui |

Le chemin moyenné historique (`hardware::averaged_slow_decay`, Q15) n'est pas
modifié. L'asymétrie Q15 relevée en SIM-01 n'existe pas dans le nouveau
chemin, qui applique ±VM exacts.

## 6. Hypothèses de modélisation et limites (sans effet sur le verdict)

1. **Alignement de la MLI.** La MLI est supposée synchrone, active haute et
   alignée sur le début de période, pour les quatre entrées. `hw-hr8833` ne
   fixe que les rapports cycliques, pas l'alignement. Avec une MLI centrée
   sur le microcontrôleur cible, l'ordre des fronts changerait mais pas la
   moyenne. Cette hypothèse est à confirmer sur le matériel.
2. **Pont statique.** Le pont est statique sur la période. L'ordre
   d'écriture IN1/IN2 et les états intermédiaires lors d'une mise à jour
   (`write_order`, écritures partielles) ne sont pas simulés.
3. **Composants idéaux.** Rails ±VM idéaux : ni R_on, ni temps mort, ni
   limitation de courant, ni dynamique de l'alimentation (voir `PLAN.md`,
   SIM-02b).
4. **Horloge de période.** Le temps final est fixé à t0 + période, alors que
   les intervalles sont intégrés avec des durées arrondies. L'écart est de
   l'ordre de l'arrondi.
5. **Performances.** `Motor::step` mesure 871 à 895 ns par sous-pas en
   Release, contre 802 à 823 ns pour C5.3 (mesure unique sur WSL2). L'écart
   est faible et proche de la dispersion de mesure.

## 7. Verdict

**SIM-02a (`a1c6839`, formaté en `6fc2192`) : PASS.** Tous les critères sont
satisfaits.

Le candidat brut échouait seulement sur `fmt --check`, corrigé dans un commit
dédié au formatage. Ni le modèle ni les critères n'ont été modifiés.
SIM-02b n'est pas commencé et la PR n'est pas fusionnée.

Journaux : `a/logs/`, pour le candidat brut et pour le candidat formaté.
