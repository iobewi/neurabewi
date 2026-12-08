# 4.6 Conversion

Une observation ne se résume pas à un nombre : elle représente aussi un état physique à un moment donné. Le courant peut évoluer pendant un cycle PWM, alors que la température varie beaucoup plus lentement. La chaîne de conversion doit préserver cette différence de temporalité.

La conversion transforme la tension issue du [conditionnement](05-conditionnement.md) en une valeur numérique datée. Outre sa résolution, il faut maîtriser la cadence, la synchronisation avec le PWM, la simultanéité des voies, la latence et l'âge des mesures.

| Convertisseur | Mesures | Contrainte dominante |
|---|---|---|
| [4.6.1 ADC interne ESP32-P4](06-conversion/01-adc-esp32-p4.md) | Courants de phase, bus VM, température | Cadence élevée et synchronisation PWM des courants |
| [4.6.2 ADS1115](06-conversion/02-ads1115.md) | Tensions de phase | Cadence limitée, voies non simultanées, horodatage de fin de conversion |

## Résolution effective

Le pas théorique indique le plus petit incrément numérique du convertisseur. Si le signal fluctue de plusieurs codes sans modification de la grandeur physique, cette finesse numérique ne correspond pas à une finesse de perception réelle.

Mesurer bruit RMS et crête à crête, offset, dérive, gain, saturation, bande passante et répétabilité, moteur arrêté puis sous PWM (essais HW-05 et HW-06). Si nécessaire, comparer suréchantillonnage, changement de conditionnement et convertisseur externe, en vérifiant bande passante, plage et pertes. Mesurer avant de modifier le matériel.

## Synchronisation PWM

Les courants ondulent à la fréquence PWM. En répétant une acquisition à une phase connue de ce cycle, on évite de confondre une partie des variations liées à la commutation avec une évolution physique du moteur.

Qualifier l'échantillonnage à phase PWM connue (déclenchement matériel si disponible, sinon solution temporelle mesurée), la latence et le jitter ; éviter les fronts et mesurer les deux courants avec leur décalage temporel. Comparer fréquences PWM et excitations exploratoires bornées.

## Horodatage et âge des mesures

Une mesure peut être terminée avant que le réseau puisse l'utiliser. Le temps écoulé depuis sa conversion et le temps nécessaire à sa publication décrivent deux propriétés différentes. Une valeur conservée entre plusieurs cycles reste la même observation : elle ne devient pas une nouvelle acquisition.

Chaque mesure est publiée au minimum sous la forme `{phase, sequence, value, t_ready, t_available, valid}`, où `t_ready` est la fin de conversion relevée sur une horloge monotone et `t_available` la mise à disposition. L'âge à l'utilisation est `t_now - t_ready` ; la latence de publication est `t_available - t_ready`. L'horodatage ne représente pas un instant physique ponctuel de mesure (retards de filtrage et de conversion) : qualifier ces retards séparément, vérifier l'alternance et la cadence effective, et mesurer le jitter au moyen d'un instrument externe (essai HW-12).

Les mesures lentes et multiplexées ne sont pas synchrones avec les courants rapides : une boucle neuronale rapide ne dispose pas nécessairement d'une nouvelle valeur de chaque voie à chaque cycle (voir [ressources et temps réel](../03-calcul/04-ressources-temps-reel.md#cadences-candidates)).
