# Boost voices 5.1 — version Windows

🇬🇧 [English version](README.md) · [Retour au projet](../README.fr.md)

Ce qui est propre à Windows : l'installation, la carte graphique et la construction du programme et de son installeur. Ce que fait le programme, les liens de téléchargement et les documents communs avec Linux sont dans le [README principal](../README.fr.md) ; le dialogue entre la fenêtre et le moteur est décrit dans [ARCHITECTURE.fr.md](../ARCHITECTURE.fr.md#windows-windows).

## Installation

Depuis la page des [Releases](https://github.com/gillesmagneville/boost-voices-5.1/releases), téléchargez `boost-voices-X.Y.Z-setup.exe` (Windows 10 version 1809 ou ultérieure, ou Windows 11, 64 bits) et lancez-le : aucun droit administrateur n'est nécessaire, et tout est inclus (ffmpeg, ONNX Runtime avec DirectML, le modèle de séparation). Le programme apparaît ensuite dans le menu Démarrer (*Boost voices 5.1*) et dans le menu *Ouvrir avec* des fichiers vidéo.

L'installeur n'est pas signé : si SmartScreen affiche « Windows a protégé votre ordinateur », cliquez sur *Informations complémentaires*, puis *Exécuter quand même*. Son empreinte `.sha256` est sur la page de la version (`Get-FileHash boost-voices-X.Y.Z-setup.exe` dans PowerShell).

Pour désinstaller : *Paramètres › Applications › Applications installées › Boost voices 5.1 › Désinstaller*.

### Version portable

Pour l'utiliser sans l'installer, téléchargez `boost-voices-X.Y.Z-windows-portable.zip` sur la même page, décompressez-le où vous voulez (une clé USB aussi) et lancez `BoostVoices.exe` dans le dossier obtenu. C'est le même programme, sans entrée dans le menu Démarrer ni dans *Ouvrir avec* ; pour l'enlever, supprimez le dossier. Les réglages (`%APPDATA%\boost-voices`) et les fichiers de travail et journaux enregistrés (`%LOCALAPPDATA%\boost-voices`) sont aux mêmes endroits que pour la version installée.

## Carte graphique

La séparation passe par **DirectML** sur toute carte graphique DirectX 12 (NVIDIA, AMD, Intel), sans rien installer d'autre que le pilote graphique. Sans carte utilisable, le programme prévient, estime la durée et propose de continuer sur le processeur. Gain attendu selon la génération : [Quelle carte graphique ?](../README.fr.md#quelle-carte-graphique-)

## Compiler depuis les sources

Le moteur se compile sous Linux (ou WSL), la fenêtre sous Windows : les outils de compilation WinUI ne fonctionnent que sous Windows. Le workflow GitHub Actions fait tout à chaque pull request ; son artefact *boost-voices-folder* est le programme complet, et son artefact *windows-installer* l'installeur et le zip portable.

**Le moteur** (Ubuntu / Debian, dans ce dossier `windows/`) :

```bash
sudo apt install gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix nsis
rustup target add x86_64-pc-windows-gnu
cargo test --locked                                   # tests, sous Linux
cargo build --release --locked --target x86_64-pc-windows-gnu
```

**La fenêtre** (Windows, SDK .NET 10, dans `windows\`) :

```powershell
dotnet run -c Release --project app/BoostVoices.Core.Tests
dotnet publish app/BoostVoices -c Release -r win-x64 -p:Platform=x64 -o publish
```

**L'installeur** (de retour sous Linux, avec le dossier `publish`) :

```bash
./build-installer.sh --app publish        # compile le moteur, récupère le runtime, construit dist/boost-voices-X.Y.Z-setup.exe et le zip portable
```

`tools/fetch-runtime.sh` télécharge ONNX Runtime avec DirectML, ffmpeg et le modèle, et vérifie leurs SHA-256 (cache : `~/.cache/boost-voices-build` ; `BANDIT_ONNX=/chemin/bandit.onnx` utilise un modèle local). Le modèle peut aussi être converti avec `../tools/model/convert_model.sh` (nécessite PyTorch). La version est le fichier `VERSION` à la racine du dépôt.

## Dans ce dossier

| Chemin | Contenu |
|---|---|
| `engine/` | Le moteur (Rust) : commandes, événements JSON, et les modules audio communs avec Linux |
| `engine/src/locales/` | Traductions : `fr.rs`, `de.rs`, `es.rs` (l'anglais sert de clé), utilisées aussi par la fenêtre |
| `app/` | La fenêtre (C#, WinUI 3) : `BoostVoices`, `BoostVoices.Core`, `BoostVoices.Core.Tests` |
| `installer/` | `installer.nsi` (NSIS, quatre langues) |
| `docs/` | Le manuel d'utilisation : [français](docs/boost-voices-manual.html), [anglais](docs/boost-voices-manual.en.html), [allemand](docs/boost-voices-manual.de.html), [espagnol](docs/boost-voices-manual.es.html) |
| `tools/` | `fetch-runtime.sh` (ONNX Runtime, ffmpeg, modèle), `check-install.ps1` (test d'installation), `check-advanced-settings.ps1` (infobulles et taille des réglages avancés), `check-layout.ps1` (tous les réglages de la fenêtre principale visibles sans défiler), `check-lock.ps1` (réglages verrouillés, nettoyage à la fermeture) |
| `build-installer.sh` | L'installeur |
| [`CHANGELOG.fr.md`](CHANGELOG.fr.md) | Historique de la version Windows jusqu'à la 1.2.1 (depuis la 1.3.0 : [`../CHANGELOG.fr.md`](../CHANGELOG.fr.md)) |
