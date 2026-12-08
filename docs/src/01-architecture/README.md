# 1. Architecture

Cette partie pose le cadre du projet. Elle définit ce que l'actionneur doit faire et ce qu'il ne doit jamais faire : exécuter une consigne et rapporter ses perceptions, sans choisir ses objectifs ni recourir à un PID. Elle fixe ensuite la frontière de confiance entre l'enfant, qui apprend à partir de ses seules mesures électriques, le parent, qui ne voit que les résultats mécaniques, et la protection, indépendante des deux. Elle se termine par les exigences du contrat éducatif, seule interface autorisée entre parent et enfant.
