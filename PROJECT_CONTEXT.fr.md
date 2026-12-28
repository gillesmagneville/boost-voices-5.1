# Boost voices 5.1 — Contexte du projet

🇬🇧 [English version](PROJECT_CONTEXT.md)

Ce document est la référence technique pour quiconque (humain ou IA) reprend
ce projet : ce que fait le programme, comment il est construit et empaqueté
sous Linux et Windows, et les décisions déjà prises, avec leurs raisons.
L'articulation des parties, fichier par fichier, est dans
[ARCHITECTURE.fr.md](ARCHITECTURE.fr.md) ; la compilation de chaque version
est expliquée dans [linux/README.fr.md](linux/README.fr.md) et
[windows/README.fr.md](windows/README.fr.md).

---

## 1. Objet du logiciel

**Boost voices 5.1** rend les dialogues plus faciles à comprendre dans les
pistes son 5.1 des vidéos et des enregistrements sonores. Il prend un fichier (MKV, MP4…) et écrit à côté un
nouveau fichier, `Vidéo [voix+].mkv`, avec une piste supplémentaire (en
premier, par défaut ; en 5.1, sauf si l'utilisateur demande de la stéréo ou
du 7.1) et la vidéo, les pistes audio, les sous-titres et les chapitres
d'origine intacts. L'utilisateur peut choisir un autre format de fichier
(MP4, MOV ; FLAC, WAV, M4A, OGG, MP3 pour un son), qui peut garder moins de
choses : le programme dit alors ce qui est perdu.
Les sous-titres forcés dans la langue de l'interface deviennent la première
piste de sous-titres (par défaut + forcés) ; l'utilisateur choisit de garder
ou non les autres. Il peut enregistrer les réglages actuels comme réglages
par défaut (`defaults.json`, à côté de `settings.json`) : le programme démarre
ensuite avec eux, quels que soient les derniers utilisés.

Le traitement reprend, dans un seul programme, une chaîne d'abord montée à
la main dans Audacity (macros `Voix-1-export-centre`,
`Voix-2-import-et-traitement`, `Voix-3-niveaux` et script `voix-tout.sh`) :

1. le canal **Centre** est extrait et rééchantillonné à 44,1 kHz ;
2. le modèle **Bandit Plus** (séparation de sources pour le cinéma : voix /
   musique / effets) isole la voix ; musique + effets forment « l'ambiance » ;
3. la **voix** passe par l'égaliseur de clarté (intensité réglable),
   l'équilibre de ses répliques faibles et fortes (`balance.rs`, désactivé par défaut), une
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
6. les pistes sont ramenées au nombre de canaux demandé (`Mixer`) et encodées (AC3 par défaut, E-AC3, FLAC ; débit de la
   piste traitée par défaut, ou 640 ou 448 kb/s) et
   multiplexées avec les flux d'origine.

Les pistes stéréo et mono reçoivent une **pseudo-5.1** (voir §6). Un extrait
(5 à 600 s, `excerpt_seconds`) peut être calculé avec les réglages du moment
et écouté (*Original* / *Traité*), ou exporté comme le serait le fichier entier,
dans `<nom>-test-voix-<durée>`. Écouter ou exporter un extrait ne verrouille
jamais les réglages : c'est ainsi qu'on les juge avant le traitement complet. La séparation (l'étape lente) n'est
faite qu'une fois par fichier et mise en cache ; tout ce qui suit est rapide.

Le programme existe pour **Linux** (un exécutable Rust avec une fenêtre
GTK 4 et une ligne de commande, `.deb` et AppImage) et pour **Windows** (un
moteur Rust piloté par une fenêtre C# WinUI 3, installeur NSIS). Les deux
exécutent **le même code audio** et partagent **un seul numéro de version et
une seule publication**.

---

## 2. Dépôt et publication

Jusqu'à la 1.2.x, Linux et Windows étaient deux dépôts,
boost-voices-5.1-linux et boost-voices-5.1-windows. Ils ont été réunis dans
celui-ci pour la 1.3.0 (2026-12-21), avec leur historique git (chacun dans
son dossier, `linux/` et `windows/`). L'organisation est décrite dans
[ARCHITECTURE.fr.md](ARCHITECTURE.fr.md#le-dépôt).

- `VERSION` à la racine est la version des deux systèmes ;
  `tools/set-version.sh` l'écrit partout (les deux paquets Cargo et leurs
  verrous, les README, les métadonnées AppStream, les CHANGELOG) et
  `--check` le vérifie.
- Un seul workflow (`.github/workflows/build.yml`) compile et teste les deux
  systèmes à chaque pull request ; la fusion d'une pull request
  `release: X.Y.Z` publie ensuite **une seule version** avec le `.deb`,
  l'AppImage, l'installeur Windows et le zip portable. Une fusion ordinaire ne
  publie rien et ne reconstruit rien (`tools/needs-full-build.sh`) : elle
  entretient seulement les caches dont se servent les pull requests suivantes.
- `tools/check-shared-code.sh` vérifie que les modules audio sont identiques
  dans `linux/src/` et `windows/engine/src/`.

---

## 3. Le modèle

`tools/model/convert_model.sh` télécharge les poids **Bandit Plus (DnR)** de
[Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training)
(version v.1.0.3, code au commit 629c103b) et `tools/model/export_onnx.py`
les exporte en ONNX :

- les opérations sur nombres complexes sont réécrites avec des tenseurs
  réels ; STFT et iSTFT sont sorties du modèle (faites en Rust) ;
- entrée `spec` (1, 1, 1025, 517, 2), sortie `stems` (1, 3, 1, 1025, 517, 2)
  — **tailles fixes**, puis simplification par `onnxsim` (11 715 → 3 350
  nœuds) ;
- `tools/model/make_fp16.py` produit les variantes fp16 (`bandit-fp16.onnx`,
  `bandit-fp16-gru32.onnx`) ;
- `tools/model/verify_onnx.py` compare à PyTorch (écart d'environ −60 dB ;
  −104 dB entre les exports dynamique et statique).

Le modèle est publié une fois dans la release `model-bandit-plus-v3` par la
CI, et téléchargé par les scripts de construction des deux systèmes
(empreinte vérifiée ; tant que cette release est inaccessible, depuis la
même release de l'ancien dépôt boost-voices-5.1-linux).

---

## 4. Dépendances

| | Linux | Windows |
|---|---|---|
| Construction | Rust 2024, `libgtk-4-dev` (GTK ≥ 4.12), `fpm`, `patchelf`/`binutils`/`curl` | Rust (fixé dans `windows/rust-toolchain.toml`) pour `x86_64-pc-windows-gnu` avec MinGW-w64 *posix* ; SDK .NET 10 et Windows App SDK sous Windows ; NSIS sous Linux |
| ONNX Runtime | 1.23.2 avec CUDA 12 (wheel `onnxruntime-gpu`), livré | 1.24.4 avec DirectML (wheel `onnxruntime-directml`), livré |
| ffmpeg | dépendance du `.deb` ; version statique BtbN n8.1 « lgpl » dans l'AppImage | BtbN 8.1 « lgpl-shared », livré |
| Carte graphique | NVIDIA, CUDA 12 + cuDNN 9 *non* livrés (≈ 3 Go) : cherchés dans `BOOST_VOICES_CUDA_DIRS`, à côté du programme, `~/.local/share/boost-voices/cuda`, `~/.audacity-data/voix-centre/venv`, `~/.local/lib/python3.*`, `/usr/local/cuda/lib64`, `/usr/lib/x86_64-linux-gnu` | toute carte DirectX 12, rien à installer d'autre que le pilote |

Crates : `ort` (2.0.0-rc.15, `load-dynamic`), `realfft`, `serde`, `chrono`,
`directories`, `anyhow` ; `gtk4` sous Linux.

---

## 5. Conventions de code

- `cargo fmt`, aucun avertissement ; `cargo test` doit passer sur les deux
  systèmes (aller-retour STFT, limiteur, traductions, longueur du filtre
  d'égalisation…), ainsi que les tests du cœur Windows
  (`dotnet run --project app/BoostVoices.Core.Tests`) avec le vrai moteur.
- Les commentaires expliquent le *pourquoi*, surtout pour les choix audio.
- La fenêtre ne fait jamais de traitement audio elle-même. Sous Linux, elle
  construit un `Job` et lance le traitement sur un fil, en lisant un
  `Progress` partagé ; sous Windows, elle lance le moteur et lit ses
  événements JSON.
- Les étapes sont journalisées avec `begin_step` / `end_step` (« ▶ étape… »,
  « ✔ étape : h:mm:ss ») ; les lignes du journal portent la date et l'heure locales.
- **Traductions** : le texte anglais du source sert de clé (`t("Quit")`,
  `tf("{n} spoken passages", &[("n", &n)])`, `_t.T("…")` en C#) ; tables
  dans `locales/{fr,de,es}.rs`. Langue : `--language`, sinon
  *☰ → Préférences*, sinon la langue du système ; anglais si elle n'existe
  pas, avec un avertissement au démarrage. Le test
  `every_text_is_translated` vérifie la complétude, les paramètres et les
  entrées inutilisées ; `no_text_escapes_the_translation` trouve les
  textes écrits sans `t(…)`. Vouvoiement dans toutes les langues (décision
  de l'utilisateur, 2026-12-25) : « vous », « Sie », « usted ».
- **Documentation** : fichiers `.md` en anglais (`X.md`) et en français
  (`X.fr.md`) ; documents communs à la racine, ce qui ne concerne qu'un
  système dans son dossier ; le manuel de chaque système en quatre langues.
  Tout changement visible par l'utilisateur va dans les deux CHANGELOG et,
  s'il y a lieu, dans les manuels.

---

## 6. Décisions techniques prises

### 6.1 Les deux systèmes

| Décision | Pourquoi |
|---|---|
| Rust, pas de Python | Demande explicite de l'utilisateur : un seul programme, portable sous Windows, sans installer Python ni PyTorch |
| **Un seul dépôt, une seule version, une seule publication** pour Linux et Windows (1.3.0) | Demandé par l'utilisateur (2026-12-21) : le code audio est commun, les deux dépôts devaient être tenus à jour à la main et leurs numéros de version s'étaient écartés (Linux 1.2.3, Windows 1.2.1) |
| Les modules audio sont les mêmes fichiers sur les deux systèmes, vérifiés par la CI | Même son sur les deux systèmes ; une correction se fait une fois, dans une seule pull request |
| Interface dans le style de Planche-Contact (onglets *Traitement* / *Aide* / *À propos*, menu ☰) | Demandée par l'utilisateur, pour être cohérente avec les autres programmes de l'auteur. L'interface egui de la 0.1.0 a été jugée trop austère |
| La langue se choisit dans **☰ → Préférences**, jamais dans *À propos* | L'utilisateur a insisté : « ce n'est pas sa place du tout » |
| Le modèle est exporté avec des **tailles fixes** et simplifié par `onnxsim` | Avec des tailles dynamiques, CUDA passait l'essentiel de son temps dans des milliers de petites opérations de forme : un fichier prenait plus de 3 heures sur une GTX 1050 Ti, environ 3 fois plus que le script PyTorch. Tailles fixes : 3 350 nœuds au lieu de 11 715 |
| Le modèle tourne sur son propre fil, avec des canaux de capacité 1 | Le bloc suivant (STFT) est préparé pendant que la carte graphique calcule ; les deux canaux sont libérés en cas de sortie anticipée pour éviter un blocage |
| **Précision du modèle choisie par un test de vitesse** sur chaque carte graphique (fp32, fp16, fp16 avec GRU en fp32), mémorisée dans `speed-test.txt` | Le fp16 est bien plus rapide sur les cartes récentes, mais son calcul est très lent sur les cartes Pascal (GTX 10xx) ; seule une mesure sur la machine le dit. Même son (écart inférieur à −60 dB). DirectML peut refuser une variante (fp16 avec GRU en fp32 sur la Titan X Pascal : `0x80070057`) : elle est écartée. `separate.rs` redemande à Windows le texte de ces erreurs, car `ort` perd les accents (« \<decode error> ») |
| **Le modèle fourni avec le programme est toujours utilisé** ; son chemin n'est pas enregistré dans les réglages | Jusqu'à la 1.6, un chemin enregistré pouvait désigner une ancienne copie sans les variantes fp16, et le test de vitesse était sauté sans rien dire. Seules la ligne de commande (`--model`) et `BOOST_VOICES_MODEL` en choisissent un autre |
| Si la séparation devait tourner sur le processeur, demander d'abord (dialogue avec la raison et une estimation) | Demandé par l'utilisateur : le processeur est environ 10 fois plus lent ; la ligne de commande répond oui |
| **Chaque bloc est monté à +6 dBFS (RMS) avant le modèle**, puis divisé par le même gain (`model_gain`, 2.3.0) | Constaté avec des voix de synthèse : au-dessous d'environ −33 dBFS, le modèle ne rendait aucune voix ; le même son, 18 dB plus fort, la donnait entière. Sans doute la constante ajoutée dans ses couches de normalisation, qui l'emporte sur un spectre faible. Les blocs forts donnent le même résultat ; pas plus haut, sinon le fp16 déborderait |
| **Équilibre des voix réplique par réplique** (`balance.rs`, 2.3.0), avant le compresseur et sur la voix séparée seulement ; part de l'écart en %, ±10 dB au plus ; **0 % par défaut** | Demande de l'utilisateur (2026-12-25) : comprendre les chuchotements et adoucir les cris, mais garder une dynamique. Un compresseur suit les syllabes, pas les répliques. Sur la voix seule, sinon l'ambiance du Centre monterait et descendrait avec elle. Désactivé par défaut, pour que le son des fichiers ne change pas sans que l'utilisateur en ait jugé sur un extrait |
| Deux parts, `raise_quiet` et `lower_loud`, au lieu d'une | Retour de l'utilisateur (2026-12-27, sur la 2.2.1) : les voix fortes devraient rester un peu plus fortes, les faibles être plus hautes. Le compresseur retire déjà l'essentiel des cris (11 dB au-dessus d'un dialogue ordinaire dans le fichier d'essai, 4 après lui) |
| Le « pompage » vient surtout du compresseur : à 3:1 et 250 ms, son gain varie d'environ 8 dB dans une réplique ; à 2:1 et 500 ms, de 6 dB et 40 % plus lentement. Le relâchement seul change peu de chose | Mesuré sur des voix de synthèse (2026-12-27) |
| Le niveau habituel des voix est la **médiane** sur la durée de parole, pas une moyenne | Une moyenne suivrait les cris, et toutes les répliques ordinaires seraient alors remontées |
| Avant la séparation du fichier entier, un extrait prend le niveau de ses voix sur **24 échantillons de 6 s répartis dans le fichier** (`sample_film_level`, `niveau-film.json`, une fois par fichier) | Mesurée sur elle-même, une scène chuchotée était amenée au niveau d'un dialogue ordinaire : ni l'équilibre ni le niveau réel de la scène ne pouvaient se juger sur un extrait |
| **Analyser et régler** (`analysis.rs`, 2.4.0) : facultatif, sur 60 échantillons de 6 s au plus ; le programme propose, l'utilisateur accepte ou non | Demandé par l'utilisateur (2026-12-27) pour les personnes qui ne sont expertes ni en informatique ni en acoustique. Facultatif, car cela prend du temps. Ce qui dépend de l'installation (canaux, formats) n'est pas touché |
| Ses objectifs sont des écarts de niveau à l'intérieur du fichier, pas les réglages personnels de l'utilisateur : ambiance 14 LU sous les voix pour les trois quarts des dialogues ; fichier entier au plus 5 LU au-dessus de ses dialogues ; répliques faibles au plus 6 dB sous le niveau habituel | Demandé par l'utilisateur : une « moyenne » précise pour une écoute neutre. 10 LU au moins sur de la musique, plus 4 LU préférés par les auditeurs non professionnels : Torcoli et al., JAES 67-12 (2019). 5 LU : EBU R 128 s4. Les 6 dB sont notre propre choix |
| Compresseur proposé à 2:1 et 500 ms, pause du ducking 2,5 s et remontée 1 s, alors que les valeurs d'origine restent 3:1, 250 ms, 1,5 s et 0,5 s | Moins de pompage dans les mesures ci-dessus. À revoir après l'écoute de la 2.3.0 par l'utilisateur sur un vrai film |
| Les niveaux après traitement sont prévus par le calcul (`Forecast`), sans rendu | Traiter chaque réglage candidat prendrait des minutes. Vérifié sur de vrais exports de fichiers synthétiques (voir la pull request) |
| **L'égaliseur de clarté ne s'applique qu'à la voix séparée**, avec un réglage d'intensité (50 % par défaut) | Appliqué à tout le Centre (comme dans les macros), il retirait aussi les graves de l'ambiance ; avec le ducking des autres pistes riches en graves, le résultat paraissait « plus aigu ». Des sons de test ont montré qu'aucune hauteur ne change |
| Toute lecture du son du film commence par `ON_TIME` (`aresample=async=1:min_comp=0.005:max_soft_comp=0.06:comp_duration=1:min_hard_comp=0.06:first_pts=0`), à la fréquence de la piste ; `extraction.ok` contient `v2` | Des échantillons bruts ne portent pas de temps : un départ tardif (1 s signalée sur un vrai film, 2026-12-28) ou un trou était perdu, et la nouvelle piste sortait en avance sur l'image. Le Centre et les autres canaux sont lus séparément : il leur faut le même filtre pour rester ensemble. Les fichiers de travail sans `v2` sont vérifiés, et séparés à nouveau s'ils étaient décalés. Les petites corrections par la vitesse servent aux pistes étirées dans mkvtoolnix : ajouter seulement du silence les gardait calées, mais avec plusieurs coupures par seconde |
| Égaliseur = `firequalizer` avec un point tous les 1/6 d'octave, paliers plats réduits à leurs extrémités | `scale=loglog` ne donnait pas la courbe voulue ; ffmpeg 8 refuse les expressions de plus d'une centaine d'entrées |
| `aformat` sur les deux branches avant `amerge` | Sans lui, ffmpeg échouait avec « Error reinitializing filters » une fois l'égaliseur sur une seule branche |
| Gains de sonie mesurés une fois sur tout le fichier et mis en cache (`sonie.txt`, clé = réglages) | Deux passes ebur128 complètes ; l'extrait utilise ensuite les mêmes gains que l'export |
| Niveaux finaux appliqués après le ducking et le limiteur | Exigence explicite : « le niveau de toutes les pistes en fin de traitement (après application de tous les effets, ducking, limiteur, etc.) doit être réglable » |
| **Un fichier, un seul jeu de réglages** : dès *Lancer l'export*, tous les réglages sont verrouillés jusqu'au nettoyage des fichiers de travail, et repris à la réouverture du fichier (`work.rs`, `run.json`) | Demande de l'utilisateur (2026-12-25) : un fichier traité en plusieurs fois doit sonner de la même façon du début à la fin. Changer un seul niveau oblige donc à recommencer, séparation comprise : les réglages se jugent sur un extrait, qui ne verrouille rien. Le programme n'est pas un éditeur de son |
| Pas de bouton *Préparer* : l'export sépare lui-même les voix, et reprend une séparation déjà commencée | Décidé par l'utilisateur (2026-12-25) pour la 2.1.0 : avec les réglages verrouillés, séparer sans exporter ne servait presque plus à rien et prêtait à confusion. Les fichiers de travail laissés par un ancien *Préparer* servent à l'export |
| **Nettoyage proposé à la fermeture**, fichier par fichier ; fichiers exportés cochés d'avance, traitements inachevés non | Demande de l'utilisateur (2026-12-25) : plusieurs Go par fichier étaient facilement oubliés. Seuls les dossiers créés par le programme sont supprimés |
| **☰ › *Fichiers de travail…*** : la même liste à tout moment, avec *Tout nettoyer* après confirmation ; un fichier en cours de traitement est verrouillé par le système (`in-use.lock`) et refusé | Demande de l'utilisateur (2026-12-25), anciens fichiers de travail compris. Le verrou protège aussi un fichier traité par une autre fenêtre, et disparaît de lui-même si le programme plante. Le dossier de travail d'origine est listé à côté de celui choisi |
| Dossier de travail choisi dans une boîte de dialogue, jamais tapé ; chemin du modèle affiché en lecture seule | Demande de l'utilisateur (2026-12-25) |
| **Fichiers stéréo et mono : pseudo-5.1** (`upmix_graph`) : avant = original moins la voix séparée, arrière = différence G−D + un peu d'ambiance retardées de 15 à 30 ms, LFE = graves < 120 Hz ; Centre = voix seule | Demandé par l'utilisateur (1.1.0) pour les fichiers sans 5.1. Retirer la voix évite de l'entendre deux fois |
| **L'extension du fichier produit décide de son format** ; les réglages `video_format` / `sound_format` donnent seulement le nom par défaut et retiennent le dernier choix | Une seule vérité, que le format soit choisi dans la liste, tapé ou donné à `--out` |
| **Le format du fichier n'est pas verrouillé** avec les autres réglages ; le nombre de canaux et le format audio le sont | L'utilisateur veut un fichier = un jeu de réglages, pour un son homogène. Le format du fichier ne touche pas au traitement du son, et le fichier produit pouvait déjà être changé |
| **Les noms et les langues des pistes ne sont pas verrouillés** et ne sont pas des réglages : ils appartiennent au fichier (`Job::tracks`, gardés dans `run.json`) | Demandé par l'utilisateur (2.2.0). Ils ne touchent pas au son : un nom à corriger ne doit pas coûter une nouvelle séparation. Une fenêtre à part évite de faire défiler la fenêtre principale |
| En MP4 et en MOV, le nom est écrit deux fois : `title` et `handler_name` (255 octets au plus) | ffmpeg écrit le premier dans un champ qu'il ne relit pas lui-même, pas plus que les lecteurs qui s'appuient sur lui ; le second est celui qu'ils montrent (vérifié avec ffmpeg 6.1 et 8.1) |
| Pas de nom de piste en FLAC, WAV, M4A, OGG et MP3 | ffmpeg y donne le nom au fichier, ou le perd |
| **Canaux** : 5.1 par défaut, comme avant ; comme l'original, stéréo, 7.1 (`Channels`) | Demandé par l'utilisateur (2.0.0) : la plupart des bandes son sont en stéréo, et beaucoup de gens n'ont pas de home cinéma |
| Réduction faite par le programme (`Mixer`), après le ducking et les niveaux finaux : Centre et arrière à −3 dB de chaque côté, pas de LFE, puis un limiteur. D'une pseudo-5.1, l'arrière est laissé de côté | La réduction automatique d'ffmpeg baisse tout pour éviter la saturation. L'arrière simulé est une copie retardée : ajouté à l'avant, il colorerait le son |
| 7.1 fait à partir du 5.1 : les côtés et l'arrière reçoivent chacun l'arrière à −3 dB ; le manuel et l'infobulle disent qu'il n'apporte rien de plus | Même puissance qu'en 5.1 ; il n'est pas présenté comme un vrai 7.1 |
| 7.1 écrit en FLAC, en AAC dans un MOV | Les encodeurs AC3 et E-AC3 d'ffmpeg s'arrêtent au 5.1. Un MOV n'accepte pas le FLAC, et le PCM 7.1 y est relu avec les côtés et l'arrière échangés (vérifié) |
| Le format est essayé sur une seconde du fichier avant la séparation (`check_format`) | Une image qu'un MP4 ne peut pas contenir (VP8…) ne doit pas se découvrir après des heures de calcul |
| **Méthode de travail de Planche-Contact** : une branche et une pull request par modification (titre Conventional Commits, fusionnée par le mainteneur), une pull request `release/X.Y.Z` par version, dont la fusion fait **publier** la version par la CI (voir `CONTRIBUTING.fr.md`) | Demandé par l'utilisateur (2026-12-21) ; chaque modification est relue avant `main`. Claude ne pousse jamais sur `main`, ne fusionne jamais et ne publie jamais |
| **Versions publiées automatiquement** après la fusion de la pull request `release: X.Y.Z`, sans essai préalable d'un brouillon | Demandé par l'utilisateur (2026-12-25), à la place du brouillon publié à la main. Si une version est défectueuse, le mainteneur la supprime et signale le problème ; la correction reçoit un nouveau numéro de version |
| GPL-3.0-only | Choix de l'utilisateur, comme pour ses autres projets |
| Le journal n'est jamais enregistré tout seul : une fenêtre le propose après chaque traitement (terminé, échoué ou arrêté) ; après des extraits, seulement quand leur journal va être perdu | Décidé par l'utilisateur (2026-12-25). On écoute un extrait de nombreuses fois de suite : une question à chaque fois gênerait |
| Journaux enregistrés hors du dossier de travail, et tous les réglages écrits au début de chaque tâche | Ils doivent survivre au nettoyage ; ils servent à retrouver de bons réglages et à chercher les problèmes |

### 6.2 Linux

| Décision | Pourquoi |
|---|---|
| Fenêtre GTK 4 + ligne de commande dans un seul exécutable | La fenêtre pour l'usage courant, `--cli` pour les scripts ; les deux appellent le même traitement |
| Fenêtre principale en trois colonnes, plus large que haute ; la troisième passe dessous quand la fenêtre est étroite | Demandé par l'utilisateur (2026-12-25) : tous les réglages principaux visibles sans défiler quand l'écran le permet. Un nouveau réglage va dans la colonne dont il relève, et `windows/tools/check-layout.ps1` vérifie que rien ne défile en 1920 × 1080 |
| ONNX Runtime **1.23.2** | Construite pour CUDA 12, avec du code pour les cartes à partir de Pascal (*compute capability* 6.0, GTX 10xx) : pas pour les GTX 900. La carte de l'utilisateur est une GTX 1050 Ti ; CUDA 13 abandonne Pascal. Avant de changer de version, vérifier les architectures contenues dans `libonnxruntime_providers_cuda.so` |
| cuDNN **9.10** dans la commande `pip` des documents | cuDNN 9.11 et les suivantes ne contiennent plus le code des cartes antérieures à Turing : avec `==9.*`, une GTX 10xx ne fonctionnerait plus |
| Cartes graphiques décrites par génération, sans chiffre, en séparant « essayé » et « attendu » | Seules la GTX 1050 Ti (Linux, CUDA) et la Titan X Pascal (Windows, DirectML) ont été mesurées ; fp32 est retenu sur les deux ; mettre à jour le tableau du README et les manuels quand une autre carte est essayée |
| Bibliothèques CUDA cherchées dans les environnements Python ; CUDA et cuDNN non livrés | Les utilisateurs de l'ancienne chaîne Audacity les ont déjà (venv PyTorch) ; environ 3 Go et conditions de licence NVIDIA ; le README donne une commande `pip` à lancer une fois |
| Paquets : `.deb` (fpm) et AppImage (quick-sharun), scripts repris de Planche-Contact | Même système de construction que les autres projets de l'auteur ; `build-deb.sh --no-version-change --yes` dans la CI |
| La version est compilée dans le programme (`BOOST_VOICES_VERSION`, sinon `VERSION`) | Le paquet peut porter la version en cours de construction |
| Sélecteur de fichier = `GtkFileChooserDialog` interne, vignettes faites avec ffmpeg (`thumbs.rs`), contournement des vignettes de GTK 4.22 | Le dialogue du portail ouvrait le premier fichier sur Espace dans la recherche ; le sélecteur GTK ne fait jamais de vignettes ; GTK 4.22 lit les vignettes PNG comme du SVG |

### 6.3 Windows

| Décision | Pourquoi |
|---|---|
| Moteur Rust + fenêtre C# WinUI 3 + installeur NSIS | La structure de planche-contact-windows, demandée par l'utilisateur pour tous les programmes Windows de l'auteur |
| Un processus moteur par tâche, lignes JSON sur stdout, réponses sur stdin | La fenêtre reste réactive ; arrêter = arrêter le processus ; la question du repli sur le processeur passe par stdin |
| Les traductions viennent du moteur (commande `strings`) | Une seule table pour le moteur et la fenêtre ; le test vérifie aussi les textes C#. `EngineRunner` ajoute `--system-language` à chaque commande : sans elle, le moteur ne peut pas connaître la langue de Windows et répondait à `info` en anglais (corrigé en 2.2.1) |
| **DirectML**, pas CUDA ; ONNX Runtime **1.24.4** | Fonctionne sur toute carte DirectX 12 (NVIDIA, AMD, Intel) avec le seul pilote graphique ; la limite CUDA 13 de Linux ne concerne pas DirectML |
| ffmpeg en version « lgpl », sur les deux systèmes | Les versions « gpl » contiennent libdvdcss (déchiffrement des DVD), que le programme ne doit pas livrer ; `tools/check-no-dvdcss.sh` arrête la construction si elle revient. Mêmes décodeurs et filtres pour notre usage ; si les fichiers de BtbN manquent, notre copie dans la release `ffmpeg-n8.1-lgpl` |
| ffmpeg en version « shared » sous Windows | Environ 200 Mo pour ffmpeg + ffprobe + ffplay, contre environ 400 Mo pour trois exécutables statiques |
| Installation par utilisateur (`%LOCALAPPDATA%\Programs\BoostVoices51`), sans droits administrateur ; *Ouvrir avec* pour les fichiers vidéo | Comme Planche-Contact pour Windows ; mises à jour et désinstallation restent simples ; *Ouvrir avec* ne demande pas de serveur COM |

---

## 7. Limites connues

- Linux : l'AppImage fait tourner ONNX Runtime avec sa propre glibc ; les
  bibliothèques CUDA du système ou d'un venv y sont chargées.
- Windows : essayé avec un fichier sur une seule carte, une Titan X Pascal
  dédiée à une machine virtuelle ; ni AMD ni Intel n'ont été essayées ;
  l'installeur n'est pas signé (SmartScreen avertit au premier lancement).
- Le modèle de séparation a été entraîné sur des bandes son anglaises (DnR) ;
  il fonctionne sur d'autres langues mais n'a pas été évalué
  systématiquement.
- Les pistes 7.1 sont traitées si leur disposition est la plus courante
  (côtés + arrière) ; les autres dispositions à 7 ou 8 canaux ne sont pas
  proposées.
- Le MP4 et le MOV ne contiennent ni sous-titres faits d'images, ni pistes
  TrueHD, ni pièces jointes ; le MOV ne signale pas les sous-titres forcés et
  ne connaît pas toutes les langues. Certains lecteurs ne montrent pas les noms
  des pistes du MP4 et du MOV.

## 8. Feuille de route

- Mesurer et ajuster la vitesse sur carte graphique, sur de vraies vidéos
  (CUDA et DirectML).
- Essayer la version Windows sur un vrai PC ; captures d'écran de la fenêtre
  Windows.
- Éventuellement une seule crate Rust pour les modules audio, utilisée par
  `linux/` et `windows/engine/`, au lieu de deux copies identiques.
- Choix de la carte graphique quand il y en a plusieurs.
