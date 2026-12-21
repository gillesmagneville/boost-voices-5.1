# Journal des modifications — version Linux, jusqu'à la 1.2.3

🇬🇧 [English version](CHANGELOG.md)

Historique de la version Linux lorsqu'elle était un projet à part (boost-voices-5.1-linux). **Depuis la 1.3.0, les modifications des deux systèmes sont dans le [journal](../CHANGELOG.fr.md) à la racine du dépôt.**

## [1.2.3] - 2026-12-21

### Corrigé

- **Cases vides dans la boîte de choix du film sous Ubuntu 26.04.** GTK 4.22 lit toutes les vignettes de sa boîte de choix comme des images SVG : un film qui a une vignette (PNG) donnait une case vide, sans même une icône ; la 1.2.2, qui fabriquait les vignettes manquantes, aggravait la chose. Reproduit avec le GTK 4.22.2 d'Ubuntu 26.04, aussi dans un simple programme GTK. En attendant une correction de GTK, le programme remplace l'image de chaque vignette affichée par le fichier PNG lu correctement (seulement avec GTK 4.21 ou plus récent). La correction de la barre d'espace de la 1.2.1 fonctionne toujours avec GTK 4.22.

## [1.2.2] - 2026-12-21

### Corrigé

- **Vignettes dans la boîte de choix du film.** La boîte de choix propre au programme (version 1.2.1) affiche les vignettes qu'elle trouve dans le cache de vignettes du bureau mais, contrairement à celle du système, n'en fabriquait aucune : les films d'un dossier jamais ouvert dans Fichiers apparaissaient sans vignette. Les vignettes manquantes des films du dossier affiché sont maintenant fabriquées en arrière-plan avec ffmpeg (une image prise à une minute), dans le même cache que Fichiers, et le dossier est rechargé pour les montrer. La correction de la barre d'espace de la 1.2.1 est conservée.

## [1.2.1] - 2026-12-21

### Corrigé

- **Barre d'espace dans la boîte de choix du film.** Dans la boîte de choix de fichiers du système, taper une espace dans la recherche ouvrait le premier fichier trouvé : impossible de chercher un nom de plusieurs mots (« la gloire de mon père »). Le programme affiche maintenant sa propre boîte de choix, où l'espace va dans la recherche. Elle s'ouvre aussi dans le dossier du film en cours.

### Ajouté

- **Infobulles sur tous les réglages et boutons** (sauf les évidents comme Choisir…, Quitter et Copier le journal), dans la fenêtre principale, les réglages avancés et les Préférences, dans les 4 langues.

## [1.2.0] - 2026-12-21

Nouvelle version mineure qui regroupe les nouveautés des versions 1.1.0 et 1.1.1, sans autre changement :

- **Pseudo 5.1 à partir d'une piste stéréo ou mono** (vieux films), voir 1.1.0.
- **« Écouter 30 s » fonctionne avant « Préparer »** : seul l'extrait est séparé, voir 1.1.1.

## [1.1.1] - 2026-12-21

### Modifié

- **« Écouter 30 s » fonctionne avant « Préparer ».** Le bouton restait grisé (avec « ▶ Original » et « ▶ Traité ») tant que le film entier n'était pas séparé, ce qui prend des heures. Il est maintenant disponible dès qu'un film est chargé : si le film entier n'est pas encore séparé, seules les 30 secondes choisies le sont (avec 3 secondes autour), environ une minute sur une carte graphique ; le niveau de la voix est alors mesuré sur l'extrait. L'extrait séparé est conservé : réécouter au même endroit avec d'autres réglages est immédiat.
- Une voix trop faible pour être mesurée (sous −60 LUFS, aucune parole) ne reçoit plus un gain de +40 dB.

## [1.1.0] - 2026-12-21

### Ajouté

- **Pseudo 5.1 à partir d'une piste stéréo ou mono** (vieux films). Quand un film n'a pas de piste 5.1, une piste stéréo ou mono peut être traitée : les voix en sont séparées et forment le Centre, les canaux avant reçoivent le son d'origine sans la voix, les canaux arrière la différence entre gauche et droite (réverbération, largeur) et un peu d'ambiance, légèrement retardées (15 à 30 ms) et adoucies au-dessus de 7 kHz, et le LFE les graves sous 120 Hz. Ensuite ducking, limiteur et niveaux finaux fonctionnent comme pour un film 5.1. La piste choisie par défaut est la première piste 5.1, sinon la première stéréo, sinon la première mono ; la fenêtre et le journal signalent quand une pseudo-piste 5.1 est construite.

## [1.0.0] - 2026-12-21

Première version stable : toute la chaîne (séparation, traitement de la voix, ducking, niveaux finaux, export) a servi sur de vrais films, avec les corrections des versions 0.2.1 à 0.2.5.

### Corrigé

- Onglet *Aide* : la ligne qui donne le chemin du manuel, sous le bouton, n'apparaît plus entièrement sélectionnée (en surbrillance). Elle reste sélectionnable à la souris pour la copier, et le chemin s'affiche sans `../`.

## [0.2.5] - 2026-12-20

### Corrigé

- **Écho sur les voix.** L'égaliseur de clarté (`firequalizer` de ffmpeg) retardait la voix traitée de 0,1 s : la voix du nouveau Centre arrivait 100 ms après l'ambiance gardée dans le Centre, après la voix restée dans les autres canaux, et après l'image. Surtout en stéréo (downmix), les voix paraissaient doublées. Ce retard est maintenant supprimé juste après l'égaliseur ; mesuré sur un film de test, le Centre est de nouveau aligné sur les autres canaux (avant : 105 ms de retard, maintenant : même instant que les autres canaux). Les films traités avec les versions 0.2.0 à 0.2.4 sont à exporter de nouveau (la séparation est réutilisée, cela ne prend que quelques minutes).

## [0.2.4] - 2026-12-20

### Ajouté

- *☰ → Préférences* : **thème de l'interface**, Thème du système (par défaut, suit le style clair ou foncé du bureau, y compris quand il change), Foncé ou Clair, appliqué immédiatement.
- **Fermer la fenêtre pendant un traitement demande d'abord confirmation** : *Continuer le traitement* ou *Quitter* (une séparation interrompue reprend là où elle s'est arrêtée).

### Corrigé

- **Le bouton *Ouvrir le manuel complet dans le navigateur* ne faisait rien** sur certains systèmes : l'erreur d'ouverture était ignorée (le portail du bureau refuse les liens `file://`, et un navigateur installé en Snap ne peut lire ni `/usr/share` ni l'intérieur de l'AppImage). Le manuel est maintenant remis au navigateur par le portail, ce qui fonctionne avec les navigateurs isolés, puis ouvert directement ou avec `xdg-open` si besoin ; le chemin du manuel s'affiche sous le bouton, avec la raison s'il ne peut toujours pas être ouvert. *Afficher le résultat* ouvre le dossier de la même façon, et le signale dans le journal en cas d'échec.

## [0.2.3] - 2026-12-20

### Ajouté

- **La précision du calcul s'adapte à l'ordinateur.** Le modèle de séparation est maintenant fourni en trois variantes : fp32, fp16, et fp16 avec les couches GRU en fp32. En mode automatique (par défaut), la première séparation sur une carte graphique commence par un test de vitesse de chaque variante (environ une minute) ; la plus rapide est retenue et mémorisée pour cette carte et cette version, et le journal affiche les temps mesurés. Le fp16 donne le même son que le fp32 (écart inférieur à −60 dB). Sur le processeur, le calcul reste en fp32 (le fp16 y est plus lent). Jusqu'à la 0.2.2, le programme calculait toujours en fp32, alors que le script `voix-tout.sh` calcule en fp16.
- *☰ → Préférences* : **Précision du calcul** (Automatique, fp32, fp16 avec couches GRU en fp32, fp16), le résultat du dernier test de vitesse et un bouton *Refaire le test*.
- Ligne de commande : `--precision auto|fp32|fp16|fp16-gru32`.

## [0.2.2] - 2026-12-19

### Corrigé

- **Le ducking suit maintenant les vrais dialogues.** Les passages parlés étaient cherchés dans le Centre traité, qui contient aussi l'ambiance remise à −12 dB ; une fois le Centre porté à sa sonie cible, cette ambiance restait au-dessus du seuil de détection, si bien que le programme ne trouvait que quelques « passages » couvrant 100 % du film, et les canaux avant et arrière restaient baissés en permanence. Les passages sont maintenant cherchés dans la voix traitée seule (comme l'*Auto Duck* d'Audacity sur la piste voix) : sur un film de test avec cinq répliques, la 0.2.1 trouvait 1 passage couvrant 100 % du film, la 0.2.2 trouve les 5 répliques (62 % du film), et l'ambiance remonte entre elles. Sur un film entier, comptez plusieurs centaines de passages.
- La séparation déjà faite pour un film est réutilisée : inutile de la refaire, il suffit de lancer l'export.

## [0.2.1] - 2026-12-19

### Corrigé

- **Après *Préparer*, le journal indique maintenant qu'aucun fichier n'a encore été écrit**, et que *Lancer l'export* crée le film (en réutilisant la séparation déjà faite). Avant, *Préparer* se terminait sans un mot après « ✔ Séparation des voix », ce qui ressemblait à un export raté.
- **À la fin d'un export, le journal donne le chemin du fichier réellement écrit** (« ✔ Fichier écrit : … »), et le bouton *Afficher le résultat* ouvre son dossier.
- **Si le dossier choisi n'accepte pas l'écriture, le fichier est écrit dans le dossier Vidéos** (sinon le dossier personnel, sinon le dossier de travail), sous un nom accepté par tous les systèmes, et le journal le signale : des heures de séparation aboutissent toujours à un fichier. La vérification est faite avant les étapes longues.
- Une erreur interne du programme est maintenant écrite dans le journal avec son message, au lieu d'un arrêt sans explication.

## [0.2.0] - 2026-12-19

Première version publique. Boost voices 5.1 remplace la chaîne Audacity (macros `Voix-1`, `Voix-2`, `Voix-3` et script `voix-tout.sh`) par un seul programme avec une fenêtre, qui fait tout le travail sur un film sans Audacity et sans Python.

### Ajouté

- **Interface graphique en GTK 4**, dans le style de Planche-Contact : un onglet *Traitement* avec tous les réglages, un onglet *Aide* qui ouvre le manuel complet, un onglet *À propos*, et un menu ☰ avec **Préférences** (langue de l'interface).
- **Quatre langues** : anglais, français, allemand et espagnol. Le programme suit la langue du système et se replie sur l'anglais, avec un avertissement, quand la langue du système n'est pas disponible. La langue peut être imposée dans *☰ → Préférences* (appliquée au prochain démarrage) ou avec `--language`.
- **Manuel complet** dans les quatre langues (`docs/boost-voices-manual*.html`), ouvert par l'onglet *Aide*.
- **Niveau final de chaque piste réglable** (Avant gauche/droite, Centre, LFE, Arrière gauche/droite), appliqué **après** tous les effets (ducking, limiteur…), ainsi que le plafond du limiteur de chaque piste.
- Réglage de l'**intensité de l'égaliseur de clarté** (de 0 à 100 %, 50 % par défaut).
- **Journal lisible** : il défile tout seul, se sélectionne et se copie (bouton *Copier le journal*), donne l'heure de chaque ligne et la durée de chaque étape.
- **Avertissement quand la séparation tournerait sur le processeur** (pas de carte graphique utilisable) : la raison et une estimation de la durée sont affichées, avec *Continuer sur le processeur* ou *Annuler*.
- **Paquet Debian** (`build-deb.sh`) et **AppImage** (`build-appimage.sh`, ffmpeg inclus), construits par le workflow GitHub Actions et joints à chaque release avec leurs empreintes `.sha256`.
- Le programme peut s'ouvrir sur un film depuis le gestionnaire de fichiers (*Ouvrir avec*), ou avec `boost-voices FILM`.
- Option `--version`.
- Documentation du projet bilingue : README, CHANGELOG, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY et PROJECT_CONTEXT, en anglais et en français.
- Icône de l'application (la même pour les versions Linux et Windows).

### Modifié

- **L'égaliseur de clarté ne s'applique plus qu'à la voix séparée**, et non plus à tout le canal Centre. Avec la courbe des macros Audacity appliquée à tout, l'ambiance gardée dans le Centre perdait ses graves et gagnait de la présence ; comme le ducking baisse aussi les pistes avant et arrière, riches en graves, pendant qu'on parle, la bande son traitée paraissait **plus aiguë** que l'originale. La hauteur des sons ne change pas (vérifié avec des sons de test sur les six pistes) : seul l'équilibre grave/aigu était touché. L'ambiance garde maintenant son propre timbre, et l'intensité de l'égaliseur est réglable (50 % par défaut, 100 % = la courbe des macros).
- **Séparation beaucoup plus rapide sur les cartes graphiques NVIDIA** : le modèle est maintenant exporté avec des tailles fixes et simplifié (3 350 opérations au lieu de 11 715), et le bloc suivant est préparé pendant que la carte graphique calcule le bloc en cours. Le journal indique le temps de calcul du modèle pour chaque bloc de 6 secondes.
- L'ONNX Runtime livré pour Linux est la version 1.23.2 pour **CUDA 12** : les versions plus récentes demandent CUDA 13, qui ne prend plus en charge les cartes GTX 10xx (Pascal).
- Le fichier des réglages s'appelle maintenant `settings.json` (l'ancien `reglages.json` est encore lu).

### Corrigé

- Compatibilité avec **ffmpeg 8** : le filtre d'égalisation avait plus de points que les versions récentes de ffmpeg n'en acceptent.

## [0.1.0] - 2026-12-18

Version de test, non publiée.

### Ajouté

- Première version du programme en Rust : séparation par IA des voix du canal Centre (modèle Bandit Plus converti en ONNX, STFT calculée en Rust), traitement de la voix (égaliseur, sonie, compresseur, limiteur), ducking des autres pistes identique à l'*Auto Duck* d'Audacity, limiteur par piste, export AC3 / E-AC3 / FLAC dans un fichier MKV avec les pistes d'origine, et un mode ligne de commande (`--cli`).
