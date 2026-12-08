# 1. Architecture

*Le robot décide du mouvement. L'actionneur apprend à le réaliser.*

Imaginez une articulation qui reçoit une intention de déplacement, mais à laquelle personne n'a expliqué comment exciter ses bobinages. Elle doit découvrir elle-même comment agir, reconnaître ce qu'elle a réalisé et signaler les difficultés rencontrées.

![Le parent observe le mouvement, l'enfant perçoit son corps et le robot fixe les objectifs.](../illustrations/architecture.svg)

## Deux regards sur un même mouvement

Pendant l'éducation, le parent peut déplacer le rotor et observer son angle réel. L'enfant, lui, ne connaît que ses perceptions électriques et thermiques. La récompense relie leurs expériences sans lui révéler la réponse mécanique.

Une fois éduqué, l'actionneur doit pouvoir fonctionner sans ce parent. Le robot lui confie une tâche ; il la réalise dans les limites physiques autorisées et restitue ses perceptions.

C'est cette séparation entre **décision, perception et action** qui donne sa particularité à NeuraBeWI.

[Découvrir la finalité de cette architecture →](01-finalite.md)
