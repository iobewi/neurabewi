# SIM-01 — Qualification différentielle du candidat C5.3

## 1. Identification

| Élément | Valeur |
|---|---|
| PR / branche | iobewi/neurabewi #9, `feat/stepper-sim` |
| Candidat C5.3 | `addd226305235b3d3081817f3a782433d8da8411` |
| Référence qualifiée C5.1 | `194a2d25fa14b69fd279e67f14e9f97ee7780b17` |
| Candidat précédent C5.2 | `f48215906789b3e6ee70ccde0c2deb7c1c30b37d` : FAIL (`RAPPORT-C5.2.md`) |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |

Changements de C5.3 par rapport à C5.2 :

- **Garde angulaire supprimée.** La garde « incrément angulaire perdu »
  était à l'origine des faux positifs de C5.2 ; elle est retirée.
- **Angle déroulé borné.** `MAX_ANGLE_RAD` passe de 10⁸ à **10³ rad** :
  l'angle initial et l'angle en cours d'intégration sont rejetés au-delà.
- **Tests.** `lost_angular_increment_rejects_transactionally` est remplacé par
  `rejects_large_unwrapped_initial_angle` et
  `phase_b_equilibrium_accepts_roundoff`.

Les protections contre les produits `J·L` et `C_th·R_th` non représentables
(R4) sont conservées sans changement.

## 2. Contrôles

| Commande | Résultat |
|---|---|
| `cargo fmt -p stepper-sim --check` | PASS (aucun commit de formatage nécessaire) |
| `cargo clippy -p stepper-sim --all-targets --locked -- -D warnings` | PASS, 0 avertissement |
| `cargo test -p stepper-sim --locked --no-fail-fast` (Debug) | **35 PASS / 0 FAIL** |
| `cargo test -p stepper-sim --release --locked --no-fail-fast` | **35 PASS / 0 FAIL** |

## 3. Critères d'acceptation

| Critère | Test(s) | Résultat |
|---|---|---|
| 35 tests PASS en Debug et Release | suite complète | **PASS** |
| Clippy sans avertissement | — | **PASS** |
| Disparition des cinq régressions de C5.2 | `mot03_electrical_symmetry`, `mot03_magnetic_symmetry`, `mot04_torque_polarity`, `mot05_torque_versus_angle`, `timing_per_substep` | **PASS** (Debug et Release) |
| Conservation des protections contre les débordements | `rejects_audit_coupling_product_overflow`, `rejects_unrepresentable_static_products`, `rejects_audit_viscous_instability`, `excessive_gravity_rejects_transactionally` | **PASS** |
| Acceptation de l'équilibre de la phase B | `phase_b_equilibrium_accepts_roundoff` | **PASS** |
| Rejet des angles initiaux hors domaine | `rejects_large_unwrapped_initial_angle` (99 999 999 rad), `reject_unresolvable_initial_angle` (10¹⁶ rad) | **PASS** |
| Identité des 63 CSV hors chronométrage avec C5.1 | comparaison octet par octet | **PASS** : 63/63 identiques en Debug et en Release, aucun absent, aucun nouveau |

**Debug et Release** produisent des CSV identiques octet par octet.

Les empreintes SHA-256 des 63 CSV sont dans `r5/sha256-csv-c51-debug.txt`
et `r5/sha256-csv-c53-debug.txt`. Les deux fichiers sont identiques.

Les trajectoires étant identiques à celles de C5.1, les conclusions de
l'oracle DOP853 sur C5.1 s'appliquent sans nouvelle investigation.

## 4. Performances

Temps de `Motor::step` en ns par sous-pas, moyenne des 4 moteurs, mesure
unique sur WSL2 (indicatif) :

| Candidat | Debug 10 µs | Debug 2,5 µs | Release 10 µs | Release 5 µs | Release 2,5 µs |
|---|---|---|---|---|---|
| C5.1 | 2 817 | 2 916 | 849 | 815 | 828 |
| C5.3 | 3 032 | 3 012 | 802 | 811 | 823 |

Les écarts restent dans la dispersion de mesure : aucun coût mesurable.

## 5. Observations pour la revue (sans effet sur le verdict)

1. **Enveloppe angulaire.** La borne de ±1 000 rad, soit environ 159 tours,
   limite la durée d'une simulation en rotation continue : environ 50 s à
   20 rad/s, et environ 5 s à 200 rad/s, la vitesse maximale autorisée à
   10 µs. Au-delà, `step` renvoie `NumericalFailure`. Cette limite est
   documentée dans le code (« use a separate turn counter »).
2. **Résolution de l'angle.** À 1 000 rad, l'ulp de l'angle vaut 1,1·10⁻¹³ rad.
   Un incrément h·ω n'est entièrement absorbé que si |ω| est inférieur à
   environ 10⁻⁸ rad/s à 10 µs, soit un rotor pratiquement à l'arrêt. Sans la
   garde de C5.2, la perte d'incrément n'est plus détectée, mais elle reste
   physiquement négligeable dans cette enveloppe.

## 6. Verdict

**C5.3 (`addd226`) : PASS.** Tous les critères d'acceptation sont satisfaits.

Ni le modèle ni les seuils n'ont été modifiés, et aucun commit de formatage
n'était nécessaire. SIM-02 n'est pas commencé et la PR n'est pas fusionnée.

Journaux : `r5/logs/`. CSV des pires cas et du chronométrage : `r5/C5.3/`.
