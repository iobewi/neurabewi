# Identification du jumeau virtuel

`motor-ident` compare les acquisitions publiées par le banc aux acquisitions simulées d'un profil candidat. Il réutilise le profil du Lab, les codes bruts INA240 A/B, VM, NTC et ADS1115 A/B et leurs métadonnées. Le contrat de mesure contient uniquement ces six voies électriques et thermiques. Un échantillon ADS maintenu entre deux lectures compte une seule fois. La comparaison vérifie notamment les horodatages, la séquence et le ticket ADS, y compris le PGA.

## Premier essai électrique

Les deux séquences démarrent sur des bancs frais. Chaque plateau PWM excite une seule phase en décroissance lente et la phase opposée reste en roue libre. Le front et la décroissance donnent de l'information sur L. La partie tardive du plateau apporte de l'information sur R. Le rejeu intègre la dynamique du rotor et la force contre-électromotrice pendant toute la séquence. Un plateau de commande peut donc coïncider avec un déplacement du rotor.

| Séquence | Commandes successives en cycles PWM | Durée à 50 µs par cycle |
|---|---|---:|
| Ajustement | 24 roue libre, 192 sur A à +12,5 %, 64 roue libre, 192 sur B à −18,75 %, 64 roue libre | 26,8 ms |
| Validation | 36 roue libre, 112 sur B à +21,875 %, 32 roue libre, 144 sur A à −15,625 %, 64 roue libre | 19,4 ms |

`Protocol::capture` exécute la séquence via `Source`. `electrical::fit` compare une grille R/L de 5 × 5 points, suivie de deux grilles resserrées autour du meilleur point de la passe précédente. Seules les mesures de la séquence d’ajustement servent à choisir le candidat. `electrical::replay` évalue ensuite ses prédictions sur la seconde séquence. Le score est une moyenne d'erreurs quadratiques dans les codes natifs, avec le même poids pour chaque voie utilisable. Les axes et bornes de recherche restent fournis par l'appelant.

L'essai de référence utilise uniquement des captures virtuelles. Le générateur détient R et L hors grille et l'ajustement part du profil nominal public. Les paramètres mécaniques, thermiques et de l'alimentation sont fixés à leur valeur nominale publique pour ce premier cas. L’essai utilise les codes bruts horodatés. Les valeurs cachées sont ensuite utilisées pour calculer les erreurs relatives et appliquer le seuil de 5 % sur R et L. Le score de validation doit aussi s'améliorer par rapport au profil nominal, sur les mêmes acquisitions.

```sh
cargo test --locked -p motor-ident --test replay \
  raw_capture_fits_off_grid_rl_and_predicts_an_independent_excitation -- --nocapture
```

## Périmètre du résultat

La précision obtenue dépend des hypothèses publiques du profil et de la synchronisation des acquisitions. Les limites actuelles surveillent les courants aux extrémités des segments simulés et les températures aux frontières des cycles. Une validation des extrema continus et une qualification matérielle restent nécessaires avant tout usage sur banc physique.

La campagne prévue sur 32 moteurs, les variations des paramètres de nuisance, les incertitudes et les corrélations restent à étudier. L'identification électromécanique, celle de l'alimentation et celle des paramètres thermiques feront l'objet d'essais distincts.
