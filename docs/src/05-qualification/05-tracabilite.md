# 5.5 Traçabilité expérimentale

Une compétence acquise doit pouvoir être retrouvée et évaluée dans les mêmes conditions. Conserver les configurations, les observations et les états du réseau permet de reproduire une expérience, mais aussi de comprendre les échecs et les différences entre deux apprentissages.

## Contenu archivé par campagne

Archiver localement, pour chaque campagne :

- identifiant, hypothèse, protocole et seuils préenregistrés ;
- révision firmware et dépendances ;
- configuration matérielle et calibration, VM/CC, paramètres PWM/ADC ;
- état mécanique et thermique initial ;
- graines aléatoires ;
- version et empreinte des poids initiaux/finaux, état récurrent initial et final, état de plasticité (traces, résidus et générateur aléatoire), politique de réinitialisation entre expériences ;
- chronologie des actions/récompenses ;
- événements de sécurité et résultats bruts.

## Règles

- Horodatage monotone et corrélation parent/enfant avec incertitude de synchronisation ; séparer les canaux privés des messages publics.
- Définir un format de journal versionné, avec unités et validités.
- Les données de qualification et d'entraînement sont séparées ; conserver aussi les échecs et les arrêts.
- Comparer plusieurs initialisations lorsque possible et publier dispersion et incertitudes, pas seulement le meilleur essai.
