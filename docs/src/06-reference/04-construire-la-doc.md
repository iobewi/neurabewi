# 6.4 Construire cette documentation

La documentation est un livre [mdBook](https://rust-lang.github.io/mdBook/). Tout le livre vit dans `docs/` : configuration `docs/book.toml`, contenu Markdown dans `docs/src/`, ressources (script Mermaid) dans `docs/assets/`. Les commandes ci-dessous se lancent depuis la racine du dépôt.

## Outils

Versions épinglées (identiques à la CI) :

```sh
cargo install mdbook --version 0.5.4 --locked
cargo install mdbook-mermaid --version 0.17.1 --locked
```

## Travailler localement

```sh
mdbook serve docs --open   # aperçu avec rechargement automatique
mdbook build docs          # site statique dans target/book/
```

## Ajouter une page

Numérotation : chaque partie est un dossier `NN-nom/` avec une page d’introduction `README.md` (résumé synthétique de la partie, sans liste des chapitres : la barre latérale la fournit) ; chaque chapitre un fichier `NN-nom.md`. Le numéro apparaît à l'identique dans le nom de fichier, le titre `#` de la page et `docs/src/SUMMARY.md` (la numérotation automatique de mdBook est désactivée).

1. Créer le fichier `NN-nom.md` dans le dossier de la partie, avec un titre `# P.N Titre`.
2. L’ajouter dans `docs/src/SUMMARY.md` (une page absente du sommaire n’est pas publiée) et ajuster si besoin le résumé du `README.md` de la partie.
3. Insérer un chapitre au milieu impose de renuméroter les suivants (fichiers, titres, sommaire, liens).
4. Les liens entre pages utilisent les chemins `.md` relatifs ; mdBook les convertit en `.html`.
5. Les diagrammes s'écrivent en bloc ` ```mermaid `.
6. Pas d'identifiant de revue (ARCH-xx, HW-Rxx) dans les titres ni le texte ; la correspondance est tenue dans [sources et historique](03-historique.md).

## Matériel : fonctions et implémentations

Dans la partie 4, les chapitres actionneur (4.3), étage de puissance (4.4), conditionnement (4.5), conversion (4.6) et capteurs intégrés (4.7) décrivent la fonction et ses exigences sans nommer de composant dans leur titre ; chaque composant est un sous-chapitre `4.N.M` dans le dossier `04-materiel/NN-fonction/`. Les autres chapitres de la partie restent sans sous-niveau.

Pour ajouter ou remplacer une puce : créer `04-materiel/NN-fonction/MM-composant.md` avec le titre `# 4.N.M Composant`, l'ajouter dans `docs/src/SUMMARY.md` et dans le tableau ou la liste d'implémentations du chapitre, avec son statut (retenue, candidate, alternative). Si elle devient retenue, mettre à jour la nomenclature de [4.1 Vue d'ensemble](../04-materiel/01-vue-ensemble.md).

## Publication GitHub Pages

Le workflow `.github/workflows/docs.yml` construit le livre à chaque push/PR touchant `docs/` (vérification) et **publie automatiquement sur GitHub Pages à chaque push sur `main`**. Une republication manuelle reste possible (*Actions → Documentation → Run workflow* sur `main`). Les branches et PR ne publient jamais.

Prérequis côté dépôt GitHub : *Settings → Pages → Source : GitHub Actions*.

<!-- Maintenance : le niveau de lecture suit la hiérarchie des titres. Les ouvertures de partie et de chapitre présentent le sujet et sa finalité dans une prose accessible. Les sections et sous-sections développent les mécanismes, puis les spécifications, calculs, contrats, exemples de code et critères de qualification sans simplification du fond. Les informations de maintenance et de revue restent dans les références ou commentaires Markdown ; les avertissements de sécurité et le statut des hypothèses restent visibles là où ils sont nécessaires. Préserver les ancres existantes. -->
