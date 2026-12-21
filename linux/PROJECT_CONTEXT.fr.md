# Boost voices 5.1 — Contexte du projet

🇬🇧 [English version](PROJECT_CONTEXT.md)

Ce document est la référence technique pour quiconque (humain ou IA) reprend
ce projet : ce que fait le programme, comment il est construit, comment il
est empaqueté, et les décisions déjà prises, avec leurs raisons. La version
Windows est un projet à part,
[boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows)
(voir §4.3).

---

## 1. Objet du logiciel

**Boost voices 5.1** rend les dialogues plus faciles à comprendre dans les
bandes son 5.1 des films. Il prend un film (MKV, MP4…) et écrit à côté un
nouveau fichier MKV, `Film [voix+].mkv`, avec une piste 5.1 supplémentaire
(en premier, par défaut) et la vidéo, les pistes audio, les sous-titres et
les chapitres d'origine intacts.

Le traitement reprend, dans un seul programme, une chaîne d'abord montée à
la main dans Audacity (macros `Voix-1-export-centre`,
`Voix-2-import-et-traitement`, `Voix-3-niveaux` et script `voix-tout.sh`) :

1. le canal **Centre** est extrait et rééchantillonné à 44,1 kHz ;
2. le modèle **Bandit Plus** (séparation de sources pour le cinéma : voix /
   musique / effets) isole la voix ; musique + effets forment « l'ambiance » ;
3. la **voix** passe par l'égaliseur de clarté (intensité réglable), une
   première normalisation de sonie, un compresseur, une seconde
   normalisation et un limiteur ; l'ambiance est remélangée à −12 dB
   (réglable) ;
4. les **passages parlés** sont détectés sur la voix traitée et les autres
   pistes (FL, FR, BL, BR) sont baissées pendant qu'on parle — le
   **ducking**, même algorithme et mêmes valeurs par défaut que l'*Auto
   Duck* d'Audacity ;
5. **chaque piste** passe par un limiteur de crête (−1 dBFS) puis reçoit son
   **niveau final** (par défaut : −3 dB sur FL/FR/BL/BR, 0 dB sur le Centre
   et le LFE). Les niveaux finaux s'appliquent *après* tous les autres
   effets — exigence explicite de l'utilisateur ;
6. les six pistes sont encodées (AC3 640 kb/s par défaut, E-AC3, FLAC) et
   multiplexées avec les flux d'origine.

Deux façons de l'utiliser : la **fenêtre GTK 4** (par défaut) et la **ligne
de commande** (`boost-voices --cli FILM`). Les deux appellent le même
traitement.

Un extrait de 30 secondes peut être calculé avec les réglages du moment et
écouté (*Original* / *Traité*) avant l'export. La séparation (l'étape lente)
n'est faite qu'une fois par film et mise en cache ; tout ce qui suit est
rapide.

---

## 2. Architecture

### 2.1 Principe général

Un seul exécutable Rust. Le gros du travail audio est partagé entre :

- **ffmpeg** (programme externe) : démultiplexage, rééchantillonnage,
  égaliseur (`firequalizer`), sonie (`ebur128`), compresseur
  (`acompressor`), limiteur (`alimiter`), encodage et multiplexage ;
- **ONNX Runtime** (bibliothèque chargée à l'exécution, crate `ort` avec
  `load-dynamic`) : le modèle de séparation ;
- **le code Rust** : STFT / STFT inverse (identiques à `torch.stft` /
  `torch.istft`), découpage en blocs avec recouvrement, ducking, limiteur
  par piste, gains finaux et mixage en flux des six pistes.

### 2.2 Fichiers sources (`src/`)

| Fichier | Rôle |
|---|---|
| `main.rs` | Point d'entrée : langue, `--cli`, `--version`, film passé en argument ; `resource_dirs()` (où chercher les fichiers livrés : à côté du programme, `$APPDIR/share/boost-voices`, `/usr/lib/boost-voices`, `/usr/share/boost-voices`) et `ort_library()` |
| `ui.rs` | La fenêtre GTK 4 : onglets *Traitement*, *Aide*, *À propos*, menu ☰ → *Préférences* (langue), réglages avancés, lecteur d'extrait, journal, dialogue de repli sur le processeur |
| `pipeline.rs` | Tout le traitement : `Job`, extraction, appel de la séparation, graphe du Centre (`centre_graph`, `eq_filter`), mesure de sonie (en cache dans `sonie.txt`), ducking, mixage final, export, extrait |
| `separate.rs` | ONNX Runtime : préchargement des bibliothèques CUDA, ouverture du modèle sur carte graphique ou processeur (`Device` avec la raison), chronométrage d'un bloc, boucle de séparation (modèle sur son propre fil, bloc suivant préparé pendant ce temps) |
| `stft.rs` | STFT / iSTFT (n_fft 2048, pas 512, Hann, normalisée, centrée) |
| `dsp.rs` | Auto Duck et limiteur de crête à anticipation |
| `ffmpeg.rs` | Recherche de ffmpeg/ffprobe/ffplay (livrés d'abord, puis `PATH`), analyse du film, lancement de ffmpeg avec progression |
| `settings.rs` | `Settings` (toutes les valeurs réglables), enregistrés en JSON dans `~/.config/boost-voices/settings.json` |
| `i18n.rs`, `locales/` | Traductions (voir §5.2) |

### 2.3 Le modèle

`tools/convert_model.sh` télécharge les poids **Bandit Plus (DnR)** de
[Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training)
(version v.1.0.3, code au commit 629c103b) et `tools/export_onnx.py` les
exporte en ONNX :

- les opérations sur nombres complexes sont réécrites avec des tenseurs
  réels ; STFT et iSTFT sont sorties du modèle (faites en Rust) ;
- entrée `spec` (1, 1, 1025, 517, 2), sortie `stems` (1, 3, 1, 1025, 517, 2)
  — **tailles fixes**, puis simplification par `onnxsim` (11 715 → 3 350
  nœuds) ;
- `tools/verify_onnx.py` compare à PyTorch (écart d'environ −60 dB ;
  −104 dB entre les exports dynamique et statique).

Le modèle est publié une fois dans la version `model-bandit-plus-v3` par la
CI, et téléchargé par les scripts de construction (empreinte vérifiée).

---

## 3. Arborescence

```
src/                  le programme (voir §2.2)
src/locales/          fr.rs, de.rs, es.rs (l'anglais sert de clé)
docs/                 boost-voices-manual.html (fr), .en/.de/.es.html
assets/icons/hicolor/ l'icône (SVG + PNG 16…512), commune avec Windows
packaging/            common.sh (modèle, ONNX Runtime, cargo build), boost-voices.desktop
debian/               postinst, postrm, copyright
metainfo/             métadonnées AppStream
screenshots/          captures d'écran du README
tools/                conversion et vérification du modèle, set-version.sh, release-notes.sh, draft-release.sh
build-deb.sh          paquet Debian (fpm)
build-appimage.sh     AppImage (quick-sharun, ffmpeg inclus), --test
.github/workflows/    build.yml : modèle, tests, .deb, AppImage, release brouillon de chaque nouvelle VERSION
VERSION               la version (lue à la compilation, voir build.rs)
```

---

## 4. Dépendances

### 4.1 Construction

Rust (édition 2024), `libgtk-4-dev` (GTK ≥ 4.12), `fpm` pour le `.deb`,
`patchelf`/`binutils`/`curl` pour l'AppImage. Crates : `gtk4`, `ort`
(2.0.0-rc.15, `load-dynamic`), `realfft`, `serde`, `chrono`,
`directories`, `anyhow`.

### 4.2 Exécution (Linux)

- **ffmpeg / ffprobe / ffplay** : dépendance du `.deb` ; inclus dans
  l'AppImage (version statique n8.1 de BtbN).
- **ONNX Runtime 1.23.2** avec le fournisseur CUDA (wheel officielle
  `onnxruntime-gpu` de PyPI), livré dans les deux paquets, dans
  `/usr/lib/boost-voices/` ou `$APPDIR/share/boost-voices/lib/`.
- **CUDA 12 + cuDNN 9** pour la carte graphique — *non* livrés (≈ 3 Go,
  licence NVIDIA) : cherchés dans `BOOST_VOICES_CUDA_DIRS`, à côté du
  programme, `~/.local/share/boost-voices/cuda` (le venv proposé par le
  README), `~/.audacity-data/voix-centre/venv`, `~/.local/lib/python3.*`,
  `/usr/local/cuda/lib64`, `/usr/lib/x86_64-linux-gnu`.

### 4.3 La version Windows (projet à part)

[boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows) :
le même traitement sous forme de moteur en Rust (événements JSON sur la
sortie standard), une fenêtre C# WinUI 3, ONNX Runtime avec **DirectML**
(toute carte graphique DirectX 12), ffmpeg inclus, un installateur NSIS —
la même structure que planche-contact-windows. Le traitement audio doit
rester identique dans les deux projets : toute modification de
`pipeline.rs`, `dsp.rs`, `stft.rs` ou `separate.rs` doit y être reportée.

---

## 5. Conventions de code

### 5.1 Généralités

- `cargo fmt`, aucun avertissement ; `cargo test` doit passer (aller-retour
  STFT, limiteur, traductions, longueur du filtre d'égalisation…).
- Les commentaires expliquent le *pourquoi*, surtout pour les choix audio.
- La fenêtre ne fait jamais de traitement audio elle-même : elle construit
  un `Job` et lance le traitement sur un fil, en lisant un `Progress`
  partagé (fraction, message, lignes du journal, question pour un dialogue).
- Les étapes sont journalisées avec `begin_step` / `end_step` (« ▶ étape… »,
  « ✔ étape : h:mm:ss ») ; les lignes du journal portent l'heure locale.

### 5.2 Traductions

- **Le texte anglais du source sert de clé** : `t("Prepare")`,
  `tf("{n} spoken passages", &[("n", &n)])` avec des paramètres nommés.
- `src/locales/{fr,de,es}.rs` : `pub const STRINGS: &[(&str, &str)]`.
- Langue : `--language`, sinon *☰ → Préférences* (enregistrée dans les
  réglages), sinon la langue du système (`LANGUAGE`, `LC_ALL`,
  `LC_MESSAGES`, `LANG`) ; anglais si elle n'existe pas, avec un dialogue
  d'avertissement au démarrage.
- Le test `every_text_is_translated` relève les littéraux `t(`/`tf(` des
  sources et vérifie chaque langue (complétude, paramètres, entrées
  inutilisées).
- Le français tutoie (comme Planche-Contact), l'allemand vouvoie (« Sie »),
  l'espagnol aussi (« usted »).

### 5.3 Documentation

Les fichiers `.md` existent en anglais (`X.md`) et en français (`X.fr.md`) ;
le manuel en quatre langues. Tout changement visible par l'utilisateur va
dans les deux CHANGELOG et, s'il y a lieu, dans les quatre manuels.

---

## 6. Décisions techniques prises

| Décision | Pourquoi |
|---|---|
| Rust, pas de Python | Demande explicite de l'utilisateur : un seul programme, portable sous Windows, sans installer Python ni PyTorch |
| Interface GTK 4 dans le style de Planche-Contact (onglets *Traitement* / *Aide* / *À propos*, menu ☰) | Demandée par l'utilisateur, pour être cohérente avec les autres programmes de l'auteur. L'interface egui de la 0.1.0 a été jugée trop austère |
| La langue se choisit dans **☰ → Préférences**, jamais dans *À propos* | L'utilisateur a insisté : « ce n'est pas sa place du tout » |
| Le modèle est exporté avec des **tailles fixes** et simplifié par `onnxsim` | Avec des tailles dynamiques, CUDA passait l'essentiel de son temps dans des milliers de petites opérations de forme : un film prenait plus de 3 heures sur une GTX 1050 Ti, environ 3 fois plus que le script PyTorch. Tailles fixes : 3 350 nœuds au lieu de 11 715 |
| Le modèle tourne sur son propre fil, avec des canaux de capacité 1 | Le bloc suivant (STFT) est préparé pendant que la carte graphique calcule ; les deux canaux sont libérés en cas de sortie anticipée pour éviter un blocage |
| ONNX Runtime **1.23.2** sous Linux | Les versions 1.24 et suivantes demandent CUDA 13, qui abandonne les cartes Pascal (GTX 10xx) — la carte de l'utilisateur est une GTX 1050 Ti |
| Bibliothèques CUDA cherchées dans les environnements Python | Les utilisateurs de l'ancienne chaîne Audacity les ont déjà (venv PyTorch) ; évite une installation de CUDA sur tout le système |
| Si la séparation devait tourner sur le processeur, demander d'abord (dialogue avec la raison et une estimation) | Demandé par l'utilisateur : le processeur est environ 10 fois plus lent ; la ligne de commande répond oui |
| **L'égaliseur de clarté ne s'applique qu'à la voix séparée**, avec un réglage d'intensité (50 % par défaut) | Appliqué à tout le Centre (comme dans les macros), il retirait aussi les graves de l'ambiance ; avec le ducking des autres pistes riches en graves, le résultat paraissait « plus aigu ». Des sons de test ont montré qu'aucune hauteur ne change |
| Égaliseur = `firequalizer` avec un point tous les 1/6 d'octave, paliers plats réduits à leurs extrémités | `scale=loglog` ne donnait pas la courbe voulue ; ffmpeg 8 refuse les expressions de plus d'une centaine d'entrées (1/12 d'octave échouait avec « Cannot allocate memory ») |
| `aformat` sur les deux branches avant `amerge` | Sans lui, ffmpeg échouait avec « Error reinitializing filters » une fois l'égaliseur sur une seule branche |
| Gains de sonie mesurés une fois sur tout le film et mis en cache (`sonie.txt`, clé = réglages) | Deux passes ebur128 complètes ; l'extrait utilise ensuite les mêmes gains que l'export |
| Niveaux finaux appliqués après le ducking et le limiteur | Exigence explicite : « le niveau de toutes les pistes en fin de traitement (après application de tous les effets, ducking, limiteur, etc.) doit être réglable » |
| **Précision du modèle choisie par un test de vitesse** sur chaque carte graphique (fp32, fp16, fp16 avec GRU en fp32), mémorisée dans `speed-test.txt` | Le fp16 est bien plus rapide sur les cartes récentes, mais son calcul est très lent sur les cartes Pascal (GTX 10xx) ; seule une mesure sur la machine le dit. Même son (écart inférieur à −60 dB) |
| **Films stéréo et mono : pseudo 5.1** construite dans le décodeur du mixage (`upmix_graph`) : avant = original moins la voix séparée, arrière = différence G−D + un peu d'ambiance retardées de 15 à 30 ms, LFE = graves < 120 Hz ; Centre = voix seule | Demandé par Gilles (1.1.0) pour les films sans 5.1. Retirer la voix évite de l'entendre deux fois ; l'ambiance n'est pas ajoutée au Centre puisque l'avant la porte déjà |
| Paquets : `.deb` (fpm) et AppImage (quick-sharun), scripts repris de Planche-Contact | Même système de construction que les autres projets de l'auteur ; `build-deb.sh` demande major/minor/patch/no-version-change et n'écrit `VERSION` qu'après une construction réussie (`--yes` pour la CI) |
| La version est compilée dans le programme (`BOOST_VOICES_VERSION`, sinon `VERSION`) | Le paquet peut porter la nouvelle version avant que `VERSION` soit mis à jour |
| CUDA et cuDNN ne sont pas livrés | Environ 3 Go et conditions de licence NVIDIA ; le README donne une commande `pip` à lancer une fois |
| **Méthode de travail de Planche-Contact** : une branche et une pull request par modification (titre Conventional Commits, fusionnée par le mainteneur), une pull request `release/X.Y.Z` par version, `tools/set-version.sh` met la version partout, la CI prépare une release **brouillon** que le mainteneur publie (voir `CONTRIBUTING.fr.md`) | Demandé par l'utilisateur (2026-12-21), pour travailler de la même façon sur tous ses projets ; chaque modification est relue avant `main`, et rien n'est publié avant que le mainteneur l'ait essayé. Claude ne pousse jamais sur `main`, ne fusionne jamais et ne publie jamais |
| GPL-3.0-only | Choix de l'utilisateur, comme pour ses autres projets |

---

## 7. Limites connues

- Vitesse sur la GTX 1050 Ti de l'utilisateur pas encore mesurée depuis
  l'export à tailles fixes (attendue bien en dessous des 3 heures d'avant).
- L'AppImage fait tourner ONNX Runtime avec sa propre glibc ; les
  bibliothèques CUDA du système ou d'un venv y sont chargées. Testé sur
  Ubuntu 24.04 seulement.
- Le modèle de séparation a été entraîné sur des bandes son anglaises (DnR) ;
  il fonctionne sur d'autres langues mais n'a pas été évalué
  systématiquement.
- Seules les pistes 5.1 sont traitées (ni 7.1, ni stéréo).

## 8. Feuille de route

- Mesurer et ajuster la vitesse sur carte graphique, sur de vrais films.
- Pistes 7.1.
- Une option de réduction stéréo centrée sur les dialogues.
