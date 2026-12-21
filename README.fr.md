<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1</h1>

<p align="center">
🇬🇧 <a href="README.md">English version</a>
</p>

<p align="center">
<strong>Des dialogues plus clairs dans les pistes 5.1 des films — pour Linux et Windows</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1)
![Licence](https://img.shields.io/badge/Licence-GPLv3-blue.svg)
![Linux](https://img.shields.io/badge/Linux-Debian%20%7C%20Ubuntu%20%7C%20AppImage-orange)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Des voix noyées sous la musique et les effets, un volume de télé qu'on monte à chaque réplique et qu'on baisse à chaque explosion : Boost voices 5.1 ajoute à votre film une **nouvelle piste son 5.1 où les dialogues se suivent sans effort**, sans toucher à l'image ni aux pistes d'origine.

Pas de piste 5.1 ? À partir d'une piste **stéréo ou mono** (vieux films), il construit une **pseudo-piste 5.1** : la voix séparée au Centre, le reste du son à l'avant, un peu d'ambiance à l'arrière.

<p align="center">
  <img src="linux/screenshots/main-window.fr.png" alt="Fenêtre principale" width="760">
</p>

---

## Téléchargement

**Dernière version : [v1.3.0](https://github.com/gillesmagneville/boost-voices-5.1/releases/tag/v1.3.0)** — une seule version pour Linux et Windows.

**Debian / Ubuntu — 64 bits**

[Télécharger `boost-voices_1.3.0_amd64.deb`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v1.3.0/boost-voices_1.3.0_amd64.deb)

```bash
sudo apt install ./boost-voices_1.3.0_amd64.deb
```

**Toute distribution Linux — AppImage**

[Télécharger `Boost-voices-1.3.0-x86_64.AppImage`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v1.3.0/Boost-voices-1.3.0-x86_64.AppImage) (ffmpeg inclus), puis rendez-le exécutable (`chmod +x`) et lancez-le.

**Windows 10 (version 1809 ou ultérieure) et Windows 11 — 64 bits**

[Télécharger `boost-voices-1.3.0-setup.exe`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v1.3.0/boost-voices-1.3.0-setup.exe) et lancez-le : aucun droit administrateur n'est nécessaire, et tout est inclus (ffmpeg, ONNX Runtime avec DirectML, le modèle de séparation). Vous préférez ne rien installer ? Prenez la **version portable**, `boost-voices-X.Y.Z-windows-portable.zip` : décompressez-la où vous voulez et lancez `BoostVoices.exe`.

Le programme apparaît ensuite dans le menu des applications (menu Démarrer sous Windows), sous le nom *Boost voices 5.1*, et dans le menu *Ouvrir avec* des fichiers vidéo. Chaque fichier a son empreinte `.sha256` sur la page de la version. Détails pour chaque système : [Linux](linux/README.fr.md) · [Windows](windows/README.fr.md).

---

## Ce que fait le programme

1. **Le canal Centre est nettoyé par l'IA.** Le modèle [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) sépare les voix de la musique et des effets ; l'ambiance est remise à un niveau plus bas (−12 dB par défaut).
2. **La voix est traitée** : égaliseur de clarté (coupe des graves, présence 2–6 kHz, intensité réglable), normalisation de la sonie, compresseur, limiteur.
3. **Les pistes avant et arrière sont baissées pendant qu'on parle** (ducking, −12 dB par défaut, même algorithme que l'*Auto Duck* d'Audacity).
4. **Chaque piste reçoit un limiteur de crête et un niveau final réglable**, appliqué après tous les effets (par défaut −3 dB sur les avant et arrière, 0 dB sur le Centre et le LFE).

La vidéo, les sous-titres, les chapitres et les pistes audio d'origine sont copiés tels quels dans un nouveau fichier, `Film [voix+].mkv`, à côté de l'original. La nouvelle piste est en premier : les lecteurs la choisissent d'office.

Le traitement audio est le même code sous Linux et sous Windows : les mêmes réglages donnent le même son.

## Fonctionnalités

- **Tout se règle** dans la fenêtre, et un **extrait de 30 secondes** se compare (*Original* / *Traité*) avant d'exporter le film entier.
- Sortie en **AC3 640 kb/s** (lu partout), **E-AC3** ou **FLAC**.
- **Carte graphique** : sous Linux, les cartes NVIDIA avec CUDA 12 (GTX 10xx et plus récentes) ; sous Windows, toute carte DirectX 12 (NVIDIA, AMD, Intel) grâce à DirectML, sans rien installer d'autre que le pilote. Sans carte utilisable, le programme prévient, estime la durée et propose de continuer sur le processeur.
- **La séparation ne se fait qu'une fois par film** et reprend là où elle s'est arrêtée ; ensuite, on peut changer les réglages et réexporter le film en quelques minutes.
- **Journal clair** : heure de chaque ligne, durée de chaque étape, bouton pour le copier.
- **Quatre langues** : anglais, français, allemand et espagnol (*☰ → Préférences*).
- **Manuel complet** dans les quatre langues (onglet *Aide*).
- **Ligne de commande** sous Linux, pour les scripts : `boost-voices --cli FILM`.
- Ni Python ni Audacity : Rust pour le traitement, une fenêtre native sur chaque système (GTK 4 sous Linux, WinUI 3 sous Windows).

## Utilisation

1. **Choisissez le film**, puis la piste son à traiter (5.1, stéréo ou mono).
2. **Préparer** : séparation des voix par l'IA, l'étape la plus longue (quelques dizaines de minutes pour un film de 2 heures avec une carte graphique).
3. **Écouter 30 s** à l'endroit choisi, comparer *Original* et *Traité*, ajuster, réécouter.
4. **Exporter** : le nouveau fichier est créé à côté de l'original.

Les fichiers de travail (environ 5 Go pour un film de 2 heures) restent jusqu'à ce que vous cliquiez sur *Nettoyer*. Tout est expliqué dans le manuel ([Linux](linux/docs/boost-voices-manual.html), [Windows](windows/docs/boost-voices-manual.html)).

## Organisation du dépôt

| Dossier | Contenu |
|---|---|
| [`linux/`](linux/README.fr.md) | Le programme Linux (Rust + GTK 4), ses paquets `.deb` et AppImage, son manuel |
| [`windows/`](windows/README.fr.md) | Le programme Windows : moteur Rust, fenêtre C# WinUI 3, installeur NSIS, son manuel |
| `assets/` | L'icône, commune aux deux |
| `tools/` | Scripts de version et de publication, conversion du modèle (`tools/model/`), contrôle du code audio commun |
| `.github/workflows/` | Un seul workflow : tests et paquets des deux systèmes, puis une seule version en brouillon |

La compilation de chaque version est expliquée dans [linux/README.fr.md](linux/README.fr.md) et [windows/README.fr.md](windows/README.fr.md) ; l'articulation des parties, dans [ARCHITECTURE.fr.md](ARCHITECTURE.fr.md).

## Documentation

- Manuel d'utilisation — Linux : [français](linux/docs/boost-voices-manual.html), [anglais](linux/docs/boost-voices-manual.en.html), [allemand](linux/docs/boost-voices-manual.de.html), [espagnol](linux/docs/boost-voices-manual.es.html) · Windows : [français](windows/docs/boost-voices-manual.html), [anglais](windows/docs/boost-voices-manual.en.html), [allemand](windows/docs/boost-voices-manual.de.html), [espagnol](windows/docs/boost-voices-manual.es.html)
- [Journal des modifications](CHANGELOG.fr.md)
- [Architecture](ARCHITECTURE.fr.md) · [Contexte du projet](PROJECT_CONTEXT.fr.md)
- [Contribuer](CONTRIBUTING.fr.md) · [Code de conduite](CODE_OF_CONDUCT.fr.md) · [Politique de sécurité](SECURITY.fr.md)

## Licence

Boost voices 5.1 est un logiciel libre, distribué sous la **licence publique générale GNU version 3** (GPL-3.0-only) : voir [LICENSE](LICENSE).

Le code de conduite est le Contributor Covenant 3.0 (CC BY-SA 4.0). Le modèle de séparation et ONNX Runtime sont sous licence MIT ; les versions d'ffmpeg fournies (BtbN) sont sous GPL.

## Remerciements

- Auteur : **Gilles MAGNEVILLE**. Conçu avec l'aide de Claude.ai (Anthropic).
- Modèle Bandit : K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023) ; poids Bandit Plus et code de [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/) ([versions BtbN](https://github.com/BtbN/FFmpeg-Builds)), [ONNX Runtime](https://onnxruntime.ai/), [ort](https://github.com/pykeio/ort), [gtk4-rs](https://gtk-rs.org/), [Windows App SDK / WinUI 3](https://learn.microsoft.com/windows/apps/windows-app-sdk/), [NSIS](https://nsis.sourceforge.io/).
