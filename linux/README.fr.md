# Boost voices 5.1 — version Linux

🇬🇧 [English version](README.md) · [Retour au projet](../README.fr.md)

Ce qui est propre à Linux : l'installation, la carte graphique NVIDIA, la ligne de commande et la construction des paquets. Ce que fait le programme, les liens de téléchargement et les documents communs avec Windows sont dans le [README principal](../README.fr.md).

## Installation

Depuis la page des [Releases](https://github.com/gillesmagneville/boost-voices-5.1/releases) :

- **Debian / Ubuntu, 64 bits** : `boost-voices_X.Y.Z_amd64.deb`, puis `sudo apt install ./boost-voices_X.Y.Z_amd64.deb`. Le programme apparaît dans le menu des applications (*Boost voices 5.1*) et dans le menu *Ouvrir avec* des fichiers vidéo.
- **Toute distribution** : `Boost-voices-X.Y.Z-x86_64.AppImage` (ffmpeg inclus), puis rendez-le exécutable (`chmod +x`) et lancez-le.

Chaque fichier a son empreinte `.sha256` (`sha256sum -c fichier.sha256`).

## Carte graphique (NVIDIA)

Il faut une **GTX 10xx (Pascal) ou une carte plus récente**. Les GTX 900 et plus anciennes, les cartes AMD et Intel ne sont pas utilisées : le calcul se fait alors sur le processeur. Gain attendu selon la génération : [Quelle carte graphique ?](../README.fr.md#quelle-carte-graphique-)

Le programme a besoin du pilote NVIDIA et des bibliothèques **CUDA 12** et **cuDNN 9**. Il les trouve dans `/usr/local/cuda`, dans les bibliothèques du système, dans un environnement Python où PyTorch pour CUDA 12 est installé (par exemple `~/.audacity-data/voix-centre/venv`), ou dans les dossiers donnés par `BOOST_VOICES_CUDA_DIRS`. Le plus simple pour les installer, sans droits administrateur (environ 3 Go, une seule fois) :

```bash
python3 -m venv ~/.local/share/boost-voices/cuda
~/.local/share/boost-voices/cuda/bin/pip install nvidia-cuda-runtime-cu12 nvidia-cublas-cu12 \
    nvidia-cufft-cu12 nvidia-curand-cu12 "nvidia-cudnn-cu12==9.10.*"
```

Gardez bien cuDNN **9.10** : à partir de la version 9.11, cuDNN n'accepte plus les GTX 10xx. De même, le pilote NVIDIA **580** est le dernier qui prend en charge ces cartes.

Sans ces bibliothèques, le journal dit quelle bibliothèque manque, et le programme propose de continuer sur le processeur (environ 10 fois plus lent).

Le modèle est fourni en fp32 et en fp16. En mode automatique (par défaut, *☰ → Préférences*), la première séparation sur une carte graphique commence par un test de vitesse d'environ une minute, et la précision la plus rapide pour cette carte est retenue et mémorisée.

## Ligne de commande

```
boost-voices --cli FICHIER [--out SORTIE] [--track N] [--auto] [--ambiance -12] [--raise-quiet 50] [--overlap 4]
             [--format mkv|mp4|mov|mka|flac|wav|m4a|ogg|mp3] [--channels source|stereo|5.1|7.1]
             [--codec ac3|eac3|flac] [--bitrate source|640|448] [--subtitles forced|forced-only|unchanged]
             [--track-name PISTE=NOM] [--track-language PISTE=CODE]
             [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDES]
             [--export-excerpt SECONDES] [--excerpt-length SECONDES] [--language en|fr|de|es]
boost-voices [FICHIER]          # ouvre la fenêtre, sur ce fichier
boost-voices --version
```

L'extension donnée à `--out` décide du format du fichier ; sans `--out`, c'est `--format`.

`--track-name` et `--track-language` changent le nom et la langue d'une piste du fichier produit : `new` (la nouvelle piste), `video:1`, `audio:2`, `subtitle:1`… Exemple : `--track-name "audio:1=VO" --track-language audio:1=eng`.

## Compiler depuis les sources

Sur Debian / Ubuntu, dans ce dossier (`linux/`) :

```bash
sudo apt install cargo libgtk-4-dev ffmpeg
cargo test --release --locked
cargo build --release --locked
```

Pour construire les paquets :

```bash
gem install --user-install fpm      # une fois
./build-deb.sh --no-version-change  # la version est le fichier VERSION à la racine (tools/set-version.sh)
./build-appimage.sh --test
```

Les deux scripts téléchargent le modèle de séparation (release `model-bandit-plus-v3`) et ONNX Runtime 1.23.2 pour CUDA 12 (depuis PyPI), et vérifient leurs empreintes. Un modèle local peut être mis dans `linux/model/` ou donné par `BANDIT_ONNX=/chemin/bandit.onnx` ; il peut aussi être converti avec `../tools/model/convert_model.sh` (il faut PyTorch), et `../tools/model/verify_onnx.py` compare le modèle ONNX à l'original.

## Dans ce dossier

| Chemin | Contenu |
|---|---|
| `src/` | Le programme : `main.rs`, `ui.rs` (fenêtre GTK 4), `thumbs.rs`, et les modules audio communs avec Windows (voir [ARCHITECTURE.fr.md](../ARCHITECTURE.fr.md)) |
| `src/locales/` | Traductions : `fr.rs`, `de.rs`, `es.rs` (l'anglais sert de clé) |
| `docs/` | Le manuel d'utilisation : [français](docs/boost-voices-manual.html), [anglais](docs/boost-voices-manual.en.html), [allemand](docs/boost-voices-manual.de.html), [espagnol](docs/boost-voices-manual.es.html) |
| `packaging/` | `common.sh` (modèle, ONNX Runtime, compilation cargo), le fichier `.desktop` |
| `debian/`, `metainfo/` | Scripts et copyright du paquet, métadonnées AppStream |
| `screenshots/` | Captures d'écran du README |
| `build-deb.sh`, `build-appimage.sh` | Les paquets |
| [`CHANGELOG.fr.md`](CHANGELOG.fr.md) | Historique de la version Linux jusqu'à la 1.2.3 (depuis la 1.3.0 : [`../CHANGELOG.fr.md`](../CHANGELOG.fr.md)) |
