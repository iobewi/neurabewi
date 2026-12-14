# Perceptions brutes — protocole v2

Le contrôleur reçoit uniquement les codes SAR non convertis des deux INA240, du bus et de la NTC. Les deux anciennes voies de tension de phase restent réservées (absentes) afin de préserver la topologie et l’affichage du Lab. L’ADS1115 reste disponible dans le banc pour la caractérisation future ; l’AS5600 reste réservé au parent.

La résolution SAR est transmise avec le tick. L’adaptateur neuronal réalise uniquement un encodage entier monotone vers Q15, sans conversion en unités physiques. Les valeurs hors plage sont absentes. Le protocole v1 est incompatible. Les réseaux entraînés avec les anciennes perceptions ne sont pas validés pour ce contrat.

Les structures physiques et les conversions existantes sont conservées pour le Lab et les diagnostics. Cette première évolution ne supprime pas le calcul des valeurs converties au sein du simulateur, ne modifie pas sa physique et n’implémente pas motor-ident.

Validation à exécuter : `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`. Requalifier les comportements neuronaux avec le nouveau contrat avant toute exploitation.
