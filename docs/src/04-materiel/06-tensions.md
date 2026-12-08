# 4.6 Acquisition des tensions de phase

Observer la tension aux bornes des bobinages complète l'observation du courant. Ces mesures peuvent notamment apporter des informations sur les conséquences d'un mouvement imposé au rotor. Le circuit retenu privilégie l'observation des variations lentes plutôt que celle des fronts de commutation.

## Circuit de conditionnement

Un ADS1115 dédié, alimenté en 3,3 V, interface I²C. Quatre réseaux identiques, un par borne de phase :

```text
Borne phase ── 47 kΩ ──┬── AINx
                       ├── 10 kΩ ── GND analogique
                       └── 100 nF ─ GND analogique
```

| Canal | Mesure |
|---|---|
| AIN0 − AIN1 | Tension signée phase A |
| AIN2 − AIN3 | Tension signée phase B |

Les points de mesure doivent être pris aux bornes réelles du bobinage si l'on veut exclure la chute du shunt ; leur emplacement exact est à figer sur le schéma de câblage. Les entrées ADC doivent rester dans leur plage physique même en mode différentiel et pendant les transitoires.

## Caractéristiques du conditionnement

- Rapport de division : 10/57 = 0,1754386 ; facteur de reconstruction nominal 5,7.
- Résistance de Thévenin : 8,246 kΩ ; constante RC : 824,6 µs ; fréquence de coupure : 193 Hz ; stabilisation à 99 % : 3,80 ms.
- À 20 kHz (PWM illustratif, non fixé), atténuation relative d'environ 40,3 dB.
- PGA initial proposé : ±1,024 V pour VM jusqu'à 5 V en régime nominal ; ±2,048 V si une marge supplémentaire est nécessaire. À 5 V, tension divisée nominale 0,877 V.
- Résolution théorique ramenée côté moteur à ±1,024 V : 178,125 µV/LSB.
- Débit maximal nominal 860 conversions/s total ; alternance deux phases ≈ 430 conversions/s/phase avant surcoûts, non simultanées.

Les valeurs ADC sont des entiers signés. Le filtre vise les tensions moyennes et ne permet pas de reconstruire les fronts PWM. À 215 Hz (Nyquist théorique par phase), l'atténuation RC n'est que d'environ 3,5 dB : l'antirepliement n'est pas garanti. Mesurer les effets de charge d'entrée, le désappairage RC, le bruit et la latence. Résistances 0,1 % et condensateurs appairés recommandés, non exigés à ce stade.

## Utilité et temporalité

Conserver l'ADS1115 : sa valeur informative au-delà des commandes PWM est une hypothèse. Comparer les signatures avec/sans tension mesurée, notamment lors de mouvements imposés et états haute impédance, sans supposer que la FEM est directement isolée. Qualifier délai RC, temps de conversion, multiplexage, latence I²C et âge des données ; documenter les écarts entre phases et avec les courants rapides.

## Horodatage de fin de conversion par ALERT/RDY

**Retenu.** Réserver une GPIO d'entrée du P4 pour la sortie open-drain ALERT/RDY, avec tirage vers 3,3 V (4,7–10 kΩ proposé, à vérifier sur le module). Configurer le mode conversion-ready : `Hi_thresh = 0x8000`, `Lo_thresh = 0x0000`, `COMP_POL = 0`, `COMP_QUE = 0b00`.

En mode single-shot, sélectionner la phase et déclencher la conversion par I²C, attendre le front descendant ALERT/RDY, capturer `t_ready` avec une horloge monotone dans l'interruption GPIO (ou capture matérielle si disponible), puis lire le registre de conversion en tâche. Associer explicitement le résultat à la phase et au numéro de conversion ; ne déclencher la suivante qu'après récupération de la précédente. Prévoir un délai maximal, la détection des événements manquants et l'invalidation des données en défaut ; pas de polling I²C nominal.

Publier au minimum `{phase, sequence, value, t_ready, t_available, valid}`. L'âge à l'utilisation est `t_now - t_ready` ; la latence de publication est `t_available - t_ready`. Le timestamp GPIO reste affecté par la latence et le jitter de capture ; il ne représente pas un instant physique ponctuel de mesure (retard RC et intégration delta-sigma). Qualifier ces retards séparément, vérifier l'alternance et la cadence effective, et mesurer le jitter au moyen d'un instrument externe.

Source : Texas Instruments, ADS111x, SBAS444E, §7.3.8, <https://www.ti.com/lit/ds/symlink/ads1115.pdf>.

```mermaid
sequenceDiagram
  participant M as MCU
  participant A as ADS1115
  participant N as Inférence
  M->>A: Sélection phase A, single-shot
  A-->>M: ALERT/RDY, t_ready A
  M->>A: Lecture résultat A
  M->>N: Valeur A, séquence, âge et validité
  M->>A: Sélection phase B, single-shot
  A-->>M: ALERT/RDY, t_ready B
  M->>A: Lecture résultat B
  M->>N: Valeur B, séquence, âge et validité
  Note over M,N: Courants rapides acquis indépendamment
```

*Figure — ordre logique des acquisitions, sans échelle temporelle ni cadence mesurée.*
