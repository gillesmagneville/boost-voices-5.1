# Journal des modifications

🇬🇧 [English version](CHANGELOG.md)

Toutes les modifications notables de **Boost voices 5.1**, pour Linux et Windows, sont consignées dans ce fichier.

Le projet suit autant que possible les recommandations de **Keep a Changelog** et du **versionnage sémantique (SemVer)**. Depuis la 1.3.0, Linux et Windows partagent un même numéro de version et une même publication. L'historique antérieur de chaque système se trouve dans [linux/CHANGELOG.fr.md](linux/CHANGELOG.fr.md) (jusqu'à la 1.2.3) et [windows/CHANGELOG.fr.md](windows/CHANGELOG.fr.md) (jusqu'à la 1.2.1).

## [Non publié]

## [2.4.1] - 2026-12-28

### Corrigé

- **Nouvelle piste en avance sur l'image** : quand la piste d'origine commence après l'image, ou comporte des trous, la nouvelle piste perdait ce silence et jouait trop tôt, d'un écart fixe ou qui augmentait à chaque trou. Elle garde maintenant les deux, et suit jusqu'à la fin une piste étirée dans MKVToolNix. Ce défaut existait depuis la première version ; les extraits ne montraient pas un départ tardif, seul l'export du fichier entier le faisait. Quand un fichier séparé par une version précédente est exporté à nouveau, le programme le vérifie et ne sépare à nouveau les voix que si elles étaient décalées.

## [2.4.0] - 2026-12-28

### Ajouté

- **Analyser et régler** : un bouton facultatif pour ceux qui ne veulent pas chercher les réglages. Le programme repère les dialogues dans 60 échantillons au plus, répartis dans le fichier, mesure les voix et l'ambiance, puis propose des réglages selon la piste d'origine (mono, stéréo, 5.1 ou 7.1). Une fenêtre explique ce qui a été trouvé et montre chaque réglage qui changerait : vous acceptez ou gardez les vôtres, et pouvez tout modifier ensuite. L'analyse prend quelques minutes, une seule fois par fichier, et n'allonge pas l'export. En ligne de commande sous Linux : `--auto`.

## [2.3.1] - 2026-12-27

### Modifié

- **« Fichier à traiter » au lieu de « Film »** dans la fenêtre principale : le programme traite aussi d'autres vidéos et des enregistrements sonores sans image. Le texte du champ vide, les autres fenêtres, les bulles d'aide, les messages et le journal parlent eux aussi de fichier, ou de vidéo quand il s'agit de l'image. L'onglet À propos, l'installeur, les manuels et la documentation aussi.

## [2.3.0] - 2026-12-27

### Ajouté

- **Voix faibles et voix fortes** : deux nouveaux réglages agissent réplique par réplique. « Remonter les voix faibles » rapproche des autres les répliques faibles ou chuchotées, « Baisser les voix fortes » fait de même pour les cris, chacun dans la proportion que vous choisissez (0 à 100 %, 10 dB au plus). Une différence reste entre les répliques, pour que les dialogues ne deviennent pas uniformes. Les deux sont à 0 % par défaut : les niveaux de vos films ne changent pas tant que vous n'en décidez pas autrement. En ligne de commande sous Linux : `--raise-quiet` et `--lower-loud`.
- **Tous les fichiers de travail peuvent être nettoyés à tout moment** : ☰ › « Fichiers de travail… » liste tous les films qui en ont encore, y compris ceux des versions précédentes et des films déplacés ou supprimés, et nettoie les films cochés ou tous, après confirmation. Un film en cours de traitement ne peut pas être nettoyé. Si le dossier de travail a été changé, celui d'origine est listé aussi, également à la fermeture.

### Modifié

- **Extraits plus fidèles** : avant la séparation du film entier, le niveau des voix d'un extrait n'est plus mesuré sur cet extrait seul, mais sur de courts échantillons de tout le film. Une scène chuchotée ou criée s'entend donc à peu près au niveau qu'elle aura dans le film exporté. Le premier extrait de chaque film prend plus de temps, une seule fois.

### Corrigé

- **Voix faibles oubliées par la séparation** : au-dessous d'un certain niveau, le modèle ne trouvait plus aucune voix, et les chuchotements, ou même les dialogues ordinaires d'un film au son peu élevé, partaient entièrement dans l'ambiance, qui est baissée. Chaque bloc est maintenant monté avant le modèle, puis ramené à son niveau. Un film déjà séparé garde sa séparation ; pour en profiter, cliquez sur « Nettoyer » et traitez-le de nouveau. Une séparation commencée avec une version précédente et non terminée reprend du début.
- **Messages d'erreur de la carte graphique sous Windows** : le journal affichait « ONNX Runtime : `<decode error>` » et des accents illisibles quand une variante du modèle était refusée pendant le test de vitesse. Il dit maintenant que cette variante n'est pas compatible avec la carte graphique et qu'elle est écartée, sans effet sur le résultat, avec le texte de Windows et ses accents.

## [2.2.1] - 2026-12-26

### Corrigé

- **Sélecteur de fichiers sous Linux** : ses textes suivent la langue choisie dans les Préférences, et plus seulement celle du système (si le système les possède dans cette langue).

## [2.2.0] - 2026-12-26

### Ajouté

- **Noms et langues des pistes** : le bouton « Noms des pistes… » ouvre une fenêtre pour changer le nom et la langue de chaque piste du fichier produit (image, nouvelle piste, pistes son d'origine, sous-titres), ou effacer un nom inutile. Le film d'origine n'est pas modifié. Les noms restent modifiables quand les réglages sont verrouillés, sans refaire la séparation, et sont gardés avec les fichiers de travail du film. La fenêtre prévient si le format choisi les garde mal. En ligne de commande sous Linux : `--track-name` et `--track-language`.

### Corrigé

- **Noms des pistes en MP4 et en MOV** : ils sont écrits aussi à l'endroit où d'autres lecteurs les cherchent, et le nom des pistes d'un film MP4 est repris quand quelqu'un les a nommées.
- **Langues en MOV** : le suédois, le croate, le serbe, le slovaque et l'irlandais n'étaient pas gardés.

## [2.1.0] - 2026-12-26

### Ajouté

- **Journaux enregistrés** : après chaque traitement, qu'il ait réussi, échoué ou été arrêté, une fenêtre propose d'enregistrer le journal ; rien n'est gardé sans votre accord. « Journaux enregistrés… » permet de les relire, à côté de la fenêtre principale, et d'en effacer certains ou tous. Le nettoyage des fichiers de travail ne les efface pas.
- **Réglages dans le journal** : chaque tâche commence par le film, la piste et tous les réglages utilisés, avec la valeur d'origine de ceux que vous avez modifiés.

### Modifié

- **Date dans le journal** : chaque ligne du journal indique la date en plus de l'heure, dans la fenêtre comme dans le fichier enregistré.
- **Le journal suit le film** : il continue tant que le film reste le même, et il est effacé de la fenêtre quand on traite un autre film. Sous Linux, il était effacé à chaque tâche ; sous Windows, jamais.
- **Fenêtre principale sans défilement** : les réglages sont rangés en trois colonnes et la fenêtre s'ouvre plus large, si bien qu'ils sont tous visibles d'un coup d'œil quand l'écran le permet, sous Linux et sous Windows. Le film et sa piste son partagent une ligne, l'extrait et ses boutons une autre. Dans une fenêtre étroite, la troisième colonne passe sous les deux autres.

### Supprimé

- **Bouton « Préparer »** : *Lancer l'export* sépare déjà les voix si besoin, puis écrit le fichier. Les réglages se jugent sur un extrait. Un export arrêté reprend toujours la séparation là où elle en était, et une séparation faite avec *Préparer* dans une version précédente est réutilisée.

### Corrigé

- **Noms des canaux, formats et autres listes sous Windows** : ils restaient en anglais quand la fenêtre était dans une autre langue.

## [2.0.0] - 2026-12-26

### Ajouté

- **Format du fichier produit** : MKV, MP4 ou MOV pour un film ; MKA, FLAC, WAV, M4A, OGG ou MP3 pour un son sans image. La fenêtre dit ce que le format choisi ne garde pas du film. Il reste modifiable quand les réglages sont verrouillés. Il vaut aussi pour l'extrait exporté. En ligne de commande sous Linux : `--format`, ou l'extension donnée à `--out`.
- **Nombre de canaux** : 5.1 (par défaut, comme avant), comme l'original, stéréo ou 7.1. En stéréo, pour ceux qui n'ont pas de home cinéma, les voix restent aussi fortes qu'en 5.1. À partir d'une piste qui a moins de canaux, le 7.1 est fabriqué et n'apporte rien de plus à entendre : le manuel l'explique. En ligne de commande sous Linux : `--channels`.
- **Les pistes 7.1** peuvent être traitées.
- **Le format est essayé avant la séparation des voix** : si le film n'y entre pas, le programme le dit aussitôt et conseille le MKV.

### Modifié

- **« Format » s'appelle maintenant « Format audio »**, pour ne pas le confondre avec le format du fichier. Le nom par défaut de la nouvelle piste suit son nombre de canaux.

### Corrigé

- **Nouvelle piste écrite loin derrière l'image dans deux autres cas** : quand une piste audio d'origine finit tôt ou commence tard (un commentaire, par exemple), et quand le film avait déjà été exporté par une version antérieure à la 1.5.0 qui avait mal placé sa piste. ffmpeg écrivait l'image sans attendre la nouvelle piste, jusqu'à deux heures d'écart dans un film qui chargeait sans fin sur un Freebox Player Pop. Chaque piste audio d'origine est maintenant lue à part, et l'écart reste à 0,1 s ou moins. Exporter à nouveau un tel film remet aussi son ancienne piste à sa place. Le contenu des pistes ne change pas.

## [1.7.0] - 2026-12-25

### Ajouté

- **Dossier de travail choisi dans une fenêtre** : dans les réglages avancés, le bouton « Choisir… » ouvre une boîte de choix de dossier, sans chemin à taper, et « Dossier par défaut » revient au dossier d'origine.
- **Chemin du modèle de séparation** affiché dans les réglages avancés, en lecture seule.
- **Manuels** : chaque réglage est expliqué en détail (à quoi il sert, effet quand on l'augmente ou le baisse, valeur d'origine), avec un petit lexique et un tableau « Quel réglage changer ? ».
- **Durée de l'extrait de test** : elle se choisit dans la fenêtre, de 5 à 600 secondes (30 par défaut, gardée pour la fois suivante). En ligne de commande sous Linux : `--excerpt-length`.
- **Exporter l'extrait** : écrit l'extrait dans un fichier nommé `<film>-test-voix-<durée>`, comme l'export le ferait pour le film entier, pour essayer les réglages sur votre téléviseur ou votre ampli avant le traitement complet. Un extrait précédent n'est jamais remplacé. En ligne de commande sous Linux : `--export-excerpt`.
- **Nettoyage proposé à la fermeture** : s'il reste des fichiers de travail, une fenêtre liste les films concernés, avec la place occupée et l'état du traitement. Les films déjà exportés sont cochés d'avance.

### Modifié

- **Un film, un seul jeu de réglages** : dès le début du traitement complet, tous les réglages sont verrouillés, sous Windows comme sous Linux, et le restent jusqu'au nettoyage des fichiers de travail. À la réouverture du même film, la fenêtre reprend les réglages du début de son traitement. Sous Windows, ils restaient modifiables pendant le traitement. Écouter un extrait ne verrouille rien.
- **Infobulles des réglages avancés plus claires**, avec l'effet du réglage dans les deux sens et sa valeur d'origine. Sous Windows, elles apparaissent sur toute la ligne, sur le bouton des curseurs, et aussi sur les commandes grisées.
- **Fenêtre des réglages avancés élargie**, et réglages regroupés par thème. Sous Windows, le contenu était coupé à droite.

### Corrigé

- **Niveaux finaux à 0 dB sous Windows** : la fenêtre écrivait « -24,0 dB » à côté d'un curseur placé à 0 dB (Centre et LFE, au démarrage). Le son produit était correct.
- **Durées du ducking sous Linux** : les pas de 0,05 s sont maintenant possibles et affichés.
- **Cases cochées qui semblaient vides sous Linux** : avec le thème clair d'Ubuntu, une case cochée perdait sa couleur et sa coche quand les réglages étaient grisés, et paraissait donc décochée. Le réglage lui-même était bon.

### Documentation

- **Cartes graphiques** : la Titan X Pascal est maintenant essayée sous Windows ; le README et les manuels précisent que le gain dépend autant du modèle de la carte que de sa génération.

## [1.6.2] - 2026-12-25

### Corrigé

- **Le programme utilise toujours le modèle de séparation fourni avec lui.** Une version précédente enregistrait le chemin du modèle dans les réglages : le programme pouvait donc continuer à utiliser une ancienne copie, sans ses variantes fp16, et sauter le test de vitesse sans rien dire. Un chemin enregistré ainsi n'est plus utilisé et le journal le signale, tout comme l'absence des variantes fp16, et le champ « Modèle (bandit.onnx) » disparaît des réglages avancés.

### Documentation

- **Quelle carte graphique ?** Le README et les manuels disent à partir de quel modèle le programme fonctionne (GTX 10xx sous Linux, carte DirectX 12 sous Windows) et quel gain attendre selon la génération, en distinguant ce qui a été essayé de ce qui est attendu.
- **Commande d'installation des bibliothèques CUDA (Linux) corrigée** : elle installait une version de cuDNN qui n'accepte plus les GTX 10xx ; elle demande maintenant cuDNN 9.10. Si vous avez une GTX 10xx et avez utilisé l'ancienne commande, relancez la nouvelle.

## [1.6.1] - 2026-12-25

### Modifié

- **ffmpeg sans libdvdcss** : le ffmpeg fourni avec l'AppImage et avec la version Windows ne contient plus cette bibliothèque, qui déchiffre les DVD protégés et dont le programme ne se servait pas. Le son et les formats lus ne changent pas. Le paquet `.deb` utilise toujours le ffmpeg du système.

## [1.6.0] - 2026-12-25

### Ajouté

- **Enregistrer par défaut** : garde les réglages actuels, réglages avancés compris, comme vos réglages par défaut. Le programme démarre ensuite toujours avec eux, et **Réinitialiser** propose de rétablir les vôtres ou ceux d'origine.
- **Sous-titres forcés affichés par défaut** : si le film a des sous-titres forcés dans la langue de l'interface, ils deviennent la première piste de sous-titres, marquée « par défaut » et « forcés ». **Garder les autres sous-titres** choisit si les autres pistes restent dans le fichier. Ces choix sont grisés pour une bande son sans vidéo, ou si le film n'a pas de tels sous-titres. En ligne de commande sous Linux : `--subtitles forced|forced-only|unchanged`.
- **README et manuel** : le but d'accessibilité du programme (personnes malentendantes), les conditions d'utilisation légale (droits nécessaires sur les fichiers, aucun contournement de protection), l'absence de droit de redistribuer le film transformé, et le fonctionnement local (aucune donnée audio envoyée sur un serveur).

### Modifié

- **Réinitialiser** se trouve maintenant sous les réglages de la voix, à côté de **Enregistrer par défaut**, et ne change plus le thème ni la précision du calcul choisis dans les Préférences.
- L'interface française **vouvoie**, comme l'allemande, l'espagnole et les manuels.

### Corrigé

- Les films en MP4 avec des sous-titres texte ne pouvaient pas être exportés (ffmpeg refusait ce type de sous-titres dans un fichier MKV) : ils sont maintenant convertis en SRT.

## [1.5.0] - 2026-12-24

### Ajouté

- **Débit de la nouvelle piste** : nouveau réglage à côté du format, en AC3 et en E-AC3. Trois choix : **identique à la piste d'origine**, **640 kb/s** ou **448 kb/s**. En ligne de commande sous Linux : `--bitrate source|640|448`. Le journal indique le débit écrit.

### Modifié

- Par défaut, la nouvelle piste prend désormais le **débit de la piste traitée** au lieu de toujours 640 kb/s en AC3 (1024 kb/s en E-AC3), avec un minimum de 384 kb/s. Si ce débit dépasse ce que permet le format (640 kb/s en AC3, 1024 kb/s en E-AC3), une fenêtre propose au début de l'export 640 ou 448 kb/s pour ce film ; en ligne de commande, le maximum du format est pris. Si le film ne l'indique pas, le débit reste celui d'avant.
- En AC3 et en E-AC3, la nouvelle piste est toujours écrite à **48 kHz**, même si la piste d'origine est à 44,1 kHz.

### Corrigé

- **Nouvelle piste placée très loin derrière l'image dans le fichier.** Avec des sous-titres peu fréquents (forcés), des polices jointes ou une affiche intégrée, ffmpeg écrivait l'image sans attendre la nouvelle piste : jusqu'à 15 minutes d'écart sur un film d'essai de 15 minutes. Cela peut gêner les lecteurs qui lisent le fichier dans l'ordre. Le chargement sans fin de certains films constaté sur le Freebox Player Pop est encore à l'étude : il n'est pas confirmé que cette correction le résolve. Ces éléments sont maintenant lus à part et l'écart reste de 0,2 s.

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
