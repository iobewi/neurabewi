# Identification du jumeau virtuel

Premier jalon expérimental, non qualifié. Aucun accès matériel ni travail neuronal.

Le profil du Lab est partagé sans duplication. Le contrat Frame réutilise ChildFrame et les conversions ADS1115 brutes, avec dates, séquences et qualité. Il ne contient pas l'AS5600. Le simulateur est encapsulé par Source ; seuls les contrôles de sécurité du générateur consultent l'état privilégié. Les contrôles portent sur les extrémités des segments acceptés et les températures aux frontières des cycles, pas sur des extrema continus certifiés.

L'ajustement initial rejoue les commandes et compare les codes bruts des acquisitions distinctes. Les scores sont séparés par voie ; la moyenne en LSB est une métrique initiale, pas une vraisemblance calibrée. Les candidats R/L sont évalués sur une grille explicite, les autres paramètres restant des hypothèses publiques. Aucun profil identifié complet ni intervalle de confiance n'est produit à ce stade.

## Identifiabilité et suite

- R/L : excitations stabilisées et transitoires, tension ADS et courant SAR ; ne pas supposer l'immobilité du rotor sans preuve.
- Couplage et mécanique : rechercher les signatures électriques du mouvement. Sans angle indépendant, ne pas annoncer l'identifiabilité des paramètres absolus sans analyse des sensibilités.
- Alimentation et pont : séparer les paramètres par les mesures VM et de phase.
- Thermique : traiter en dernier.
- Cycles électriques par tour : 50 connus par hypothèse, non vérifiables directement sans référence mécanique indépendante.

La campagne initiale proposée conserve les seuils R/L 5 %, couplage 10 %, mécanique 20 %, 32 moteurs et graine 0x4E45555241424557. Les plages, protocoles et critères définitifs doivent être enregistrés avant la campagne. Les résultats difficiles, les arrêts et les modèles incomplets doivent rester comptabilisés. L'incertitude, les corrélations, les essais indépendants, le bruit et la détection de modèle incomplet ne sont pas encore implémentés.

## Vérifications à exécuter

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

Ne pas fusionner ce jalon avant compilation et revue.
