# 3.1 Arithmétique entière

Le réseau reçoit des mesures numériques et produit des commandes électriques numériques. Entre ces deux extrémités, les synapses, les activations et leurs mises à jour peuvent également être représentées par des entiers. Le choix de leur échelle détermine alors ce que le réseau peut distinguer et apprendre.

## Décision

Les perceptions, activations, synapses, états, récompenses, commandes et mécanismes de plasticité sont conçus en arithmétique entière. Aucun flottant n'est imposé à la chaîne embarquée. L'apprentissage entier n'est pas en soi une garantie de convergence ; il faut spécifier les échelles et les mises à jour. Le flottant n'est pas intrinsèquement nécessaire et ne crée aucune information supplémentaire. Une référence numérique sur PC peut servir à la qualification, sans participer à l'éducation opérationnelle ni imposer du FP32 à l'enfant.

## Formats candidats

Un entier peut représenter une grandeur fractionnaire si l'on fixe implicitement la valeur de son unité. Par exemple, en Q1.15, le code 16384 représente 0,5. Le format est choisi selon la plage et la précision nécessaires à chaque étape du calcul, plutôt que d'imposer la même représentation à tous les signaux.

| Grandeur | Format initial à qualifier |
|---|---|
| ADC / référence angle | Entiers bruts, généralement 12 bits selon périphérique et configuration |
| Courant et tension centrés | INT16 après calibration et mise à l'échelle |
| Synapses actives | INT16, Q1.15 candidat |
| Activations | INT16 avec échelle adaptée |
| État neuronal | INT16 ou INT32 |
| Produit INT16 × INT16 | INT32 |
| Somme de produits | INT64 de référence ou accumulateur matériel dimensionné |
| Biais | Échelle compatible avec l'accumulation |
| Poids maîtres | INT32, éventuellement INT64 si nécessaire |
| Gradients / corrections / résidus | INT32 ou INT64 selon algorithme |
| Récompense | Entier normalisé |
| Horodatage | UINT64 ou compteur adapté |
| Commande | Entier signé vers PWM et état de pont |

Q1.15 couvre [-1, 1-2^-15] avec un pas de 2^-15 ≈ 3,052e-5. Q1.31 a un pas de 2^-31 ≈ 4,657e-10, mais la même plage normalisée. Les poids ne sont pas présumés tous bornés à cette plage ; choisir les formats, échelles et limites en fonction des besoins. L'avantage du FP32 est notamment sa plage dynamique et son échelle variable, pas une supériorité intrinsèque de précision pour des valeurs bornées. Les mesures entières peuvent être conservées sans conversion flottante mais exigent toujours calibration, centrage et conditionnement.

### Préserver les petites variations synaptiques

Une mise à jour de 0,00001 serait perdue par arrondi direct en Q1.15. Un poids maître à haute précision ou un résidu de mise à jour peut l'accumuler jusqu'à modifier la synapse active. L'inférence reste INT16 vectorisée ; la plasticité utilise une précision distincte. Prévoir un mécanisme cohérent de publication des poids actifs entre cycles pour éviter une inférence sur des poids partiellement modifiés.

## Primitives à qualifier

Le calcul d'un neurone repose sur quelques opérations élémentaires. Leur comportement doit être défini indépendamment du processeur, afin que leur optimisation matérielle ne change pas le résultat numérique.

- Addition, multiplication, produit scalaire, opérations matricielles, MAC.
- Accumulation, changement d'échelle, décalages, arrondis signés et saturation explicite.
- Biais, activations (linéaire saturée et autres candidates), dérivées si nécessaires.
- Accumulation des corrections synaptiques, conversion poids maître/actif.
- Gestion des limites, alignement, blocs vectoriels et reste scalaire.
- Comportement bit à bit déterministe entre référence scalaire et kernels optimisés, selon la spécification retenue.

### Accumulation et débordements

Deux produits maximaux `(-32768) * (-32768)` suffisent à dépasser `INT32_MAX` lorsqu'ils sont additionnés. Il faut donc borner la longueur des blocs d'accumulation ou employer une précision suffisante. En Rust, définir explicitement les règles d'accumulation et de débordement ; ne pas dépendre du profil de compilation ni d'une hypothèse non vérifiée concernant l'accumulateur XespV.

### Exemple de neurone en Rust

La fonction suivante reçoit deux vecteurs de même longueur, sans imposer de nombre fixe d'entrées, additionne leurs produits pondérés et ramène le résultat dans la plage de sortie. Elle illustre la référence scalaire, non le noyau final :

```rust
// Q1.15 inputs and weights, Q30 bias. Truncation toward zero.
// None means invalid dimensions or accumulator overflow.
fn neuron_q15(inputs: &[i16], weights: &[i16], bias_q30: i32) -> Option<i16> {
    if inputs.len() != weights.len() {
        return None;
    }
    let mut acc = i64::from(bias_q30);
    for (&x, &w) in inputs.iter().zip(weights.iter()) {
        let product = i64::from(x) * i64::from(w);
        acc = acc.checked_add(product)?;
    }
    let scaled = acc / 32768;
    Some(scaled.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16)
}
```

La politique d'arrondi de référence n'est pas encore arrêtée. Un changement vers l'arrondi au plus proche devra être reproduit dans les kernels vectoriels et les tests. Les extrêmes, les signes, les égalités à mi-pas et les saturations doivent être testés.

## Contrat numérique

Toute primitive précise ses échelles, bornes, largeur des intermédiaires, arrondi, saturation et comportement sur erreur. La référence ci-dessus choisit la troncature vers zéro et rejette un débordement d'accumulation ; ce choix est celui de l'exemple, non un format global imposé. Interdire les conversions tronquantes non justifiées et les débordements dépendant du profil debug/release. Tester les deux profils, longueurs incohérentes, vecteurs vides, signes, extrêmes et accumulation des corrections sous le LSB. Les kernels optimisés doivent reproduire le contrat scalaire. Le code illustratif reste à intégrer et tester.

## Publication cohérente des synapses

Chaque cycle d'inférence doit consommer une version complète et immuable des paramètres actifs. La publication intervient à une frontière de cycle, sans attente non bornée ; en cas de retard de l'apprentissage, conserver la dernière version valide. Un double tampon est candidat, avec propriété explicite des buffers et acquittement de fin de lecture avant réutilisation ; une permutation atomique seule ne suffit pas. Tester concurrence, intégrité des versions et latence maximale.

```mermaid
flowchart LR
  L["Plasticité locale"] --> M["Poids maîtres haute précision"]
  M --> Q["Quantification et saturation"]
  Q --> B["Version préparée"]
  B --> P["Publication à frontière de cycle"]
  P --> A["Version active immuable"]
  A --> N["Inférence"]
  N -->|Fin de lecture| P
```
