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
