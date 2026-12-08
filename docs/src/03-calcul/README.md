# 3. Calcul neuronal

*Des perceptions aux actions, un réseau qui évolue avec l'expérience.*

Un courant varie. Une tension change. Le moteur réagit. Pour transformer ces signaux en une action pertinente, l'enfant doit apprendre à combiner ses observations et, si nécessaire, à conserver une mémoire de ce qui vient de se produire.

![Un réseau neuronal relie les observations du moteur à ses actions et à ses perceptions.](../illustrations/calcul.svg)

## Une intelligence au cœur du microcontrôleur

Chaque neurone combine des entrées pondérées par ses synapses. Pendant l'éducation, ces pondérations peuvent évoluer à partir de l'expérience et des récompenses. En exploitation initiale, les compétences acquises sont conservées sans poursuivre l'apprentissage.

NeuraBeWI explore une particularité supplémentaire : réaliser cette chaîne de calcul et d'apprentissage en arithmétique entière, directement sur un ESP32-P4.

La question n'est donc pas seulement de construire un réseau neuronal, mais de construire un réseau capable d'agir **au rythme de son corps physique**.

[Comprendre la représentation entière du calcul →](01-arithmetique-entiere.md)
