//! French texts (key: the English text used in the sources).

pub const STRINGS: &[(&str, &str)] = &[
    (
        "Choose…",
        "Choisir…",
    ),
    (
        "File to process:",
        "Fichier à traiter :",
    ),
    (
        "Audio track:",
        "Piste son :",
    ),
    (
        "Output file:",
        "Fichier produit :",
    ),
    (
        "Voice (Centre channel)",
        "Voix (canal Centre)",
    ),
    (
        "Ambiance kept in the Centre:",
        "Ambiance gardée dans le Centre :",
    ),
    (
        "Even voice level (normalisation, compressor, limiter)",
        "Niveau de voix régulier (normalisation, compresseur, limiteur)",
    ),
    (
        "Lower the ambiance while people speak (fronts and rears)",
        "Baisse de l'ambiance quand on parle (avant et arrière)",
    ),
    (
        "Enable ducking",
        "Activer le ducking",
    ),
    (
        "Reduction during dialogue:",
        "Baisse pendant les dialogues :",
    ),
    (
        "Voice detection threshold:",
        "Seuil de détection de la voix :",
    ),
    (
        "Final level of each channel (after every effect)",
        "Niveau final de chaque piste (après tous les effets)",
    ),
    (
        "Anti-clipping ceiling:",
        "Plafond anti-saturation :",
    ),
    (
        "best",
        "maximale",
    ),
    (
        "fast (2× shorter)",
        "rapide (2× plus court)",
    ),
    (
        "Separation quality:",
        "Qualité de séparation :",
    ),
    (
        "Graphics card",
        "Carte graphique",
    ),
    (
        "Keep the original audio tracks",
        "Garder les pistes son d'origine",
    ),
    (
        "Excerpt from:",
        "Extrait à partir de :",
    ),
    (
        "Listen to the excerpt",
        "Écouter l'extrait",
    ),
    (
        "Length (s):",
        "Durée (s) :",
    ),
    (
        "Length of the excerpt, in seconds (5 to 600). A longer excerpt takes longer to separate.",
        "Durée de l'extrait, en secondes (5 à 600). Un extrait plus long est plus long à séparer.",
    ),
    (
        "Export the excerpt",
        "Exporter l'extrait",
    ),
    (
        "Writes the excerpt to a file, with the current settings, as the export would write the whole file: to try it on your television or your amplifier. The file is named “<name>-voice-test-<length>” and goes in the folder of the output file. An earlier excerpt is never replaced.",
        "Écrit l'extrait dans un fichier, avec les réglages actuels, comme l'export le ferait pour le fichier entier : pour l'essayer sur votre téléviseur ou votre ampli. Le fichier s'appelle « <nom>-test-voix-<durée> » et se place dans le dossier du fichier produit. Un extrait précédent n'est jamais remplacé.",
    ),
    (
        "voice-test",
        "test-voix",
    ),
    (
        "Export of an excerpt: {start} to {end}.",
        "Export d'un extrait : {start} à {end}.",
    ),
    (
        "Excerpt written: {file}",
        "Extrait écrit : {file}",
    ),
    (
        "▶ Original",
        "▶ Original",
    ),
    (
        "▶ Processed",
        "▶ Traité",
    ),
    (
        "Start the export",
        "Lancer l'export",
    ),
    (
        "Stop",
        "Arrêter",
    ),
    (
        "Advanced settings…",
        "Réglages avancés…",
    ),
    (
        "Reset",
        "Réinitialiser",
    ),
    (
        "Show the result",
        "Afficher le résultat",
    ),
    (
        "Clean up",
        "Nettoyer",
    ),
    (
        "Deletes the work files made for this file (about 5 GB for 2 hours) and unlocks the settings. Processing it again then starts from the beginning.",
        "Supprime les fichiers de travail créés pour ce fichier (environ 5 Go pour 2 h) et déverrouille les réglages. Le traiter de nouveau reprend alors depuis le début.",
    ),
    (
        "Quit",
        "Quitter",
    ),
    (
        "Log",
        "Journal",
    ),
    (
        "Copy the log",
        "Copier le journal",
    ),
    (
        "Processing",
        "Traitement",
    ),
    (
        "Help",
        "Aide",
    ),
    (
        "About",
        "À propos",
    ),
    (
        "Separation done ✔",
        "Séparation faite ✔",
    ),
    (
        "Cancel",
        "Annuler",
    ),
    (
        "Continue on the processor",
        "Continuer sur le processeur",
    ),
    (
        "Excerpt ready: playing the processed result.",
        "Extrait prêt : écoute du résultat traité.",
    ),
    (
        "Videos and audio",
        "Vidéos et sons",
    ),
    (
        "Choose the file to process",
        "Choisir le fichier à traiter",
    ),
    (
        "Save the processed file",
        "Enregistrer le fichier traité",
    ),
    (
        "Stopping…",
        "Arrêt en cours…",
    ),
    (
        "Default settings restored.",
        "Réglages par défaut rétablis.",
    ),
    ("Clean-up complete", "Nettoyage terminé"),
    (
        "The work files of “{film}” have been cleaned up.",
        "Les fichiers de travail de « {film} » ont bien été nettoyés.",
    ),
    (
        "Advanced settings",
        "Réglages avancés",
    ),
    (
        "Voice loudness before compression:",
        "Sonie de la voix avant compression :",
    ),
    (
        "Compressor threshold:",
        "Seuil du compresseur :",
    ),
    (
        "Compression ratio:",
        "Taux de compression :",
    ),
    (
        "Attack:",
        "Attaque :",
    ),
    (
        "Release:",
        "Relâchement :",
    ),
    (
        "Final voice loudness:",
        "Sonie finale de la voix :",
    ),
    (
        "Voice limiter threshold:",
        "Seuil du limiteur de voix :",
    ),
    (
        "Voice peak level:",
        "Niveau maximal de la voix :",
    ),
    (
        "Ducking: longest pause within dialogue:",
        "Ducking : pause maximale dans un dialogue :",
    ),
    (
        "Ducking: fade-down time:",
        "Ducking : durée de la baisse :",
    ),
    (
        "Ducking: fade-up time:",
        "Ducking : durée de la remontée :",
    ),
    (
        "Name of the new track:",
        "Nom de la nouvelle piste :",
    ),
    (
        "Work folder:",
        "Dossier de travail :",
    ),
    (
        "OK",
        "Valider",
    ),
    (
        "Front left",
        "Avant gauche",
    ),
    (
        "Front right",
        "Avant droite",
    ),
    (
        "Centre",
        "Centre",
    ),
    (
        "LFE (bass)",
        "LFE (basses)",
    ),
    (
        "Rear left",
        "Arrière gauche",
    ),
    (
        "Rear right",
        "Arrière droite",
    ),
    (
        "AC3 (plays everywhere)",
        "AC3 (lu partout)",
    ),
    (
        "E-AC3 (better quality)",
        "E-AC3 (meilleure qualité)",
    ),
    (
        "FLAC (lossless, large file)",
        "FLAC (sans perte, gros fichier)",
    ),
    (
        "5.1 boosted voices",
        "5.1 voix renforcées",
    ),
    (
        "Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).",
        "Séparation des voix : modèle Bandit Plus (K. N. Watcharasupat et al.),\npoids publiés par Music-Source-Separation-Training (ZFTurbo).",
    ),
    (
        "Duration {d}",
        "Durée {d}",
    ),
    (
        "Finished successfully: {file}",
        "Terminé avec succès : {file}",
    ),
    (
        "elapsed {t}",
        "écoulé {t}",
    ),
    (
        "[voices+]",
        "[voix+]",
    ),
    (
        "cannot create {dir}",
        "impossible de créer {dir}",
    ),
    (
        "Centre channel already extracted: reused.",
        "Canal Centre déjà extrait : réutilisé.",
    ),
    (
        "This file was separated by an earlier version, out of step with the picture: the voices are separated again.",
        "Ce fichier a été séparé par une version précédente, avec un décalage par rapport à l'image : les voix sont séparées à nouveau.",
    ),
    (
        "Extracting the Centre channel",
        "Extraction du canal Centre",
    ),
    (
        "Separation already done: reused.",
        "Séparation déjà faite : réutilisée.",
    ),
    (
        "Voice separation on: {device}",
        "Séparation des voix sur : {device}",
    ),
    (
        "Measuring the processor speed…",
        "Mesure de la vitesse du processeur…",
    ),
    (
        "Reason: {reason}",
        "Raison : {reason}",
    ),
    (
        "The graphics card could not be used",
        "La carte graphique n'a pas pu être utilisée",
    ),
    (
        "The voice separation will run on the processor, much more slowly: about {total} for this file ({per} s per 6-second block).\n\nContinue on the processor?",
        "La séparation des voix va tourner sur le processeur, beaucoup plus lentement : environ {total} pour ce fichier ({per} s par bloc de 6 s).\n\nContinuer sur le processeur ?",
    ),
    (
        "separation cancelled: the graphics card is not available",
        "séparation annulée : la carte graphique n'est pas disponible",
    ),
    (
        "Voice separation",
        "Séparation des voix",
    ),
    (
        "Voice: loudness {i1} LUFS, then {i2} LUFS after compression; gains {g1} dB and {g2} dB.",
        "Voix : sonie {i1} LUFS puis {i2} LUFS après compression ; gains {g1} dB et {g2} dB.",
    ),
    (
        "Measuring the voice loudness (1/2)",
        "Mesure de la sonie de la voix (1/2)",
    ),
    (
        "Measuring the voice loudness (2/2)",
        "Mesure de la sonie de la voix (2/2)",
    ),
    (
        "Processing the voice (Centre)",
        "Traitement de la voix (Centre)",
    ),
    (
        "Finding the spoken passages (ducking)",
        "Repérage des passages parlés (ducking)",
    ),
    (
        "{n} spoken passages, {pc} % of the duration: ambiance lowered by {db} dB during them.",
        "{n} passages parlés, {pc} % de la durée : ambiance baissée de {db} dB pendant ces passages.",
    ),
    (
        "stopped by the user",
        "arrêt demandé",
    ),
    (
        "ffmpeg failed while writing: {err}",
        "ffmpeg a échoué à l'écriture : {err}",
    ),
    (
        "no sound read from the file: {err}",
        "aucun son lu dans le fichier : {err}",
    ),
    (
        "the output file must differ from the original file",
        "le fichier de sortie doit être différent du fichier d'origine",
    ),
    (
        "Mixing and encoding ({codec})",
        "Mixage et encodage ({codec})",
    ),
    (
        "Mixing and encoding",
        "Mixage et encodage",
    ),
    (
        "cannot rename the final file",
        "impossible de renommer le fichier final",
    ),
    (
        "the output file has no audio track",
        "le fichier produit n'a pas de piste audio",
    ),
    (
        "Check: {track}; duration {d} (difference {dd} s).",
        "Contrôle : {track} ; durée {d} (écart {dd} s).",
    ),
    (
        "the output file does not look right (channels or duration): check it before using it",
        "le fichier produit ne semble pas correct (canaux ou durée) : vérifiez-le avant de l'utiliser",
    ),
    (
        "Original excerpt",
        "Extrait original",
    ),
    (
        "Processed excerpt",
        "Extrait traité",
    ),
    (
        "ONNX Runtime missing or invalid ({file}): {err}",
        "ONNX Runtime introuvable ou invalide ({file}) : {err}",
    ),
    (
        "ONNX Runtime is not initialised",
        "ONNX Runtime n'est pas initialisé",
    ),
    (
        "model not found: {file}",
        "modèle introuvable : {file}",
    ),
    (
        "CUDA 12 / cuDNN 9 libraries not found ({libs})",
        "bibliothèques CUDA 12 / cuDNN 9 introuvables ({libs})",
    ),
    (
        "graphics card (DirectML)",
        "carte graphique (DirectML)",
    ),
    (
        "graphics card (CUDA)",
        "carte graphique (CUDA)",
    ),
    (
        "processor (slow)",
        "processeur (lent)",
    ),
    (
        "processor (slow); graphics card unavailable: {err}",
        "processeur (lent) ; carte graphique indisponible : {err}",
    ),
    (
        "extracted Centre channel not found",
        "canal Centre extrait introuvable",
    ),
    (
        "the extracted Centre channel is empty",
        "le canal Centre extrait est vide",
    ),
    (
        "Resuming the separation at {pc} %.",
        "Reprise de la séparation à {pc} %.",
    ),
    (
        "unexpected model output ({n} values)",
        "sortie du modèle inattendue ({n} valeurs)",
    ),
    (
        "stopped by the user: the separation will resume where it stopped",
        "arrêt demandé : la séparation reprendra là où elle s'est arrêtée",
    ),
    (
        "the model computation stopped",
        "le calcul du modèle s'est arrêté",
    ),
    (
        "Voice separation: {pc} %, about {eta} left",
        "Séparation des voix : {pc} %, reste environ {eta}",
    ),
    (
        "Separation: {model} s of model computation per 6-second block, {prep} s of preparation; about {eta} left.",
        "Séparation : {model} s de calcul du modèle par bloc de 6 s, {prep} s de préparation ; reste environ {eta}.",
    ),
    (
        "incomplete separation: {got} samples instead of {n}",
        "séparation incomplète : {got} échantillons au lieu de {n}",
    ),
    (
        "{tool} not found: put {tool} next to the program or install ffmpeg",
        "{tool} est introuvable : placez {tool} à côté du programme ou installez ffmpeg",
    ),
    (
        "Track {n}: {codec} {layout} ({ch} channels, {sr} Hz)",
        "Piste {n} : {codec} {layout} ({ch} canaux, {sr} Hz)",
    ),
    (
        "cannot start ffprobe",
        "impossible de lancer ffprobe",
    ),
    (
        "ffprobe cannot read this file: {err}",
        "ffprobe ne sait pas lire ce fichier : {err}",
    ),
    (
        "unreadable ffprobe answer",
        "réponse de ffprobe illisible",
    ),
    (
        "cannot start ffmpeg",
        "impossible de lancer ffmpeg",
    ),
    (
        "ffmpeg failed ({step}): {err}",
        "ffmpeg a échoué ({step}) : {err}",
    ),
    (
        "loudness measurement missing from the ffmpeg output",
        "mesure de sonie introuvable dans la sortie de ffmpeg",
    ),
    (
        "ONNX Runtime library not found next to the program",
        "bibliothèque ONNX Runtime introuvable à côté du programme",
    ),
    (
        "missing value after {arg}",
        "valeur manquante après {arg}",
    ),
    (
        "unknown argument: {arg}",
        "argument inconnu : {arg}",
    ),
    (
        "track {n} does not exist",
        "la piste {n} n'existe pas",
    ),
    (
        "Work folder: {dir}",
        "Dossier de travail : {dir}",
    ),
    (
        "ERROR:",
        "ERREUR :",
    ),
    (
        "Menu",
        "Menu",
    ),
    (
        "Preferences",
        "Préférences",
    ),
    (
        "Language not available",
        "Langue non disponible",
    ),
    (
        "No translation is available for the language of your system ({code}). English is used instead.",
        "Aucune traduction n'est disponible pour la langue de votre système ({code}). L'anglais est utilisé à la place.",
    ),
    (
        "Language:",
        "Langue :",
    ),
    (
        "System language",
        "Langue du système",
    ),
    (
        "Restart the application to apply this change of language.",
        "Redémarrez l'application pour appliquer ce changement de langue.",
    ),
    (
        "Help - Boost Voices 5.1",
        "Aide - Boost Voices 5.1",
    ),
    (
        "Click the button below to open the full manual in your browser.",
        "Cliquez sur le bouton ci-dessous pour ouvrir le manuel complet dans votre navigateur.",
    ),
    (
        "Open the full manual in the browser",
        "Ouvrir le manuel complet dans le navigateur",
    ),
    (
        "The detailed manual should be in {path}.",
        "Le manuel détaillé se trouve dans {path}.",
    ),
    (
        "Version {version}",
        "Version {version}",
    ),
    (
        "Clearer dialogue in 5.1 soundtracks",
        "Des dialogues plus clairs dans les pistes son 5.1",
    ),
    (
        "Developed by {name}",
        "Développé par {name}",
    ),
    (
        "Designed with the help of {link} (Anthropic)",
        "Conçu avec l'aide de {link} (Anthropic)",
    ),
    (
        "Distributed under the GNU GPL v3 license",
        "Distribué sous licence GNU GPL v3",
    ),
    (
        "model: {err}",
        "modèle : {err}",
    ),
    (
        "{name}:",
        "{name} :",
    ),
    (
        "Clarity EQ on the voice:",
        "Égaliseur de clarté sur la voix :",
    ),
    (
        "Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.",
        "Coupe les graves de la voix et renforce la zone de 2 à 6 kHz. 100 % = la courbe des macros Audacity ; baissez-la si le résultat sonne trop aigu.",
    ),
    (
        "Stopped.",
        "Arrêté.",
    ),
    (
        "cannot read {file}",
        "impossible de lire {file}",
    ),
    (
        "File written: {file}",
        "Fichier écrit : {file}",
    ),
    (
        "Cannot write in {dir} ({err}): the file is written to {file} instead.",
        "Impossible d'écrire dans {dir} ({err}) : le fichier est écrit dans {file} à la place.",
    ),
    (
        "cannot write the output file {file}: {err}",
        "impossible d'écrire le fichier produit {file} : {err}",
    ),
    (
        "internal error: {err}",
        "erreur interne : {err}",
    ),
    (
        "Automatic (speed test on this computer)",
        "Automatique (test de vitesse sur cet ordinateur)",
    ),
    (
        "fp32 (most precise)",
        "fp32 (la plus précise)",
    ),
    (
        "fp16, GRU layers in fp32",
        "fp16, couches GRU en fp32",
    ),
    (
        "fp16 (fastest on recent graphics cards)",
        "fp16 (la plus rapide sur les cartes graphiques récentes)",
    ),
    (
        "Model precision: {precision}",
        "Précision du modèle : {precision}",
    ),
    (
        "Model {precision} not found ({file}): the fp32 model is used.",
        "Modèle {precision} introuvable ({file}) : le modèle fp32 est utilisé.",
    ),
    (
        "Speed test of the graphics card",
        "Test de vitesse de la carte graphique",
    ),
    (
        "Model {precision} not compatible with this graphics card: set aside, with no effect on the result. Detail: {err}",
        "Modèle {precision} non compatible avec cette carte graphique : écarté, sans effet sur le résultat. Détail : {err}",
    ),
    (
        "ONNX Runtime sent a message in an unreadable encoding.",
        "ONNX Runtime a envoyé un message dans un encodage illisible.",
    ),
    (
        "Model {precision} unusable on this graphics card: {err}",
        "Modèle {precision} inutilisable sur cette carte graphique : {err}",
    ),
    (
        "Speed test (model time per 6-second block): {list}. Kept: {precision} (remembered; can be changed in ☰ → Preferences).",
        "Test de vitesse (calcul du modèle par bloc de 6 secondes) : {list}. Retenu : {precision} (mémorisé ; modifiable dans ☰ → Préférences).",
    ),
    (
        "Calculation precision:",
        "Précision du calcul :",
    ),
    (
        "In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB).",
        "En mode automatique, la première séparation sur une carte graphique commence par un test de vitesse de chaque précision (environ une minute), et la plus rapide est mémorisée. Le fp16 donne le même son (écart inférieur à −60 dB).",
    ),
    (
        "Last speed test: {list}. Kept: {precision}.",
        "Dernier test de vitesse : {list}. Retenu : {precision}.",
    ),
    (
        "Test again",
        "Refaire le test",
    ),
    (
        "The speed test will be made again at the next separation.",
        "Le test de vitesse sera refait à la prochaine séparation.",
    ),
    (
        "Manual: {path}",
        "Manuel : {path}",
    ),
    (
        "The manual could not be opened ({err}). Open this file in your browser: {path}",
        "Le manuel n'a pas pu être ouvert ({err}). Ouvrez ce fichier dans votre navigateur : {path}",
    ),
    (
        "A processing is running",
        "Un traitement est en cours",
    ),
    (
        "If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time.",
        "Si vous quittez maintenant, il s'arrête. Une séparation des voix interrompue reprend là où elle s'est arrêtée la fois suivante.",
    ),
    (
        "Continue the processing",
        "Continuer le traitement",
    ),
    (
        "Theme:",
        "Thème :",
    ),
    (
        "System theme",
        "Thème du système",
    ),
    (
        "Dark",
        "Foncé",
    ),
    (
        "Light",
        "Clair",
    ),
    (
        "This file has no 7.1, 5.1, stereo or mono track.",
        "Ce fichier n'a pas de piste 7.1, 5.1, stéréo ou mono.",
    ),
    (
        "Mono track: for a 5.1 or 7.1 output, the missing channels will be built from it.",
        "Piste mono : pour une sortie en 5.1 ou 7.1, les canaux manquants seront construits à partir d'elle.",
    ),
    (
        "Stereo track: for a 5.1 or 7.1 output, the missing channels will be built from it.",
        "Piste stéréo : pour une sortie en 5.1 ou 7.1, les canaux manquants seront construits à partir d'elle.",
    ),
    (
        "Video or audio (7.1, 5.1, stereo or mono)",
        "Vidéo ou son (7.1, 5.1, stéréo ou mono)",
    ),
    (
        "no 7.1, 5.1, stereo or mono track in this file",
        "aucune piste 7.1, 5.1, stéréo ou mono dans ce fichier",
    ),
    (
        "This track cannot be used: choose a 7.1, 5.1, stereo or mono track.",
        "Cette piste ne peut pas servir : choisissez une piste 7.1, 5.1, stéréo ou mono.",
    ),
    (
        "the chosen track has {n} channels: a 7.1, 5.1, stereo or mono track is needed",
        "la piste choisie a {n} canaux : il faut une piste 7.1, 5.1, stéréo ou mono",
    ),
    (
        "Mono track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        "Piste mono : une pseudo-piste 5.1 est construite à partir d'elle (voix au Centre, ambiance autour).",
    ),
    (
        "Stereo track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        "Piste stéréo : une pseudo-piste 5.1 est construite à partir d'elle (voix au Centre, ambiance autour).",
    ),
    (
        "Excerpt already separated: reused.",
        "Extrait déjà séparé : réutilisé.",
    ),
    (
        "Extracting the excerpt",
        "Extraction de l'extrait",
    ),
    (
        "Quick listen: the voice level is measured on this excerpt only; the export measures it on the whole file.",
        "Écoute rapide : le niveau de la voix est mesuré sur cet extrait seulement ; l'export le mesure sur tout le fichier.",
    ),
    (
        "Quick listen: only this excerpt is separated ({start} to {end}). The export will separate the whole file.",
        "Écoute rapide : seul cet extrait est séparé ({start} à {end}). L'export séparera tout le fichier.",
    ),
    (
        "Renders the excerpt with the current settings, then plays it. Only this excerpt is separated, not the whole file (about a minute for 30 seconds).",
        "Produit l'extrait avec les réglages actuels, puis le joue. Seul cet extrait est séparé, pas le fichier entier (environ une minute pour 30 secondes).",
    ),
    (
        "Voice separation of the excerpt",
        "Séparation des voix de l'extrait",
    ),
    (
        "The audio track to process. A 5.1 or 7.1 track is used as it is; a stereo or mono track becomes a pseudo 5.1 track.",
        "La piste son à traiter. Une piste 5.1 ou 7.1 est utilisée telle quelle ; une piste stéréo ou mono devient une pseudo-piste 5.1.",
    ),
    (
        "The file written with the processed track. You can also type another name or folder here.",
        "Le fichier écrit avec la piste traitée. Vous pouvez aussi taper ici un autre nom ou un autre dossier.",
    ),
    (
        "How much of the music and effects stays in the Centre channel, under the voice. Lower = clearer voice; higher = closer to the original Centre.",
        "Quantité de musique et d'effets gardée dans le canal Centre, sous la voix. Plus bas = voix plus nette ; plus haut = plus proche du Centre d'origine.",
    ),
    (
        "Brings the voice to an even loudness (normalisation, compressor, limiter): quiet lines are raised, loud ones held back.",
        "Amène la voix à un niveau régulier (normalisation, compresseur, limiteur) : les répliques faibles sont remontées, les fortes retenues.",
    ),
    (
        "Lowers the music and effects of the other channels (fronts and rears) while someone speaks, so that the voice stands out.",
        "Baisse la musique et les effets des autres canaux (avant et arrière) pendant qu'on parle, pour que la voix ressorte.",
    ),
    (
        "How much the fronts and rears are lowered during the dialogue. 0 dB = no lowering.",
        "De combien les canaux avant et arrière sont baissés pendant les dialogues. 0 dB = aucune baisse.",
    ),
    (
        "Level of the separated voice above which it counts as speech. Lower it if quiet lines are missed; raise it if the ambiance drops while nobody speaks.",
        "Niveau de la voix séparée au-dessus duquel on considère qu'on parle. Baissez-le si des répliques faibles sont manquées ; montez-le si l'ambiance baisse alors que personne ne parle.",
    ),
    (
        "Level of this channel in the final track, applied after every effect (ducking, limiter). 0 dB = unchanged. Above 0 dB the channel is made louder; a safety limiter then keeps it from clipping, but loud scenes may sound crushed.",
        "Niveau de ce canal dans la piste finale, appliqué après tous les effets (ducking, limiteur). 0 dB = inchangé. Au-dessus de 0 dB, le canal est renforcé ; un limiteur de sécurité empêche alors la saturation, mais les scènes fortes peuvent paraître écrasées.",
    ),
    (
        "Highest peak allowed on every channel: a limiter keeps the sound below it so that it never clips.",
        "Crête la plus haute permise sur chaque canal : un limiteur garde le son en dessous pour qu'il ne sature jamais.",
    ),
    (
        "Audio format of the new track. AC3 is read by every player and TV; E-AC3 sounds better but some older devices cannot read it; FLAC is lossless but makes a large file.",
        "Format audio de la nouvelle piste. L'AC3 est lu par tous les lecteurs et téléviseurs ; l'E-AC3 sonne mieux mais certains appareils anciens ne le lisent pas ; le FLAC est sans perte mais donne un gros fichier.",
    ),
    (
        "Best: each moment is separated in 4 overlapping blocks, for the cleanest voice. Fast: 2 blocks, about twice as fast, slightly less clean.",
        "Maximale : chaque instant est séparé dans 4 blocs qui se chevauchent, pour la voix la plus propre. Rapide : 2 blocs, environ deux fois plus vite, un peu moins propre.",
    ),
    (
        "Runs the voice separation on the graphics card (much faster). Unticked, or if the card cannot be used, the processor does it.",
        "Fait la séparation des voix sur la carte graphique (bien plus rapide). Décoché, ou si la carte ne peut pas servir, c'est le processeur qui la fait.",
    ),
    (
        "Also copies the original audio tracks into the output file, after the new track (which stays the default one).",
        "Copie aussi les pistes son d'origine dans le fichier produit, après la nouvelle piste (qui reste celle par défaut).",
    ),
    (
        "Moment where the excerpt starts. With a picture, it can start a few seconds earlier: a video can only be cut on certain pictures.",
        "Moment où commence l'extrait. Avec une image, il peut commencer quelques secondes plus tôt : une vidéo ne peut être coupée que sur certaines images.",
    ),
    (
        "Plays the original excerpt, to compare.",
        "Joue l'extrait original, pour comparer.",
    ),
    (
        "Plays the processed excerpt.",
        "Joue l'extrait traité.",
    ),
    (
        "Stops playback.",
        "Arrête la lecture.",
    ),
    (
        "Processes the whole file and writes the output file. The voice separation by the AI, the longest step, comes first; it is done once per file. It locks the settings until “Clean up”: judge them first on an excerpt.",
        "Traite le fichier entier et écrit le fichier produit. La séparation des voix par l'IA, l'étape la plus longue, vient d'abord ; elle est faite une seule fois par fichier. Verrouille les réglages jusqu'au « Nettoyer » : jugez-les d'abord sur un extrait.",
    ),
    (
        "Stops the running processing. An interrupted voice separation resumes where it stopped the next time.",
        "Arrête le traitement en cours. Une séparation des voix interrompue reprend là où elle s'était arrêtée la fois suivante.",
    ),
    (
        "Finer settings: voice loudness and compressor, ducking timings, name of the new track, work folder, and where the separation model is.",
        "Réglages plus fins : sonie et compresseur de la voix, temps du ducking, nom de la nouvelle piste, dossier de travail, et emplacement du modèle de séparation.",
    ),
    (
        "Puts every setting back to its default value: yours if you saved some, or the original ones (the Preferences and the work folder are kept).",
        "Remet tous les réglages à leur valeur par défaut : les vôtres si vous en avez enregistré, ou ceux d'origine (les Préférences et le dossier de travail sont gardés).",
    ),
    (
        "Opens the folder of the file produced by the last export.",
        "Ouvre le dossier du fichier produit par le dernier export.",
    ),
    (
        "Language of the interface and of the manual.",
        "Langue de l'interface et du manuel.",
    ),
    (
        "Colours of the interface: those of the system, dark or light.",
        "Couleurs de l'interface : celles du système, foncées ou claires.",
    ),
    (
        "Number format used by the separation model on the graphics card. Automatic picks the fastest one for this computer.",
        "Format des nombres utilisé par le modèle de séparation sur la carte graphique. Automatique choisit le plus rapide pour cet ordinateur.",
    ),
    (
        "Average loudness given to the voice before the compressor. Higher: the voice is compressed more, its level is more even. Lower: it is compressed less. Original value: −23 LUFS.",
        "Sonie moyenne donnée à la voix avant le compresseur. Plus haut : la voix est davantage compressée, son niveau est plus régulier. Plus bas : elle l'est moins. Valeur d'origine : −23 LUFS.",
    ),
    (
        "Level above which the compressor holds the voice back. Lower: quiet and loud lines come closer together. Higher: only the loudest lines are held back. Original value: −30 dB.",
        "Niveau au-dessus duquel le compresseur retient la voix. Plus bas : les répliques faibles et fortes se rapprochent. Plus haut : seules les plus fortes sont retenues. Valeur d'origine : −30 dB.",
    ),
    (
        "How strongly the voice is held back above the threshold: at 3 : 1, a line 3 dB louder comes out only 1 dB louder. 1 : 1 = no compression; very high, the voice loses its natural variations. Original value: 3 : 1.",
        "Force avec laquelle la voix est retenue au-dessus du seuil : à 3 : 1, une réplique plus forte de 3 dB ne ressort que 1 dB plus fort. 1 : 1 = aucune compression ; très haut, la voix perd ses nuances naturelles. Valeur d'origine : 3 : 1.",
    ),
    (
        "Time the compressor takes to react when the voice gets louder. Shorter: shouts are held back at once, but words can sound dull. Longer: words keep their bite, but the start of a shout gets through. Original value: 15 ms.",
        "Temps mis par le compresseur pour réagir quand la voix devient plus forte. Plus court : les cris sont retenus aussitôt, mais les mots peuvent sembler ternes. Plus long : les mots restent nets, mais le début d'un cri passe. Valeur d'origine : 15 ms.",
    ),
    (
        "Time the compressor takes to let go when the voice gets quieter. Too short: the level wavers between words. Too long: a quiet line right after a shout stays too quiet. Original value: 250 ms.",
        "Temps mis par le compresseur pour relâcher la voix quand elle redevient plus faible. Trop court : le niveau varie entre les mots. Trop long : une réplique faible juste après un cri reste trop faible. Valeur d'origine : 250 ms.",
    ),
    (
        "Average loudness given to the voice after the compressor: the main setting for the volume of the dialogue. Raise it by 1 or 2 dB if the voices are still too quiet, lower it if they are too loud. Original value: −18 LUFS.",
        "Sonie moyenne donnée à la voix après le compresseur : c'est le réglage principal du volume des dialogues. Montez-la de 1 ou 2 dB si les voix restent trop faibles, baissez-la si elles sont trop fortes. Valeur d'origine : −18 LUFS.",
    ),
    (
        "Voice peaks above this level are held back; the whole voice is then moved so that this level becomes the “Voice peak level”. Lower: a louder, denser voice, crushed if too low. Original value: −3 dB.",
        "Les crêtes de la voix au-dessus de ce niveau sont retenues ; toute la voix est ensuite décalée pour que ce niveau devienne le « Niveau maximal de la voix ». Plus bas : voix plus forte et plus dense, écrasée si c'est trop bas. Valeur d'origine : −3 dB.",
    ),
    (
        "Highest peak of the processed voice. The whole voice moves with it: 1 dB lower here makes the dialogue 1 dB quieter. Original value: −1 dB.",
        "Crête la plus haute de la voix traitée. Toute la voix suit ce réglage : 1 dB de moins ici baisse les dialogues de 1 dB. Valeur d'origine : −1 dB.",
    ),
    (
        "Longest silence between two lines during which the ambiance stays lowered. Longer: it stays low through the whole conversation. Shorter: it comes back up in each pause and may seem to pump. Original value: 1.5 s.",
        "Plus long silence entre deux répliques pendant lequel l'ambiance reste baissée. Plus long : elle reste basse pendant toute la conversation. Plus court : elle remonte à chaque pause et peut sembler « pomper ». Valeur d'origine : 1,5 s.",
    ),
    (
        "Time the ambiance takes to go down, just before the first word. Shorter: a more abrupt drop. Longer: a gentler drop, which starts earlier. Original value: 0.4 s.",
        "Temps mis par l'ambiance pour baisser, juste avant le premier mot. Plus court : la baisse est plus brusque. Plus long : elle est plus douce et commence plus tôt. Valeur d'origine : 0,4 s.",
    ),
    (
        "Time the ambiance takes to come back up after the last word. Shorter: a more abrupt return. Longer: a gentler, less noticeable one. Original value: 0.5 s.",
        "Temps mis par l'ambiance pour remonter après le dernier mot. Plus court : le retour est plus brusque. Plus long : il est plus doux et s'entend moins. Valeur d'origine : 0,5 s.",
    ),
    (
        "Name of the new audio track, shown in the audio menu of players. If you empty this field, the program's own name is used again.",
        "Nom de la nouvelle piste son, affiché dans le menu audio des lecteurs. Si vous videz ce champ, le nom prévu par le programme est repris.",
    ),
    (
        "The model {old}, saved in the settings by an earlier version, is no longer used: the program uses the one supplied with it ({new}).",
        "Le modèle {old}, enregistré dans les réglages par une version précédente, n'est plus utilisé : le programme se sert de celui qui est fourni avec lui ({new}).",
    ),
    (
        "The fp16 variants of the model were not found next to {file}: no speed test, the fp32 model is used.",
        "Les variantes fp16 du modèle sont introuvables à côté de {file} : pas de test de vitesse, le modèle fp32 est utilisé.",
    ),
    (
        "Folder of the work files (separated voice and ambiance: about 5 GB for 2 hours). Choose a disk with enough free space. After a change, the files already separated must be separated again.",
        "Dossier des fichiers de travail (voix et ambiance séparées : environ 5 Go pour 2 heures). Choisissez un disque qui a assez de place. Après un changement, les fichiers déjà séparés doivent être séparés de nouveau.",
    ),
    (
        "New track and output file",
        "Nouvelle piste et fichier produit",
    ),
    (
        "Bit rate:",
        "Débit :",
    ),
    (
        "same as the original track",
        "identique à la piste d'origine",
    ),
    (
        "Bit rate of the new track, for AC3 and E-AC3. Same as the original track: that of the track you process, but at least 384 kb/s. If it is above what the format allows (640 kb/s in AC3, 1024 kb/s in E-AC3), a window asks you to choose. If a player cannot read the new track, try 448 kb/s.",
        "Débit de la nouvelle piste, en AC3 et en E-AC3. Identique à la piste d'origine : celui de la piste que vous traitez, mais au moins 384 kb/s. S'il dépasse ce que permet le format (640 kb/s en AC3, 1024 kb/s en E-AC3), une fenêtre vous demande de choisir. Si un lecteur ne lit pas la nouvelle piste, essayez 448 kb/s.",
    ),
    (
        "Bit rate too high for {codec}\n\nThe track to process ({track}) is above what {codec} allows ({max} kb/s). Choose the bit rate of the new track for this file: 640 kb/s sounds a little better, 448 kb/s is read by more players.",
        "Débit trop élevé pour le format {codec}\n\nLa piste à traiter ({track}) dépasse ce que permet le format {codec} ({max} kb/s). Choisissez le débit de la nouvelle piste pour ce fichier : 640 kb/s sonne un peu mieux, 448 kb/s est lu par davantage de lecteurs.",
    ),
    (
        "French",
        "français",
    ),
    (
        "German",
        "allemand",
    ),
    (
        "Spanish",
        "espagnol",
    ),
    (
        "English",
        "anglais",
    ),
    (
        "track {n} ({codec})",
        "piste {n} ({codec})",
    ),
    ("Found: track {n}", "Trouvés : piste {n}"),
    ("None in {language}", "Aucun en {language}"),
    ("Sound without picture", "Son sans image"),
    (
        "Forced subtitles shown by default: {track}. The other subtitles are kept.",
        "Sous-titres forcés affichés par défaut : {track}. Les autres sous-titres sont gardés.",
    ),
    (
        "Forced subtitles shown by default: {track}. The other subtitles are removed.",
        "Sous-titres forcés affichés par défaut : {track}. Les autres sous-titres sont supprimés.",
    ),
    (
        "Forced subtitles shown by default",
        "Sous-titres forcés affichés par défaut",
    ),
    (
        "If the video has forced subtitles (those that translate only the foreign lines) in the language of the interface, puts them first and marks them “default” and “forced”, so that players show them by themselves.",
        "Si la vidéo a des sous-titres forcés (ceux qui ne traduisent que les passages en langue étrangère) dans la langue de l'interface, les place en premier et les marque « par défaut » et « forcés », pour que les lecteurs les affichent d'eux-mêmes.",
    ),
    (
        "Keep the other subtitles",
        "Garder les autres sous-titres",
    ),
    (
        "Also copies the other subtitle tracks, after the forced ones. Unticked, only the forced subtitles are kept in the output file.",
        "Copie aussi les autres pistes de sous-titres, après les sous-titres forcés. Décoché, seuls les sous-titres forcés sont gardés dans le fichier produit.",
    ),
    (
        "Save as default",
        "Enregistrer par défaut",
    ),
    (
        "Keeps the current settings, advanced ones included, as your default settings: the program starts with them, and “Reset” brings them back.",
        "Garde les réglages actuels, réglages avancés compris, comme vos réglages par défaut : le programme démarre avec eux, et « Réinitialiser » les rétablit.",
    ),
    (
        "Current settings saved as your default settings.",
        "Réglages actuels enregistrés comme vos réglages par défaut.",
    ),
    (
        "The default settings could not be saved: {err}",
        "Impossible d'enregistrer les réglages par défaut : {err}",
    ),
    (
        "Which default settings?",
        "Quels réglages par défaut ?",
    ),
    (
        "You saved your own default settings. Bring them back, or go back to the original settings of the program? Your saved settings are not deleted.",
        "Vous avez enregistré vos propres réglages par défaut. Les rétablir, ou revenir aux réglages d'origine du programme ? Vos réglages enregistrés ne sont pas effacés.",
    ),
    (
        "Original settings",
        "Réglages d'origine",
    ),
    (
        "My settings",
        "Mes réglages",
    ),
    ("Choose the work folder", "Choisir le dossier de travail"),
    (
        "Opens a window to choose the work folder.",
        "Ouvre une fenêtre pour choisir le dossier de travail.",
    ),
    (
        "Default folder",
        "Dossier par défaut",
    ),
    (
        "Goes back to the work folder the program uses when none is chosen.",
        "Revient au dossier de travail que le programme utilise quand aucun n'est choisi.",
    ),
    (
        "Separation model:",
        "Modèle de séparation :",
    ),
    (
        "The separation model used, supplied with the program. For information only: it cannot be changed. Its fp16 variants are in the same folder.",
        "Le modèle de séparation utilisé, fourni avec le programme. Pour information seulement : il ne peut pas être changé. Ses variantes fp16 sont dans le même dossier.",
    ),
    (
        "Voice (when “Even voice level” is ticked)",
        "Voix (si « Niveau de voix régulier » est coché)",
    ),
    (
        "Ducking (when “Enable ducking” is ticked)",
        "Ducking (si « Activer le ducking » est coché)",
    ),
    (
        "New track and folders",
        "Nouvelle piste et dossiers",
    ),
    (
        "The folder window could not be opened ({err}).",
        "La fenêtre de choix du dossier n'a pas pu s'ouvrir ({err}).",
    ),
    (
        "exported",
        "exporté",
    ),
    (
        "voices separated, not exported yet",
        "voix séparées, pas encore exporté",
    ),
    (
        "processing unfinished",
        "traitement inachevé",
    ),
    ("excerpts or analysis only", "extraits ou analyse seulement"),
    (
        "{film}: {size}, {state}",
        "{film} : {size}, {state}",
    ),
    (
        "{n} MB",
        "{n} Mo",
    ),
    (
        "{n} GB",
        "{n} Go",
    ),
    (
        "Clean up the work files?",
        "Nettoyer les fichiers de travail ?",
    ),
    (
        "The work folder still holds data for these files. Tick those to clean up before quitting.",
        "Le dossier de travail contient encore des données pour ces fichiers. Cochez ceux à nettoyer avant de quitter.",
    ),
    (
        "After a clean-up, processing the file again starts from the beginning, voice separation included. The exported files are not deleted.",
        "Après un nettoyage, traiter de nouveau le fichier reprend tout depuis le début, séparation des voix comprise. Les fichiers exportés ne sont pas supprimés.",
    ),
    (
        "Clean up and quit",
        "Nettoyer et quitter",
    ),
    (
        "Quit without cleaning up",
        "Quitter sans nettoyer",
    ),
    (
        "The work files could not be deleted: {err}",
        "Les fichiers de travail n'ont pas pu être supprimés : {err}",
    ),
    (
        "Settings locked while the processing runs.",
        "Réglages verrouillés pendant le traitement.",
    ),
    (
        "Settings locked: this file keeps those with which its processing began, so that the sound stays the same from beginning to end. To change them, click “Clean up”: the processing then starts again from the beginning.",
        "Réglages verrouillés : ce fichier garde ceux du début de son traitement, pour que le son reste le même du début à la fin. Pour les modifier, cliquez sur « Nettoyer » : le traitement reprendra alors depuis le début.",
    ),
    ("Save the log", "Enregistrer le journal"),
    ("Keeps this log, with the settings used, in the saved logs.", "Garde ce journal, avec les réglages utilisés, dans les journaux enregistrés."),
    ("Saved logs…", "Journaux enregistrés…"),
    ("Saved logs", "Journaux enregistrés"),
    ("Opens the logs you saved, to read them again or delete them.", "Ouvre les journaux que vous avez enregistrés, pour les relire ou les effacer."),
    ("Save the log of “{film}”?", "Enregistrer le journal de « {film} » ?"),
    ("It holds the settings used and each step of the processing: useful to compare settings or to report a problem. If you do not save it, it is lost when another file is processed or when the program closes.", "Il contient les réglages utilisés et chaque étape du traitement : utile pour comparer des réglages ou signaler un problème. Si vous ne l'enregistrez pas, il est perdu au traitement d'un autre fichier ou à la fermeture du programme."),
    ("Do not save", "Ne pas enregistrer"),
    ("Save", "Enregistrer"),
    ("Log saved: see “Saved logs…”.", "Journal enregistré : voir « Journaux enregistrés… »."),
    ("The log could not be saved: {err}", "Le journal n'a pas pu être enregistré : {err}"),
    ("No saved log.", "Aucun journal enregistré."),
    ("Delete the ticked logs", "Effacer les journaux cochés"),
    ("Delete all", "Tout effacer"),
    ("Delete the ticked logs?", "Effacer les journaux cochés ?"),
    ("Delete all the saved logs?", "Effacer tous les journaux enregistrés ?"),
    ("They cannot be brought back. Your files and their work files are not touched.", "Ils ne pourront pas être récupérés. Vos fichiers et leurs fichiers de travail ne sont pas touchés."),
    ("Delete", "Effacer"),
    ("Close", "Fermer"),
    ("The logs could not be deleted: {err}", "Les journaux n'ont pas pu être effacés : {err}"),
    ("Settings used:", "Réglages utilisés :"),
    ("original value: {value}", "valeur d'origine : {value}"),
    ("yes", "oui"),
    ("no", "non"),
    ("Even voice level:", "Niveau de voix régulier :"),
    ("Compressor knee:", "Genou du compresseur :"),
    ("Ducking:", "Ducking :"),
    ("Final levels:", "Niveaux finaux :"),
    ("Graphics card:", "Carte graphique :"),
    ("Original audio tracks kept:", "Pistes son d'origine gardées :"),
    ("Forced subtitles shown by default:", "Sous-titres forcés affichés par défaut :"),
    ("Other subtitles kept:", "Autres sous-titres gardés :"),
    (
        "File format:",
        "Format du fichier :",
    ),
    (
        "Channels:",
        "Canaux :",
    ),
    (
        "Audio format:",
        "Format audio :",
    ),
    (
        "Format of the output file. For a video, MKV keeps everything; MP4 and MOV are read by more devices, but keep neither subtitles made of pictures nor every audio track. For sound without picture, MKA keeps the original tracks; the other formats hold the new track alone. What the chosen format does not keep is written next to it. It does not touch the processing: it can still be changed when the settings are locked.",
        "Format du fichier produit. Pour une vidéo, le MKV garde tout ; le MP4 et le MOV sont lus par davantage d'appareils, mais ne gardent ni les sous-titres faits d'images ni toutes les pistes son. Pour un son sans image, le MKA garde les pistes d'origine ; les autres formats contiennent la nouvelle piste seule. Ce que le format choisi ne garde pas est écrit à côté. Il ne touche pas au traitement : vous pouvez encore le changer quand les réglages sont verrouillés.",
    ),
    (
        "Number of channels of the new track. 5.1: for a home cinema. As in the original: as many as the track you process. Stereo: for a television, a computer or headphones; the voices go to both sides, as loud as in 5.1. 7.1: from a track with fewer channels, the sides and the back share the two rears of the 5.1, so nothing more is heard; the sound is then written in FLAC, which fewer devices read.",
        "Nombre de canaux de la nouvelle piste. 5.1 : pour un home cinéma. Comme l'original : autant que la piste que vous traitez. Stéréo : pour un téléviseur, un ordinateur ou un casque ; les voix vont des deux côtés, aussi fortes qu'en 5.1. 7.1 : à partir d'une piste qui a moins de canaux, les côtés et l'arrière se partagent les deux canaux arrière du 5.1, donc rien de plus ne s'entend ; le son est alors écrit en FLAC, que moins d'appareils lisent.",
    ),
    (
        "as in the original",
        "comme l'original",
    ),
    (
        "stereo",
        "stéréo",
    ),
    (
        "mono",
        "mono",
    ),
    (
        "Boosted voices, mono",
        "Voix renforcées, mono",
    ),
    (
        "Boosted voices, stereo",
        "Voix renforcées, stéréo",
    ),
    (
        "7.1 boosted voices",
        "7.1 voix renforcées",
    ),
    (
        "MKV (keeps everything)",
        "MKV (garde tout)",
    ),
    (
        "MKA (keeps every track)",
        "MKA (garde toutes les pistes)",
    ),
    (
        "FLAC (lossless)",
        "FLAC (sans perte)",
    ),
    (
        "WAV (uncompressed)",
        "WAV (non compressé)",
    ),
    (
        "MP3 (stereo)",
        "MP3 (stéréo)",
    ),
    (
        "MP3 has two channels at most: the new track is written in stereo.",
        "Le MP3 a deux canaux au maximum : la nouvelle piste est écrite en stéréo.",
    ),
    (
        "{format} holds one audio track: the picture, the original tracks and the subtitles are not kept.",
        "{format} : une seule piste son dans le fichier ; l'image, les pistes d'origine et les sous-titres ne sont pas gardés.",
    ),
    (
        "{format} holds one track: the original tracks are not kept.",
        "{format} : une seule piste dans le fichier ; les pistes d'origine ne sont pas gardées.",
    ),
    (
        "{format} cannot hold these original audio tracks, which are not kept: {tracks}.",
        "Le {format} ne peut pas contenir ces pistes son d'origine, qui ne sont pas gardées : {tracks}.",
    ),
    (
        "{format} only holds text subtitles; these ones, made of pictures, are not kept: {tracks}.",
        "Le {format} n'accepte que les sous-titres en texte ; ceux-ci, faits d'images, ne sont pas gardés : {tracks}.",
    ),
    (
        "MOV does not say which subtitles are forced.",
        "Le MOV n'indique pas quels sous-titres sont forcés.",
    ),
    (
        "7.1 sound is written in FLAC (in AAC in a MOV file): AC3 and E-AC3 stop at 5.1.",
        "Le son 7.1 est écrit en FLAC (en AAC dans un MOV) : l'AC3 et l'E-AC3 s'arrêtent au 5.1.",
    ),
    (
        "This file cannot be written in {format}: choose {other}, which holds everything. ({err})",
        "Ce fichier ne peut pas être écrit en {format} : choisissez {other}, qui accepte tout. ({err})",
    ),
    (
        "Track names…",
        "Noms des pistes…",
    ),
    (
        "Names of the tracks",
        "Noms des pistes",
    ),
    (
        "Name",
        "Nom",
    ),
    (
        "Language",
        "Langue",
    ),
    (
        "No name",
        "Sans nom",
    ),
    (
        "Not specified",
        "Non précisée",
    ),
    (
        "Picture",
        "Image",
    ),
    (
        "Sound",
        "Son",
    ),
    (
        "Subtitles",
        "Sous-titres",
    ),
    (
        "(not in the output file)",
        "(absente du fichier produit)",
    ),
    (
        "Picture {n}: {codec} {size}",
        "Image {n} : {codec} {size}",
    ),
    (
        "Original track {n}: {codec} {layout}",
        "Piste d'origine {n} : {codec} {layout}",
    ),
    (
        "Subtitles {n}: {codec}",
        "Sous-titres {n} : {codec}",
    ),
    (
        "New track, boosted voices: {format}",
        "Nouvelle piste, voix renforcées : {format}",
    ),
    (
        "Restore the original names",
        "Rétablir les noms d'origine",
    ),
    (
        "Puts back the names and languages of the original file and, for the new track, the name of the advanced settings.",
        "Remet les noms et les langues du fichier d'origine et, pour la nouvelle piste, le nom des réglages avancés.",
    ),
    (
        "Changes the name and the language of each track of the output file: picture, sound, subtitles. They do not touch the sound: they can still be changed when the settings are locked.",
        "Change le nom et la langue de chaque piste du fichier produit : image, son, sous-titres. Ils ne touchent pas au son : ils restent modifiables quand les réglages sont verrouillés.",
    ),
    (
        "The names and languages that players show for each track of the output file. The original file is not changed, and neither is the sound.",
        "Les noms et les langues que les lecteurs affichent pour chaque piste du fichier produit. Ni le fichier d'origine ni le son ne sont modifiés.",
    ),
    (
        "The name shown in the menus of players. Empty: the track has no name.",
        "Le nom affiché dans les menus des lecteurs. Vide : la piste n'a pas de nom.",
    ),
    (
        "The language of the track: many players use it to choose the sound and the subtitles by themselves.",
        "La langue de la piste : beaucoup de lecteurs s'en servent pour choisir eux-mêmes le son et les sous-titres.",
    ),
    (
        "{format} does not keep the names of the tracks: choose MKV or MKA to keep them.",
        "{format} ne garde pas les noms des pistes : choisissez MKV ou MKA pour les garder.",
    ),
    (
        "{format} keeps the names, but some players do not show them. MKV is the safest choice.",
        "{format} garde les noms, mais certains lecteurs ne les affichent pas. MKV est le choix le plus sûr.",
    ),
    (
        "MOV does not know every language: Galician, for example, is not kept.",
        "MOV ne connaît pas toutes les langues : le galicien, par exemple, n'est pas gardé.",
    ),
    (
        "This format may not keep the names of the tracks. MKV is the safest choice.",
        "Ce format ne garde peut-être pas les noms des pistes. MKV est le choix le plus sûr.",
    ),
    (
        "Track changed: {track} → “{name}” [{language}]",
        "Piste modifiée : {track} → « {name} » [{language}]",
    ),
    (
        "Several languages",
        "Plusieurs langues",
    ),
    (
        "No dialogue",
        "Sans dialogue",
    ),
    (
        "Arabic",
        "Arabe",
    ),
    (
        "Basque",
        "Basque",
    ),
    (
        "Bulgarian",
        "Bulgare",
    ),
    (
        "Catalan",
        "Catalan",
    ),
    (
        "Chinese",
        "Chinois",
    ),
    (
        "Croatian",
        "Croate",
    ),
    (
        "Czech",
        "Tchèque",
    ),
    (
        "Danish",
        "Danois",
    ),
    (
        "Dutch",
        "Néerlandais",
    ),
    (
        "Estonian",
        "Estonien",
    ),
    (
        "Finnish",
        "Finnois",
    ),
    (
        "Galician",
        "Galicien",
    ),
    (
        "Greek",
        "Grec",
    ),
    (
        "Hebrew",
        "Hébreu",
    ),
    (
        "Hindi",
        "Hindi",
    ),
    (
        "Hungarian",
        "Hongrois",
    ),
    (
        "Icelandic",
        "Islandais",
    ),
    (
        "Indonesian",
        "Indonésien",
    ),
    (
        "Irish",
        "Irlandais",
    ),
    (
        "Italian",
        "Italien",
    ),
    (
        "Japanese",
        "Japonais",
    ),
    (
        "Korean",
        "Coréen",
    ),
    (
        "Latvian",
        "Letton",
    ),
    (
        "Lithuanian",
        "Lituanien",
    ),
    (
        "Malay",
        "Malais",
    ),
    (
        "Norwegian",
        "Norvégien",
    ),
    (
        "Persian",
        "Persan",
    ),
    (
        "Polish",
        "Polonais",
    ),
    (
        "Portuguese",
        "Portugais",
    ),
    (
        "Romanian",
        "Roumain",
    ),
    (
        "Russian",
        "Russe",
    ),
    (
        "Serbian",
        "Serbe",
    ),
    (
        "Slovak",
        "Slovaque",
    ),
    (
        "Slovenian",
        "Slovène",
    ),
    (
        "Swedish",
        "Suédois",
    ),
    (
        "Tamil",
        "Tamoul",
    ),
    (
        "Telugu",
        "Télougou",
    ),
    (
        "Thai",
        "Thaï",
    ),
    (
        "Turkish",
        "Turc",
    ),
    (
        "Ukrainian",
        "Ukrainien",
    ),
    (
        "Vietnamese",
        "Vietnamien",
    ),
    (
        "Welsh",
        "Gallois",
    ),
    (
        "Raise the quiet voices:",
        "Remonter les voix faibles :",
    ),
    (
        "Lower the loud voices:",
        "Baisser les voix fortes :",
    ),
    (
        "Compares each line of dialogue with the usual level of the voices of the file and raises the quiet and whispered ones. 50 % = half of the difference is taken away: a whisper is still a whisper, but you understand it. 0 % = quiet lines left as they are.",
        "Compare chaque réplique au niveau habituel des voix du fichier et remonte celles qui sont faibles ou chuchotées. 50 % = la moitié de l'écart est retirée : un chuchotement reste un chuchotement, mais vous le comprenez. 0 % = répliques faibles laissées telles quelles.",
    ),
    (
        "Does the same for the loud lines and shouts: 50 % = half of the difference is taken away. The compressor (“Even voice level”) already holds them back: leave 0 % if you want shouts to stay strong.",
        "Fait de même pour les répliques fortes et les cris : 50 % = la moitié de l'écart est retirée. Le compresseur (« Niveau de voix régulier ») les retient déjà : laissez 0 % si vous voulez que les cris restent forts.",
    ),
    (
        "Measuring the usual level of the voices on short samples of the file (once per file).",
        "Mesure du niveau habituel des voix sur de courts échantillons du fichier (une seule fois par fichier).",
    ),
    (
        "Measuring the usual level of the voices",
        "Mesure du niveau habituel des voix",
    ),
    (
        "Measuring the lines of dialogue",
        "Mesure des répliques",
    ),
    (
        "Quiet and loud voices: {n} lines of dialogue, {up} raised (by {max} dB at most), {down} lowered (by {min} dB at most).",
        "Équilibre des voix : {n} répliques, {up} remontées (de {max} dB au plus), {down} baissées (de {min} dB au plus).",
    ),
    (
        "Quiet and loud voices: too little dialogue to compare the lines, nothing changed.",
        "Équilibre des voix : trop peu de dialogues pour comparer les répliques, rien n'est changé.",
    ),
    (
        "Quick listen: the voice level is estimated on samples of the file; the export measures it on the whole file.",
        "Écoute rapide : le niveau de la voix est estimé sur des échantillons du fichier ; l'export le mesure sur tout le fichier.",
    ),
    (
        "Work files…",
        "Fichiers de travail…",
    ),
    (
        "Work files",
        "Fichiers de travail",
    ),
    (
        "The work files take {size} in all. Tick the files whose data you no longer need.",
        "Les fichiers de travail occupent {size} au total. Cochez les fichiers dont les données ne vous servent plus.",
    ),
    (
        "Clean up the ticked files",
        "Nettoyer les fichiers cochés",
    ),
    (
        "Clean up all",
        "Tout nettoyer",
    ),
    (
        "Clean up the ticked files?",
        "Nettoyer les fichiers cochés ?",
    ),
    (
        "Clean up all the work files?",
        "Nettoyer tous les fichiers de travail ?",
    ),
    (
        "The work files cannot be brought back: processing these files again starts from the beginning, voice separation included. Your files and the saved logs are not touched.",
        "Les fichiers de travail ne pourront pas être récupérés : traiter de nouveau ces fichiers reprendra tout depuis le début, séparation des voix comprise. Vos fichiers et les journaux enregistrés ne sont pas touchés.",
    ),
    (
        "There are no work files.",
        "Il n'y a aucun fichier de travail.",
    ),
    (
        "The work files have been cleaned up.",
        "Les fichiers de travail ont bien été nettoyés.",
    ),
    (
        "being processed: cannot be cleaned up now",
        "traitement en cours : ne peut pas être nettoyé maintenant",
    ),
    (
        "voices separated by an earlier version of the program",
        "voix séparées par une version précédente du programme",
    ),
    (
        "{state}, file not found",
        "{state}, fichier introuvable",
    ),
    (
        "This file is being processed: its work files cannot be cleaned up now.",
        "Ce fichier est en cours de traitement : ses fichiers de travail ne peuvent pas être nettoyés maintenant.",
    ),
    ("Analyse and adjust", "Analyser et régler"),
    ("Optional: finds the dialogue in samples of the file, measures the voices and the ambiance, and suggests the settings that suit them. You choose whether to use them, and can then change them. Takes a few minutes, once per file; the export takes as long as before.", "Facultatif : repère les dialogues dans des échantillons du fichier, mesure les voix et l'ambiance, puis propose les réglages qui leur conviennent. Vous choisissez de les utiliser ou non, et pouvez ensuite les modifier. Prend quelques minutes, une seule fois par fichier ; l'export dure aussi longtemps qu'avant."),
    ("Analysis of the file", "Analyse du fichier"),
    ("Analysis finished.", "Analyse terminée."),
    ("Keep my settings", "Garder mes réglages"),
    ("Use these settings", "Utiliser ces réglages"),
    ("Suggested settings in place: listen to an excerpt, then change what you like.", "Réglages proposés en place : écoutez un extrait, puis modifiez ce que vous voulez."),
    ("File already analysed: measurements reused.", "Fichier déjà analysé : mesures réutilisées."),
    ("Reading samples of the file", "Lecture d'échantillons du fichier"),
    ("Analysis: {n} samples of 6 seconds, spread over the file.", "Analyse : {n} échantillons de 6 secondes, répartis dans le fichier."),
    ("{speech} of dialogue found in {listened} of samples spread over the file.", "Dialogues repérés : {speech}, dans {listened} d'échantillons répartis dans le fichier."),
    ("This is too little to choose settings: yours have not been changed.", "C'est trop peu pour choisir des réglages : les vôtres n'ont pas été modifiés."),
    ("• The voices already stand out well: {n} dB above the ambiance.", "• Les voix ressortent déjà bien : {n} dB au-dessus de l'ambiance."),
    ("• The ambiance is rather loud: the voices are only {n} dB above it.", "• L'ambiance est assez forte : les voix ne la dépassent que de {n} dB."),
    ("• The ambiance partly covers the voices, which are only {n} dB above it.", "• L'ambiance couvre en partie les voix, qui ne la dépassent que de {n} dB."),
    ("• The ambiance covers the voices: it is as loud as they are, or louder.", "• L'ambiance couvre les voix : elle est aussi forte qu'elles, ou plus forte."),
    ("• The quiet lines are {below} dB below the usual level of the voices, the loud ones {above} dB above it.", "• Les répliques faibles sont {below} dB sous le niveau habituel des voix, les fortes {above} dB au-dessus."),
    ("Your settings already suit this file.", "Vos réglages conviennent déjà à ce fichier."),
    ("Suggested settings (current value → suggested value):", "Réglages proposés (valeur actuelle → valeur proposée) :"),
    ("They aim at clear dialogue in an ordinary, quiet room. It is a starting point: listen to an excerpt, then change what you like. They suit this file only: analyse each file.", "Ils visent des dialogues clairs dans une pièce ordinaire et calme. C'est un point de départ : écoutez un extrait, puis modifiez ce que vous voulez. Ils ne conviennent qu'à ce fichier : analysez chaque fichier."),
];
