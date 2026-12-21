//! French texts (key: the English text used in the sources).

pub const STRINGS: &[(&str, &str)] = &[
    ("Choose…", "Choisir…"),
    ("Film:", "Film :"),
    ("Audio track:", "Piste son :"),
    ("Output file:", "Fichier produit :"),
    ("Voice (Centre channel)", "Voix (canal Centre)"),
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
    ("Enable ducking", "Activer le ducking"),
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
    ("Anti-clipping ceiling:", "Plafond anti-saturation :"),
    ("Format:", "Format :"),
    ("best", "maximale"),
    ("fast (2× shorter)", "rapide (2× plus court)"),
    ("Separation quality:", "Qualité de séparation :"),
    ("Graphics card", "Carte graphique"),
    (
        "Keep the original audio tracks",
        "Garder les pistes son d'origine",
    ),
    ("Excerpt from:", "Extrait à partir de :"),
    ("Listen to 30 s", "Écouter 30 s"),
    ("▶ Original", "▶ Original"),
    ("▶ Processed", "▶ Traité"),
    ("Start the export", "Lancer l'export"),
    ("Prepare", "Préparer"),
    (
        "AI voice separation: the longest step, done once per film",
        "Séparation des voix par l'IA : l'étape la plus longue, faite une seule fois par film",
    ),
    ("Stop", "Arrêter"),
    ("Advanced settings…", "Réglages avancés…"),
    ("Reset", "Réinitialiser"),
    ("Show the result", "Afficher le résultat"),
    ("Clean up", "Nettoyer"),
    (
        "Delete this film's work files (about 5 GB for 2 hours)",
        "Supprimer les fichiers de travail de ce film (environ 5 Go pour 2 h)",
    ),
    ("Quit", "Quitter"),
    ("Log", "Journal"),
    ("Copy the log", "Copier le journal"),
    ("Processing", "Traitement"),
    ("Help", "Aide"),
    ("About", "À propos"),
    ("Separation done ✔", "Séparation faite ✔"),
    (
        "Separation ready: listen to excerpts, adjust, then start the export.",
        "Séparation prête : écoute des extraits, règle, puis lance l'export.",
    ),
    ("Cancel", "Annuler"),
    ("Continue on the processor", "Continuer sur le processeur"),
    (
        "Excerpt ready: playing the processed result.",
        "Extrait prêt : écoute du résultat traité.",
    ),
    ("Films and audio", "Films et sons"),
    ("Choose the film", "Choisir le film"),
    ("Save the processed film", "Enregistrer le film traité"),
    ("Stopping…", "Arrêt en cours…"),
    ("Default settings restored.", "Réglages d'origine rétablis."),
    ("Work files deleted.", "Fichiers de travail supprimés."),
    ("Advanced settings", "Réglages avancés"),
    (
        "Voice loudness before compression:",
        "Sonie de la voix avant compression :",
    ),
    ("Compressor threshold:", "Seuil du compresseur :"),
    ("Compression ratio:", "Taux de compression :"),
    ("Attack:", "Attaque :"),
    ("Release:", "Relâchement :"),
    ("Final voice loudness:", "Sonie finale de la voix :"),
    ("Voice limiter threshold:", "Seuil du limiteur de voix :"),
    ("Voice peak level:", "Niveau maximal de la voix :"),
    (
        "Ducking: longest pause within dialogue:",
        "Ducking : pause maximale dans un dialogue :",
    ),
    ("Ducking: fade-down time:", "Ducking : durée de la baisse :"),
    ("Ducking: fade-up time:", "Ducking : durée de la remontée :"),
    ("Name of the new track:", "Nom de la nouvelle piste :"),
    ("Model (bandit.onnx):", "Modèle (bandit.onnx) :"),
    ("Work folder:", "Dossier de travail :"),
    ("OK", "Valider"),
    ("Front left", "Avant gauche"),
    ("Front right", "Avant droite"),
    ("Centre", "Centre"),
    ("LFE (bass)", "LFE (basses)"),
    ("Rear left", "Arrière gauche"),
    ("Rear right", "Arrière droite"),
    (
        "AC3 640 kb/s (plays everywhere)",
        "AC3 640 kb/s (lu partout)",
    ),
    (
        "E-AC3 1024 kb/s (better quality)",
        "E-AC3 1024 kb/s (meilleure qualité)",
    ),
    (
        "FLAC (lossless, large file)",
        "FLAC (sans perte, gros fichier)",
    ),
    ("5.1 boosted voices", "5.1 voix renforcées"),
    (
        "Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).",
        "Séparation des voix : modèle Bandit Plus (K. N. Watcharasupat et al.),\npoids publiés par Music-Source-Separation-Training (ZFTurbo).",
    ),
    ("Duration {d}", "Durée {d}"),
    (
        "Finished successfully: {file}",
        "Terminé avec succès : {file}",
    ),
    ("elapsed {t}", "écoulé {t}"),
    ("[voices+]", "[voix+]"),
    ("cannot create {dir}", "impossible de créer {dir}"),
    (
        "Centre channel already extracted: reused.",
        "Canal Centre déjà extrait : réutilisé.",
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
    ("Reason: {reason}", "Raison : {reason}"),
    (
        "The graphics card could not be used",
        "La carte graphique n'a pas pu être utilisée",
    ),
    (
        "The voice separation will run on the processor, much more slowly: about {total} for this film ({per} s per 6-second block).\n\nContinue on the processor?",
        "La séparation des voix va tourner sur le processeur, beaucoup plus lentement : environ {total} pour ce film ({per} s par bloc de 6 s).\n\nContinuer sur le processeur ?",
    ),
    (
        "separation cancelled: the graphics card is not available",
        "séparation annulée : la carte graphique n'est pas disponible",
    ),
    ("Voice separation", "Séparation des voix"),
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
        "{n} spoken passages, {pc} % of the film: ambiance lowered by {db} dB during them.",
        "{n} passages parlés, {pc} % du film : ambiance baissée de {db} dB pendant ces passages.",
    ),
    ("stopped by the user", "arrêt demandé"),
    (
        "ffmpeg failed while writing: {err}",
        "ffmpeg a échoué à l'écriture : {err}",
    ),
    (
        "no sound read from the film: {err}",
        "aucun son lu dans le film : {err}",
    ),
    (
        "the output file must differ from the original film",
        "le fichier de sortie doit être différent du film d'origine",
    ),
    (
        "Mixing and encoding ({codec})",
        "Mixage et encodage ({codec})",
    ),
    ("Mixing and encoding", "Mixage et encodage"),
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
        "le fichier produit ne semble pas correct (canaux ou durée) : vérifie-le avant de l'utiliser",
    ),
    ("Original excerpt", "Extrait original"),
    ("Processed excerpt", "Extrait traité"),
    (
        "ONNX Runtime missing or invalid ({file}): {err}",
        "ONNX Runtime introuvable ou invalide ({file}) : {err}",
    ),
    (
        "ONNX Runtime is not initialised",
        "ONNX Runtime n'est pas initialisé",
    ),
    ("model not found: {file}", "modèle introuvable : {file}"),
    (
        "CUDA 12 / cuDNN 9 libraries not found ({libs})",
        "bibliothèques CUDA 12 / cuDNN 9 introuvables ({libs})",
    ),
    ("graphics card (DirectML)", "carte graphique (DirectML)"),
    ("graphics card (CUDA)", "carte graphique (CUDA)"),
    ("processor (slow)", "processeur (lent)"),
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
        "{tool} est introuvable : place {tool} à côté du programme ou installe ffmpeg",
    ),
    (
        "Track {n}: {codec} {layout} ({ch} channels, {sr} Hz)",
        "Piste {n} : {codec} {layout} ({ch} canaux, {sr} Hz)",
    ),
    ("cannot start ffprobe", "impossible de lancer ffprobe"),
    (
        "ffprobe cannot read this file: {err}",
        "ffprobe ne sait pas lire ce fichier : {err}",
    ),
    ("unreadable ffprobe answer", "réponse de ffprobe illisible"),
    ("cannot start ffmpeg", "impossible de lancer ffmpeg"),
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
    ("missing value after {arg}", "valeur manquante après {arg}"),
    ("unknown codec: {c}", "codec inconnu : {c}"),
    ("unknown argument: {arg}", "argument inconnu : {arg}"),
    (
        "usage: boost-voices --cli FILM [--out OUTPUT] [--track N] [--ambiance dB] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDS] [--language en|fr|de|es]",
        "usage : boost-voices --cli FILM [--out SORTIE] [--track N] [--ambiance dB] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDES] [--language en|fr|de|es]",
    ),
    ("track {n} does not exist", "la piste {n} n'existe pas"),
    ("Work folder: {dir}", "Dossier de travail : {dir}"),
    ("Excerpts: {a} and {b}", "Extraits : {a} et {b}"),
    ("Finished: {file}", "Terminé : {file}"),
    ("ERROR:", "ERREUR :"),
    ("Menu", "Menu"),
    ("Preferences", "Préférences"),
    ("Language not available", "Langue non disponible"),
    (
        "No translation is available for the language of your system ({code}). English is used instead.",
        "Aucune traduction n'est disponible pour la langue de votre système ({code}). L'anglais est utilisé à la place.",
    ),
    ("Language:", "Langue :"),
    ("System language", "Langue du système"),
    (
        "Restart the application to apply this change of language.",
        "Redémarrez l'application pour appliquer ce changement de langue.",
    ),
    ("Help - Boost Voices 5.1", "Aide - Boost Voices 5.1"),
    (
        "Click the button below to open the full manual in your browser.",
        "Clique sur le bouton ci-dessous pour ouvrir le manuel complet dans ton navigateur.",
    ),
    (
        "Open the full manual in the browser",
        "Ouvrir le manuel complet dans le navigateur",
    ),
    (
        "The detailed manual should be in {path}.",
        "Le manuel détaillé se trouve dans {path}.",
    ),
    ("Version {version}", "Version {version}"),
    (
        "Clearer dialogue in 5.1 film soundtracks",
        "Des dialogues plus clairs dans les bandes son 5.1 des films",
    ),
    ("Developed by {name}", "Développé par {name}"),
    (
        "Designed with the help of {link} (Anthropic)",
        "Conçu avec l'aide de {link} (Anthropic)",
    ),
    (
        "Distributed under the GNU GPL v3 license",
        "Distribué sous licence GNU GPL v3",
    ),
    ("model: {err}", "modèle : {err}"),
    ("{name}:", "{name} :"),
    (
        "Clarity EQ on the voice:",
        "Égaliseur de clarté sur la voix :",
    ),
    (
        "Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.",
        "Coupe les graves de la voix et renforce la zone de 2 à 6 kHz. 100 % = la courbe des macros Audacity ; baisse-la si le résultat sonne trop aigu.",
    ),
    (
        "Separation ready. No file has been written yet: click “{button}” to create the film with the new track.",
        "Séparation prête. Aucun fichier n'a encore été écrit : clique sur « {button} » pour créer le film avec la nouvelle piste.",
    ),
    ("File written: {file}", "Fichier écrit : {file}"),
    (
        "Cannot write in {dir} ({err}): the file is written to {file} instead.",
        "Impossible d'écrire dans {dir} ({err}) : le fichier est écrit dans {file} à la place.",
    ),
    (
        "cannot write the output file {file}: {err}",
        "impossible d'écrire le fichier produit {file} : {err}",
    ),
    ("internal error: {err}", "erreur interne : {err}"),
    (
        "Automatic (speed test on this computer)",
        "Automatique (test de vitesse sur cet ordinateur)",
    ),
    ("fp32 (most precise)", "fp32 (la plus précise)"),
    ("fp16, GRU layers in fp32", "fp16, couches GRU en fp32"),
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
        "Model {precision} unusable on this graphics card: {err}",
        "Modèle {precision} inutilisable sur cette carte graphique : {err}",
    ),
    (
        "Speed test (model time per 6-second block): {list}. Kept: {precision} (remembered; can be changed in ☰ → Preferences).",
        "Test de vitesse (calcul du modèle par bloc de 6 secondes) : {list}. Retenu : {precision} (mémorisé ; modifiable dans ☰ → Préférences).",
    ),
    ("Calculation precision:", "Précision du calcul :"),
    (
        "In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB).",
        "En mode automatique, la première séparation sur une carte graphique commence par un test de vitesse de chaque précision (environ une minute), et la plus rapide est mémorisée. Le fp16 donne le même son (écart inférieur à −60 dB).",
    ),
    (
        "Last speed test: {list}. Kept: {precision}.",
        "Dernier test de vitesse : {list}. Retenu : {precision}.",
    ),
    ("Test again", "Refaire le test"),
    (
        "The speed test will be made again at the next separation.",
        "Le test de vitesse sera refait à la prochaine séparation.",
    ),
    ("Manual: {path}", "Manuel : {path}"),
    (
        "The manual could not be opened ({err}). Open this file in your browser: {path}",
        "Le manuel n'a pas pu être ouvert ({err}). Ouvre ce fichier dans ton navigateur : {path}",
    ),
    (
        "Cannot open the folder: {err}",
        "Impossible d'ouvrir le dossier : {err}",
    ),
    ("A processing is running", "Un traitement est en cours"),
    (
        "If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time.",
        "Si tu quittes maintenant, il s'arrête. Une séparation des voix interrompue reprend là où elle s'est arrêtée la fois suivante.",
    ),
    ("Continue the processing", "Continuer le traitement"),
    ("Theme:", "Thème :"),
    ("System theme", "Thème du système"),
    ("Dark", "Foncé"),
    ("Light", "Clair"),
    (
        "This file has no 5.1, stereo or mono track.",
        "Ce fichier n'a pas de piste 5.1, stéréo ou mono.",
    ),
    (
        "Mono track: a pseudo 5.1 track will be built from it.",
        "Piste mono : une pseudo-piste 5.1 sera construite à partir d'elle.",
    ),
    (
        "Stereo track: a pseudo 5.1 track will be built from it.",
        "Piste stéréo : une pseudo-piste 5.1 sera construite à partir d'elle.",
    ),
    (
        "Choose a film (5.1, stereo or mono track)",
        "Choisis un film (piste 5.1, stéréo ou mono)",
    ),
    (
        "no 5.1, stereo or mono track in this file",
        "aucune piste 5.1, stéréo ou mono dans ce fichier",
    ),
    (
        "This track cannot be used: choose a 5.1, stereo or mono track.",
        "Cette piste ne peut pas servir : choisis une piste 5.1, stéréo ou mono.",
    ),
    (
        "the chosen track has {n} channels: a 5.1, stereo or mono track is needed",
        "la piste choisie a {n} canaux : il faut une piste 5.1, stéréo ou mono",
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
    ("Extracting the excerpt", "Extraction de l'extrait"),
    (
        "Quick listen: the voice level is measured on this excerpt only; the export measures it on the whole film.",
        "Écoute rapide : le niveau de la voix est mesuré sur cet extrait seulement ; l'export le mesure sur tout le film.",
    ),
    (
        "Quick listen: the whole film is not separated yet, so only this excerpt is ({start} to {end}). “Prepare” or the export separate the whole film.",
        "Écoute rapide : le film entier n'est pas encore séparé, seul cet extrait l'est donc ({start} à {end}). « Préparer » ou l'export séparent tout le film.",
    ),
    (
        "Renders a 30-second excerpt with the current settings, then plays it. Before “Prepare”, only this excerpt is separated (about a minute).",
        "Produit un extrait de 30 secondes avec les réglages actuels, puis le joue. Avant « Préparer », seul cet extrait est séparé (environ une minute).",
    ),
    (
        "Voice separation of the excerpt",
        "Séparation des voix de l'extrait",
    ),
];
