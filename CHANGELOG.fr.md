# Journal des modifications

🇬🇧 [English version](CHANGELOG.md)

Toutes les modifications notables de **Boost voices 5.1**, pour Linux et Windows, sont consignées dans ce fichier.

Le projet suit autant que possible les recommandations de **Keep a Changelog** et du **versionnage sémantique (SemVer)**. Depuis la 1.3.0, Linux et Windows partagent un même numéro de version et une même publication. L'historique antérieur de chaque système se trouve dans [linux/CHANGELOG.fr.md](linux/CHANGELOG.fr.md) (jusqu'à la 1.2.3) et [windows/CHANGELOG.fr.md](windows/CHANGELOG.fr.md) (jusqu'à la 1.2.1).

## [Non publié]

## [1.3.0] - 2026-12-21

### Modifié

- **Un seul projet pour Linux et Windows.** Les anciens dépôts boost-voices-5.1-linux et boost-voices-5.1-windows sont réunis dans [boost-voices-5.1](https://github.com/gillesmagneville/boost-voices-5.1), avec leur historique : un seul numéro de version, une seule publication avec le `.deb`, l'AppImage et l'installeur Windows, un seul jeu de documents.
- La version Windows passe de 1.2.1 à 1.3.0 et la version Linux de 1.2.3 à 1.3.0, sans changement du programme : les corrections de Linux 1.2.2 et 1.2.3 (vignettes du sélecteur de fichiers GTK) ne concernent que Linux.
- L'onglet *À propos*, les métadonnées des paquets et l'installeur renvoient désormais au nouveau dépôt.
