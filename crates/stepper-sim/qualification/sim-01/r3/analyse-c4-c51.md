## Identité Debug / Release

- C4 : identiques octet par octet
- C5.1 : identiques octet par octet

## Points hors tolérance par expérience (Debug)

| Expérience | C4 | C5.1 |
|---|---|---|
| MOT-01 | 0 / 11100 | 0 / 11100 |
| MOT-02 | 0 / 8820 | 0 / 8820 |
| MOT-03 | 0 / 7668 | 0 / 7668 |
| MOT-04 | 0 / 11934 | 0 / 11934 |
| MOT-05 | 0 / 5220 | 0 / 5220 |
| MOT-06 ω constant | 0 / 50652 | 0 / 50652 |
| MOT-06 inversion | 0 / 28808 | 0 / 28808 |
| MOT-06 rotor libre | 44 / 9608 | 0 / 9608 |
| MOT-06 réciprocité/énergie | 0 / 22424 | 0 / 22424 |

## Erreurs maximales et convergence (MOT-06)

| Fichier | Grandeur | Cand. | 10 µs | 5 µs | 2,5 µs | ordre 10→5 | ordre 5→2,5 | FAIL |
|---|---|---|---|---|---|---|---|---|
| mot06 | iA | C4 | 6.63e-07 | 6.63e-07 | 6.63e-07 | 0.00 | 0.00 | 0 |
| mot06 | iA | C5.1 | 6.63e-07 | 6.63e-07 | 6.63e-07 | 0.00 | 0.00 | 0 |
| mot06 | iB | C4 | 6.63e-07 | 6.63e-07 | 6.63e-07 | 0.00 | 0.00 | 0 |
| mot06 | iB | C5.1 | 6.63e-07 | 6.63e-07 | 6.63e-07 | 0.00 | 0.00 | 0 |
| mot06 | T_brake | C4 | 7.05e-08 | 7.05e-08 | 7.05e-08 | 0.00 | 0.00 | 0 |
| mot06 | T_brake | C5.1 | 7.05e-08 | 7.05e-08 | 7.05e-08 | 0.00 | 0.00 | 0 |
| mot06 | P_mech_plus_P_cu | C4 | 7.29e-07 | 7.29e-07 | 7.29e-07 | 0.00 | 0.00 | 0 |
| mot06 | P_mech_plus_P_cu | C5.1 | 7.29e-07 | 7.29e-07 | 7.29e-07 | 0.00 | 0.00 | 0 |
| mot06-reversal | iA | C4 | 5.91e-07 | 1.48e-07 | 3.70e-08 | 2.00 | 2.00 | 0 |
| mot06-reversal | iA | C5.1 | 3.71e-10 | 2.30e-11 | 1.43e-12 | 4.01 | 4.01 | 0 |
| mot06-reversal | iB | C4 | 5.87e-07 | 1.47e-07 | 3.67e-08 | 2.00 | 2.00 | 0 |
| mot06-reversal | iB | C5.1 | 3.78e-11 | 2.32e-12 | 4.06e-13 | 4.03 | 2.51 | 0 |
| mot06-reversal | theta | C4 | 3.19e-12 | 7.89e-13 | 1.93e-13 | 2.01 | 2.03 | 0 |
| mot06-reversal | theta | C5.1 | 1.15e-14 | 1.08e-14 | 1.12e-14 | 0.08 | -0.05 | 0 |
| mot06-reversal | omega | C4 | 1.28e-10 | 3.20e-11 | 8.00e-12 | 2.00 | 2.00 | 0 |
| mot06-reversal | omega | C5.1 | 1.94e-13 | 1.99e-13 | 1.87e-13 | -0.04 | 0.08 | 0 |
| mot06-free | iA | C4 | 4.71e-05 | 1.18e-05 | 2.94e-06 | 2.00 | 2.00 | 2 |
| mot06-free | iA | C5.1 | 6.13e-09 | 3.82e-10 | 2.38e-11 | 4.01 | 4.00 | 0 |
| mot06-free | iB | C4 | 7.22e-05 | 1.80e-05 | 4.51e-06 | 2.00 | 2.00 | 7 |
| mot06-free | iB | C5.1 | 5.16e-09 | 3.21e-10 | 2.00e-11 | 4.01 | 4.00 | 0 |
| mot06-free | theta | C4 | 5.22e-07 | 1.31e-07 | 3.26e-08 | 2.00 | 2.00 | 0 |
| mot06-free | theta | C5.1 | 4.21e-11 | 2.63e-12 | 1.64e-13 | 4.00 | 4.00 | 0 |
| mot06-free | omega | C4 | 8.10e-04 | 2.02e-04 | 5.06e-05 | 2.00 | 2.00 | 35 |
| mot06-free | omega | C5.1 | 1.14e-07 | 7.14e-09 | 4.46e-10 | 4.00 | 4.00 | 0 |
| mot06-reciprocity | eI_minus_Tw | C4 | 2.22e-16 | 2.22e-16 | 2.22e-16 | 0.00 | 0.00 | 0 |
| mot06-reciprocity | eI_minus_Tw | C5.1 | 2.22e-16 | 2.22e-16 | 2.22e-16 | 0.00 | 0.00 | 0 |
| mot06-reciprocity | T | C4 | 0.00e+00 | 0.00e+00 | 0.00e+00 | — | — | 0 |
| mot06-reciprocity | T | C5.1 | 0.00e+00 | 0.00e+00 | 0.00e+00 | — | — | 0 |
| mot06-reciprocity | eA | C4 | 0.00e+00 | 0.00e+00 | 0.00e+00 | — | — | 0 |
| mot06-reciprocity | eA | C5.1 | 0.00e+00 | 0.00e+00 | 0.00e+00 | — | — | 0 |
| mot06-reciprocity | residual_over_supplied | C4 | 2.59e-05 | 6.46e-06 | 1.62e-06 | 2.00 | 2.00 | 0 |
| mot06-reciprocity | residual_over_supplied | C5.1 | 2.22e-05 | 5.55e-06 | 1.39e-06 | 2.00 | 2.00 | 0 |

## MOT-06 à vitesse constante : erreur max sur iA, iB par vitesse (A)

| ω (rad/s) | Cand. | 10 µs | 5 µs | 2,5 µs | FAIL |
|---|---|---|---|---|---|
| 2.0 | C4 | 5.18e-07 | 5.18e-07 | 5.18e-07 | 0 |
| 2.0 | C5.1 | 5.18e-07 | 5.18e-07 | 5.18e-07 | 0 |
| 8.0 | C4 | 6.63e-07 | 6.63e-07 | 6.63e-07 | 0 |
| 8.0 | C5.1 | 6.63e-07 | 6.63e-07 | 6.63e-07 | 0 |
| 20.0 | C4 | 3.62e-07 | 3.62e-07 | 3.62e-07 | 0 |
| 20.0 | C5.1 | 3.61e-07 | 3.62e-07 | 3.62e-07 | 0 |
| -2.0 | C4 | 5.18e-07 | 5.18e-07 | 5.18e-07 | 0 |
| -2.0 | C5.1 | 5.18e-07 | 5.18e-07 | 5.18e-07 | 0 |
| -20.0 | C4 | 3.62e-07 | 3.62e-07 | 3.62e-07 | 0 |
| -20.0 | C5.1 | 3.61e-07 | 3.62e-07 | 3.62e-07 | 0 |
| 0.001 | C4 | 2.86e-10 | 2.86e-10 | 2.86e-10 | 0 |
| 0.001 | C5.1 | 2.86e-10 | 2.86e-10 | 2.86e-10 | 0 |
| -0.001 | C4 | 2.86e-10 | 2.86e-10 | 2.86e-10 | 0 |
| -0.001 | C5.1 | 2.86e-10 | 2.86e-10 | 2.86e-10 | 0 |

## Passages par zéro : points où |attendu| < 1 % de la crête de la série (courants)

| Fichier | Cand. | h (µs) | points | FAIL | max abs (A) |
|---|---|---|---|---|---|
| mot06 | C4 | 10 | 3384 | 0 | 6.48e-07 |
| mot06 | C4 | 5 | 3384 | 0 | 6.48e-07 |
| mot06 | C4 | 2.5 | 3384 | 0 | 6.48e-07 |
| mot06 | C5.1 | 10 | 3384 | 0 | 6.48e-07 |
| mot06 | C5.1 | 5 | 3384 | 0 | 6.48e-07 |
| mot06 | C5.1 | 2.5 | 3384 | 0 | 6.48e-07 |
| mot06-reversal | C4 | 10 | 117 | 0 | 3.12e-07 |
| mot06-reversal | C4 | 5 | 117 | 0 | 7.79e-08 |
| mot06-reversal | C4 | 2.5 | 117 | 0 | 1.95e-08 |
| mot06-reversal | C5.1 | 10 | 117 | 0 | 1.46e-11 |
| mot06-reversal | C5.1 | 5 | 117 | 0 | 1.23e-12 |
| mot06-reversal | C5.1 | 2.5 | 117 | 0 | 4.03e-13 |
| mot06-free | C4 | 10 | 286 | 9 | 7.47e-06 |
| mot06-free | C4 | 5 | 286 | 0 | 1.87e-06 |
| mot06-free | C4 | 2.5 | 286 | 0 | 4.67e-07 |
| mot06-free | C5.1 | 10 | 286 | 0 | 8.20e-10 |
| mot06-free | C5.1 | 5 | 286 | 0 | 5.12e-11 |
| mot06-free | C5.1 | 2.5 | 286 | 0 | 3.20e-12 |
| mot04-reversal | C4 | 10 | 10 | 0 | 5.48e-16 |
| mot04-reversal | C4 | 5 | 10 | 0 | 8.88e-16 |
| mot04-reversal | C4 | 2.5 | 10 | 0 | 6.90e-16 |
| mot04-reversal | C5.1 | 10 | 10 | 0 | 1.84e-09 |
| mot04-reversal | C5.1 | 5 | 10 | 0 | 1.14e-10 |
| mot04-reversal | C5.1 | 2.5 | 10 | 0 | 7.09e-12 |

## Passages de la vitesse par zéro (|ω_oracle| < 0,05 rad/s) : erreur max sur les courants (A)

| Fichier | Cand. | 10 µs | 5 µs | 2,5 µs |
|---|---|---|---|---|
| mot06-reversal | C4 | 5.36e-07 | 1.34e-07 | 3.35e-08 |
| mot06-reversal | C5.1 | 1.65e-10 | 1.03e-11 | 6.38e-13 |
| mot06-free | C4 | 1.15e-05 | 2.89e-06 | 7.22e-07 |
| mot06-free | C5.1 | 6.27e-10 | 3.88e-11 | 2.42e-12 |

## Temps d'exécution (ns par sous-pas, moyenne des 4 moteurs)

| Cand. | Debug 10 µs | Debug 2,5 µs | Release 10 µs | Release 5 µs | Release 2,5 µs |
|---|---|---|---|---|---|
| C4 | 481 | 455 | 239 | 233 | 238 |
| C5.1 | 2817 | 2916 | 849 | 815 | 828 |

