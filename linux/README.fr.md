<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1</h1>

<p align="center">
🇬🇧 <a href="README.md">English version</a>
</p>

<p align="center">
<strong>Des dialogues plus clairs dans les bandes son 5.1 des films</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1-linux)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1-linux)
![Licence](https://img.shields.io/badge/Licence-GPLv3-blue.svg)
![Plateforme](https://img.shields.io/badge/Linux-Debian%20%7C%20Ubuntu%20%7C%20AppImage-orange)
[![Windows](https://img.shields.io/badge/Windows-boost--voices--5.1--windows-0078D6)](https://github.com/gillesmagneville/boost-voices-5.1-windows)
![GTK](https://img.shields.io/badge/GTK-4-3584E4)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Des voix noyées sous la musique et les effets, un volume de télé qu'on monte à chaque réplique et qu'on baisse à chaque explosion : Boost voices 5.1 ajoute à votre film une **nouvelle piste son 5.1 où les dialogues se suivent sans effort**, sans toucher à l'image ni aux pistes d'origine.

Pas de piste 5.1 ? À partir d'une piste **stéréo ou mono** (vieux films), il construit une **pseudo-piste 5.1** : la voix séparée au Centre, le reste du son à l'avant, un peu d'ambiance à l'arrière.

<p align="center">
  <img src="screenshots/main-window.fr.png" alt="Fenêtre principale" width="760">
</p>

---

## Téléchargement

**Dernière version : [v1.2.2](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/tag/v1.2.2)** — la version Windows est un projet à part, [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows).

**Debian / Ubuntu — 64 bits**

[Télécharger `boost-voices_1.2.2_amd64.deb`](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/download/v1.2.2/boost-voices_1.2.2_amd64.deb)

```bash
sudo apt install ./boost-voices_1.2.2_amd64.deb
```

Le programme apparaît ensuite dans le menu des applications (*Boost voices 5.1*) et dans le menu *Ouvrir avec* des fichiers vidéo.

**Toute distribution Linux — AppImage**

[Télécharger `Boost-voices-1.2.2-x86_64.AppImage`](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/download/v1.2.2/Boost-voices-1.2.2-x86_64.AppImage) (ffmpeg inclus)

```bash
chmod +x Boost-voices-1.2.2-x86_64.AppImage
./Boost-voices-1.2.2-x86_64.AppImage
```

Chaque fichier a son empreinte `.sha256` sur la page de la version (`sha256sum -c fichier.sha256`).

---

## Ce que fait le programme

1. **Le canal Centre est nettoyé par l'IA.** Le modèle [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) sépare les voix de la musique et des effets ; l'ambiance est remise à un niveau plus bas (−12 dB par défaut).
2. **La voix est traitée** : égaliseur de clarté (coupe des graves, présence 2–6 kHz, intensité réglable), normalisation de la sonie, compresseur, limiteur.
3. **Les pistes avant et arrière sont baissées pendant qu'on parle** (ducking, −12 dB par défaut, même algorithme que l'*Auto Duck* d'Audacity).
4. **Chaque piste reçoit un limiteur de crête et un niveau final réglable**, appliqué après tous les effets (par défaut −3 dB sur les avant et arrière, 0 dB sur le Centre et le LFE).

La vidéo, les sous-titres, les chapitres et les pistes audio d'origine sont copiés tels quels dans un nouveau fichier, `Film [voix+].mkv`, à côté de l'original. La nouvelle piste est en premier : les lecteurs la choisissent d'office.

## Fonctionnalités

- **Tout se règle** dans la fenêtre, et un **extrait de 30 secondes** se compare (*Original* / *Traité*) avant d'exporter le film entier.
- Sortie en **AC3 640 kb/s** (lu partout), **E-AC3** ou **FLAC**.
- **Carte graphique** : la séparation tourne sur les cartes NVIDIA avec CUDA 12 (GTX 10xx et plus récentes) ; sans carte utilisable, le programme prévient, estime la durée et propose de continuer sur le processeur.
- **La séparation ne se fait qu'une fois par film** et reprend là où elle s'est arrêtée ; ensuite, on peut changer les réglages et réexporter le film en quelques minutes.
- **Journal clair** : heure de chaque ligne, durée de chaque étape, bouton pour le copier.
- **Quatre langues** : anglais, français, allemand et espagnol (*☰ → Préférences*).
- **Manuel complet** dans les quatre langues (onglet *Aide*).
- **Ligne de commande** pour les scripts : `boost-voices --cli FILM`.
- Ni Python ni Audacity : un seul programme écrit en Rust.

## Utilisation

1. **Choisissez le film**, puis la piste son à traiter (5.1, stéréo ou mono).
2. **Préparer** : la séparation des voix par l'IA, l'étape la plus longue (quelques dizaines de minutes pour un film de 2 h avec une carte graphique).
3. **Écouter 30 s** à l'endroit choisi, comparez *Original* et *Traité*, ajustez, réécoutez.
4. **Lancer l'export** : le nouveau fichier est créé à côté de l'original.

Les fichiers de travail (environ 5 Go pour un film de 2 h) restent jusqu'à ce que vous cliquiez sur *Nettoyer*. Tout est expliqué dans le [manuel](docs/boost-voices-manual.html).

## Carte graphique (NVIDIA)

Le programme a besoin du pilote NVIDIA et des bibliothèques **CUDA 12** et **cuDNN 9**. Il les trouve dans `/usr/local/cuda`, dans les bibliothèques du système, dans un environnement Python où PyTorch pour CUDA 12 est installé (par exemple `~/.audacity-data/voix-centre/venv`), ou dans les dossiers donnés par `BOOST_VOICES_CUDA_DIRS`. Le plus simple pour les installer, sans droits administrateur (environ 3 Go, une seule fois) :

```bash
python3 -m venv ~/.local/share/boost-voices/cuda
~/.local/share/boost-voices/cuda/bin/pip install nvidia-cuda-runtime-cu12 nvidia-cublas-cu12 \
    nvidia-cufft-cu12 nvidia-curand-cu12 "nvidia-cudnn-cu12==9.*"
```

Sans elles, le journal dit quelle bibliothèque manque, et le programme propose de continuer sur le processeur (environ 10 fois plus lent).

Le modèle est fourni en fp32 et en fp16. En mode automatique (par défaut, *☰ → Préférences*), la première séparation sur une carte graphique commence par un test de vitesse d'environ une minute, et la précision la plus rapide pour cette carte est retenue et mémorisée.

## Ligne de commande

```
boost-voices --cli FILM [--out SORTIE] [--track N] [--ambiance -12] [--overlap 4]
             [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDES] [--language en|fr|de|es]
boost-voices [FILM]          # ouvre la fenêtre, sur ce film
boost-voices --version
```

## Compiler soi-même

Sur Debian / Ubuntu :

```bash
sudo apt install cargo libgtk-4-dev ffmpeg
cargo build --release
```

Pour construire les paquets :

```bash
gem install --user-install fpm      # une fois
./build-deb.sh                      # demande major / minor / patch / no-version-change
./build-appimage.sh --test
```

Les deux scripts téléchargent le modèle de séparation (depuis la version [`model-bandit-plus-v3`](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/tag/model-bandit-plus-v3)) et ONNX Runtime 1.23.2 pour CUDA 12 (depuis PyPI), et vérifient leurs empreintes. Le modèle peut aussi être converti soi-même avec `tools/convert_model.sh` (il faut PyTorch) ; `tools/verify_onnx.py` compare le modèle ONNX à l'original. Le [contexte du projet](PROJECT_CONTEXT.fr.md) décrit comment le programme est construit.

## Documentation

- [Manuel d'utilisation](docs/boost-voices-manual.html) (aussi en [anglais](docs/boost-voices-manual.en.html), [allemand](docs/boost-voices-manual.de.html) et [espagnol](docs/boost-voices-manual.es.html))
- [Journal des modifications](CHANGELOG.fr.md)
- [Contexte du projet](PROJECT_CONTEXT.fr.md)
- [Contribuer](CONTRIBUTING.fr.md) · [Code de conduite](CODE_OF_CONDUCT.fr.md) · [Politique de sécurité](SECURITY.fr.md)

## Licence

Boost voices 5.1 est un logiciel libre, distribué sous la **licence publique générale GNU version 3** (GPL-3.0-only) : voir [LICENSE](LICENSE).

Le code de conduite est le Contributor Covenant 3.0 (CC BY-SA 4.0). Le modèle de séparation et ONNX Runtime sont sous licence MIT.

## Crédits

- Auteur : **Gilles MAGNEVILLE**. Conçu avec l'aide de Claude.ai (Anthropic).
- Modèle Bandit : K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023) ; poids Bandit Plus et code de [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/), [ONNX Runtime](https://onnxruntime.ai/), [ort](https://github.com/pykeio/ort), [gtk4-rs](https://gtk-rs.org/).
