# Construire cette documentation

La documentation est un livre [mdBook](https://rust-lang.github.io/mdBook/). Les sources Markdown vivent dans `docs/` ; la configuration est `book.toml` à la racine du dépôt.

## Outils

Versions épinglées (identiques à la CI) :

```sh
cargo install mdbook --version 0.5.4 --locked
cargo install mdbook-mermaid --version 0.17.1 --locked
```

## Travailler localement

```sh
mdbook serve --open     # aperçu avec rechargement automatique
mdbook build            # site statique dans target/book/
```

## Ajouter une page

1. Créer le fichier Markdown dans `docs/` (ou un sous-dossier).
2. L'ajouter dans `docs/SUMMARY.md` : une page absente du sommaire n'est pas publiée.
3. Les liens entre pages utilisent les chemins `.md` relatifs ; mdBook les convertit en `.html`.
4. Les diagrammes s'écrivent en bloc ` ```mermaid `.

## Publication GitHub Pages

Le workflow `.github/workflows/docs.yml` construit le livre à chaque push/PR (vérification), mais **ne publie que sur déclenchement manuel** (`workflow_dispatch`) depuis `main`. Aucun push ne déploie implicitement : la publication est une décision explicite, cohérente avec la règle de diffusion du projet (développement local, publication après expérimentation).

Prérequis côté dépôt GitHub : *Settings → Pages → Source : GitHub Actions*.
