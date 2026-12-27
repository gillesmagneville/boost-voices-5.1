<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1</h1>

<p align="center">
🇬🇧 <a href="README.md">English version</a>
</p>

<p align="center">
<strong>Des dialogues plus clairs dans les pistes son 5.1 — pour Linux et Windows</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1)
![Licence](https://img.shields.io/badge/Licence-GPLv3-blue.svg)
![Linux](https://img.shields.io/badge/Linux-Debian%20%7C%20Ubuntu%20%7C%20AppImage-orange)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Des voix noyées sous la musique et les effets, un volume de télé qu'on monte à chaque réplique et qu'on baisse à chaque explosion : Boost voices 5.1 ajoute à votre fichier une **nouvelle piste son 5.1 où les dialogues se suivent sans effort**, sans toucher à l'image ni aux pistes d'origine. Pas de home cinéma ? La nouvelle piste peut aussi être en **stéréo**.

Pas de piste 5.1 ? À partir d'une piste **stéréo ou mono** (vieilles vidéos), il construit une **pseudo-piste 5.1** : la voix séparée au Centre, le reste du son à l'avant, un peu d'ambiance à l'arrière.

**Un logiciel pensé pour l'accessibilité.** Boost voices 5.1 est développé dans le but de faciliter l'accès aux œuvres pour les personnes en situation de handicap auditif (malentendantes). Il ajoute une nouvelle piste son, sans rien modifier d'autre de l'œuvre : votre fichier d'origine n'est jamais modifié et, dans le nouveau fichier, l'image et les pistes son d'origine sont reprises telles quelles.

<p align="center">
  <img src="linux/screenshots/main-window.fr.png" alt="Fenêtre principale" width="760">
</p>

## Sommaire

- [Téléchargement](#téléchargement)
- [Pourquoi l'utiliser ?](#pourquoi-lutiliser-)
- [Ce que fait le programme](#ce-que-fait-le-programme)
- [Qu'est-ce qui le distingue ?](#quest-ce-qui-le-distingue-)
- [Fonctionnalités](#fonctionnalités)
- [Utilisation](#utilisation)
- [Fonctionnement local et confidentialité](#fonctionnement-local-et-confidentialité)
- [Utilisation légale et redistribution](#utilisation-légale-et-redistribution)
- [Organisation du dépôt](#organisation-du-dépôt)
- [Documentation](#documentation)
- [Feuille de route](#feuille-de-route)
- [Contribuer](#contribuer)
- [Licence](#licence)

---

## Téléchargement

**Dernière version : [v2.3.1](https://github.com/gillesmagneville/boost-voices-5.1/releases/tag/v2.3.1)** — une seule version pour Linux et Windows.

**Debian / Ubuntu — 64 bits**

[Télécharger `boost-voices_2.3.1_amd64.deb`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v2.3.1/boost-voices_2.3.1_amd64.deb)

```bash
sudo apt install ./boost-voices_2.3.1_amd64.deb
```

**Toute distribution Linux — AppImage**

[Télécharger `Boost-voices-2.3.1-x86_64.AppImage`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v2.3.1/Boost-voices-2.3.1-x86_64.AppImage) (ffmpeg inclus), puis rendez-le exécutable (`chmod +x`) et lancez-le.

**Windows 10 (version 1809 ou ultérieure) et Windows 11 — 64 bits**

[Télécharger `boost-voices-2.3.1-setup.exe`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v2.3.1/boost-voices-2.3.1-setup.exe) et lancez-le : aucun droit administrateur n'est nécessaire, et tout est inclus (ffmpeg, ONNX Runtime avec DirectML, le modèle de séparation). Vous préférez ne rien installer ? Prenez la **version portable**, `boost-voices-X.Y.Z-windows-portable.zip` : décompressez-la où vous voulez et lancez `BoostVoices.exe`.

Le programme apparaît ensuite dans le menu des applications (menu Démarrer sous Windows), sous le nom *Boost voices 5.1*, et dans le menu *Ouvrir avec* des fichiers vidéo. Chaque fichier a son empreinte `.sha256` sur la page de la version. Détails pour chaque système : [Linux](linux/README.fr.md) · [Windows](windows/README.fr.md).

---

## Pourquoi l'utiliser ?

La plupart des œuvres de cinéma sont mixées pour les salles : les dialogues sont seuls sur la voie **Centre**, tandis que la musique et les effets occupent les cinq autres, forts et larges. À la maison, sur une télé, une barre de son ou des enceintes modestes, à un volume raisonnable, le résultat est bien connu : **on monte le son pour comprendre une réplique, puis on le baisse à l'explosion suivante**, et l'on finit par activer les sous-titres même dans sa propre langue.

Les remèdes habituels ne règlent pas vraiment le problème :

- le **« mode nuit » ou « amélioration des dialogues »** d'une télé ou d'un ampli compresse ou égalise tout le son : la voix ressort un peu, mais la musique et les effets qui la couvrent aussi ;
- **monter la voie Centre** dans un lecteur monte aussi tout ce qui y est mélangé avec la voix — musique, effets, foule ;
- le faire **à la main dans Audacity**, piste par piste, fonctionne, mais prend une soirée par fichier.

Boost voices 5.1 fait ce que ferait un ingénieur du son : il **sépare la voix de tout le reste** avec un modèle d'IA entraîné sur des bandes son de cinéma, la rend claire et régulière, baisse les autres pistes **seulement pendant qu'on parle**, et écrit le résultat dans une nouvelle piste du fichier. Le son d'origine est conservé : vous choisissez la piste dans votre lecteur, fichier par fichier.

Un déroulement typique :

```text
Vidéo.mkv (piste 7.1, 5.1, stéréo ou mono)
        │
        ▼
  Boost voices 5.1
        │
        ├──► Écouter un extrait : Original / Traité, ajuster, réécouter
        │
        └──► Lancer l'export : l'IA sépare la voix, puis Vidéo [voix+].mkv est écrit
                   │
                   ├── nouvelle piste, dialogues clairs (en premier, par défaut) : 5.1, stéréo ou 7.1
                   └── vidéo, pistes d'origine, sous-titres, chapitres : intacts
```

## Ce que fait le programme

1. **Le canal Centre est nettoyé par l'IA.** Le modèle [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) sépare les voix de la musique et des effets ; l'ambiance est remise à un niveau plus bas (−12 dB par défaut).
2. **La voix est traitée** : égaliseur de clarté (coupe des graves, présence 2–6 kHz, intensité réglable), équilibre des répliques faibles et fortes (facultatif), normalisation de la sonie, compresseur, limiteur.
3. **Les pistes avant et arrière sont baissées pendant qu'on parle** (ducking, −12 dB par défaut, même algorithme que l'*Auto Duck* d'Audacity).
4. **Chaque piste reçoit un limiteur de crête et un niveau final réglable**, appliqué après tous les effets (par défaut −3 dB sur les avant et arrière, 0 dB sur le Centre et le LFE).

La vidéo, les sous-titres, les chapitres et les pistes audio d'origine sont copiés tels quels dans un nouveau fichier, `Vidéo [voix+].mkv`, à côté de l'original (ou dans [un autre format](#formats-et-canaux)). La nouvelle piste est en premier : les lecteurs la choisissent d'office. Si le fichier a des sous-titres forcés dans votre langue, ils sont eux aussi affichés d'office, et vous choisissez de garder ou non les autres.

Le traitement audio est le même code sous Linux et sous Windows : les mêmes réglages donnent le même son.

## Qu'est-ce qui le distingue ?

- **La voix est séparée, pas seulement amplifiée** : la musique et les effets sont retirés du Centre avant le traitement de la voix ; monter la voix ne monte donc pas ce qui la couvre.
- **Ducking seulement pendant qu'on parle** : les autres pistes baissent pendant les dialogues et reviennent entre les répliques ; les scènes d'action gardent leur puissance.
- **Chaque niveau vous appartient** : le niveau final de chacune des six pistes s'applique après tous les effets, et un extrait, de la durée de votre choix, permet de comparer avant d'exporter le fichier entier.
- **Rien n'est perdu** : une nouvelle piste est ajoutée ; l'image, les pistes d'origine, les sous-titres et les chapitres sont copiés tels quels.
- **Les vieilles vidéos aussi** : les pistes stéréo ou mono deviennent une pseudo-5.1 avec la voix au Centre, ou restent en stéréo.
- **Tout se passe sur votre ordinateur** : ni compte, ni envoi de fichiers, ni abonnement ; la carte graphique est utilisée s'il y en a une.
- **Logiciel libre** (GPL v3), pour **Linux et Windows**, en quatre langues.

| | Boost voices 5.1 | Mode « dialogues » d'une télé / d'un ampli | Voie Centre montée dans un lecteur | Chaîne manuelle dans Audacity |
|:--|:--:|:--:|:--:|:--:|
| Voix séparée de la musique et des effets | ✅ | ❌ | ❌ | ✅ |
| Autres pistes baissées seulement pendant les dialogues | ✅ | ❌ | ❌ | ✅ |
| Niveau de chaque piste réglable | ✅ | ❌ | ⚠️ | ✅ |
| Résultat enregistré dans le fichier, lisible partout | ✅ | ❌ | ❌ | ✅ |
| Pistes d'origine conservées | ✅ | ✅ | ✅ | ⚠️ |
| Fichiers stéréo / mono | ✅ | ✅ | ❌ | ⚠️ |
| Temps par fichier | variable selon la carte graphique, sans surveillance | aucun | aucun | une soirée |

## Fonctionnalités

- **Pas besoin d'être expert** : *Analyser et régler* mesure les voix et l'ambiance de votre fichier (mono, stéréo, 5.1 ou 7.1) et propose les réglages de départ.
- **Tout se règle** dans la fenêtre, et un **extrait de la durée de votre choix** se compare (*Original* / *Traité*), ou s'exporte pour l'essayer sur votre téléviseur, avant de traiter le fichier entier.
- Sortie en **AC3** (lu partout), **E-AC3** ou **FLAC**, au débit de la piste d'origine par défaut, ou à 640 ou 448 kb/s.
- **Format de fichier au choix** : MKV, MP4 ou MOV pour une vidéo ; MKA, FLAC, WAV, M4A, OGG ou MP3 pour un son sans image.
- **Noms et langues des pistes** modifiables dans le fichier produit : image, son, sous-titres, avec un avertissement si le format choisi les garde mal.
- **Stéréo, 5.1 ou 7.1** : pour un téléviseur ou un casque comme pour un home cinéma. Voir [Formats et canaux](#formats-et-canaux).
- **Carte graphique** : sous Linux, les cartes NVIDIA avec CUDA 12 (GTX 10xx et plus récentes ; pas les GTX 900 ni les précédentes) ; sous Windows, toute carte DirectX 12 (NVIDIA, AMD, Intel) grâce à DirectML, sans rien installer d'autre que le pilote. Sans carte utilisable, le programme prévient, estime la durée et propose de continuer sur le processeur. Voir [Quelle carte graphique ?](#quelle-carte-graphique-)
- **La séparation ne se fait qu'une fois par fichier** et reprend là où elle s'est arrêtée ; un fichier garde les mêmes réglages du début à la fin, jugés avant sur un extrait et verrouillés jusqu'au clic sur *Nettoyer*.
- **Journal clair** : date et heure de chaque ligne, durée de chaque étape, tous les réglages utilisés, bouton pour le copier. Après chaque traitement, le programme propose de l'enregistrer ; les journaux enregistrés peuvent être relus et effacés.
- **Quatre langues** : anglais, français, allemand et espagnol (*☰ → Préférences*).
- **Manuel complet** dans les quatre langues (onglet *Aide*).
- **Ligne de commande** sous Linux, pour les scripts : `boost-voices --cli FICHIER`.
- Ni Python ni Audacity : Rust pour le traitement, une fenêtre native sur chaque système (GTK 4 sous Linux, WinUI 3 sous Windows).

## Formats et canaux

| Fichier | Ce qui est gardé |
|:--|:--|
| **MKV** (par défaut pour une vidéo) | tout : image, pistes son, sous-titres, chapitres, pièces jointes |
| **MP4**, **MOV** | l'image, les chapitres, les sous-titres en texte et les pistes son les plus courantes ; pas les sous-titres faits d'images (Blu-ray, DVD), ni les pistes TrueHD, ni les pièces jointes |
| **MKA** (par défaut pour un son) | toutes les pistes son |
| **FLAC**, **WAV**, **M4A**, **OGG**, **MP3** | la nouvelle piste seule (MP3 : stéréo au maximum) |

La fenêtre dit ce que le format choisi ne garde pas de votre fichier. Les noms des pistes sont tous gardés en MKV et en MKA ; en MP4 et en MOV, certains lecteurs ne les affichent pas ; les formats de la dernière ligne n'en ont pas.

| Canaux | |
|:--|:--|
| **5.1** (par défaut) | pour un home cinéma ; à partir d'une piste stéréo ou mono, c'est une pseudo-5.1 |
| **Stéréo** | pour un téléviseur, un ordinateur, un casque, de la musique ; les voix restent aussi fortes qu'en 5.1 |
| **7.1** | pour un fichier déjà en 7.1. **À partir d'une piste qui a moins de canaux, il est fabriqué** : les côtés et l'arrière se partagent l'arrière du 5.1, et rien de plus ne s'entend |
| **Comme l'original** | autant que la piste traitée |

## Quelle carte graphique ?

Une carte graphique n'est pas obligatoire, mais la séparation des voix va beaucoup plus vite avec elle. **Au minimum : une NVIDIA GTX 10xx sous Linux, une carte DirectX 12 sous Windows.** 4 Go de mémoire graphique suffisent ; avec moins, rien n'a été essayé.

| Carte graphique | Linux | Windows | Gain attendu par rapport au processeur |
|:--|:--|:--|:--|
| **NVIDIA GTX 900, GTX Titan X (Maxwell, 2015) et plus anciennes** | ❌ calcul sur le processeur | attendu, à partir des GTX 600 | sous Windows : incertain, au mieux modeste |
| **NVIDIA GTX 10xx, Titan X Pascal** | ✅ essayé (GTX 1050 Ti, 4 Go) | ✅ essayé (Titan X Pascal, 12 Go) | déjà net, mais très variable selon le modèle : une Titan X Pascal va bien plus vite qu'une GTX 1050 Ti |
| **NVIDIA GTX 16xx** | attendu | attendu | un peu meilleur que les GTX 10xx de même gamme : ces cartes calculent vite en fp16 |
| **NVIDIA RTX 20xx** | attendu | attendu | nettement meilleur que les GTX 10xx : fp16 rapide et unités de calcul pour l'IA |
| **NVIDIA RTX 30xx et 40xx** | attendu | attendu | fort, en progrès à chaque génération |
| **NVIDIA RTX 50xx** | attendu ; premier démarrage plus lent | attendu | le plus élevé, à gamme égale |
| **AMD Radeon et Intel Arc** | ❌ calcul sur le processeur | attendu | sous Windows : variable selon le modèle ; les plus récentes sont les mieux placées |
| **Puces graphiques intégrées au processeur** | ❌ calcul sur le processeur | possible | sous Windows : faible, parfois nul |

**Essayé** : le programme a tourné sur cette carte. **Attendu** : les composants utilisés (ONNX Runtime, CUDA, DirectML) acceptent ces cartes d'après leur documentation ou leur contenu, mais le programme n'y a pas encore été essayé ; le gain indiqué se déduit de leur architecture, pas d'une mesure. Il dépend autant du modèle que de la génération : une carte haut de gamme ancienne peut dépasser une carte récente d'entrée de gamme. Votre carte n'est pas « essayée » ? [Dites comment elle se comporte](CONTRIBUTING.fr.md), avec le journal : il affiche le temps de calcul par bloc.

Le modèle existe en deux précisions, fp32 et fp16, au son identique. Les cartes récentes sont souvent bien plus rapides en fp16, les GTX 10xx non : un test de vitesse choisit la meilleure pour votre carte à la première séparation.

## Utilisation

1. **Choisissez le fichier à traiter** (vidéo ou enregistrement sonore), puis la piste son à traiter (7.1, 5.1, stéréo ou mono), le format du nouveau fichier et son nombre de canaux.
2. **Analyser et régler** (facultatif) : le programme repère les dialogues dans des échantillons du fichier et propose les réglages qui lui conviennent, avec une explication. Vous les acceptez ou gardez les vôtres, et pouvez les modifier ensuite.
3. **Écouter l'extrait** à l'endroit choisi, comparer *Original* et *Traité*, ajuster, réécouter. **Exporter l'extrait** l'écrit dans un fichier, `<nom>-test-voix-<durée>`.
4. **Lancer l'export** : l'IA sépare d'abord les voix, l'étape la plus longue ; sa durée dépend surtout de la [carte graphique](#quelle-carte-graphique-). Le nouveau fichier est ensuite créé à côté de l'original. Les réglages sont verrouillés dès le début, pour que tout le fichier reçoive les mêmes. Un export arrêté reprend la séparation là où elle en était.

Les fichiers de travail (environ 5 Go pour une vidéo de 2 heures) restent jusqu'à ce que vous cliquiez sur *Nettoyer*, qui déverrouille aussi les réglages, ou que vous acceptiez le nettoyage proposé à la fermeture. ☰ › *Fichiers de travail…* les supprime tous à tout moment, même les anciens. Tout est expliqué dans le manuel ([Linux](linux/docs/boost-voices-manual.html), [Windows](windows/docs/boost-voices-manual.html)).

## Fonctionnement local et confidentialité

Tout le traitement se fait sur votre ordinateur, séparation des voix par l'IA comprise : le modèle est fourni avec le programme. **Aucune donnée audio n'est envoyée sur un serveur**, pas plus que l'image ou le nom de vos fichiers. Il n'y a ni compte ni abonnement et, une fois le programme installé, le traitement fonctionne sans connexion à Internet. Les fichiers de travail restent sur votre disque jusqu'à ce que vous cliquiez sur *Nettoyer*.

## Utilisation légale et redistribution

- **Vos droits sur les fichiers.** Vous devez disposer des droits nécessaires sur les fichiers que vous traitez, et respecter la loi de votre pays. Vous êtes responsable de l'usage que vous faites du programme.
- **Aucun contournement de protection.** Boost voices 5.1 ne fournit aucun moyen d'obtenir des œuvres, ni de contourner des mesures de protection ou de contrôle d'accès (DRM, chiffrement de disques ou de services de vidéo). Il traite seulement des fichiers que vous pouvez déjà lire.
- **Aucun droit de diffusion.** Exporter une nouvelle piste ne vous donne aucun droit de diffuser, de partager ou de mettre à disposition le fichier transformé. Les droits sur l'œuvre restent à leurs titulaires, et le but d'accessibilité du programme ne remplace pas leur autorisation quand elle est nécessaire.

Ces précisions portent sur les fichiers que vous traitez. Elles n'ajoutent aucune restriction à la licence du programme lui-même (voir [Licence](#licence)).

## Organisation du dépôt

| Dossier | Contenu |
|---|---|
| [`linux/`](linux/README.fr.md) | Le programme Linux (Rust + GTK 4), ses paquets `.deb` et AppImage, son manuel |
| [`windows/`](windows/README.fr.md) | Le programme Windows : moteur Rust, fenêtre C# WinUI 3, installeur NSIS, son manuel |
| `assets/` | L'icône, commune aux deux |
| `tools/` | Scripts de version et de publication, conversion du modèle (`tools/model/`), contrôle du code audio commun |
| `.github/workflows/` | Un seul workflow : tests et paquets des deux systèmes, puis une seule version publiée à la fusion d'une pull request de version |

La compilation de chaque version est expliquée dans [linux/README.fr.md](linux/README.fr.md) et [windows/README.fr.md](windows/README.fr.md) ; l'articulation des parties, dans [ARCHITECTURE.fr.md](ARCHITECTURE.fr.md).

## Documentation

- Manuel d'utilisation — Linux : [français](linux/docs/boost-voices-manual.html), [anglais](linux/docs/boost-voices-manual.en.html), [allemand](linux/docs/boost-voices-manual.de.html), [espagnol](linux/docs/boost-voices-manual.es.html) · Windows : [français](windows/docs/boost-voices-manual.html), [anglais](windows/docs/boost-voices-manual.en.html), [allemand](windows/docs/boost-voices-manual.de.html), [espagnol](windows/docs/boost-voices-manual.es.html)
- [Journal des modifications](CHANGELOG.fr.md)
- [Architecture](ARCHITECTURE.fr.md) · [Contexte du projet](PROJECT_CONTEXT.fr.md)
- [Contribuer](CONTRIBUTING.fr.md) · [Code de conduite](CODE_OF_CONDUCT.fr.md) · [Politique de sécurité](SECURITY.fr.md)

## Feuille de route

- Mesurer et ajuster la vitesse sur carte graphique avec de vraies vidéos (CUDA sous Linux, DirectML sous Windows).
- Captures d'écran de la fenêtre Windows.
- Choix de la carte graphique quand il y en a plusieurs.

Le [journal des modifications](CHANGELOG.fr.md) liste ce que chaque version a apporté.

## Contribuer

Les contributions sont les bienvenues : signalements de bugs, retours d'écoute sur de vraies vidéos, traductions, documentation et code. Lisez **[CONTRIBUTING.fr.md](CONTRIBUTING.fr.md)** avant d'ouvrir une Issue ou une Pull Request. En participant à ce projet, vous acceptez d'en respecter le [code de conduite](CODE_OF_CONDUCT.fr.md). Pour signaler un problème de sécurité, n'ouvrez pas d'Issue publique : suivez la [politique de sécurité](SECURITY.fr.md).

## Licence

Boost voices 5.1 est un logiciel libre, distribué sous la **licence publique générale GNU version 3** (GPL-3.0-only) : voir [LICENSE](LICENSE).

Le code de conduite est le Contributor Covenant 3.0 (CC BY-SA 4.0). Le modèle de séparation et ONNX Runtime sont sous licence MIT ; les versions d'ffmpeg fournies (BtbN) sont sous LGPL version 3.

## Remerciements

- Auteur : **Gilles MAGNEVILLE**. Conçu avec l'aide de Claude.ai (Anthropic).
- Modèle Bandit : K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023) ; poids Bandit Plus et code de [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/) ([versions BtbN](https://github.com/BtbN/FFmpeg-Builds)), [ONNX Runtime](https://onnxruntime.ai/), [ort](https://github.com/pykeio/ort), [gtk4-rs](https://gtk-rs.org/), [Windows App SDK / WinUI 3](https://learn.microsoft.com/windows/apps/windows-app-sdk/), [NSIS](https://nsis.sourceforge.io/).
