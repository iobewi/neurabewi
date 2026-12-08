# 1.3 Contrat éducatif

Pour accompagner l'enfant sans commander le moteur à sa place, le parent ouvre une expérience, propose éventuellement une consigne, puis évalue le résultat. Cette interface matérialise la séparation entre les deux acteurs.

## Messages et responsabilités

Le contrat éducatif est la seule interface entre parent et enfant. Il reste à spécifier ; ce chapitre en fixe les exigences minimales.

| Sens | Messages minimaux | Contraintes |
|---|---|---|
| Parent → enfant | Début/fin d'expérience, consigne optionnelle, récompense, niveau autorisé | Identifiant d'expérience, numéro de séquence, validité temporelle, échelle entière documentée |
| Enfant → parent | Résultat estimé, état d'exécution, perceptions et confiance | Identifiant corrélé, indicateur de validité, aucune mesure électrique brute |
| Protection → banc | Inhibition / défaut | Canal prioritaire indépendant de la récompense |

## Exigences

- Spécifier unités, bornes, version de protocole, délais, doublons, perte de liaison, redémarrage, récompenses différées et rejet des messages périmés.
- Une récompense dupliquée ne doit pas provoquer une seconde mise à jour.
- La consigne absente de S1 n'est pas une consigne nulle.
- L'angle réel, les poids et les gradients restent interdits sur le canal éducatif ; les journaux de qualification sont séparés et inaccessibles aux algorithmes pendant l'expérience.
- Tester ces invariants, y compris les erreurs de protocole.

La forme des récompenses est décrite dans [maturation et récompenses](../02-education/02-maturation-recompenses.md) ; l'interface d'exploitation, distincte, dans [perceptions](../02-education/03-perceptions.md#interface-opérationnelle-candidate).
