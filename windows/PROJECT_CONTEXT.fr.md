# Boost voices 5.1 pour Windows — Contexte du projet

🇬🇧 [English version](PROJECT_CONTEXT.md)

Ce document est la référence technique pour quiconque (humain ou IA) reprend
ce projet : ce que fait le programme, comment il est construit et empaqueté,
et les décisions déjà prises, avec leurs raisons. La façon dont les parties
communiquent est décrite dans [ARCHITECTURE.fr.md](ARCHITECTURE.fr.md). La
version Linux est un projet à part,
[boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux),
dont le [contexte du projet](https://github.com/gillesmagneville/boost-voices-5.1-linux/blob/main/PROJECT_CONTEXT.fr.md)
détaille le traitement audio.

---

## 1. Objet du logiciel

**Boost voices 5.1** rend les dialogues plus compréhensibles dans les bandes
son 5.1 des films. Il prend un film (MKV, MP4…) et écrit à côté un nouveau
fichier MKV, `Film [voix+].mkv`, avec une piste 5.1 supplémentaire (en
premier, par défaut) et l'image, les pistes son, les sous-titres et les
chapitres d'origine intacts.

Le traitement reprend, en un seul programme, une chaîne d'abord construite
à la main dans Audacity (macros `Voix-1`, `Voix-2`, `Voix-3` et script
`voix-tout.sh`) :

1. le canal **Centre** est extrait et rééchantillonné à 44,1 kHz ;
2. le modèle **Bandit Plus** sépare la voix de la musique et des effets
   (l'« ambiance ») ;
3. la **voix** passe par l'égaliseur de clarté (intensité réglable), une
   normalisation de sonie, un compresseur et un limiteur ; l'ambiance est
   remise à −12 dB (réglable) ;
4. les autres canaux baissent pendant les dialogues (**ducking**,
   l'algorithme de l'*Auto Duck* d'Audacity) ;
5. **chaque canal** passe par un limiteur de crête puis reçoit son **niveau
   final**, appliqué *après* tous les autres effets (exigence explicite) ;
6. les six canaux sont encodés (AC3 640 kb/s, E-AC3 ou FLAC) et assemblés
   avec les flux d'origine.

La séparation (l'étape lente) est faite une fois par film et conservée ; un
extrait de 30 secondes peut être calculé et comparé avant l'export.

---

## 2. Organisation des dossiers

```
engine/               le moteur (Rust) : modules audio communs avec Linux, commandes, événements JSON
engine/src/locales/   fr.rs, de.rs, es.rs (l'anglais est la clé), utilisés aussi par la fenêtre
app/BoostVoices/      la fenêtre (C#, WinUI 3, construite en code)
app/BoostVoices.Core/ lancement du moteur, événements, traductions, réglages (sans WinUI)
app/BoostVoices.Core.Tests/  tests console du cœur, avec le vrai moteur
installer/            installer.nsi (NSIS, quatre langues)
docs/                 boost-voices-manual.html (fr), .en/.de/.es.html
assets/icons/         l'icône (SVG + PNG), la même que sous Linux
tools/                fetch-runtime.sh, check-install.ps1, set-version.sh, release-notes.sh, draft-release.sh, model/ (conversion)
build-installer.sh    rassemble le programme et construit l'installeur (sous Linux)
.github/workflows/    build.yml : modèle, moteur, fenêtre, installeur, test d'installation, release brouillon
VERSION               la version (moteur, fenêtre, installeur, release)
```

---

## 3. Dépendances

### 3.1 Compilation

- Rust (version fixée dans `rust-toolchain.toml`) avec la cible
  `x86_64-pc-windows-gnu` et les compilateurs MinGW-w64 *posix* ; liaison
  statique.
- SDK .NET 10 (`global.json`) et Windows App SDK 2.5.1, sous Windows.
- NSIS (`makensis`), sous Linux.

### 3.2 Fournis avec le programme (`engine\`)

| Composant | Provenance | Licence |
|---|---|---|
| ONNX Runtime 1.24.4 + DirectML | paquet `onnxruntime-directml` de PyPI (SHA-256 de PyPI) | MIT |
| ffmpeg, ffprobe, ffplay 8.1 + DLL | BtbN `ffmpeg-n8.1-latest-win64-gpl-shared-8.1.zip` (leur `checksums.sha256`) | GPL |
| `bandit.onnx`, `bandit-fp16*.onnx` | release `model-bandit-plus-v3` de boost-voices-5.1-linux, sinon converti par la CI (`tools/model/`) | MIT |

---

## 4. Conventions de code

- `cargo fmt`, aucun avertissement ; `cargo test` doit passer (aller-retour
  STFT, limiteur, traductions du moteur *et* de la fenêtre, longueur du
  filtre d'égalisation…). Les tests du cœur
  (`dotnet run --project app/BoostVoices.Core.Tests`) doivent passer avec le
  vrai moteur.
- La fenêtre ne fait aucun traitement audio et ne contient aucune table de
  traduction : elle les demande au moteur.
- Traductions : le texte anglais est la clé (`t("…")`, `tf("… {n}", …)` en
  Rust, `_t.T("…", ("n", valeur))` en C#). Le français tutoie (comme
  Planche-Contact), l'allemand dit « Sie », l'espagnol « usted ».
- Documentation : fichiers `.md` en anglais (`X.md`) et en français
  (`X.fr.md`) ; le manuel en quatre langues. Tout changement visible va dans
  les deux CHANGELOG et, si besoin, dans les quatre manuels.

---

## 5. Décisions techniques prises

| Décision | Pourquoi |
|---|---|
| Moteur Rust + fenêtre C# WinUI 3 + installeur NSIS, construits par GitHub Actions | La structure de planche-contact-windows, demandée par l'utilisateur pour tous les programmes Windows de l'auteur |
| Le moteur reprend tels quels les modules audio de Linux | Même son sur les deux systèmes ; un seul endroit où corriger le traitement |
| Un processus par tâche, lignes JSON sur stdout, réponses sur stdin | La fenêtre reste réactive ; arrêter = arrêter le processus ; la question du repli sur le processeur (demandée par l'utilisateur) passe par stdin |
| Les traductions viennent du moteur (commande `strings`) | Une seule table pour le moteur et la fenêtre ; le test vérifie aussi les textes C# |
| La langue se choisit dans **☰ → Préférences**, jamais dans *À propos* | L'utilisateur a insisté : « ce n'est pas sa place du tout » |
| **DirectML** sous Windows, pas CUDA | Fonctionne sur toute carte DirectX 12 (NVIDIA, AMD, Intel) avec le seul pilote graphique : pas 3 Go de CUDA/cuDNN à télécharger, pas de question de licence NVIDIA. La GTX 1050 Ti de l'utilisateur gère DirectX 12 |
| ONNX Runtime **1.24.4** sous Windows (1.23.2 sous Linux) | La limite CUDA 13 qui bloque Linux en 1.23 ne concerne pas DirectML |
| ffmpeg en version « gpl-shared » | Environ 200 Mo pour ffmpeg + ffprobe + ffplay, contre environ 400 Mo pour trois exécutables statiques |
| Installation par utilisateur (`%LOCALAPPDATA%\Programs\BoostVoices51`), sans droits administrateur | Comme Planche-Contact pour Windows ; mises à jour et désinstallation restent simples |
| *Ouvrir avec* pour les fichiers vidéo plutôt qu'un menu contextuel | Les films se traitent un par un ; *Ouvrir avec* ne demande pas de serveur COM |
| La CI prépare une release **brouillon** à partir de `VERSION` sur main (ou d'un tag poussé) ; le mainteneur la publie | La publication crée le tag sur le commit construit et entièrement testé ; rien n'est public avant que le mainteneur l'ait essayé |
| **Méthode de travail de Planche-Contact** : une branche et une pull request par modification (titre Conventional Commits, fusionnée par le mainteneur), une pull request `release/X.Y.Z` par version, `tools/set-version.sh` met la version partout, la CI prépare une release **brouillon** que le mainteneur publie (voir `CONTRIBUTING.fr.md`) | Demandé par l'utilisateur (2026-12-21), pour travailler de la même façon sur tous ses projets ; chaque modification est relue avant `main`, et rien n'est publié avant que le mainteneur l'ait essayé. Claude ne pousse jamais sur `main`, ne fusionne jamais et ne publie jamais |
| Le modèle est téléchargé depuis la release Linux, sinon converti par la CI | Le même fichier de modèle sur les deux systèmes ; la CI fonctionne même quand le dépôt Linux est privé |
| GPL-3.0-only | Choix de l'utilisateur, comme pour les autres projets de l'auteur |

---

## 6. Limites connues

- La fenêtre n'a été compilée et lancée que par la CI (Windows Server 2025,
  sans carte graphique) : pas encore essayée sur un vrai PC avec un film.
- Vitesse de DirectML sur la GTX 1050 Ti de l'utilisateur pas encore mesurée.
- L'installeur n'est pas signé : SmartScreen avertit au premier lancement.
- Seules les pistes 5.1 sont traitées (ni 7.1, ni stéréo).

## 7. Feuille de route

- Essayer la release sur un vrai PC Windows ; mesurer la vitesse de DirectML.
- Captures d'écran de la fenêtre dans le README.
- Choix de la carte graphique quand il y en a plusieurs.
- Pistes 7.1.
