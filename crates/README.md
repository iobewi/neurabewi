# Crates matériel

Une crate par composant de la nomenclature (`docs/src/04-materiel/01-vue-ensemble.md`).
Toutes sont `no_std`, sans `unsafe`, en arithmétique entière, indépendantes du HAL
(embedded-hal 1.0 uniquement), compilées pour `riscv32imafc-unknown-none-elf` et testées sur hôte.

**Règle : les crates sont génériques.** Elles ne contiennent que ce qui appartient au composant
(registres, gains de la puce, table de vérité, physique). Les valeurs du montage (résistances, shunt,
référence, pleine échelle, affectation des canaux, courbe de thermistance, caractéristiques moteur) sont
des paramètres fournis par l'intégration. Les valeurs du banc n'apparaissent que comme données de test,
pour vérifier les calculs contre les tableaux de la documentation.

| Crate | Composant | Crate existante évaluée | Décision |
|---|---|---|---|
| `hw-hr8833` | Pont en H HR8833 (un pont ou deux en parallèle) | `drv8833-driver` 0.1.0 (eh 1.0, 2024) | Maison : pont logique IN1/IN2 en sorties logiques ou PWM, choix de la décroissance |
| `hw-ads1115` | ADS1115 | `ads1x1x` 0.3.0 (eh 1.0) | Maison : fin de conversion sur ALERT/RDY, sans polling I²C (que fait `ads1x1x`) |
| `hw-as5600` | AS5600 | `as5600` 0.8.0 (eh 1.0, async optionnel) | **Réutilisée** ; façade sans accès OTP (`persist_*`), suivi multi-tours, conversions en pas |
| `hw-ina240` | INA240 + shunt | aucune (composant analogique) | Conversion Vout ↔ courant, saturation |
| `hw-rc-divider` | Diviseur R/R + C | aucune (passif) | Reconstruction de tension, Thévenin, τ, coupure ; `SensorDivider` : capteur résistif sur un bras (résistance inconnue) |
| `hw-ntc` | Thermistance NTC en pont | aucune crate `no_std` adaptée | Pont via `hw-rc-divider::SensorDivider`, puis résistance → température par table ; génération Beta derrière la feature `beta` |
| `hw-stepper` | Moteur pas à pas (générique) | sans objet | Description (bobinages, phases, pas, couple, gabarit) et grandeurs dérivées |

Hors périmètre : la configuration du banc (valeurs retenues, à placer dans une crate d'intégration),
les limites et l'arrêt (`actuator-safety`), l'horodatage (`t_ready` capturé par l'intégration) et la
carte ESP32-P4 (brochage non attribué avant HW-01).

```sh
cargo test --workspace --all-features
cargo build --workspace --target riscv32imafc-unknown-none-elf
cargo clippy --workspace --all-targets --all-features
```
