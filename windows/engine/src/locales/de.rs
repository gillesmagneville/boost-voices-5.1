//! German texts (key: the English text used in the sources).

pub const STRINGS: &[(&str, &str)] = &[
    (
        "Choose…",
        "Auswählen…",
    ),
    (
        "Film:",
        "Film:",
    ),
    (
        "Audio track:",
        "Tonspur:",
    ),
    (
        "Output file:",
        "Ausgabedatei:",
    ),
    (
        "Voice (Centre channel)",
        "Stimme (Center-Kanal)",
    ),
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
    (
        "Enable ducking",
        "Ducking aktivieren",
    ),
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
    (
        "Anti-clipping ceiling:",
        "Übersteuerungsgrenze:",
    ),
    (
        "Format:",
        "Format:",
    ),
    (
        "best",
        "maximal",
    ),
    (
        "fast (2× shorter)",
        "schnell (2× kürzer)",
    ),
    (
        "Separation quality:",
        "Trennqualität:",
    ),
    (
        "Graphics card",
        "Grafikkarte",
    ),
    (
        "Keep the original audio tracks",
        "Originale Tonspuren behalten",
    ),
    (
        "Excerpt from:",
        "Ausschnitt ab:",
    ),
    (
        "Listen to 30 s",
        "30 s anhören",
    ),
    (
        "▶ Original",
        "▶ Original",
    ),
    (
        "▶ Processed",
        "▶ Bearbeitet",
    ),
    (
        "Start the export",
        "Export starten",
    ),
    (
        "Prepare",
        "Vorbereiten",
    ),
    (
        "AI voice separation: the longest step, done once per film",
        "KI-Stimmtrennung: der längste Schritt, einmal pro Film",
    ),
    (
        "Stop",
        "Stoppen",
    ),
    (
        "Advanced settings…",
        "Erweiterte Einstellungen…",
    ),
    (
        "Reset",
        "Zurücksetzen",
    ),
    (
        "Show the result",
        "Ergebnis anzeigen",
    ),
    (
        "Clean up",
        "Aufräumen",
    ),
    (
        "Delete this film's work files (about 5 GB for 2 hours)",
        "Die Arbeitsdateien dieses Films löschen (etwa 5 GB für 2 Stunden)",
    ),
    (
        "Quit",
        "Beenden",
    ),
    (
        "Log",
        "Protokoll",
    ),
    (
        "Copy the log",
        "Protokoll kopieren",
    ),
    (
        "Processing",
        "Bearbeitung",
    ),
    (
        "Help",
        "Hilfe",
    ),
    (
        "About",
        "Über",
    ),
    (
        "Separation done ✔",
        "Trennung erledigt ✔",
    ),
    (
        "Separation ready: listen to excerpts, adjust, then start the export.",
        "Trennung bereit: Ausschnitte anhören, einstellen, dann den Export starten.",
    ),
    (
        "Cancel",
        "Abbrechen",
    ),
    (
        "Continue on the processor",
        "Auf dem Prozessor fortfahren",
    ),
    (
        "Excerpt ready: playing the processed result.",
        "Ausschnitt bereit: Das bearbeitete Ergebnis wird abgespielt.",
    ),
    (
        "Films and audio",
        "Filme und Audio",
    ),
    (
        "Choose the film",
        "Film auswählen",
    ),
    (
        "Save the processed film",
        "Bearbeiteten Film speichern",
    ),
    (
        "Stopping…",
        "Wird gestoppt…",
    ),
    (
        "Default settings restored.",
        "Standardeinstellungen wiederhergestellt.",
    ),
    ("Clean-up complete", "Aufräumen abgeschlossen"),
    (
        "The work files of the film “{film}” have been cleaned up.",
        "Die Arbeitsdateien des Films „{film}“ wurden gelöscht.",
    ),
    (
        "Advanced settings",
        "Erweiterte Einstellungen",
    ),
    (
        "Voice loudness before compression:",
        "Lautheit der Stimme vor der Kompression:",
    ),
    (
        "Compressor threshold:",
        "Kompressor-Schwelle:",
    ),
    (
        "Compression ratio:",
        "Kompressionsverhältnis:",
    ),
    (
        "Attack:",
        "Attack:",
    ),
    (
        "Release:",
        "Release:",
    ),
    (
        "Final voice loudness:",
        "Endgültige Lautheit der Stimme:",
    ),
    (
        "Voice limiter threshold:",
        "Schwelle des Stimm-Limiters:",
    ),
    (
        "Voice peak level:",
        "Spitzenpegel der Stimme:",
    ),
    (
        "Ducking: longest pause within dialogue:",
        "Ducking: längste Pause innerhalb eines Dialogs:",
    ),
    (
        "Ducking: fade-down time:",
        "Ducking: Dauer der Absenkung:",
    ),
    (
        "Ducking: fade-up time:",
        "Ducking: Dauer des Wiederanstiegs:",
    ),
    (
        "Name of the new track:",
        "Name der neuen Tonspur:",
    ),
    (
        "Work folder:",
        "Arbeitsordner:",
    ),
    (
        "OK",
        "OK",
    ),
    (
        "Front left",
        "Vorne links",
    ),
    (
        "Front right",
        "Vorne rechts",
    ),
    (
        "Centre",
        "Center",
    ),
    (
        "LFE (bass)",
        "LFE (Bass)",
    ),
    (
        "Rear left",
        "Hinten links",
    ),
    (
        "Rear right",
        "Hinten rechts",
    ),
    (
        "AC3 (plays everywhere)",
        "AC3 (überall abspielbar)",
    ),
    (
        "E-AC3 (better quality)",
        "E-AC3 (bessere Qualität)",
    ),
    (
        "FLAC (lossless, large file)",
        "FLAC (verlustfrei, große Datei)",
    ),
    (
        "5.1 boosted voices",
        "5.1 verstärkte Stimmen",
    ),
    (
        "Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).",
        "Stimmtrennung: Modell Bandit Plus (K. N. Watcharasupat et al.),\nGewichte veröffentlicht von Music-Source-Separation-Training (ZFTurbo).",
    ),
    (
        "Duration {d}",
        "Dauer {d}",
    ),
    (
        "Finished successfully: {file}",
        "Erfolgreich abgeschlossen: {file}",
    ),
    (
        "elapsed {t}",
        "vergangen {t}",
    ),
    (
        "[voices+]",
        "[Stimmen+]",
    ),
    (
        "cannot create {dir}",
        "{dir} kann nicht erstellt werden",
    ),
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
    (
        "Reason: {reason}",
        "Grund: {reason}",
    ),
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
    (
        "Voice separation",
        "Stimmtrennung",
    ),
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
    (
        "stopped by the user",
        "vom Benutzer gestoppt",
    ),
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
    (
        "Mixing and encoding",
        "Mischen und Kodieren",
    ),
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
    (
        "Original excerpt",
        "Originalausschnitt",
    ),
    (
        "Processed excerpt",
        "Bearbeiteter Ausschnitt",
    ),
    (
        "ONNX Runtime missing or invalid ({file}): {err}",
        "ONNX Runtime fehlt oder ist ungültig ({file}): {err}",
    ),
    (
        "ONNX Runtime is not initialised",
        "ONNX Runtime ist nicht initialisiert",
    ),
    (
        "model not found: {file}",
        "Modell nicht gefunden: {file}",
    ),
    (
        "CUDA 12 / cuDNN 9 libraries not found ({libs})",
        "CUDA-12- / cuDNN-9-Bibliotheken nicht gefunden ({libs})",
    ),
    (
        "graphics card (DirectML)",
        "Grafikkarte (DirectML)",
    ),
    (
        "graphics card (CUDA)",
        "Grafikkarte (CUDA)",
    ),
    (
        "processor (slow)",
        "Prozessor (langsam)",
    ),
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
    (
        "unreadable ffprobe answer",
        "unlesbare Antwort von ffprobe",
    ),
    (
        "cannot start ffmpeg",
        "ffmpeg kann nicht gestartet werden",
    ),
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
    (
        "missing value after {arg}",
        "fehlender Wert nach {arg}",
    ),
    (
        "unknown argument: {arg}",
        "unbekanntes Argument: {arg}",
    ),
    (
        "track {n} does not exist",
        "Spur {n} existiert nicht",
    ),
    (
        "Work folder: {dir}",
        "Arbeitsordner: {dir}",
    ),
    (
        "ERROR:",
        "FEHLER:",
    ),
    (
        "Menu",
        "Menü",
    ),
    (
        "Preferences",
        "Einstellungen",
    ),
    (
        "Language not available",
        "Sprache nicht verfügbar",
    ),
    (
        "No translation is available for the language of your system ({code}). English is used instead.",
        "Für Ihre Systemsprache ({code}) ist keine Übersetzung verfügbar. Es wird stattdessen Englisch verwendet.",
    ),
    (
        "Language:",
        "Sprache:",
    ),
    (
        "System language",
        "Systemsprache",
    ),
    (
        "Restart the application to apply this change of language.",
        "Starten Sie die Anwendung neu, damit diese Sprachänderung wirksam wird.",
    ),
    (
        "Help - Boost Voices 5.1",
        "Hilfe - Boost Voices 5.1",
    ),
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
    (
        "Version {version}",
        "Version {version}",
    ),
    (
        "Clearer dialogue in 5.1 film soundtracks",
        "Klarere Dialoge in 5.1-Filmtonspuren",
    ),
    (
        "Developed by {name}",
        "Entwickelt von {name}",
    ),
    (
        "Designed with the help of {link} (Anthropic)",
        "Entwickelt mit Unterstützung von {link} (Anthropic)",
    ),
    (
        "Distributed under the GNU GPL v3 license",
        "Vertrieben unter der Lizenz GNU GPL v3",
    ),
    (
        "model: {err}",
        "Modell: {err}",
    ),
    (
        "{name}:",
        "{name}:",
    ),
    (
        "Clarity EQ on the voice:",
        "Klarheits-EQ auf der Stimme:",
    ),
    (
        "Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.",
        "Senkt die tiefen Frequenzen der Stimme ab und hebt den Bereich von 2 bis 6 kHz an. 100 % = die Kurve der Audacity-Makros; verringern Sie sie, wenn das Ergebnis zu hell klingt.",
    ),
    (
        "Stopped.",
        "Angehalten.",
    ),
    (
        "cannot read {file}",
        "{file} kann nicht gelesen werden",
    ),
    (
        "Separation ready. No file has been written yet: click “{button}” to create the film with the new track.",
        "Trennung fertig. Es wurde noch keine Datei geschrieben: Klicken Sie auf „{button}“, um den Film mit der neuen Spur zu erstellen.",
    ),
    (
        "File written: {file}",
        "Datei geschrieben: {file}",
    ),
    (
        "Cannot write in {dir} ({err}): the file is written to {file} instead.",
        "In {dir} kann nicht geschrieben werden ({err}): Die Datei wird stattdessen als {file} geschrieben.",
    ),
    (
        "cannot write the output file {file}: {err}",
        "die Ausgabedatei {file} kann nicht geschrieben werden: {err}",
    ),
    (
        "internal error: {err}",
        "interner Fehler: {err}",
    ),
    (
        "Automatic (speed test on this computer)",
        "Automatisch (Geschwindigkeitstest auf diesem Computer)",
    ),
    (
        "fp32 (most precise)",
        "fp32 (am genauesten)",
    ),
    (
        "fp16, GRU layers in fp32",
        "fp16, GRU-Schichten in fp32",
    ),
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
    (
        "Calculation precision:",
        "Rechengenauigkeit:",
    ),
    (
        "In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB).",
        "Im automatischen Modus beginnt die erste Trennung auf einer Grafikkarte mit einem Geschwindigkeitstest jeder Genauigkeit (etwa eine Minute); die schnellste wird gespeichert. fp16 ergibt denselben Klang (Abweichung unter −60 dB).",
    ),
    (
        "Last speed test: {list}. Kept: {precision}.",
        "Letzter Geschwindigkeitstest: {list}. Gewählt: {precision}.",
    ),
    (
        "Test again",
        "Erneut testen",
    ),
    (
        "The speed test will be made again at the next separation.",
        "Der Geschwindigkeitstest wird bei der nächsten Trennung wiederholt.",
    ),
    (
        "Manual: {path}",
        "Handbuch: {path}",
    ),
    (
        "The manual could not be opened ({err}). Open this file in your browser: {path}",
        "Das Handbuch konnte nicht geöffnet werden ({err}). Öffnen Sie diese Datei in Ihrem Browser: {path}",
    ),
    (
        "A processing is running",
        "Eine Verarbeitung läuft",
    ),
    (
        "If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time.",
        "Wenn Sie jetzt beenden, wird sie abgebrochen. Eine unterbrochene Stimmtrennung wird beim nächsten Mal dort fortgesetzt, wo sie aufgehört hat.",
    ),
    (
        "Continue the processing",
        "Verarbeitung fortsetzen",
    ),
    (
        "Theme:",
        "Design:",
    ),
    (
        "System theme",
        "System-Design",
    ),
    (
        "Dark",
        "Dunkel",
    ),
    (
        "Light",
        "Hell",
    ),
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
    (
        "Extracting the excerpt",
        "Ausschnitt wird extrahiert",
    ),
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
    (
        "The audio track of the film to process. A 5.1 track is used as it is; a stereo or mono track becomes a pseudo 5.1 track.",
        "Die zu bearbeitende Tonspur des Films. Eine 5.1-Spur wird unverändert verwendet; aus einer Stereo- oder Mono-Spur wird eine Pseudo-5.1-Spur.",
    ),
    (
        "The film written with the processed track. You can also type another name or folder here.",
        "Der Film, der mit der bearbeiteten Spur geschrieben wird. Sie können hier auch einen anderen Namen oder Ordner eingeben.",
    ),
    (
        "How much of the music and effects stays in the Centre channel, under the voice. Lower = clearer voice; higher = closer to the original Centre.",
        "Wie viel Musik und Effekte im Center-Kanal unter der Stimme bleiben. Niedriger = klarere Stimme; höher = näher am ursprünglichen Center.",
    ),
    (
        "Brings the voice to an even loudness (normalisation, compressor, limiter): quiet lines are raised, loud ones held back.",
        "Bringt die Stimme auf einen gleichmäßigen Pegel (Normalisierung, Kompressor, Limiter): Leise Sätze werden angehoben, laute gebremst.",
    ),
    (
        "Lowers the music and effects of the other channels (fronts and rears) while someone speaks, so that the voice stands out.",
        "Senkt Musik und Effekte der anderen Kanäle (vorne und hinten), solange gesprochen wird, damit die Stimme hervortritt.",
    ),
    (
        "How much the fronts and rears are lowered during the dialogue. 0 dB = no lowering.",
        "Um wie viel die vorderen und hinteren Kanäle während der Dialoge abgesenkt werden. 0 dB = keine Absenkung.",
    ),
    (
        "Level of the separated voice above which it counts as speech. Lower it if quiet lines are missed; raise it if the ambiance drops while nobody speaks.",
        "Pegel der getrennten Stimme, ab dem als Sprache gilt. Senken Sie ihn, wenn leise Sätze übersehen werden; erhöhen Sie ihn, wenn die Atmosphäre absinkt, obwohl niemand spricht.",
    ),
    (
        "Level of this channel in the final track, applied after every effect (ducking, limiter). 0 dB = unchanged.",
        "Pegel dieses Kanals in der fertigen Spur, nach allen Effekten angewendet (Ducking, Limiter). 0 dB = unverändert.",
    ),
    (
        "Highest peak allowed on every channel: a limiter keeps the sound below it so that it never clips.",
        "Höchste erlaubte Spitze auf jedem Kanal: Ein Limiter hält den Ton darunter, damit er nie übersteuert.",
    ),
    (
        "Audio format of the new track. AC3 is read by every player and TV; E-AC3 sounds better but some older devices cannot read it; FLAC is lossless but makes a large file.",
        "Audioformat der neuen Spur. AC3 spielt jeder Player und Fernseher ab; E-AC3 klingt besser, aber manche älteren Geräte können es nicht lesen; FLAC ist verlustfrei, ergibt aber eine große Datei.",
    ),
    (
        "Best: each moment is separated in 4 overlapping blocks, for the cleanest voice. Fast: 2 blocks, about twice as fast, slightly less clean.",
        "Maximal: Jeder Moment wird in 4 überlappenden Blöcken getrennt, für die sauberste Stimme. Schnell: 2 Blöcke, etwa doppelt so schnell, etwas weniger sauber.",
    ),
    (
        "Runs the voice separation on the graphics card (much faster). Unticked, or if the card cannot be used, the processor does it.",
        "Führt die Stimmtrennung auf der Grafikkarte aus (viel schneller). Ohne Haken, oder wenn die Karte nicht nutzbar ist, übernimmt der Prozessor.",
    ),
    (
        "Also copies the film's original audio tracks into the output file, after the new track (which stays the default one).",
        "Kopiert auch die ursprünglichen Tonspuren des Films in die erzeugte Datei, nach der neuen Spur (die die Standardspur bleibt).",
    ),
    (
        "Moment of the film where the 30-second excerpt starts.",
        "Stelle im Film, an der der 30-Sekunden-Ausschnitt beginnt.",
    ),
    (
        "Plays the original excerpt, to compare.",
        "Spielt den Originalausschnitt zum Vergleich ab.",
    ),
    (
        "Plays the processed excerpt.",
        "Spielt den bearbeiteten Ausschnitt ab.",
    ),
    (
        "Stops playback.",
        "Beendet die Wiedergabe.",
    ),
    (
        "Processes the whole film and writes the output file (the voice separation is done first if needed).",
        "Bearbeitet den ganzen Film und schreibt die Ausgabedatei (die Stimmtrennung wird vorher erledigt, falls nötig).",
    ),
    (
        "Stops the running processing. An interrupted voice separation resumes where it stopped the next time.",
        "Beendet die laufende Bearbeitung. Eine unterbrochene Stimmtrennung wird beim nächsten Mal dort fortgesetzt, wo sie aufgehört hat.",
    ),
    (
        "Finer settings: voice loudness and compressor, ducking timings, name of the new track and work folder.",
        "Feinere Einstellungen: Lautheit und Kompressor der Stimme, Ducking-Zeiten, Name der neuen Spur und Arbeitsordner.",
    ),
    (
        "Puts every setting back to its default value: yours if you saved some, or the original ones (the Preferences and the work folder are kept).",
        "Setzt alle Einstellungen auf ihre Standardwerte zurück: auf Ihre, falls gespeichert, oder auf die ursprünglichen (Einstellungen im Menü und Arbeitsordner bleiben erhalten).",
    ),
    (
        "Opens the folder of the file produced by the last export.",
        "Öffnet den Ordner der Datei, die der letzte Export erzeugt hat.",
    ),
    (
        "Language of the interface and of the manual.",
        "Sprache der Oberfläche und des Handbuchs.",
    ),
    (
        "Colours of the interface: those of the system, dark or light.",
        "Farben der Oberfläche: die des Systems, dunkel oder hell.",
    ),
    (
        "Number format used by the separation model on the graphics card. Automatic picks the fastest one for this computer.",
        "Zahlenformat, das das Trennmodell auf der Grafikkarte verwendet. Automatisch wählt das schnellste für diesen Computer.",
    ),
    (
        "Voice loudness aimed at before the compressor (average over the whole film).",
        "Angestrebte Lautheit der Stimme vor dem Kompressor (Durchschnitt über den ganzen Film).",
    ),
    (
        "Level above which the compressor reduces the voice.",
        "Pegel, ab dem der Kompressor die Stimme absenkt.",
    ),
    (
        "How strongly the voice is compressed above the threshold: at 3 : 1, 3 dB more in gives 1 dB more out.",
        "Stärke der Kompression über dem Schwellwert: Bei 3 : 1 ergeben 3 dB mehr am Eingang 1 dB mehr am Ausgang.",
    ),
    (
        "How fast the compressor reacts when the voice gets louder.",
        "Wie schnell der Kompressor reagiert, wenn die Stimme lauter wird.",
    ),
    (
        "How fast the compressor lets go when the voice gets quieter.",
        "Wie schnell der Kompressor loslässt, wenn die Stimme leiser wird.",
    ),
    (
        "Voice loudness aimed at after the compressor.",
        "Angestrebte Lautheit der Stimme nach dem Kompressor.",
    ),
    (
        "Voice peaks above this level are held back by the limiter; the voice is then raised so that its peaks reach the “Voice peak level”.",
        "Stimmspitzen über diesem Pegel werden vom Limiter gebremst; danach wird die Stimme angehoben, sodass ihre Spitzen den „Spitzenpegel der Stimme“ erreichen.",
    ),
    (
        "Highest peak of the processed voice.",
        "Höchste Spitze der bearbeiteten Stimme.",
    ),
    (
        "Silences between lines shorter than this do not raise the ambiance again.",
        "Pausen zwischen Sätzen, die kürzer sind, heben die Atmosphäre nicht wieder an.",
    ),
    (
        "Time taken to lower the ambiance when speech starts.",
        "Zeit, um die Atmosphäre abzusenken, wenn das Sprechen beginnt.",
    ),
    (
        "Time taken to raise the ambiance again after the speech.",
        "Zeit, um die Atmosphäre nach dem Sprechen wieder anzuheben.",
    ),
    (
        "Name of the new audio track, shown by players.",
        "Name der neuen Tonspur, von Playern angezeigt.",
    ),
    (
        "The model {old}, saved in the settings by an earlier version, is no longer used: the program uses the one supplied with it ({new}).",
        "Das Modell {old}, das eine frühere Version in den Einstellungen gespeichert hat, wird nicht mehr verwendet: Das Programm verwendet das mitgelieferte ({new}).",
    ),
    (
        "The fp16 variants of the model were not found next to {file}: no speed test, the fp32 model is used.",
        "Die fp16-Varianten des Modells wurden neben {file} nicht gefunden: kein Geschwindigkeitstest, das fp32-Modell wird verwendet.",
    ),
    (
        "Folder of the work files (separated voice and ambiance: about 5 GB for 2 hours of film).",
        "Ordner der Arbeitsdateien (getrennte Stimme und Atmosphäre: etwa 5 GB für 2 Stunden Film).",
    ),
    (
        "Bit rate:",
        "Bitrate:",
    ),
    (
        "same as the original track",
        "wie die Originalspur",
    ),
    (
        "Bit rate of the new track, for AC3 and E-AC3. Same as the original track: that of the track you process, but at least 384 kb/s. If it is above what the format allows (640 kb/s in AC3, 1024 kb/s in E-AC3), a window asks you to choose. If a player cannot read the new track, try 448 kb/s.",
        "Bitrate der neuen Spur, bei AC3 und E-AC3. Wie die Originalspur: die der bearbeiteten Spur, aber mindestens 384 kb/s. Liegt sie über dem, was das Format zulässt (640 kb/s bei AC3, 1024 kb/s bei E-AC3), fragt ein Fenster nach Ihrer Wahl. Wenn ein Player die neue Spur nicht abspielt, versuchen Sie 448 kb/s.",
    ),
    (
        "Bit rate too high for {codec}\n\nThe track to process ({track}) is above what {codec} allows ({max} kb/s). Choose the bit rate of the new track for this film: 640 kb/s sounds a little better, 448 kb/s is read by more players.",
        "Bitrate zu hoch für {codec}\n\nDie zu bearbeitende Spur ({track}) liegt über dem, was {codec} zulässt ({max} kb/s). Wählen Sie die Bitrate der neuen Spur für diesen Film: 640 kb/s klingt etwas besser, 448 kb/s wird von mehr Playern abgespielt.",
    ),
    (
        "French",
        "Französisch",
    ),
    (
        "German",
        "Deutsch",
    ),
    (
        "Spanish",
        "Spanisch",
    ),
    (
        "English",
        "Englisch",
    ),
    (
        "track {n} ({codec})",
        "Spur {n} ({codec})",
    ),
    ("Found: track {n}", "Gefunden: Spur {n}"),
    ("None in {language}", "Keine auf {language}"),
    ("Sound without picture", "Ton ohne Bild"),
    (
        "Forced subtitles shown by default: {track}. The other subtitles are kept.",
        "Erzwungene Untertitel standardmäßig angezeigt: {track}. Die anderen Untertitel bleiben erhalten.",
    ),
    (
        "Forced subtitles shown by default: {track}. The other subtitles are removed.",
        "Erzwungene Untertitel standardmäßig angezeigt: {track}. Die anderen Untertitel werden entfernt.",
    ),
    (
        "Forced subtitles shown by default",
        "Erzwungene Untertitel standardmäßig anzeigen",
    ),
    (
        "If the film has forced subtitles (those that translate only the foreign lines) in the language of the interface, puts them first and marks them “default” and “forced”, so that players show them by themselves.",
        "Hat der Film erzwungene Untertitel (die nur die fremdsprachigen Stellen übersetzen) in der Sprache der Oberfläche, werden sie an die erste Stelle gesetzt und als „Standard“ und „erzwungen“ markiert, damit Player sie von selbst anzeigen.",
    ),
    (
        "Keep the other subtitles",
        "Andere Untertitel behalten",
    ),
    (
        "Also copies the other subtitle tracks, after the forced ones. Unticked, only the forced subtitles are kept in the output file.",
        "Kopiert auch die anderen Untertitelspuren, nach den erzwungenen. Ohne Häkchen bleiben nur die erzwungenen Untertitel in der Ausgabedatei.",
    ),
    (
        "Save as default",
        "Als Standard speichern",
    ),
    (
        "Keeps the current settings, advanced ones included, as your default settings: the program starts with them, and “Reset” brings them back.",
        "Übernimmt die aktuellen Einstellungen, auch die erweiterten, als Ihre Standardeinstellungen: Das Programm startet damit, und „Zurücksetzen“ stellt sie wieder her.",
    ),
    (
        "Current settings saved as your default settings.",
        "Aktuelle Einstellungen als Ihre Standardeinstellungen gespeichert.",
    ),
    (
        "The default settings could not be saved: {err}",
        "Die Standardeinstellungen konnten nicht gespeichert werden: {err}",
    ),
    (
        "Which default settings?",
        "Welche Standardeinstellungen?",
    ),
    (
        "You saved your own default settings. Bring them back, or go back to the original settings of the program? Your saved settings are not deleted.",
        "Sie haben eigene Standardeinstellungen gespeichert. Diese wiederherstellen oder zu den ursprünglichen Einstellungen des Programms zurückkehren? Ihre gespeicherten Einstellungen werden nicht gelöscht.",
    ),
    (
        "Original settings",
        "Ursprüngliche Einstellungen",
    ),
    (
        "My settings",
        "Meine Einstellungen",
    ),
];
