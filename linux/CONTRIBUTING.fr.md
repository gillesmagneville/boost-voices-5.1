# Contribuer à Boost voices 5.1

🇬🇧 [English version](CONTRIBUTING.md)

Merci de l'intérêt que vous portez à **Boost voices 5.1**.

Toutes les contributions sont les bienvenues : rapports de bugs, demandes de fonctionnalités, retours d'écoute sur de vrais films, améliorations de la documentation, traductions et code.

Ce dépôt est la version Linux. La version Windows est un projet à part, [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows) : les bugs et contributions qui concernent Windows vont là-bas.

En participant à ce projet, vous acceptez de respecter son [Code de conduite](CODE_OF_CONDUCT.fr.md).

Pour signaler un **problème de sécurité**, n'ouvrez pas d'Issue publique : suivez la [Politique de sécurité](SECURITY.fr.md).

## Signaler un bug

Si vous trouvez un bug, ouvrez une Issue sur GitHub avec le plus d'informations possible :

- système d'exploitation et version, carte graphique ;
- version de Boost voices (onglet *À propos*, ou `boost-voices --version`) et mode d'installation (`.deb`, AppImage, compilé soi-même) ;
- les étapes pour reproduire le problème ;
- le comportement attendu et le comportement obtenu ;
- **le journal** : le bouton *Copier le journal* le met en entier dans le presse-papiers. Il indique sur quel matériel la séparation a tourné, et pourquoi.

Un problème de son se comprend mieux avec l'instant du passage et, si vous pouvez le partager, un court extrait.

## Proposer une amélioration

Les suggestions sont les bienvenues. Avant d'ouvrir une nouvelle Issue, vérifiez que la fonctionnalité n'a pas déjà été demandée, et expliquez le problème à résoudre, en quoi la solution proposée aiderait, et les autres solutions possibles.

## Contribuer au code

1. Forkez le dépôt.
2. Créez une branche pour votre modification.
3. Limitez vos changements à une seule fonctionnalité ou correction.
4. Lancez `cargo test` et essayez le programme sur un film avant de proposer.
5. Ouvrez une Pull Request avec une description claire de vos changements.

## Méthode de travail

Le mainteneur travaille comme pour Planche-Contact :

- **Rien n'est poussé directement sur `main`.** Chaque modification a sa branche, nommée selon sa nature : `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, et `release/X.Y.Z` pour une version.
- **Une pull request par modification**, avec un titre [Conventional Commits](https://www.conventionalcommits.org/fr/) : `fix(ui): …`, `feat(pipeline): …`, `docs: …`, `chore: …`, `ci: …`, `release: X.Y.Z`. Le mainteneur la relit et la fusionne (squash : le titre devient le commit de `main`, avec le numéro de la pull request).
- Le workflow compile et teste chaque pull request. Une modification qui change ce que voit l'utilisateur ajoute ses lignes à la section `[Non publié]` de `CHANGELOG.fr.md` et `[Unreleased]` de `CHANGELOG.md`.
- Les versions suivent SemVer : correctif (`1.2.3` → `1.2.4`) pour les corrections, mineure (`1.3.0`) dès qu'il y a une nouvelle fonction, majeure pour un changement incompatible.
- Une modification du traitement audio se fait aussi dans [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows), de préférence dans deux pull requests qui se citent l'une l'autre.
- Un assistant IA (Claude) travaille de la même façon : il ouvre la pull request, ne la fusionne jamais et ne publie jamais de version.

## Publier une version

1. Sur une branche `release/X.Y.Z`, mettez la version partout où elle est écrite : `tools/set-version.sh X.Y.Z`. Le script transforme aussi la section `[Non publié]` (`[Unreleased]`) en section de la version, datée du jour, et en ouvre une nouvelle, vide, au-dessus.
2. Vérifiez les notes qui seront publiées, `tools/release-notes.sh X.Y.Z` (il échoue si une section manque ou est vide), et `tools/set-version.sh --check`.
3. Ouvrez la pull request `release: X.Y.Z` ; le mainteneur la fusionne.
4. Sur `main`, le workflow compile et teste tout, puis prépare une version **brouillon** `vX.Y.Z` avec le `.deb` et l'AppImage, leurs `.sha256` et les notes (anglais, puis français). Pousser le tag vous-même (`git tag vX.Y.Z && git push origin vX.Y.Z`) fait la même chose.
5. Le mainteneur relit le brouillon sur la page Releases, l'essaie, puis le **publie** : cela crée le tag `vX.Y.Z` sur le commit construit.

Tant que le brouillon n'est pas publié, chaque nouveau push sur `main` le remplace par la dernière construction. Une version publiée n'est jamais modifiée par le workflow. Le workflow échoue si `VERSION`, `Cargo.toml`, `Cargo.lock`, les README et les métadonnées AppStream ne concordent pas, ou si un CHANGELOG n'a pas la section de `VERSION`.

La version n'est changée que par `tools/set-version.sh`. Pour un paquet local, utilisez `./build-deb.sh --no-version-change` (ses questions de version ne changent que `VERSION`, ce que le workflow refuse ensuite).

## Règles d'écriture du code

- Rust édition 2024, formaté avec `cargo fmt` ; pas de nouvel avertissement de `cargo build`.
- Un code lisible, commenté là où le *pourquoi* n'est pas évident (surtout les choix de traitement audio).
- Tout texte montré à l'utilisateur passe par `t("...")` ou `tf("...", &[...])` (voir Traductions).
- Le traitement audio doit rester identique entre la fenêtre, l'extrait et la ligne de commande : il est dans `src/pipeline.rs` et `src/dsp.rs`, jamais dans `src/ui.rs`.

## Documentation

La documentation du projet (`README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md` et `PROJECT_CONTEXT.md`) est bilingue : la version anglaise est le fichier par défaut (`X.md`) et la version française est à côté (`X.fr.md`). Quand vous modifiez l'un, mettez aussi l'autre à jour, ou signalez-le dans votre Pull Request.

Le manuel d'utilisation (`docs/boost-voices-manual*.html`) existe en quatre langues : français (`boost-voices-manual.html`), anglais (`.en.html`), allemand (`.de.html`) et espagnol (`.es.html`).

## Traductions

L'interface existe en anglais, français, allemand et espagnol. Le texte anglais du code source sert de clé ; les traductions sont dans `src/locales/` (`fr.rs`, `de.rs`, `es.rs`). Le test `every_text_is_translated` (`cargo test`) vérifie que chaque texte des sources est traduit dans chaque langue, avec les mêmes `{paramètres}`, et qu'aucune traduction ne reste inutilisée.

L'interface française tutoie, l'allemande vouvoie (« Sie »), l'espagnole aussi (« usted »). Les nouvelles langues sont les bienvenues : ajoutez un fichier dans `src/locales/`, puis la langue dans `src/i18n.rs`.

## Questions

Pour toute question, ouvrez une Issue sur GitHub.

## Licence

En contribuant à ce projet, vous acceptez que vos contributions soient distribuées sous la licence GNU GPL v3.0 (GPL-3.0-only).

Le Code de conduite est le Contributor Covenant 3.0, adapté à ce projet, et il est distribué sous sa propre licence, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
