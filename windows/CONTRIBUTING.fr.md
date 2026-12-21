# Contribuer à Boost voices 5.1 pour Windows

🇬🇧 [English version](CONTRIBUTING.md)

Merci de votre intérêt pour **Boost voices 5.1**.

Toutes les contributions sont les bienvenues : signalements de bugs, demandes de fonctionnalités, retours d'écoute sur de vrais films, améliorations de la documentation, traductions et code.

Ce dépôt est la version Windows. La version Linux est un projet à part, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux) : les signalements et contributions qui concernent Linux vont là-bas. Le traitement audio est commun aux deux (voir [ARCHITECTURE.fr.md](ARCHITECTURE.fr.md#ce-qui-doit-changer-ensemble)).

En participant à ce projet, vous acceptez d'en respecter le [code de conduite](CODE_OF_CONDUCT.fr.md).

Pour signaler un **problème de sécurité**, n'ouvrez pas d'Issue publique : suivez la [politique de sécurité](SECURITY.fr.md).

## Signaler un bug

Si vous découvrez un bug, ouvrez une Issue sur GitHub en donnant le plus d'informations possible :

- version de Windows, carte graphique et version de son pilote ;
- version de Boost voices (onglet *À propos*) ;
- étapes pour reproduire le problème ;
- comportement attendu et comportement observé ;
- **le journal** : le bouton *Copier le journal* met tout le journal dans le presse-papiers. Il indique sur quel appareil la séparation a tourné, et pourquoi ;
- si la fenêtre s'est fermée toute seule : le fichier `%TEMP%\boost-voices-app.log`.

Un problème de son se comprend mieux avec l'horodatage d'un passage et, si vous pouvez le partager, un court extrait.

## Proposer une amélioration

Les suggestions sont les bienvenues. Avant d'ouvrir une nouvelle Issue, vérifiez que la fonctionnalité n'a pas déjà été demandée, et expliquez le problème à résoudre, en quoi la solution proposée aiderait, et les alternatives possibles.

## Compilation

Le moteur se compile sous Linux (ou WSL), la fenêtre sous Windows : les outils de compilation WinUI ne fonctionnent que sous Windows. Le workflow GitHub Actions (`.github/workflows/build.yml`) fait tout à chaque push ; son artefact *boost-voices-folder* est le programme complet, et son artefact *installer* l'installeur.

**Le moteur** (Ubuntu / Debian) :

```bash
sudo apt install gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix nsis
rustup target add x86_64-pc-windows-gnu
cargo test --locked                                   # tests, sous Linux
cargo build --release --locked --target x86_64-pc-windows-gnu
```

**La fenêtre** (Windows, SDK .NET 10) :

```powershell
dotnet run -c Release --project app/BoostVoices.Core.Tests
dotnet publish app/BoostVoices -c Release -r win-x64 -p:Platform=x64 -o publish
```

**L'installeur** (de retour sous Linux, avec le dossier `publish`) :

```bash
./build-installer.sh --app publish        # compile le moteur, récupère le runtime, construit dist/boost-voices-X.Y.Z-setup.exe
```

`tools/fetch-runtime.sh` télécharge ONNX Runtime avec DirectML, ffmpeg et le modèle, et vérifie leurs SHA-256 (cache : `~/.cache/boost-voices-build` ; `BANDIT_ONNX=/chemin/bandit.onnx` utilise un modèle local). Le modèle peut aussi être converti avec `tools/model/convert_model.sh` (nécessite PyTorch).

## Contribuer du code

1. Faites un fork du dépôt.
2. Créez une branche.
3. Limitez vos modifications à une seule fonctionnalité ou correction.
4. Lancez `cargo test` et les tests du cœur, et essayez le programme sur un film avant de proposer.
5. Ouvrez une Pull Request avec une description claire de vos modifications.

## Méthode de travail

Le mainteneur travaille comme pour Planche-Contact :

- **Rien n'est poussé directement sur `main`.** Chaque modification a sa branche, nommée selon sa nature : `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, et `release/X.Y.Z` pour une version.
- **Une pull request par modification**, avec un titre [Conventional Commits](https://www.conventionalcommits.org/fr/) : `fix(ui): …`, `feat(pipeline): …`, `docs: …`, `chore: …`, `ci: …`, `release: X.Y.Z`. Le mainteneur la relit et la fusionne (squash : le titre devient le commit de `main`, avec le numéro de la pull request).
- Le workflow compile et teste chaque pull request. Une modification qui change ce que voit l'utilisateur ajoute ses lignes à la section `[Non publié]` de `CHANGELOG.fr.md` et `[Unreleased]` de `CHANGELOG.md`.
- Les versions suivent SemVer : correctif (`1.2.3` → `1.2.4`) pour les corrections, mineure (`1.3.0`) dès qu'il y a une nouvelle fonction, majeure pour un changement incompatible.
- Une modification du traitement audio se fait dans les deux dépôts, de préférence dans deux pull requests qui se citent l'une l'autre. Les numéros de version suivent ceux de la version Linux : un même numéro signifie un même traitement audio.
- Un assistant IA (Claude) travaille de la même façon : il ouvre la pull request, ne la fusionne jamais et ne publie jamais de version.

## Publier une version

1. Sur une branche `release/X.Y.Z`, mettez la version partout où elle est écrite : `tools/set-version.sh X.Y.Z`. Le script transforme aussi la section `[Non publié]` (`[Unreleased]`) en section de la version, datée du jour, et en ouvre une nouvelle, vide, au-dessus.
2. Vérifiez les notes qui seront publiées, `tools/release-notes.sh X.Y.Z` (il échoue si une section manque ou est vide), et `tools/set-version.sh --check`.
3. Ouvrez la pull request `release: X.Y.Z` ; le mainteneur la fusionne.
4. Sur `main`, le workflow compile et teste tout, puis prépare une version **brouillon** `vX.Y.Z` avec l'installeur et son `.sha256` et les notes (anglais, puis français). Pousser le tag vous-même (`git tag vX.Y.Z && git push origin vX.Y.Z`) fait la même chose.
5. Le mainteneur relit le brouillon sur la page Releases, l'essaie, puis le **publie** : cela crée le tag `vX.Y.Z` sur le commit construit.

Tant que le brouillon n'est pas publié, chaque nouveau push sur `main` le remplace par la dernière construction. Une version publiée n'est jamais modifiée par le workflow. Le workflow échoue si `VERSION`, `engine/Cargo.toml`, `Cargo.lock` et les README ne concordent pas, ou si un CHANGELOG n'a pas la section de `VERSION`.

## Règles de code

- Rust, édition 2024, formaté avec `cargo fmt` ; aucun nouvel avertissement de `cargo build`.
- C# : la fenêtre est construite en code, sans pages XAML ; la logique du moteur n'y a pas sa place (elle ne fait que lancer le moteur et afficher ce qu'il dit).
- Gardez le code lisible et commentez le *pourquoi* quand il n'est pas évident (en particulier les choix de traitement audio).
- Tout texte affiché passe par `t("...")` / `tf("...")` en Rust et `_t.T("...")` en C# (voir Traductions).
- Le traitement audio doit rester identique à la version Linux : une modification de `pipeline.rs`, `separate.rs`, `dsp.rs`, `stft.rs` ou `ffmpeg.rs` se fait dans les deux dépôts.

## Documentation

La documentation du projet (`README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md`, `PROJECT_CONTEXT.md` et `ARCHITECTURE.md`) est bilingue : la version anglaise est le fichier par défaut (`X.md`) et la version française est à côté (`X.fr.md`). Si vous modifiez l'une, mettez l'autre à jour, ou signalez-le dans votre Pull Request.

Le manuel d'utilisation (`docs/boost-voices-manual*.html`) existe en quatre langues : français (`boost-voices-manual.html`), anglais (`.en.html`), allemand (`.de.html`) et espagnol (`.es.html`).

## Traductions

L'interface existe en anglais, français, allemand et espagnol. Le texte anglais du code source sert de clé ; les traductions sont dans `engine/src/locales/` (`fr.rs`, `de.rs`, `es.rs`) et servent au moteur comme à la fenêtre (qui les lit avec `boost-voices-engine strings`). Le test `every_text_is_translated` (`cargo test`) parcourt les sources du moteur et les fichiers `.cs` de la fenêtre et vérifie que chaque texte est traduit dans chaque langue, avec les mêmes `{paramètres}`, et qu'aucune traduction n'est inutilisée.

L'interface française tutoie, l'allemande vouvoie (« Sie »), l'espagnole aussi (« usted »). L'installeur a ses propres textes, dans `installer/installer.nsi`.

## Questions

Pour toute question, ouvrez une Issue GitHub.

## Licence

En contribuant à ce projet, vous acceptez que vos contributions soient distribuées sous la licence GNU GPL v3.0 (GPL-3.0-only).

Le code de conduite est le Contributor Covenant 3.0, adapté à ce projet, et est distribué sous sa propre licence, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.fr).
