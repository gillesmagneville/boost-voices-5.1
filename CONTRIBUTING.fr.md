# Contribuer à Boost voices 5.1

🇬🇧 [English version](CONTRIBUTING.md)

Merci de votre intérêt pour **Boost voices 5.1**.

Toutes les contributions sont les bienvenues : signalements de bugs, demandes de fonctionnalités, retours d'écoute sur de vraies vidéos, améliorations de la documentation, traductions et code.

Ce dépôt contient les deux versions : Linux dans [`linux/`](linux/README.fr.md), Windows dans [`windows/`](windows/README.fr.md). Le traitement audio est commun aux deux (voir [ARCHITECTURE.fr.md](ARCHITECTURE.fr.md#ce-qui-doit-changer-ensemble)).

En participant à ce projet, vous acceptez d'en respecter le [code de conduite](CODE_OF_CONDUCT.fr.md).

Pour signaler un **problème de sécurité**, n'ouvrez pas d'Issue publique : suivez la [politique de sécurité](SECURITY.fr.md).

## Signaler un bug

Si vous découvrez un bug, ouvrez une Issue sur GitHub en donnant le plus d'informations possible :

- système et version (distribution Linux ou version de Windows), carte graphique et version de son pilote ;
- version de Boost voices (onglet *À propos*, ou `boost-voices --version` sous Linux) et façon dont vous l'avez installé (`.deb`, AppImage, installeur Windows, compilé depuis les sources) ;
- étapes pour reproduire le problème ;
- comportement attendu et comportement observé ;
- **le journal** : le bouton *Copier le journal* met tout le journal dans le presse-papiers (et *Journaux enregistrés…* permet de copier un ancien journal). Il indique sur quel appareil la séparation a tourné, et pourquoi ;
- sous Windows, si la fenêtre s'est fermée toute seule : le fichier `%TEMP%\boost-voices-app.log`.

Un problème de son se comprend mieux avec l'horodatage d'un passage et, si vous pouvez le partager, un court extrait.

## Proposer une amélioration

Les suggestions sont les bienvenues. Avant d'ouvrir une nouvelle Issue, vérifiez que la fonctionnalité n'a pas déjà été demandée, et expliquez le problème à résoudre, en quoi la solution proposée aiderait, et les alternatives possibles.

## Compiler

- **Linux** : voir [linux/README.fr.md](linux/README.fr.md#compiler-depuis-les-sources) (`cargo build` dans `linux/`, puis `build-deb.sh` et `build-appimage.sh`).
- **Windows** : voir [windows/README.fr.md](windows/README.fr.md#compiler-depuis-les-sources) (le moteur se compile sous Linux, la fenêtre sous Windows, l'installeur sous Linux).

Le workflow GitHub Actions (`.github/workflows/build.yml`) compile et teste les deux à chaque pull request ; ses artefacts sont le `.deb`, l'AppImage et l'installeur Windows.

## Contribuer du code

1. Faites un fork du dépôt.
2. Créez une branche.
3. Limitez vos modifications à une seule fonctionnalité ou correction.
4. Lancez les tests du système modifié (`cargo test` dans `linux/` ou `windows/`, et les tests du cœur de la fenêtre Windows), et essayez le programme sur un fichier avant de proposer.
5. Ouvrez une Pull Request avec une description claire de vos modifications.

## Méthode de travail

Le mainteneur travaille comme pour Planche-Contact :

- **Rien n'est poussé directement sur `main`.** Chaque modification a sa branche, nommée selon sa nature : `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, et `release/X.Y.Z` pour une version.
- **Une pull request par modification**, avec un titre [Conventional Commits](https://www.conventionalcommits.org/fr/) : `fix(ui): …`, `feat(pipeline): …`, `docs: …`, `chore: …`, `ci: …`, `release: X.Y.Z` ; la portée peut nommer le système, par exemple `fix(linux): …`, `fix(windows): …`. Le mainteneur la relit et la fusionne (squash : le titre devient le commit de `main`, avec le numéro de la pull request).
- Le workflow compile et teste chaque pull request, pour les deux systèmes, sauf si elle ne fait que modifier des fichiers `.md`. L'installeur et le zip Windows d'une pull request sont à peine compressés, pour gagner du temps : ils sont plus gros que ceux qui sont publiés. Une modification qui change ce que voit l'utilisateur ajoute ses lignes à la section `[Non publié]` de `CHANGELOG.fr.md` et `[Unreleased]` de `CHANGELOG.md`, en précisant le système concerné s'il n'y en a qu'un.
- Les versions suivent SemVer et sont **communes à Linux et Windows** : correctif (`1.3.0` → `1.3.1`) pour les corrections, mineure (`1.4.0`) dès qu'il y a une nouvelle fonction, majeure pour un changement incompatible. Une correction qui ne concerne qu'un système donne quand même une version des deux.
- Une modification du traitement audio se fait une seule fois, dans la même pull request, dans `linux/src/` et `windows/engine/src/` (le CI vérifie que les modules communs sont identiques : `tools/check-shared-code.sh`).
- Un assistant IA (Claude) travaille de la même façon : il ouvre la pull request, ne la fusionne jamais, et ne publie donc jamais de version.

## Publier une version

1. Sur une branche `release/X.Y.Z`, mettez la version partout où elle est écrite : `tools/set-version.sh X.Y.Z`. Le script transforme aussi la section `[Non publié]` (`[Unreleased]`) en section de la version, datée du jour, et en ouvre une nouvelle, vide, au-dessus.
2. Vérifiez les notes qui seront publiées, `tools/release-notes.sh X.Y.Z` (il échoue si une section manque ou est vide), et `tools/set-version.sh --check`.
3. Ouvrez la pull request, avec exactement le titre `release: X.Y.Z`. La fusionner publie la version : le mainteneur la fusionne quand la version est prête.
4. Sur `main`, le workflow compile et teste tout de nouveau. Si tout réussit, sous Linux et Windows, il **publie** la version `vX.Y.Z` avec le `.deb`, l'AppImage, l'installeur Windows, le zip portable, leurs `.sha256` et les notes (anglais, puis français). Cela crée le tag `vX.Y.Z` sur le commit construit, sans relancer de compilation. Ne poussez pas le tag vous-même.

Une fusion ordinaire ne publie rien, et ne reconstruit pas tout : sa pull request vient d'être compilée et testée. Un conflit entre deux pull requests réussies séparément se voit donc dans la pull request suivante, au plus tard dans celle de la version, avant toute publication. Pour construire `main` à tout moment : *Actions → Build → Run workflow*.

Si une tâche échoue, rien n'est publié : après un échec passager (réseau…), utilisez *Re-run failed jobs* sur cette exécution ; sinon, corrigez le problème et préparez la version suivante.

**Si une version publiée est défectueuse**, supprimez-la sur la page Releases et signalez le problème. Rien ne la publie de nouveau, sauf si son exécution du workflow est relancée à la main. La correction sort sous un nouveau numéro, jamais le même : des utilisateurs ont peut-être déjà les fichiers défectueux, et le tag reste sur l'ancien commit.

Une version publiée n'est jamais modifiée par le workflow. Le workflow échoue si `VERSION`, `linux/Cargo.toml`, `linux/Cargo.lock`, `windows/engine/Cargo.toml`, `windows/Cargo.lock`, les README et les métadonnées AppStream ne concordent pas, si un CHANGELOG n'a pas la section de `VERSION`, ou si le titre de la pull request de version ne nomme pas `VERSION`.

La version ne se règle qu'avec `tools/set-version.sh`. Pour un paquet Linux local, utilisez `linux/build-deb.sh --no-version-change` (ses questions de version ne changent que `VERSION`, ce que le workflow refuse ensuite).

## Règles de code

- Rust, édition 2024, formaté avec `cargo fmt` ; aucun nouvel avertissement de `cargo build`.
- C# (fenêtre Windows) : construite en code, sans pages XAML ; la logique du moteur n'y a pas sa place (elle ne fait que lancer le moteur et afficher ce qu'il dit).
- Gardez le code lisible et commentez le *pourquoi* quand il n'est pas évident (en particulier les choix de traitement audio).
- Tout texte affiché passe par `t("...")` / `tf("...", &[...])` en Rust et `_t.T("...")` en C# (voir Traductions).
- Le traitement audio est dans `pipeline.rs`, `separate.rs`, `analysis.rs`, `balance.rs`, `dsp.rs`, `stft.rs`, `ffmpeg.rs`, `format.rs`, `work.rs` et `report.rs`, jamais dans la fenêtre (`linux/src/ui.rs`, `windows/app/`) ; ces fichiers doivent rester identiques dans `linux/src/` et `windows/engine/src/`.

## Documentation

La documentation du projet est bilingue : la version anglaise est le fichier par défaut (`X.md`) et la version française est à côté (`X.fr.md`). Ce qui concerne les deux systèmes est à la racine (`README`, `CHANGELOG`, `CONTRIBUTING`, `CODE_OF_CONDUCT`, `SECURITY`, `PROJECT_CONTEXT`, `ARCHITECTURE`) ; ce qui ne concerne qu'un système est dans son dossier (`linux/README.md`, `windows/README.md`, et l'historique de chaque version avant la 1.3.0 dans `linux/CHANGELOG.md` et `windows/CHANGELOG.md`). Si vous modifiez une langue, mettez l'autre à jour, ou signalez-le dans votre Pull Request.

Le manuel d'utilisation existe pour chaque système (`linux/docs/`, `windows/docs/`) en quatre langues : français (`boost-voices-manual.html`), anglais (`.en.html`), allemand (`.de.html`) et espagnol (`.es.html`).

## Traductions

L'interface existe en anglais, français, allemand et espagnol. Le texte anglais du code source sert de clé ; les traductions sont dans `linux/src/locales/` et `windows/engine/src/locales/` (`fr.rs`, `de.rs`, `es.rs` ; sous Windows, elles servent au moteur comme à la fenêtre, qui les lit avec `boost-voices-engine strings`). Le test `every_text_is_translated` (`cargo test`) vérifie que chaque texte des sources (et, sous Windows, des fichiers `.cs` de la fenêtre) est traduit dans chaque langue, avec les mêmes `{paramètres}`, et qu'aucune traduction n'est inutilisée. Le test `no_text_escapes_the_translation` trouve les textes écrits sans `t(…)` ni `T(…)` : traduisez-les ou, pour un nom ou une unité identique dans toutes les langues, ajoutez-les à sa liste `NOT_TRANSLATED`. Il refuse aussi un appel comme `t(label)`, dont il ne peut pas lire le texte. Sous Windows, la CI vérifie ensuite que le moteur et la vraie fenêtre n'affichent aucun texte anglais dans les autres langues.

L'interface vouvoie dans toutes les langues : « vous » en français, « Sie » en allemand, « usted » en espagnol (le test `formal_address` refuse les formes familières qu'il connaît). L'installeur Windows a ses propres textes, dans `windows/installer/installer.nsi`. Les nouvelles langues sont bienvenues : ajoutez un fichier dans les deux dossiers `locales/`, puis la langue dans les deux `i18n.rs`.

## Questions

Pour toute question, ouvrez une Issue GitHub.

## Licence

En contribuant à ce projet, vous acceptez que vos contributions soient distribuées sous la licence GNU GPL v3.0 (GPL-3.0-only).

Le code de conduite est le Contributor Covenant 3.0, adapté à ce projet, et est distribué sous sa propre licence, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.fr).
