# 4.5.2 Diviseurs RC

Les diviseurs RC ramènent les tensions du moteur dans la plage des convertisseurs. Quatre voies mesurent les bornes des bobinages pour reconstruire les tensions de phase. Une cinquième voie mesure VM, la tension réellement disponible à l'alimentation des ponts.

## Tensions de phase

### Présentation

Quatre réseaux passifs identiques, un par borne de phase, ramènent la tension de chaque borne dans la plage du convertisseur et filtrent le PWM :

```text
Borne phase ── 47 kΩ ──┬── AINx
                       ├── 10 kΩ ── GND analogique
                       └── 100 nF ─ GND analogique
```

Les deux bornes d'une même phase alimentent une paire différentielle de l'[ADS1115](../06-conversion/02-ads1115.md) : AIN0 − AIN1 pour la phase A, AIN2 − AIN3 pour la phase B.

### Mise en œuvre

Le rapport de division définit l'amplitude mesurable ; le condensateur définit la rapidité avec laquelle le signal conditionné suit les variations de tension. Ces deux choix répondent à des besoins différents et doivent être évalués ensemble avec le convertisseur.

**Pourquoi 47 kΩ / 10 kΩ.** Le rapport k = 10/57 = 0,1754 (facteur de reconstruction 5,7) satisfait les critères des [tensions de phase](../05-conditionnement.md#tensions-de-phase) avec l'ADS1115 alimenté en 3,3 V :

- *plage absolue* (−0,3 V à 3,6 V par entrée) : −0,123 V au pire transitoire de −0,7 V, et 2,37 V pour une borne estimée à VM + 0,7 V avec VM à la limite du HR8833 (12,8 V) ;
- *pleine échelle différentielle* : avec le PGA ±1,024 V, VM jusqu'à 5,84 V (0,877 V divisés à 5 V), ce qui couvre la plage envisagée de 3,3 à 5 V. Le PGA ±2,048 V couvre VM jusqu'à 11,67 V en excitation franche. Pour mesurer jusqu'à 12 V en excitation franche, le PGA ±4,096 V est un réglage candidat à qualifier en HW-06 ;
- *résolution* : pas de 178,1 µV ramené côté moteur avec ±1,024 V ;
- *impédance* : Thévenin de 8,25 kΩ, faible devant l'impédance d'entrée de l'ADS1115 (de l'ordre du MΩ selon le PGA, à confirmer) ; environ 88 µA prélevés par borne à 5 V.

**Pourquoi 100 nF.** Avec le Thévenin, le condensateur forme un passe-bas de constante de temps 824,6 µs : coupure à 193 Hz, stabilisation à 99 % en 3,80 ms, atténuation d'environ 40,3 dB à 20 kHz (PWM illustratif, non fixé). À 215 Hz, fréquence de Nyquist par phase de l'ADS1115, l'atténuation n'est que d'environ 3,5 dB : l'antirepliement n'est pas garanti. Placé avant le multiplexeur, sur chaque borne, le filtre n'a pas à se stabiliser entre deux conversions mais retarde le signal.

**Appairage.** Résistances 0,1 % et condensateurs appairés recommandés, non exigés à ce stade.

À vérifier en HW-06 : rapport, signe, réponse RC, saturation, transitoires, effets de charge d'entrée, désappairage, bruit et latence.

## Tension du bus VM

On prélève VM sur le rail local qui alimente les deux HR8833, par rapport à la masse analogique au point commun du banc. L'enfant peut ainsi observer la baisse de tension lorsque l'alimentation passe en limitation de courant. La voie de protection peut également surveiller le niveau du bus. Cette mesure utilise une entrée dédiée de l'[ADC interne de l'ESP32-P4](../06-conversion/01-adc-esp32-p4.md).

### Plage de tension

Les 3,8 V sont une consigne de [mise en service](../08-alimentations.md#bus-moteur-vm). Sur un moteur pas à pas, augmenter VM accélère la montée du courant dans les bobinages. Cette évolution du banc nécessite une maîtrise du courant par phase et une protection individuelle qualifiée. Les modules actuels ne donnent pas accès aux broches ISEN. L'énergie renvoyée par le moteur peut également faire monter le bus au-dessus de la consigne.

La [fiche du HR8833](https://datasheet.lcsc.com/lcsc/2504101957_Jiaxing-Heroic-Elec-Tech-HR8833MTE_C128666.pdf#page=4) recommande 2,7 à 12 V en application pas à pas et donne 12,8 V comme limite du composant. La tension retenue pour le banc doit garder une marge pour les pointes mesurées aux ponts.

### Diviseur et réglage de l'ADC

```mermaid
flowchart TD
  VM["Bus VM local"] -->|"33 kΩ"| N["Nœud de mesure"]
  N --> ADC["ADC ESP32-P4, 12 dB"]
  N -->|"10 kΩ"| GND["Masse analogique"]
  N -->|"100 nF, près de l’ADC"| GND
```

Les résistances de 33 kΩ et 10 kΩ sont spécifiées à ±1 %. Le rapport nominal vaut 10/43. Pour reconstruire VM, on convertit le code ADC en tension calibrée, puis on applique le facteur nominal 4,3 ou le gain mesuré sur le banc.

| VM au point de mesure | Tension nominale à l'ADC |
|---:|---:|
| 3,3 V | 0,767 V |
| 3,8 V | 0,884 V |
| 5,0 V | 1,163 V |
| 12,0 V (haut de la plage recommandée du HR8833) | 2,791 V |
| 12,8 V (limite du HR8833) | 2,977 V |

La voie VM utilise l'atténuation de 12 dB (ATTEN3). Sa plage de mesure calibrée publiée s'étend de 0 à 3,3 V. Avec les tolérances de ±1 %, l'entrée reçoit au plus environ 3,02 V à VM = 12,8 V en régime établi, hors effets de charge. Voir les [caractéristiques ADC d'Espressif](https://documentation.espressif.com/esp32-p4_datasheet_en.pdf).

Le condensateur de 100 nF est placé en parallèle sur les 10 kΩ, près de l'ADC. Avec une résistance de Thévenin nominale de 7,67 kΩ, la coupure est d'environ 207 Hz et la réponse atteint 99 % d'un échelon en 3,53 ms. Le pont consomme environ 116 µA à 5 V. La cadence de conversion et l'effet de charge de l'ADC sont à vérifier sur la voie réelle.

### Validation sur le banc

L'essai [HW-07](../../05-qualification/02-plan-materiel.md) doit confirmer la broche, l'atténuation et l'étalonnage face à un multimètre, puis vérifier à l'oscilloscope les chutes en limitation de courant et les pointes lors du freinage. Le filtre atténue les pointes brèves. La protection contre les surtensions du bus et la protection de l'entrée ADC restent à dimensionner, y compris lorsque VM est présent et que le P4 est hors tension. Voir [alimentations et masses](../08-alimentations.md#bus-moteur-vm).
