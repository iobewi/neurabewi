# 4.3 Étage de puissance HR8833

L'étage de puissance relie les décisions du réseau aux bobinages. Il permet d'appliquer une excitation dans les deux sens, de laisser décroître le courant ou de freiner électriquement. Deux modules sont utilisés pour commander indépendamment les deux phases.

## Caractéristiques électriques

Source : fiche constructeur Heroic, HR8833-S402-V1.2, mars 2020, pages 4–6 et 8–11.

- VM recommandé : 2,7 à 12 V (application pas à pas) ; maximum absolu 12,8 V.
- Courant continu recommandé : 1 A par pont ; limite de courant continu indiquée : 1,5 A par pont. Le constructeur annonce 3 A en parallèle, mais le fonctionnement permanent des modules à ce courant n'est pas garanti.
- Résistance de conduction typique HS + LS : 450 mΩ par pont, spécifiée à VM = 5 V ; estimation parallèle idéale : 225 mΩ.
- Entrées logiques compatibles 3,3 V : VIH minimum 2 V sur xIN, 2,2 V sur nSLEEP.
- Protection OCP indépendante des broches ISEN, seuil 2,5 A minimum / 2,7 A typique par FET, redémarrage automatique typique 1,1 ms. Seul le pont concerné peut être arrêté : ce mécanisme ne protège pas individuellement le moteur à 1,5 A.

## Montage parallèle (par module)

| Signal commun | Connexions HR8833 |
|---|---|
| IN1 | AIN1 + BIN1 |
| IN2 | AIN2 + BIN2 |
| OUT1 | AOUT1 + BOUT1 |
| OUT2 | AOUT2 + BOUT2 |

Le montage correspond au mode parallèle décrit page 11. Vérifier la continuité et la concordance des entrées/sorties avant mise sous tension. Les broches AISEN et BISEN ne sont pas exposées ; leur raccordement effectif à la masse doit être confirmé. Aucun circuit de régulation ISEN n'est prévu dans cette version.

| IN1 | IN2 | Mode |
|---:|---:|---|
| 0 | 0 | Haute impédance / roue libre, décroissance rapide |
| 0 | 1 | Excitation inverse |
| 1 | 0 | Excitation directe |
| 1 | 1 | Freinage, décroissance lente |

Quatre commandes physiques indépendantes pour les deux phases. Les deux ponts d'un même circuit reçoivent les mêmes signaux. Les états sûrs au démarrage et à l'arrêt sont imposés hors du réseau neuronal. L'usage de ces modes par le réseau est décrit dans [espace d'action](../03-calcul/02-moteur-neuronal.md#espace-daction).

## Dimensionnement statique indicatif

À rotor immobile, en utilisant Rtotal = 2,7 + 0,225 + 0,025 = 2,95 Ω :

| VM | Courant / phase | Courant / pont idéal | Courant total deux phases |
|---:|---:|---:|---:|
| 3,3 V | 1,12 A | 0,56 A | 2,24 A |
| 3,8 V | 1,29 A | 0,64 A | 2,58 A |
| 4,1 V | 1,39 A | 0,69 A | 2,78 A |
| 5 V | 1,69 A | 0,85 A | 3,39 A |

À 1,5 A par phase, pertes de conduction estimées par circuit : 0,506 W. Constante de temps RL indicative : 4,7 mH / 2,95 Ω = 1,59 ms. Ces calculs ne constituent pas une garantie : résistance de conduction variable avec VM et la température, partage non idéal, tolérances du moteur, commutations et force contre-électromotrice.
