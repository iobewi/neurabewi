# SIM-01 — Qualification différentielle du candidat C5.2 (R4)

## 1. Identification

| Élément | Valeur |
|---|---|
| PR / branche | iobewi/neurabewi #9, `feat/stepper-sim` |
| Candidat C5.2 | `f48215906789b3e6ee70ccde0c2deb7c1c30b37d` |
| Référence qualifiée C5.1 | `194a2d25fa14b69fd279e67f14e9f97ee7780b17` |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |

C5.2 modifie, par rapport à C5.1 :
- **`static_envelope`** : rejet des produits `J·L` et `C_th·R_th` non
  normaux (débordement ou sous-normaux) ;
- **`integration::advance`** : rejet (`NumericalFailure`) d'un pas dont
  l'incrément angulaire RK4 est non nul mais ne modifie pas l'angle déroulé ;
- **trois tests R4** et la documentation.

## 2. Résultats

| Commande | Résultat |
|---|---|
| `cargo fmt -p stepper-sim --check` | PASS (aucun commit de formatage nécessaire) |
| `cargo clippy -p stepper-sim --all-targets --locked -- -D warnings` | **FAIL** : `clippy::float_cmp` (`next[2] == x[2]`, `integration.rs:121`) |
| `cargo test -p stepper-sim --locked --no-fail-fast` (Debug) | **29 PASS / 5 FAIL** sur 34 |
| `cargo test -p stepper-sim --release --locked --no-fail-fast` | **29 PASS / 5 FAIL** sur 34 |

Critères de clôture :

| Critère | Résultat |
|---|---|
| 34 tests PASS en Debug et en Release | **FAIL** (29/34) |
| Débordement de J × L rejeté (`rejects_audit_coupling_product_overflow`) | PASS |
| Produits thermiques non représentables rejetés (`rejects_unrepresentable_static_products`) | PASS |
| Perte d'incrément angulaire détectée sans mutation de l'état (`lost_angular_increment_rejects_transactionally`) | PASS |
| Aucune régression sur les 31 tests historiques | **FAIL** : 5 régressions |
| CSV physiques identiques à C5.1 | **Partiel** : les 52 CSV produits sont identiques octet par octet ; les 11 CSV des tests en échec ne sont pas produits |

## 3. Régressions

Les 5 tests suivants échouent en Debug et en Release, tous avec
`Err(NumericalFailure)` renvoyé par `Motor::step` :

| Test | Scénario |
|---|---|
| `mot03_electrical_symmetry` | Phase B alimentée, rotor au repos à son équilibre (θ = π/(2p)) |
| `mot03_magnetic_symmetry` | Phase B, rotor quasi bloqué à φ = π/2 |
| `mot04_torque_polarity` | Phase B à φ = π/2 |
| `mot05_torque_versus_angle` | Phase B à φ = π/2 |
| `timing_per_substep` | Rotor libre qui s'immobilise sur un équilibre (8 des 12 combinaisons moteur / pas) |

### Cause

Les cinq échecs sont des **faux positifs de la nouvelle garde angulaire**,
dans des états physiquement réguliers. Le diagnostic a été fait dans une copie
jetable du candidat ; son code est dans `r4/diagnostic_garde_angulaire.rs.txt`
et sa sortie dans `r4/logs/diagnostic.log`.

- **Équilibre de la phase B.** Au repos à θ = π/(2p), on a
  cos(p·θ) ≈ 6·10⁻¹⁷ au lieu de 0, à cause de l'arrondi de π/2. Le couple
  résiduel est d'environ 10⁻¹⁷ N·m, et l'incrément angulaire RK4 est non nul
  mais très inférieur à l'ulp de l'angle (≈ 7·10⁻¹⁸ rad) : l'angle ne change
  pas. La garde rejette alors **dès le premier sous-pas**, avec ω = 0, i = 0
  et t = 0.
- **Rotor immobilisé.** Sans frottement visqueux, le rotor du test de temps
  d'exécution se stabilise sur un équilibre, avec une vitesse résiduelle de
  10⁻¹¹ à 4·10⁻¹⁰ rad/s. Selon le moteur et le pas, le pas est rejeté entre
  37 et 197 ms (moteurs nema17-annonce à 5 µs, haute-impedance et tau-court à
  10, 5 et 2,5 µs).

Dans tous les cas observés, l'état reste **inchangé** (comparaison bit à bit) :
le rejet est bien transactionnel. Mais il interrompt la simulation d'un rotor
au repos ou immobilisé, ce qui est un cas d'usage nominal.

La garde ne distingue pas une perte significative de mouvement d'un
incrément physiquement négligeable : elle s'arrête au critère « non nul ». Sa
correction relève de l'auteur du modèle, qui pourrait par exemple se fonder
sur un seuil relatif à l'ulp de l'angle ou sur le cumul des incréments
perdus. Elle n'est pas appliquée ici : le mandat interdit de modifier le
modèle.

### Clippy

```
error: strict comparison of `f32` or `f64`
   --> crates/stepper-sim/src/integration.rs:121:36
121 |     if angular_increment != 0.0 && next[2] == x[2] {
    = note: `-D clippy::float-cmp` implied by `-D warnings`
```

Ce n'est pas un écart de formatage, donc il n'a pas été corrigé.

## 4. Comparaison avec C5.1

- **CSV** : les 52 CSV produits par les tests qui passent sont **identiques
  octet par octet** à ceux de C5.1, en Debug et en Release. Quand elles ne se
  déclenchent pas, les nouvelles protections ne changent aucune trajectoire.
- **Oracle DOP853** : il n'a pas été rejoué, faute d'être disponible dans le
  dépôt. Ses conclusions sur C5.1 restent valables pour les scénarios dont
  les trajectoires sont identiques. Elles ne couvrent pas les 5 scénarios
  interrompus.

## 5. Verdict

**C5.2 (`f482159`) : FAIL.** Il y a 5 régressions sur les tests historiques,
causées par les faux positifs de la garde angulaire, et clippy échoue.
**C5.1 (`194a2d2`) reste le dernier candidat qualifié.**

Ni le modèle ni les seuils n'ont été modifiés. Aucun commit de formatage
n'était nécessaire. SIM-02 n'est pas commencé et la PR n'est pas fusionnée.

Journaux : `r4/logs/` (fmt, clippy, Debug, Release, diagnostic).
