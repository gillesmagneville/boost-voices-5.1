//! German texts (key: the English text used in the sources).

pub const STRINGS: &[(&str, &str)] = &[
    ("Choose…", "Auswählen…"),
    ("Film:", "Film:"),
    ("Audio track:", "Tonspur:"),
    ("Output file:", "Ausgabedatei:"),
    ("Voice (Centre channel)", "Stimme (Center-Kanal)"),
    (
        "Ambiance kept in the Centre:",
        "Im Center behaltene Atmosphäre:",
    ),
    (
        "Even voice level (normalisation, compressor, limiter)",
        "Gleichmäßiger Stimmpegel (Normalisierung, Kompressor, Limiter)",
    ),
    (
        "Lower the ambiance while people speak (fronts and rears)",
        "Atmosphäre absenken, während gesprochen wird (Front und Rear)",
    ),
    ("Enable ducking", "Ducking aktivieren"),
    (
        "Reduction during dialogue:",
        "Absenkung während der Dialoge:",
    ),
    (
        "Voice detection threshold:",
        "Schwelle der Spracherkennung:",
    ),
    (
        "Final level of each channel (after every effect)",
        "Endpegel jedes Kanals (nach allen Effekten)",
    ),
    ("Anti-clipping ceiling:", "Übersteuerungsgrenze:"),
    ("Format:", "Format:"),
    ("best", "maximal"),
    ("fast (2× shorter)", "schnell (2× kürzer)"),
    ("Separation quality:", "Trennqualität:"),
    ("Graphics card", "Grafikkarte"),
    (
        "Keep the original audio tracks",
        "Originale Tonspuren behalten",
    ),
    ("Excerpt from:", "Ausschnitt ab:"),
    ("Listen to 30 s", "30 s anhören"),
    ("▶ Original", "▶ Original"),
    ("▶ Processed", "▶ Bearbeitet"),
    ("Start the export", "Export starten"),
    ("Prepare", "Vorbereiten"),
    (
        "AI voice separation: the longest step, done once per film",
        "KI-Stimmtrennung: der längste Schritt, einmal pro Film",
    ),
    ("Stop", "Stoppen"),
    ("Advanced settings…", "Erweiterte Einstellungen…"),
    ("Reset", "Zurücksetzen"),
    ("Show the result", "Ergebnis anzeigen"),
    ("Clean up", "Aufräumen"),
    (
        "Delete this film's work files (about 5 GB for 2 hours)",
        "Die Arbeitsdateien dieses Films löschen (etwa 5 GB für 2 Stunden)",
    ),
    ("Quit", "Beenden"),
    ("Log", "Protokoll"),
    ("Copy the log", "Protokoll kopieren"),
    ("Processing", "Bearbeitung"),
    ("Help", "Hilfe"),
    ("About", "Über"),
    ("Separation done ✔", "Trennung erledigt ✔"),
    (
        "Separation ready: listen to excerpts, adjust, then start the export.",
        "Trennung bereit: Ausschnitte anhören, einstellen, dann den Export starten.",
    ),
    ("Cancel", "Abbrechen"),
    ("Continue on the processor", "Auf dem Prozessor fortfahren"),
    (
        "Excerpt ready: playing the processed result.",
        "Ausschnitt bereit: Das bearbeitete Ergebnis wird abgespielt.",
    ),
    ("Films and audio", "Filme und Audio"),
    ("Choose the film", "Film auswählen"),
    ("Save the processed film", "Bearbeiteten Film speichern"),
    ("Stopping…", "Wird gestoppt…"),
    (
        "Default settings restored.",
        "Standardeinstellungen wiederhergestellt.",
    ),
    ("Work files deleted.", "Arbeitsdateien gelöscht."),
    ("Advanced settings", "Erweiterte Einstellungen"),
    (
        "Voice loudness before compression:",
        "Lautheit der Stimme vor der Kompression:",
    ),
    ("Compressor threshold:", "Kompressor-Schwelle:"),
    ("Compression ratio:", "Kompressionsverhältnis:"),
    ("Attack:", "Attack:"),
    ("Release:", "Release:"),
    ("Final voice loudness:", "Endgültige Lautheit der Stimme:"),
    ("Voice limiter threshold:", "Schwelle des Stimm-Limiters:"),
    ("Voice peak level:", "Spitzenpegel der Stimme:"),
    (
        "Ducking: longest pause within dialogue:",
        "Ducking: längste Pause innerhalb eines Dialogs:",
    ),
    ("Ducking: fade-down time:", "Ducking: Dauer der Absenkung:"),
    (
        "Ducking: fade-up time:",
        "Ducking: Dauer des Wiederanstiegs:",
    ),
    ("Name of the new track:", "Name der neuen Tonspur:"),
    ("Model (bandit.onnx):", "Modell (bandit.onnx):"),
    ("Work folder:", "Arbeitsordner:"),
    ("OK", "OK"),
    ("Front left", "Vorne links"),
    ("Front right", "Vorne rechts"),
    ("Centre", "Center"),
    ("LFE (bass)", "LFE (Bass)"),
    ("Rear left", "Hinten links"),
    ("Rear right", "Hinten rechts"),
    (
        "AC3 640 kb/s (plays everywhere)",
        "AC3 640 kb/s (überall abspielbar)",
    ),
    (
        "E-AC3 1024 kb/s (better quality)",
        "E-AC3 1024 kb/s (bessere Qualität)",
    ),
    (
        "FLAC (lossless, large file)",
        "FLAC (verlustfrei, große Datei)",
    ),
    ("5.1 boosted voices", "5.1 verstärkte Stimmen"),
    (
        "Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).",
        "Stimmtrennung: Modell Bandit Plus (K. N. Watcharasupat et al.),\nGewichte veröffentlicht von Music-Source-Separation-Training (ZFTurbo).",
    ),
    ("Duration {d}", "Dauer {d}"),
    (
        "Finished successfully: {file}",
        "Erfolgreich abgeschlossen: {file}",
    ),
    ("elapsed {t}", "vergangen {t}"),
    ("[voices+]", "[Stimmen+]"),
    ("cannot create {dir}", "{dir} kann nicht erstellt werden"),
    (
        "Centre channel already extracted: reused.",
        "Center-Kanal bereits extrahiert: wiederverwendet.",
    ),
    (
        "Extracting the Centre channel",
        "Extrahieren des Center-Kanals",
    ),
    (
        "Separation already done: reused.",
        "Trennung bereits erledigt: wiederverwendet.",
    ),
    (
        "Voice separation on: {device}",
        "Stimmtrennung auf: {device}",
    ),
    (
        "Measuring the processor speed…",
        "Messung der Prozessorgeschwindigkeit…",
    ),
    ("Reason: {reason}", "Grund: {reason}"),
    (
        "The graphics card could not be used",
        "Die Grafikkarte konnte nicht verwendet werden",
    ),
    (
        "The voice separation will run on the processor, much more slowly: about {total} for this film ({per} s per 6-second block).\n\nContinue on the processor?",
        "Die Stimmtrennung läuft auf dem Prozessor, viel langsamer: etwa {total} für diesen Film ({per} s pro 6-Sekunden-Block).\n\nAuf dem Prozessor fortfahren?",
    ),
    (
        "separation cancelled: the graphics card is not available",
        "Trennung abgebrochen: Die Grafikkarte ist nicht verfügbar",
    ),
    ("Voice separation", "Stimmtrennung"),
    (
        "Voice: loudness {i1} LUFS, then {i2} LUFS after compression; gains {g1} dB and {g2} dB.",
        "Stimme: Lautheit {i1} LUFS, dann {i2} LUFS nach der Kompression; Verstärkungen {g1} dB und {g2} dB.",
    ),
    (
        "Measuring the voice loudness (1/2)",
        "Messung der Lautheit der Stimme (1/2)",
    ),
    (
        "Measuring the voice loudness (2/2)",
        "Messung der Lautheit der Stimme (2/2)",
    ),
    (
        "Processing the voice (Centre)",
        "Bearbeitung der Stimme (Center)",
    ),
    (
        "Finding the spoken passages (ducking)",
        "Suche der gesprochenen Passagen (Ducking)",
    ),
    (
        "{n} spoken passages, {pc} % of the film: ambiance lowered by {db} dB during them.",
        "{n} gesprochene Passagen, {pc} % des Films: Atmosphäre währenddessen um {db} dB abgesenkt.",
    ),
    ("stopped by the user", "vom Benutzer gestoppt"),
    (
        "ffmpeg failed while writing: {err}",
        "ffmpeg ist beim Schreiben fehlgeschlagen: {err}",
    ),
    (
        "no sound read from the film: {err}",
        "kein Ton aus dem Film gelesen: {err}",
    ),
    (
        "the output file must differ from the original film",
        "die Ausgabedatei muss sich vom Originalfilm unterscheiden",
    ),
    (
        "Mixing and encoding ({codec})",
        "Mischen und Kodieren ({codec})",
    ),
    ("Mixing and encoding", "Mischen und Kodieren"),
    (
        "cannot rename the final file",
        "die endgültige Datei kann nicht umbenannt werden",
    ),
    (
        "the output file has no audio track",
        "die Ausgabedatei hat keine Tonspur",
    ),
    (
        "Check: {track}; duration {d} (difference {dd} s).",
        "Kontrolle: {track}; Dauer {d} (Abweichung {dd} s).",
    ),
    (
        "the output file does not look right (channels or duration): check it before using it",
        "die Ausgabedatei scheint nicht korrekt zu sein (Kanäle oder Dauer): prüfen Sie sie vor der Verwendung",
    ),
    ("Original excerpt", "Originalausschnitt"),
    ("Processed excerpt", "Bearbeiteter Ausschnitt"),
    (
        "ONNX Runtime missing or invalid ({file}): {err}",
        "ONNX Runtime fehlt oder ist ungültig ({file}): {err}",
    ),
    (
        "ONNX Runtime is not initialised",
        "ONNX Runtime ist nicht initialisiert",
    ),
    ("model not found: {file}", "Modell nicht gefunden: {file}"),
    (
        "CUDA 12 / cuDNN 9 libraries not found ({libs})",
        "CUDA-12- / cuDNN-9-Bibliotheken nicht gefunden ({libs})",
    ),
    ("graphics card (DirectML)", "Grafikkarte (DirectML)"),
    ("graphics card (CUDA)", "Grafikkarte (CUDA)"),
    ("processor (slow)", "Prozessor (langsam)"),
    (
        "processor (slow); graphics card unavailable: {err}",
        "Prozessor (langsam); Grafikkarte nicht verfügbar: {err}",
    ),
    (
        "extracted Centre channel not found",
        "extrahierter Center-Kanal nicht gefunden",
    ),
    (
        "the extracted Centre channel is empty",
        "der extrahierte Center-Kanal ist leer",
    ),
    (
        "Resuming the separation at {pc} %.",
        "Fortsetzung der Trennung bei {pc} %.",
    ),
    (
        "unexpected model output ({n} values)",
        "unerwartete Modellausgabe ({n} Werte)",
    ),
    (
        "stopped by the user: the separation will resume where it stopped",
        "vom Benutzer gestoppt: Die Trennung wird dort fortgesetzt, wo sie aufgehört hat",
    ),
    (
        "the model computation stopped",
        "die Modellberechnung wurde beendet",
    ),
    (
        "Voice separation: {pc} %, about {eta} left",
        "Stimmtrennung: {pc} %, noch etwa {eta}",
    ),
    (
        "Separation: {model} s of model computation per 6-second block, {prep} s of preparation; about {eta} left.",
        "Trennung: {model} s Modellberechnung pro 6-Sekunden-Block, {prep} s Vorbereitung; noch etwa {eta}.",
    ),
    (
        "incomplete separation: {got} samples instead of {n}",
        "unvollständige Trennung: {got} Samples statt {n}",
    ),
    (
        "{tool} not found: put {tool} next to the program or install ffmpeg",
        "{tool} nicht gefunden: Legen Sie {tool} neben das Programm oder installieren Sie ffmpeg",
    ),
    (
        "Track {n}: {codec} {layout} ({ch} channels, {sr} Hz)",
        "Spur {n}: {codec} {layout} ({ch} Kanäle, {sr} Hz)",
    ),
    (
        "cannot start ffprobe",
        "ffprobe kann nicht gestartet werden",
    ),
    (
        "ffprobe cannot read this file: {err}",
        "ffprobe kann diese Datei nicht lesen: {err}",
    ),
    ("unreadable ffprobe answer", "unlesbare Antwort von ffprobe"),
    ("cannot start ffmpeg", "ffmpeg kann nicht gestartet werden"),
    (
        "ffmpeg failed ({step}): {err}",
        "ffmpeg ist fehlgeschlagen ({step}): {err}",
    ),
    (
        "loudness measurement missing from the ffmpeg output",
        "Lautheitsmessung fehlt in der Ausgabe von ffmpeg",
    ),
    (
        "ONNX Runtime library not found next to the program",
        "ONNX-Runtime-Bibliothek neben dem Programm nicht gefunden",
    ),
    ("missing value after {arg}", "fehlender Wert nach {arg}"),
    ("unknown codec: {c}", "unbekannter Codec: {c}"),
    ("unknown argument: {arg}", "unbekanntes Argument: {arg}"),
    (
        "usage: boost-voices --cli FILM [--out OUTPUT] [--track N] [--ambiance dB] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDS] [--language en|fr|de|es]",
        "Verwendung: boost-voices --cli FILM [--out AUSGABE] [--track N] [--ambiance dB] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SEKUNDEN] [--language en|fr|de|es]",
    ),
    ("track {n} does not exist", "Spur {n} existiert nicht"),
    ("Work folder: {dir}", "Arbeitsordner: {dir}"),
    ("Excerpts: {a} and {b}", "Ausschnitte: {a} und {b}"),
    ("Finished: {file}", "Fertig: {file}"),
    ("ERROR:", "FEHLER:"),
    ("Menu", "Menü"),
    ("Preferences", "Einstellungen"),
    ("Language not available", "Sprache nicht verfügbar"),
    (
        "No translation is available for the language of your system ({code}). English is used instead.",
        "Für Ihre Systemsprache ({code}) ist keine Übersetzung verfügbar. Es wird stattdessen Englisch verwendet.",
    ),
    ("Language:", "Sprache:"),
    ("System language", "Systemsprache"),
    (
        "Restart the application to apply this change of language.",
        "Starten Sie die Anwendung neu, damit diese Sprachänderung wirksam wird.",
    ),
    ("Help - Boost Voices 5.1", "Hilfe - Boost Voices 5.1"),
    (
        "Click the button below to open the full manual in your browser.",
        "Klicken Sie auf die Schaltfläche unten, um das vollständige Handbuch in Ihrem Browser zu öffnen.",
    ),
    (
        "Open the full manual in the browser",
        "Vollständiges Handbuch im Browser öffnen",
    ),
    (
        "The detailed manual should be in {path}.",
        "Das ausführliche Handbuch befindet sich in {path}.",
    ),
    ("Version {version}", "Version {version}"),
    (
        "Clearer dialogue in 5.1 film soundtracks",
        "Klarere Dialoge in 5.1-Filmtonspuren",
    ),
    ("Developed by {name}", "Entwickelt von {name}"),
    (
        "Designed with the help of {link} (Anthropic)",
        "Entwickelt mit Unterstützung von {link} (Anthropic)",
    ),
    (
        "Distributed under the GNU GPL v3 license",
        "Vertrieben unter der Lizenz GNU GPL v3",
    ),
    ("model: {err}", "Modell: {err}"),
    ("{name}:", "{name}:"),
    ("Clarity EQ on the voice:", "Klarheits-EQ auf der Stimme:"),
    (
        "Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.",
        "Senkt die tiefen Frequenzen der Stimme ab und hebt den Bereich von 2 bis 6 kHz an. 100 % = die Kurve der Audacity-Makros; verringern Sie sie, wenn das Ergebnis zu hell klingt.",
    ),
    (
        "Separation ready. No file has been written yet: click “{button}” to create the film with the new track.",
        "Trennung fertig. Es wurde noch keine Datei geschrieben: Klicken Sie auf „{button}“, um den Film mit der neuen Spur zu erstellen.",
    ),
    ("File written: {file}", "Datei geschrieben: {file}"),
    (
        "Cannot write in {dir} ({err}): the file is written to {file} instead.",
        "In {dir} kann nicht geschrieben werden ({err}): Die Datei wird stattdessen als {file} geschrieben.",
    ),
    (
        "cannot write the output file {file}: {err}",
        "die Ausgabedatei {file} kann nicht geschrieben werden: {err}",
    ),
    ("internal error: {err}", "interner Fehler: {err}"),
    (
        "Automatic (speed test on this computer)",
        "Automatisch (Geschwindigkeitstest auf diesem Computer)",
    ),
    ("fp32 (most precise)", "fp32 (am genauesten)"),
    ("fp16, GRU layers in fp32", "fp16, GRU-Schichten in fp32"),
    (
        "fp16 (fastest on recent graphics cards)",
        "fp16 (am schnellsten auf neueren Grafikkarten)",
    ),
    (
        "Model precision: {precision}",
        "Genauigkeit des Modells: {precision}",
    ),
    (
        "Model {precision} not found ({file}): the fp32 model is used.",
        "Modell {precision} nicht gefunden ({file}): Das fp32-Modell wird verwendet.",
    ),
    (
        "Speed test of the graphics card",
        "Geschwindigkeitstest der Grafikkarte",
    ),
    (
        "Model {precision} unusable on this graphics card: {err}",
        "Modell {precision} auf dieser Grafikkarte nicht verwendbar: {err}",
    ),
    (
        "Speed test (model time per 6-second block): {list}. Kept: {precision} (remembered; can be changed in ☰ → Preferences).",
        "Geschwindigkeitstest (Modellzeit pro 6-Sekunden-Block): {list}. Gewählt: {precision} (gespeichert; änderbar unter ☰ → Einstellungen).",
    ),
    ("Calculation precision:", "Rechengenauigkeit:"),
    (
        "In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB).",
        "Im automatischen Modus beginnt die erste Trennung auf einer Grafikkarte mit einem Geschwindigkeitstest jeder Genauigkeit (etwa eine Minute); die schnellste wird gespeichert. fp16 ergibt denselben Klang (Abweichung unter −60 dB).",
    ),
    (
        "Last speed test: {list}. Kept: {precision}.",
        "Letzter Geschwindigkeitstest: {list}. Gewählt: {precision}.",
    ),
    ("Test again", "Erneut testen"),
    (
        "The speed test will be made again at the next separation.",
        "Der Geschwindigkeitstest wird bei der nächsten Trennung wiederholt.",
    ),
    ("Manual: {path}", "Handbuch: {path}"),
    (
        "The manual could not be opened ({err}). Open this file in your browser: {path}",
        "Das Handbuch konnte nicht geöffnet werden ({err}). Öffnen Sie diese Datei in Ihrem Browser: {path}",
    ),
    (
        "Cannot open the folder: {err}",
        "Der Ordner kann nicht geöffnet werden: {err}",
    ),
    ("A processing is running", "Eine Verarbeitung läuft"),
    (
        "If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time.",
        "Wenn Sie jetzt beenden, wird sie abgebrochen. Eine unterbrochene Stimmtrennung wird beim nächsten Mal dort fortgesetzt, wo sie aufgehört hat.",
    ),
    ("Continue the processing", "Verarbeitung fortsetzen"),
    ("Theme:", "Design:"),
    ("System theme", "System-Design"),
    ("Dark", "Dunkel"),
    ("Light", "Hell"),
    (
        "This file has no 5.1, stereo or mono track.",
        "Diese Datei hat keine 5.1-, Stereo- oder Mono-Spur.",
    ),
    (
        "Mono track: a pseudo 5.1 track will be built from it.",
        "Mono-Spur: Daraus wird eine Pseudo-5.1-Spur erstellt.",
    ),
    (
        "Stereo track: a pseudo 5.1 track will be built from it.",
        "Stereo-Spur: Daraus wird eine Pseudo-5.1-Spur erstellt.",
    ),
    (
        "Choose a film (5.1, stereo or mono track)",
        "Wählen Sie einen Film (5.1-, Stereo- oder Mono-Spur)",
    ),
    (
        "no 5.1, stereo or mono track in this file",
        "keine 5.1-, Stereo- oder Mono-Spur in dieser Datei",
    ),
    (
        "This track cannot be used: choose a 5.1, stereo or mono track.",
        "Diese Spur ist nicht verwendbar: Wählen Sie eine 5.1-, Stereo- oder Mono-Spur.",
    ),
    (
        "the chosen track has {n} channels: a 5.1, stereo or mono track is needed",
        "die gewählte Spur hat {n} Kanäle: Es wird eine 5.1-, Stereo- oder Mono-Spur benötigt",
    ),
    (
        "Mono track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        "Mono-Spur: Daraus wird eine Pseudo-5.1-Spur erstellt (Stimmen im Center, Atmosphäre ringsum).",
    ),
    (
        "Stereo track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        "Stereo-Spur: Daraus wird eine Pseudo-5.1-Spur erstellt (Stimmen im Center, Atmosphäre ringsum).",
    ),
    (
        "Excerpt already separated: reused.",
        "Ausschnitt bereits getrennt: wiederverwendet.",
    ),
    ("Extracting the excerpt", "Ausschnitt wird extrahiert"),
    (
        "Quick listen: the voice level is measured on this excerpt only; the export measures it on the whole film.",
        "Schnelles Anhören: Der Stimmpegel wird nur in diesem Ausschnitt gemessen; der Export misst ihn im ganzen Film.",
    ),
    (
        "Quick listen: the whole film is not separated yet, so only this excerpt is ({start} to {end}). “Prepare” or the export separate the whole film.",
        "Schnelles Anhören: Der ganze Film ist noch nicht getrennt, daher nur dieser Ausschnitt ({start} bis {end}). „Vorbereiten“ oder der Export trennen den ganzen Film.",
    ),
    (
        "Renders a 30-second excerpt with the current settings, then plays it. Before “Prepare”, only this excerpt is separated (about a minute).",
        "Erstellt einen 30-Sekunden-Ausschnitt mit den aktuellen Einstellungen und spielt ihn ab. Vor „Vorbereiten“ wird nur dieser Ausschnitt getrennt (etwa eine Minute).",
    ),
    (
        "Voice separation of the excerpt",
        "Stimmtrennung des Ausschnitts",
    ),
];
