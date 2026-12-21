# Journal des modifications

🇬🇧 [English version](CHANGELOG.md)

Toutes les modifications notables de **Boost voices 5.1 pour Windows** sont consignées dans ce fichier.

Le projet suit autant que possible les recommandations de **Keep a Changelog** et du **versionnage sémantique (SemVer)**. Les numéros de version suivent ceux de la version Linux, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux) : un même numéro signifie un même traitement audio.

## [Non publié]

## [1.2.1] - 2026-12-21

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

Première version stable : toute la chaîne (séparation, traitement de la voix, ducking, niveaux finaux, export) a servi sur de vrais films, avec les corrections des versions 0.2.1 à 0.2.5. Même moteur que Boost voices 5.1 pour Linux 1.0.0.

## [0.2.5] - 2026-12-20

### Corrigé

- **Écho sur les voix.** L'égaliseur de clarté (`firequalizer` de ffmpeg) retardait la voix traitée de 0,1 s : la voix du nouveau Centre arrivait 100 ms après l'ambiance gardée dans le Centre, après la voix restée dans les autres canaux, et après l'image. Surtout en stéréo (downmix), les voix paraissaient doublées. Ce retard est maintenant supprimé juste après l'égaliseur ; mesuré sur un film de test, le Centre est de nouveau aligné sur les autres canaux (avant : 105 ms de retard, maintenant : même instant que les autres canaux). Les films traités avec les versions 0.2.0 à 0.2.4 sont à exporter de nouveau (la séparation est réutilisée, cela ne prend que quelques minutes).

## [0.2.4] - 2026-12-20

### Ajouté

- *☰ → Préférences* : **thème de l'interface**, Thème du système (par défaut, suit Windows), Foncé ou Clair, appliqué immédiatement à la fenêtre, à sa barre de titre et à ses boîtes de dialogue.

### Modifié

- Fermer la fenêtre pendant un traitement demande maintenant *Continuer le traitement* ou *Quitter*, avec les mêmes mots que la version Linux.
- L'onglet *Aide* affiche le chemin du manuel sous le bouton, et la raison s'il ne peut pas être ouvert.

## [0.2.3] - 2026-12-20

### Ajouté

- **La précision du calcul s'adapte à l'ordinateur.** Le modèle de séparation est maintenant fourni en trois variantes : fp32, fp16, et fp16 avec les couches GRU en fp32. En mode automatique (par défaut), la première séparation sur une carte graphique (DirectML) commence par un test de vitesse de chaque variante (environ une minute) ; la plus rapide est retenue et mémorisée pour cette carte et cette version, et le journal affiche les temps mesurés. Le fp16 donne le même son que le fp32 (écart inférieur à −60 dB). Sur le processeur, le calcul reste en fp32 (le fp16 y est plus lent). Jusqu'à la 0.2.2, le programme calculait toujours en fp32, alors que le script `voix-tout.sh` calcule en fp16.
- *☰ → Préférences* : **Précision du calcul** (Automatique, fp32, fp16 avec couches GRU en fp32, fp16), le résultat du dernier test de vitesse et un bouton *Refaire le test*.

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

Première version pour Windows. Elle fait le même traitement que la version 0.2.0 pour Linux, avec une fenêtre et un installeur Windows natifs.

### Ajouté

- **Fenêtre Windows en WinUI 3**, dans le style de Planche-Contact pour Windows : un onglet *Traitement* avec tous les réglages, un onglet *Aide* qui ouvre le manuel complet, un onglet *À propos*, et un menu ☰ avec les **Préférences** (langue de l'interface).
- **Moteur en Rust** (`engine\boost-voices-engine.exe`), dont le code est commun avec la version Linux : séparation des voix par le modèle Bandit Plus, égaliseur de clarté sur la voix (intensité réglable, 50 % par défaut), normalisation de sonie, compresseur, limiteur, ducking, limiteur par canal et **niveau final de chaque canal réglable, appliqué après tous les effets**.
- **Carte graphique via DirectML** (ONNX Runtime 1.24.4) : toute carte DirectX 12 (NVIDIA y compris GTX 10xx, AMD, Intel), sans rien installer d'autre que le pilote graphique.
- **Avertissement quand la séparation tournerait sur le processeur** : la raison et une estimation de la durée sont affichées, avec *Continuer sur le processeur* ou *Annuler*.
- **Extraits de 30 secondes** pour comparer *Original* et *Traité* avant d'exporter.
- **Journal lisible** : il défile tout seul, indique l'heure de chaque ligne et la durée de chaque étape, et le bouton *Copier le journal* le copie.
- **Quatre langues** : anglais, français, allemand et espagnol, selon la langue de Windows, avec repli sur l'anglais (et un avertissement) ; la langue peut être imposée dans *☰ → Préférences*.
- **Manuel complet** dans les quatre langues (`docs\boost-voices-manual*.html`).
- **Installeur NSIS** en quatre langues, par utilisateur (sans droits administrateur), avec ffmpeg 8.1, ONNX Runtime avec DirectML et le modèle de séparation inclus ; raccourci dans le menu Démarrer, entrée *Ouvrir avec* pour les fichiers vidéo, entrée dans *Paramètres › Applications*, désinstallation propre.
- Workflow GitHub Actions : tests du moteur, compilation de la fenêtre, exécution réelle du moteur sous Windows, installeur, vérification de l'installation et de la désinstallation, et publication de la version à chaque nouveau numéro.
- Documentation du projet bilingue : README, CHANGELOG, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, PROJECT_CONTEXT et ARCHITECTURE, en anglais et en français.
- Icône de l'application (la même que la version Linux).
