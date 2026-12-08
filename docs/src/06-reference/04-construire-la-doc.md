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

Numérotation : chaque partie est un dossier `NN-nom/` avec une page d'index `README.md` ; chaque chapitre un fichier `NN-nom.md`. Le numéro apparaît à l'identique dans le nom de fichier, le titre `#` de la page et `docs/src/SUMMARY.md` (la numérotation automatique de mdBook est désactivée).

1. Créer le fichier `NN-nom.md` dans le dossier de la partie, avec un titre `# P.N Titre`.
2. L'ajouter dans `docs/src/SUMMARY.md` et dans le `README.md` de la partie : une page absente du sommaire n'est pas publiée.
3. Insérer un chapitre au milieu impose de renuméroter les suivants (fichiers, titres, sommaire, liens).
4. Les liens entre pages utilisent les chemins `.md` relatifs ; mdBook les convertit en `.html`.
5. Les diagrammes s'écrivent en bloc ` ```mermaid `.
6. Pas d'identifiant de revue (ARCH-xx, HW-Rxx) dans les titres ni le texte ; la correspondance est tenue dans [sources et historique](03-historique.md).

## Publication GitHub Pages

Le workflow `.github/workflows/docs.yml` construit le livre à chaque push/PR (vérification), mais **ne publie que sur déclenchement manuel** (`workflow_dispatch`) depuis `main`. Aucun push ne déploie implicitement : la publication est une décision explicite, cohérente avec la règle de diffusion du projet (développement local, publication après expérimentation).

Prérequis côté dépôt GitHub : *Settings → Pages → Source : GitHub Actions*.
