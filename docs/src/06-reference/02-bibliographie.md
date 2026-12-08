# 6.2 Inspirations scientifiques et techniques

NeuraBeWI s'inscrit au croisement de la robotique développementale, de la commande moteur et de l'apprentissage embarqué. Les travaux suivants offrent des pistes pour approfondir ces domaines et comparer les hypothèses du projet.

## Travaux et références techniques

Les échanges ont identifié les pistes suivantes. Il s'agit d'une bibliographie de travail issue des discussions, non d'une revue systématique ou d'une vérification bibliographique nouvelle. Aucune publication citée ne suffit à démontrer la faisabilité ni la nouveauté de l'architecture complète.

- Robotique développementale et maturation artificielle : équipe Flowers de l'INRIA, Pierre-Yves Oudeyer, Adrien Baranes ; motivation intrinsèque, progression des compétences, SAGG-RIAC et SGIM-ACTS. <https://flowers.inria.fr/active-learning/index.html> ; <https://arxiv.org/abs/1804.06819>
- Développement prénatal et interactions corporelles : Hiroki Mori et Yasuo Kuniyoshi, travaux sur les comportements réflexes fœtaux et plateforme EMFANT. <https://www.jstage.jst.go.jp/article/jrsj/28/8/28_8_1014/_article/-char/en> ; <https://www.isi.imi.i.u-tokyo.ac.jp/public/emfant/>
- Découverte géométrique et contingences sensorimotrices : Alban Laflaquière et collaborateurs. <https://pubmed.ncbi.nlm.nih.gov/29940487/> ; <https://arxiv.org/abs/1810.01870>
- Développement infantile et perception/action : *Sensorimotor Contingencies as a Key Drive of Development: From Babies to Robots*. <https://doi.org/10.3389/fnbot.2019.00098>
- Autonomie motrice distribuée et CPG : A. J. Ijspeert, revue de 2008. <https://pubmed.ncbi.nlm.nih.gov/18555958/> ; contrôleur distribué de robot salamandre <https://doi.org/10.3389/fnbot.2020.604426>
- Apprentissage avec information privilégiée : *Asymmetric Actor Critic for Image-Based Robot Learning*. <https://arxiv.org/abs/1710.06542> (inspiration seulement, voir [apprentissage](../03-calcul/03-apprentissage.md)).
- Arithmétique d'apprentissage entière : WAGE <https://arxiv.org/abs/1802.04680> ; NITI <https://arxiv.org/abs/2009.13108> (résultats sur tâches différentes du contrôle moteur récurrent par récompense).
- Estimation sensorless de moteurs pas à pas hybrides : <https://doi.org/10.1049/iet-pel.2019.1128> (référence comparative, pas un algorithme imposé).
- Primitives Espressif : <https://github.com/espressif/esp-nn> ; <https://github.com/espressif/esp-dl>
- Chaînage et interactions : *Virtual Decomposition Control*, commande décentralisée de manipulateurs, apprentissage multi-agent et composition de compétences ; approfondissement bibliographique à réaliser avant S4.
