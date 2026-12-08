# 3. Calcul neuronal

Cette partie spécifie le moteur de calcul embarqué. Toute la chaîne est en arithmétique entière, avec un contrat numérique explicite (échelles, arrondis, saturations) que les kernels optimisés devront reproduire bit à bit. Elle décrit le modèle de réseau, l'espace d'action sur les ponts, les pistes d'apprentissage local (renforcement, auto-supervision, simulation facultative), le budget de calcul et les cadences sur ESP32-P4, et enfin le découpage du logiciel Rust `no_std`.
