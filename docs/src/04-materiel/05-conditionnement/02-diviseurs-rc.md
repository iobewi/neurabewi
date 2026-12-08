# 4.5.2 Diviseurs RC

La tension aux bornes d'un bobinage change rapidement lorsque le pont commute. Le diviseur résistif réduit l'amplitude du signal et le condensateur atténue les variations rapides. La différence entre les deux tensions ainsi conditionnées fournit une observation filtrée de la tension de phase.

## Présentation

Quatre réseaux passifs identiques, un par borne de phase, ramènent la tension de chaque borne dans la plage du convertisseur et filtrent le PWM :

```text
Borne phase ── 47 kΩ ──┬── AINx
                       ├── 10 kΩ ── GND analogique
                       └── 100 nF ─ GND analogique
```

Les deux bornes d'une même phase alimentent une paire différentielle de l'[ADS1115](../06-conversion/02-ads1115.md) : AIN0 − AIN1 pour la phase A, AIN2 − AIN3 pour la phase B.

## Mise en œuvre

Le rapport de division définit l'amplitude mesurable ; le condensateur définit la rapidité avec laquelle le signal conditionné suit les variations de tension. Ces deux choix répondent à des besoins différents et doivent être évalués ensemble avec le convertisseur.

**Pourquoi 47 kΩ / 10 kΩ.** Le rapport k = 10/57 = 0,1754 (facteur de reconstruction 5,7) satisfait les critères des [tensions de phase](../05-conditionnement.md#tensions-de-phase) avec l'ADS1115 alimenté en 3,3 V :

- *plage absolue* (−0,3 V à 3,6 V par entrée) : −0,123 V au pire transitoire de −0,7 V, et 2,25 V au maximum absolu de 12,8 V de l'étage de puissance (HR8833) ;
- *pleine échelle différentielle* : avec le PGA ±1,024 V, VM jusqu'à 5,84 V (0,877 V divisés à 5 V), ce qui couvre la plage envisagée de 3,3 à 5 V ; le PGA ±2,048 V double cette marge ;
- *résolution* : pas de 178,1 µV ramené côté moteur avec ±1,024 V ;
- *impédance* : Thévenin de 8,25 kΩ, faible devant l'impédance d'entrée de l'ADS1115 (de l'ordre du MΩ selon le PGA, à confirmer) ; environ 88 µA prélevés par borne à 5 V.

**Pourquoi 100 nF.** Avec le Thévenin, le condensateur forme un passe-bas de constante de temps 824,6 µs : coupure à 193 Hz, stabilisation à 99 % en 3,80 ms, atténuation d'environ 40,3 dB à 20 kHz (PWM illustratif, non fixé). À 215 Hz, fréquence de Nyquist par phase de l'ADS1115, l'atténuation n'est que d'environ 3,5 dB : l'antirepliement n'est pas garanti. Placé avant le multiplexeur, sur chaque borne, le filtre n'a pas à se stabiliser entre deux conversions mais retarde le signal.

**Appairage.** Résistances 0,1 % et condensateurs appairés recommandés, non exigés à ce stade.

À vérifier en HW-06 : rapport, signe, réponse RC, saturation, transitoires, effets de charge d'entrée, désappairage, bruit et latence.
