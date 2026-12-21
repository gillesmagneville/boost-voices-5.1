<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1 pour Windows</h1>

<p align="center">
🇬🇧 <a href="README.md">English version</a>
</p>

<p align="center">
<strong>Des dialogues plus clairs dans les bandes son 5.1 des films</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1-windows)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1-windows)
![Licence](https://img.shields.io/badge/Licence-GPLv3-blue.svg)
![Plateforme](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
[![Linux](https://img.shields.io/badge/Linux-boost--voices--5.1--linux-orange)](https://github.com/gillesmagneville/boost-voices-5.1-linux)
![WinUI](https://img.shields.io/badge/WinUI-3-5C2D91)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Des voix noyées dans la musique et les bruitages, un volume de télévision qu'on monte à chaque réplique et qu'on baisse à chaque explosion : Boost voices 5.1 ajoute à votre film une **nouvelle bande son 5.1 où les dialogues se suivent sans effort**, sans toucher à l'image ni aux pistes d'origine.

Pas de piste 5.1 ? À partir d'une piste **stéréo ou mono** (vieux films), il construit une **pseudo-piste 5.1** : la voix séparée au Centre, le reste du son à l'avant, un peu d'ambiance à l'arrière.

---

## Téléchargement

**Dernière version : [v1.2.1](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases/tag/v1.2.1)** — la version Linux est un projet séparé, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux).

**Windows 10 (version 1809 ou ultérieure) et Windows 11 — 64 bits**

[Télécharger `boost-voices-1.2.1-setup.exe`](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases/download/v1.2.1/boost-voices-1.2.1-setup.exe)

Lancez-le : aucun droit administrateur n'est nécessaire, et tout est inclus (ffmpeg, ONNX Runtime avec DirectML, le modèle de séparation). Le programme apparaît ensuite dans le menu Démarrer (*Boost voices 5.1*) et dans le menu *Ouvrir avec* des fichiers vidéo.

L'installeur n'est pas signé : si SmartScreen affiche « Windows a protégé votre ordinateur », cliquez sur *Informations complémentaires*, puis *Exécuter quand même*. Son empreinte `.sha256` est sur la page de la version (`Get-FileHash boost-voices-1.2.1-setup.exe` dans PowerShell).

Pour désinstaller : *Paramètres › Applications › Applications installées › Boost voices 5.1 › Désinstaller*.

---

## Ce qu'il fait

1. **Le canal Centre est nettoyé par IA.** Le modèle [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) sépare la parole de la musique et des effets ; l'ambiance est remise plus bas (−12 dB par défaut).
2. **La voix est traitée** : égaliseur de clarté (coupe des graves, présence 2–6 kHz, intensité réglable), normalisation de sonie, compresseur, limiteur.
3. **Les canaux avant et arrière baissent pendant les dialogues** (ducking, −12 dB par défaut, même algorithme que l'*Auto Duck* d'Audacity).
4. **Chaque canal passe par un limiteur et reçoit un niveau final réglable**, appliqué après tous les effets (par défaut −3 dB pour les avant et arrière, 0 dB pour le Centre et le LFE).

L'image, les sous-titres, les chapitres et les pistes son d'origine sont copiés tels quels dans un nouveau fichier, `Film [voix+].mkv`, à côté de l'original. La nouvelle piste est placée en premier : les lecteurs la choisissent par défaut.

## Fonctionnalités

- **Tout est réglable** dans la fenêtre, et un **extrait de 30 secondes** peut être comparé (*Original* / *Traité*) avant d'exporter le film entier.
- Sortie **AC3 640 kb/s** (lue partout), **E-AC3** ou **FLAC**.
- **Toute carte graphique** : la séparation passe par DirectML sur toute carte DirectX 12 (NVIDIA, AMD, Intel), sans rien installer d'autre que le pilote ; sans carte, le programme prévient, estime la durée et propose de continuer sur le processeur.
- **La séparation est faite une fois par film** et reprend là où elle s'était arrêtée ; on peut ensuite changer les réglages et réexporter le film en quelques minutes.
- **Journal clair** : heure de chaque ligne, durée de chaque étape, bouton de copie.
- **Quatre langues** : anglais, français, allemand et espagnol (*☰ → Préférences*).
- **Manuel complet** dans les quatre langues (onglet *Aide*).
- Ni Python, ni Audacity : un moteur en Rust et une fenêtre Windows native.

## Utilisation

1. **Choisissez le film**, puis la piste son à traiter (5.1, stéréo ou mono).
2. **Préparer** : séparation des voix par l'IA, l'étape la plus longue (quelques dizaines de minutes pour un film de 2 h avec une carte graphique).
3. **Écouter 30 s** à l'endroit choisi, comparez *Original* et *Traité*, réglez, réécoutez.
4. **Exporter** : le nouveau fichier est créé à côté de l'original.

Les fichiers de travail (environ 5 Go pour un film de 2 h) restent jusqu'à ce que vous cliquiez sur *Nettoyer*. Tout est expliqué dans le [manuel](docs/boost-voices-manual.html).

## Compiler depuis les sources

Le moteur est compilé de façon croisée sous Linux ; la fenêtre est compilée sous Windows (les outils de compilation WinUI ne fonctionnent que là). Le workflow GitHub Actions fait les deux et construit l'installeur : voir [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md#compilation) pour les commandes, et [ARCHITECTURE.fr.md](ARCHITECTURE.fr.md) pour l'organisation des parties.

## Documentation

- [Manuel d'utilisation](docs/boost-voices-manual.html) (aussi en [anglais](docs/boost-voices-manual.en.html), [allemand](docs/boost-voices-manual.de.html) et [espagnol](docs/boost-voices-manual.es.html))
- [Journal des modifications](CHANGELOG.fr.md)
- [Architecture](ARCHITECTURE.fr.md) · [Contexte du projet](PROJECT_CONTEXT.fr.md)
- [Contribuer](CONTRIBUTING.fr.md) · [Code de conduite](CODE_OF_CONDUCT.fr.md) · [Politique de sécurité](SECURITY.fr.md)

## Licence

Boost voices 5.1 est un logiciel libre, distribué sous la **licence publique générale GNU version 3** (GPL-3.0-only) : voir [LICENSE](LICENSE).

Le code de conduite est le Contributor Covenant 3.0 (CC BY-SA 4.0). Le modèle de séparation et ONNX Runtime sont sous licence MIT ; la version de ffmpeg fournie (BtbN) est sous GPL.

## Crédits

- Auteur : **Gilles MAGNEVILLE**. Conçu avec l'aide de Claude.ai (Anthropic).
- Modèle Bandit : K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023) ; poids Bandit Plus et code de [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/) ([versions BtbN](https://github.com/BtbN/FFmpeg-Builds)), [ONNX Runtime](https://onnxruntime.ai/) avec DirectML, [ort](https://github.com/pykeio/ort), [Windows App SDK / WinUI 3](https://learn.microsoft.com/windows/apps/windows-app-sdk/), [NSIS](https://nsis.sourceforge.io/).
