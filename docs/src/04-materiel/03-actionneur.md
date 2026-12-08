# 4.3 Actionneur

Dans un moteur pas à pas bipolaire, deux bobinages créent des champs magnétiques qui interagissent avec le rotor. Modifier leur excitation change l'équilibre mécanique vers lequel le rotor tend. NeuraBeWI cherche à apprendre cette relation par l'expérience, plutôt qu'à fournir une séquence de commutation au réseau.

L'actionneur enfant est un moteur pas à pas bipolaire à deux phases (quatre fils), commandé bobinage par bobinage par l'[étage de puissance](04-puissance.md). Le premier objectif expérimental porte sur le déplacement angulaire relatif ; les limites d'observabilité propres aux moteurs hybrides sont traitées dans [observabilité](../05-qualification/01-observabilite.md).

## Caractéristiques à qualifier

Pour tout moteur, les valeurs commerciales sont des annonces jusqu'à mesure (essai HW-02) : référence exacte, résistance et inductance des deux bobinages, angle de pas, diamètre et nombre d'arbres, tolérances, température admissible et conditions de mesure. Le montage mécanique doit permettre de fixer la [référence angulaire](07-capteurs-integres.md#angle-réel) sur le rotor enfant et l'[accouplement parental](09-banc-parental.md).

## Implémentations

- [4.3.1 NEMA17 bipolaire 4,1 V / 1,5 A](03-actionneur/01-nema17.md) — retenu
- Anet 42SHDC3025-24B — matériel alternatif, non retenu comme référence
