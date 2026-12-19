# Journal des modifications

🇬🇧 [English version](CHANGELOG.md)

Toutes les modifications notables de **Boost voices 5.1 pour Windows** sont consignées dans ce fichier.

Le projet suit autant que possible les recommandations de **Keep a Changelog** et du **versionnage sémantique (SemVer)**. Les numéros de version suivent ceux de la version Linux, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux) : un même numéro signifie un même traitement audio.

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
