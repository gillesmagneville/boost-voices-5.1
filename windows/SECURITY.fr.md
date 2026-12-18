# Politique de sécurité

🇬🇧 [English version](SECURITY.md)

Boost voices 5.1 pour Windows est maintenu par une seule personne, à titre bénévole. Cette page explique comment signaler un problème de sécurité et ce que vous pouvez en attendre.

## Versions prises en charge

Seule la **dernière version publiée** reçoit les correctifs de sécurité. Si vous utilisez une version plus ancienne, mettez-la d'abord à jour : les versions sont sur la page des [Releases](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases) et les changements sont listés dans le [CHANGELOG](CHANGELOG.fr.md).

## Signaler une vulnérabilité

**Merci de ne pas signaler une vulnérabilité dans une Issue, une Pull Request ou une discussion publique** : n'importe qui pourrait la lire avant qu'un correctif existe.

Signalez-la en privé, de l'une de ces deux façons :

1. **Sur GitHub** : ouvrez l'[onglet Security](https://github.com/gillesmagneville/boost-voices-5.1-windows/security) du dépôt et cliquez sur **Report a vulnerability**. Seuls vous et le mainteneur voyez le signalement.
2. **Par courriel** : écrivez à [gilles@magneville.fr](mailto:gilles@magneville.fr) avec l'objet « Boost voices sécurité ».

Indiquez, autant que possible :

- la version de Boost voices (affichée dans l'onglet *À propos*) et la façon dont vous l'avez installée (installeur ou code source) ;
- votre version de Windows ;
- une description du problème et les étapes pour le reproduire ;
- l'impact que vous lui supposez ;
- si le problème vient d'un fichier particulier, le fichier lui-même — seulement si vous pouvez le partager.

## À quoi vous attendre

Ce sont des objectifs, pas des garanties, puisqu'il n'y a qu'un mainteneur :

- un accusé de réception sous **7 jours** ;
- une réponse indiquant si le problème est considéré comme une vulnérabilité, puis des nouvelles au moins toutes les quelques semaines jusqu'à sa résolution ;
- un correctif publié dans une **nouvelle version**, mentionné dans le CHANGELOG ; pour un problème grave, un avis de sécurité GitHub en plus ;
- votre nom dans les notes de version, sauf si vous préférez rester anonyme.

Merci de garder les détails privés jusqu'à ce qu'une version corrigée soit disponible, pour laisser aux utilisateurs le temps de mettre à jour.

## Ce qui est couvert

Boost voices fonctionne sur votre ordinateur, sur vos propres films, et n'envoie rien nulle part. Un signalement est pertinent, par exemple, si :

- un fichier vidéo, un nom de fichier ou un fichier de réglages (`settings.json`) fait exécuter du code au programme, ou lui fait lire ou écrire des fichiers qu'il ne devrait pas ;
- l'installeur, le désinstalleur ou les entrées de registre qu'ils écrivent (*Ouvrir avec*, *Paramètres › Applications*) peuvent être détournés, par exemple pour exécuter du code depuis un autre dossier ou sous un autre utilisateur ;
- le moteur peut être amené à charger une DLL ou un programme depuis un endroit inattendu ;
- un fichier d'une version ne correspond pas à son empreinte `.sha256` publiée ;
- les scripts de construction acceptent un composant téléchargé (modèle, ONNX Runtime, DirectML, ffmpeg) dont l'empreinte ne correspond pas.

## Ce qui n'est pas couvert

- Une vulnérabilité dans un **composant développé par d'autres** (ffmpeg, ONNX Runtime, DirectML, le Windows App SDK, .NET…) : signalez-la à ce projet. Prévenez-moi quand même si la version livrée avec Boost voices est touchée, pour que je la mette à jour.
- Les problèmes qui supposent un ordinateur déjà compromis, ou un accès physique à celui-ci.
- Les bugs ordinaires sans conséquence de sécurité : ouvrez plutôt une [Issue](https://github.com/gillesmagneville/boost-voices-5.1-windows/issues).

## Vérifier ce que vous téléchargez

Téléchargez Boost voices uniquement depuis la page des [Releases](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases) de ce dépôt. Chaque fichier est publié avec son empreinte `.sha256` (dans PowerShell : `Get-FileHash boost-voices-X.Y.Z-setup.exe`, puis comparez). L'installeur n'est pas signé, donc SmartScreen avertit à son sujet : vérifiez l'empreinte plutôt que de faire confiance à une copie trouvée ailleurs. La version Linux est un projet à part, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux), avec sa propre [politique de sécurité](https://github.com/gillesmagneville/boost-voices-5.1-linux/blob/main/SECURITY.fr.md) : signalez-y les vulnérabilités de la version Linux.
