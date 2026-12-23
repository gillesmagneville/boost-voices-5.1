# Journal des modifications

🇬🇧 [English version](CHANGELOG.md)

Toutes les modifications notables de **Boost voices 5.1**, pour Linux et Windows, sont consignées dans ce fichier.

Le projet suit autant que possible les recommandations de **Keep a Changelog** et du **versionnage sémantique (SemVer)**. Depuis la 1.3.0, Linux et Windows partagent un même numéro de version et une même publication. L'historique antérieur de chaque système se trouve dans [linux/CHANGELOG.fr.md](linux/CHANGELOG.fr.md) (jusqu'à la 1.2.3) et [windows/CHANGELOG.fr.md](windows/CHANGELOG.fr.md) (jusqu'à la 1.2.1).

## [Non publié]

## [1.4.1] - 2026-12-23

### Modifié

- **Nettoyer** confirme désormais ce qui a été fait : un message indique que les fichiers de travail du film, cité par son nom, ont bien été nettoyés. Jusqu'ici, seule la petite ligne d'état affichait « Fichiers de travail supprimés. », sans le nom du film.

## [1.4.0] - 2026-12-22

### Ajouté

- **Version portable pour Windows** : `boost-voices-X.Y.Z-windows-portable.zip`, publiée avec chaque version à côté de l'installeur. Décompressez-la où vous voulez (une clé USB aussi) et lancez `BoostVoices.exe` : rien à installer, rien ne reste dans le système une fois le dossier supprimé (sauf les réglages et les fichiers de travail, comme pour la version installée). Le workflow la décompresse et la lance sous Windows avant chaque publication.

### Modifié

- La version Linux prend le même numéro (sans changement du programme Linux), pour que les deux systèmes gardent une seule version.
- README : nouvelles sections *Pourquoi l'utiliser ?*, *Qu'est-ce qui le distingue ?* (avec un tableau comparatif), sommaire, feuille de route et contribution.

## [1.3.0] - 2026-12-21

### Modifié

- **Un seul projet pour Linux et Windows.** Les anciens dépôts boost-voices-5.1-linux et boost-voices-5.1-windows sont réunis dans [boost-voices-5.1](https://github.com/gillesmagneville/boost-voices-5.1), avec leur historique : un seul numéro de version, une seule publication avec le `.deb`, l'AppImage et l'installeur Windows, un seul jeu de documents.
- La version Windows passe de 1.2.1 à 1.3.0 et la version Linux de 1.2.3 à 1.3.0, sans changement du programme : les corrections de Linux 1.2.2 et 1.2.3 (vignettes du sélecteur de fichiers GTK) ne concernent que Linux.
- L'onglet *À propos*, les métadonnées des paquets et l'installeur renvoient désormais au nouveau dépôt.
