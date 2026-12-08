# NeuraBeWI

NeuraBeWI est un actionneur sensorimoteur autonome : un moteur pas à pas piloté par un réseau neuronal embarqué en arithmétique entière, qui apprend localement à exécuter une consigne de déplacement et à rapporter ce qu'il perçoit de son exécution.

L'actionneur — l'**enfant** — détermine lui-même les excitations électriques de ses bobinages, sans PID. Un **parent** éducatif le stimule physiquement, mesure l'angle réel, qu'il est seul à connaître, et le récompense ; il ne voit ni ses mesures électriques ni ses poids. Une **protection** déterministe indépendante borne toujours le banc. Le développement suit des strates successives, de la découverte sensorimotrice à l'intégration de plusieurs actionneurs.

Le POC vise une démonstration reproductible : un enfant qui ne reçoit que des récompenses acquiert une maîtrise sensorimotrice exploitable sans référence mécanique externe. Cible : Rust `no_std` sur ESP32-P4 (RISC-V), moteur NEMA17 bipolaire.

| Champ | Valeur |
|---|---|
| Référentiel | v0.7 — 8 décembre 2026 (voir [historique](06-reference/03-historique.md)) |
| Statut | Document de cadrage préalable à l'implémentation, non qualifié expérimentalement ; valeurs candidates à qualifier (voir [état des décisions](06-reference/01-decisions.md)) |
| Périmètre | Actionneur individuel, apprentissage développemental supervisé, puis intégration mécanique distribuée |
| Diffusion | Développement intégralement local pendant la phase expérimentale ; publication des résultats après expérimentation |
| Licence | MIT — © 2026 IOBEWI |
