<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Boost voices 5.1 — Architecture

🇬🇧 [English version](ARCHITECTURE.md)

Ce document est le contrat technique du projet : ce que fait chaque
programme, ce qu'ils se disent, et ce qui doit changer ensemble. Les raisons
de ces choix sont dans [PROJECT_CONTEXT.fr.md](PROJECT_CONTEXT.fr.md).

## Le dépôt

```
linux/                le programme Linux : un exécutable Rust avec une fenêtre GTK 4
  src/                  main.rs, ui.rs, tracks_ui.rs, thumbs.rs + les modules audio communs
  src/locales/          fr.rs, de.rs, es.rs (l'anglais sert de clé)
  docs/                 le manuel de la version Linux (fr, en, de, es)
  packaging/ debian/ metainfo/ screenshots/
  build-deb.sh, build-appimage.sh
windows/              le programme Windows : moteur Rust + fenêtre C# WinUI 3
  engine/src/           main.rs, events.rs + les modules audio communs
  engine/src/locales/   fr.rs, de.rs, es.rs, utilisés aussi par la fenêtre
  app/                  BoostVoices (fenêtre), BoostVoices.Core (+ .Tests)
  installer/            installer.nsi (NSIS)
  docs/                 le manuel de la version Windows (fr, en, de, es)
  tools/                fetch-runtime.sh, check-install.ps1, check-advanced-settings.ps1, check-analysis.ps1, check-layout.ps1, check-lock.ps1, check-logs.ps1
  build-installer.sh
assets/icons/         l'icône (SVG + PNG 16…512), commune
tools/                set-version.sh, release-notes.sh, is-release-merge.sh,
                      needs-full-build.sh, publish-release.sh,
                      check-shared-code.sh, model/ (conversion du modèle)
.github/workflows/    build.yml : les deux systèmes, puis une seule version (PR de version)
VERSION               la version des deux systèmes
```

## Le traitement audio commun

Le traitement audio est le même code Rust sur les deux systèmes :

| Fichier | Rôle |
|---|---|
| `pipeline.rs` | Tout le traitement (`Job`) : extraction, appel de la séparation, graphe du Centre (`centre_graph`, `eq_filter`), sonie (mise en cache dans `sonie.txt`), ducking, pseudo-5.1 pour la stéréo et le mono (`upmix_graph`), niveaux finaux, nombre de canaux de la sortie (`Mixer`), export, extrait, contrôle du format de fichier avant la séparation (`check_format`) |
| `separate.rs` | ONNX Runtime : CUDA (Linux) ou DirectML (Windows), ouverture du modèle sur la carte graphique ou le processeur (`Device` avec la raison), mesure par bloc, boucle de séparation (modèle sur son propre fil, bloc suivant préparé pendant ce temps) |
| `stft.rs` | STFT / iSTFT (n_fft 2048, hop 512, Hann, normalisée, centrée), identiques à `torch.stft` / `torch.istft` |
| `work.rs` | Ce que le dossier de travail garde de chaque fichier : les réglages du début du traitement (`run.json`, sur lesquels la fenêtre verrouille les siens), son avancement, le nettoyage proposé à la fermeture ou à tout moment, sauf pour un fichier en cours de traitement (`in-use.lock`) |
| `report.rs` | Ce que dit le journal au début de chaque tâche : le fichier, la piste, tous les réglages utilisés et la valeur d'origine de ceux qui ont changé. Un nouveau réglage ne compile pas tant qu'il n'y est pas traité |
| `analysis.rs` | Réglages proposés pour un fichier : ce qui est mesuré sur des échantillons séparés (`Measures`, gardé dans `analyse.json`), le choix des réglages (`suggest`) et son explication (`explain`). `pipeline::analyse` lit et sépare les échantillons |
| `balance.rs` | Équilibre des voix : trouve les répliques dans la voix séparée (`lines`), leur niveau (BS.1770), le niveau habituel du fichier (`usual_level`) et le gain qui les rapproche (`curve`) |
| `dsp.rs` | Auto Duck et le limiteur de crête à anticipation |
| `ffmpeg.rs` | Recherche d'ffmpeg / ffprobe / ffplay (fournis d'abord, puis `PATH`), analyse du fichier, recherche de l'endroit où couper un extrait sans réencoder (`cut_before`), lancement d'ffmpeg avec progression |
| `format.rs` | Les formats du fichier produit (`FileFormat`) : ce que la fenêtre propose, ce que chacun peut contenir (pistes, sous-titres, codecs) et ce qu'il faut dire à l'utilisateur qu'il ne garde pas ; codec et canaux de la nouvelle piste (`encoding`, `out_channels`) |
| `tracks.rs` | Les noms et les langues des pistes du fichier produit : ce que la fenêtre montre (`rows`, `languages`), ce que l'utilisateur a changé (`Edit`, dans `Job::tracks`), les options ffmpeg de chaque format (`metadata`) et ce que le format en garde (`format_note`) |

Ces fichiers sont **identiques** dans `linux/src/` et
`windows/engine/src/` ; `tools/check-shared-code.sh` (lancé par le CI) échoue
dès qu'ils diffèrent. `settings.rs` et `i18n.rs` sont presque identiques
(Windows ajoute `settings_file()` et `table()` ; Linux enregistre lui-même
les réglages).

## Linux (`linux/`)

Un seul exécutable, `boost-voices` : la fenêtre GTK 4 (par défaut) ou la
ligne de commande (`--cli`), qui appellent le même traitement.

| Fichier | Rôle |
|---|---|
| `main.rs` | Point d'entrée : langue, `--cli`, `--version`, fichier passé en argument ; `resource_dirs()` (à côté du programme, `$APPDIR/share/boost-voices`, `/usr/lib/boost-voices`, `/usr/share/boost-voices`) et `ort_library()` |
| `ui.rs` | La fenêtre : onglets *Traitement*, *Aide*, *À propos*, menu ☰ → *Préférences* (langue), réglages avancés, lecteur d'extrait, journal, dialogue de repli sur le processeur. Les réglages sont en trois colonnes ; `fit_width` place la troisième sous les autres quand la fenêtre est trop étroite pour la langue et la police |
| `logs.rs` | Les journaux que l'utilisateur a choisi d'enregistrer, un fichier texte chacun dans `~/.local/state/boost-voices/logs` (hors du dossier de travail) |
| `tracks_ui.rs` | La fenêtre *Noms des pistes* |
| `thumbs.rs` | Vignettes manquantes du sélecteur de fichier, faites avec ffmpeg (et le contournement de GTK 4.22) |

La fenêtre ne traite jamais le son : elle construit un `Job` et lance le
traitement sur un fil, en lisant un `Progress` partagé (fraction, message,
lignes du journal, question pour un dialogue). Le `.deb` installe dans
`/usr/lib/boost-voices/` (programme, ONNX Runtime avec CUDA, modèle) et
`/usr/share/boost-voices/` (manuel) ; l'AppImage contient la même chose,
plus ffmpeg.

## Windows (`windows/`)

### Vue d'ensemble

```
 Explorateur de fichiers / menu Démarrer
      │  BoostVoices.exe ["C:\Vidéos\Vidéo.mkv"]
      ▼
 BoostVoices.exe                       la fenêtre (C#, WinUI 3)
      │  lance, autant de fois que nécessaire :
      │    engine\boost-voices-engine.exe info | strings | probe FICHIER
      │    engine\boost-voices-engine.exe preview | export-excerpt | export FICHIER --track N --settings FICHIER
      │    engine\boost-voices-engine.exe clean FICHIER
      │  lit sa sortie standard (un objet JSON par ligne),
      │  répond à ses questions sur son entrée standard (« yes » / « no » / « cancel »)
      ▼
 boost-voices-engine.exe               le moteur (Rust)
      │  lance ffmpeg / ffprobe (à côté de lui, dans engine\)
      │  calcule le modèle bandit.onnx avec onnxruntime.dll + DirectML.dll
      ▼
 Vidéo [voix+].mkv (ou .mp4, .mp3…)     à côté du fichier
```

Deux programmes distincts, volontairement, comme pour Planche-Contact pour
Windows :

* **La fenêtre ne traite jamais le son.** La séparation (plusieurs dizaines
  de minutes) et l'export tournent dans le processus du moteur : la fenêtre
  reste réactive, et arrêter une tâche, c'est arrêter ce processus.
* **Le moteur est le code de la version Linux.** Ses modules audio sont les
  mêmes fichiers que dans `linux/src/` (voir plus haut) : les deux versions
  produisent le même son avec les mêmes réglages.
* **Les traductions sont à un seul endroit** : les tables du moteur, que la
  fenêtre lit avec la commande `strings`.

### Le moteur (`windows/engine/`)

| Fichier | Rôle | Équivalent Linux (`linux/`) |
|---|---|---|
| `main.rs` | Commandes, options, `resource_dirs()` (dossier du moteur, puis `lib\`), `ort_library()`, réponses JSON | `src/main.rs` (fenêtre et CLI remplacées par des commandes) |
| `events.rs` | Événements JSON sur stdout, réponses sur stdin | — (dialogues GTK sous Linux) |
| `pipeline.rs` | Tout le traitement (`Job`) : extraction, séparation, graphe du Centre, sonie, ducking, niveaux finaux, export, extrait | `src/pipeline.rs` (identique) |
| `separate.rs` | ONNX Runtime : DirectML (Windows) ou CUDA (Linux), mesure par bloc, boucle de séparation | `src/separate.rs` (identique) |
| `analysis.rs` | Réglages proposés pour un fichier : ce qui est mesuré sur des échantillons séparés (`Measures`, gardé dans `analyse.json`), le choix des réglages (`suggest`) et son explication (`explain`). `pipeline::analyse` lit et sépare les échantillons | identique |
| `balance.rs` | Équilibre des voix : trouve les répliques dans la voix séparée (`lines`), leur niveau (BS.1770), le niveau habituel du fichier (`usual_level`) et le gain qui les rapproche (`curve`) | identique |
| `stft.rs`, `dsp.rs` | STFT / iSTFT, Auto Duck, limiteur à anticipation | identiques |
| `work.rs` | Ce que le dossier de travail garde de chaque fichier : les réglages du début du traitement (`run.json`, sur lesquels la fenêtre verrouille les siens), son avancement, le nettoyage proposé à la fermeture ou à tout moment, sauf pour un fichier en cours de traitement (`in-use.lock`) | identique |
| `report.rs` | Ce que dit le journal au début de chaque tâche : le fichier, la piste, tous les réglages utilisés et la valeur d'origine de ceux qui ont changé. Un nouveau réglage ne compile pas tant qu'il n'y est pas traité | identique |
| `ffmpeg.rs` | Trouver et lancer ffmpeg / ffprobe, couper les extraits (`cut_before`) | identique |
| `format.rs` | Les formats du fichier produit et ce que chacun garde | identique |
| `tracks.rs` | Les noms et les langues des pistes du fichier produit | identique |
| `settings.rs` | `Settings` (toutes les valeurs réglables), `%APPDATA%\boost-voices\config\settings.json` | identique, plus `settings_file()` |
| `i18n.rs`, `locales/` | Traductions : le texte anglais est la clé ; `fr.rs`, `de.rs`, `es.rs` | identique, plus `table()` et la langue du système donnée par la fenêtre ; les tests parcourent aussi `app\*.cs` |
| `i18n_scan.rs` | Tests seulement : trouve les textes des sources, traduits ou non | identique |

Le moteur est compilé de façon croisée sous Linux pour
`x86_64-pc-windows-gnu`, en liaison statique (`.cargo/config.toml`) : il
n'a besoin d'aucune DLL MinGW (vérifié par la CI et par
`build-installer.sh`).

#### Commandes

| Commande | Écrit |
|---|---|
| `--version` | `boost-voices-engine X.Y.Z` |
| `info` | `{"event":"info", "version", "settings_file", "logs_folder", "settings", "defaults", "channels", "codecs", "channel_choices", "video_formats", "sound_formats", "channels_note", "default_track_titles", "model", "model_found", "onnxruntime_found", "language"}` |
| `strings [--language L]` | `{"event":"strings", "language", "strings": {anglais: traduction}}` |
| `probe FICHIER` | `{"event":"probe", "tracks":[{"index","description","usable","channels","locked_settings","track_edits"}], "first_usable", "duration", "duration_text", "has_video", "prepared", "default_output", "format_notes"}` |
| `tracks FICHIER --track N [--out FICHIER] [--track-edits FICHIER]` | `{"event":"tracks","editable","note","languages":[{"code","label"}],"tracks":[{"kind","index","label","name","language","original_name","original_language","kept"}]}` |
| `analyse FICHIER --track N` | des événements, puis `{"event":"analysis","text","settings"}` : l'explication, déjà traduite, et les réglages proposés (null quand il n'y a rien à changer). Aucun réglage n'est modifié |
| `preview FICHIER --track N --start S` | des événements, puis `{"event":"preview","original","processed"}` (deux fichiers WAV) ; la durée est le réglage `excerpt_seconds` |
| `export-excerpt FICHIER --track N --start S [--out FICHIER]` | des événements, puis `{"event":"done","output"}` : `<nom>-test-voix-<durée>` dans le dossier de `--out` |
| `export FICHIER --track N [--out FICHIER]` | des événements, puis `{"event":"done","output"}` |
| `clean FICHIER` | `{"event":"done"}` |
| `work-files` | `{"event":"work_files","total","films":[{"dir","description","finished","in_use"}]}` : les fichiers qui ont encore des fichiers de travail |
| `clean-work-files --dir DOSSIER…` | `{"event":"done"}` ; seuls les dossiers donnés par `work-files` sont supprimés, sauf ceux d'un fichier en cours de traitement |

Dès que `export` a commencé sur un fichier, le moteur utilise les
réglages du début (`run.json`, donnés par `probe` dans `locked_settings`),
quoi que dise `--settings`, jusqu'au nettoyage de ses fichiers de travail.

Les noms et les langues de pistes changés par l'utilisateur ne sont pas
verrouillés. La fenêtre les donne à `preview`, `export` et `export-excerpt` avec
`--track-edits FICHIER` (une liste JSON de `{"kind","index","name","language"}`) ;
sans cette option, ce sont ceux du dernier traitement du fichier (`run.json`, donnés
par `probe` dans `track_edits`).

Chaque commande de tâche accepte aussi `--settings FICHIER` (la fenêtre y
enregistre d'abord ses réglages) et `--language L`. Pendant une tâche :

```
{"event":"log","text":"2026-12-25 21:04:12  ▶ Séparation des voix…"}
{"event":"progress","fraction":0.42,"message":"Séparation des voix : 42 %"}
{"event":"question","text":"Pas de carte graphique utilisable… Continuer sur le processeur ?"}
{"event":"error","message":"…"}          (puis code de sortie 1)
```

Une `question` attend une ligne sur stdin : `yes` ou `no`. `cancel` arrête
la tâche au bloc suivant. Si stdin est fermé, la réponse est `no`.

### La fenêtre (`windows/app/`)

| Projet | Rôle |
|---|---|
| `BoostVoices.Core` | Sans WinUI : `LogStore` (les journaux que l'utilisateur a choisi d'enregistrer, dans le `logs_folder` donné par `info` ; mêmes fichiers que `linux/src/logs.rs`), `EngineRunner` (lance le moteur, lit ses événements, répond), `EngineEvent` (événements typés), `Translator` (charge la table `strings`, `T("anglais", ("nom", valeur))`), `Settings` (les réglages JSON du moteur, modifiés par nom de champ) |
| `BoostVoices.Core.Tests` | Tests console du cœur, exécutés aussi avec le vrai moteur (`BOOST_VOICES_ENGINE`) |
| `BoostVoices` | La fenêtre WinUI 3, construite en code (pas de pages XAML) : `MainWindow.cs` (onglets, réglages, boutons, journal, lecture des extraits par `engine\ffplay.exe` ; `Arrange` et `LimitFormHeight` adaptent les trois colonnes de réglages à la taille de la fenêtre), `MainWindow.Dialogs.cs` (messages, choix de fichiers, noms des pistes, réglages avancés, Préférences, Aide, À propos), `LogsWindow.cs` (les journaux enregistrés), `App.xaml.cs` (démarrage, journal d'erreurs `%TEMP%\boost-voices-app.log`) |

La fenêtre est *non empaquetée* et *autonome* : `dotnet publish` produit un
dossier avec les runtimes .NET et Windows App SDK, et
`PublishWinUIResources.targets` copie l'index de ressources
`BoostVoices.pri`, sans lequel la fenêtre ne démarre pas.

### Le dossier installé

```
%LOCALAPPDATA%\Programs\BoostVoices51\
  BoostVoices.exe, BoostVoices.pri, fichiers .NET et Windows App SDK
  engine\  boost-voices-engine.exe, bandit.onnx,
           onnxruntime.dll, onnxruntime_providers_shared.dll, DirectML.dll,
           ffmpeg.exe, ffprobe.exe, ffplay.exe, av*.dll, sw*.dll, licenses\
  docs\    boost-voices-manual.html (fr), .en, .de, .es
  Uninstall.exe
```

`tools/fetch-runtime.sh` récupère le contenu de `engine\` (paquet
ONNX Runtime DirectML de PyPI, ffmpeg « lgpl-shared » de BtbN, le modèle de
la release du modèle) en vérifiant chaque SHA-256. `installer/installer.nsi`
installe le dossier pour l'utilisateur, enregistre *Ouvrir avec* pour les
fichiers vidéo, le raccourci du menu Démarrer et l'entrée de
*Paramètres › Applications*.

## Ce qui doit changer ensemble

| Quand vous modifiez… | …modifiez aussi |
|---|---|
| `pipeline.rs`, `separate.rs`, `analysis.rs`, `balance.rs`, `dsp.rs`, `stft.rs`, `ffmpeg.rs`, `format.rs`, `tracks.rs`, `work.rs`, `report.rs` | le même fichier de l'autre système, dans la même pull request (`tools/check-shared-code.sh`) |
| `settings.rs`, `i18n.rs` | le fichier de l'autre système, en gardant ses ajouts propres |
| un réglage (`Settings`) | la fenêtre Linux (`ui.rs`), la fenêtre Windows (`MainWindow.cs`, réglages avancés), les manuels des deux systèmes |
| un format de fichier (`format.rs`) | `FileFormats.cs`, le tableau des formats des manuels et du README, les formats essayés par le workflow |
| un événement ou une commande du moteur Windows | `EngineEvent.cs`, `EngineRunner.cs`, les tests, ce document |
| un texte affiché | les trois tables de traduction du système concerné (sinon le test `every_text_is_translated` échoue) |
| les fichiers du runtime Windows | `windows/build-installer.sh` (fichiers vérifiés), `windows/tools/check-install.ps1` |
| le modèle (`tools/model/`) | `MODEL_RELEASE` dans le workflow, `linux/packaging/common.sh`, `windows/tools/fetch-runtime.sh` (un nouveau nom de release) |
| `VERSION` | uniquement avec `tools/set-version.sh`, avec les deux CHANGELOG (la publication lit leur section) |
