//! German texts (key: the English text used in the sources).

pub const STRINGS: &[(&str, &str)] = &[
    (
        "Choose…",
        "Auswählen…",
    ),
    (
        "File to process:",
        "Zu bearbeitende Datei:",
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
        "Listen to the excerpt",
        "Ausschnitt anhören",
    ),
    (
        "Length (s):",
        "Dauer (s):",
    ),
    (
        "Length of the excerpt, in seconds (5 to 600). A longer excerpt takes longer to separate.",
        "Dauer des Ausschnitts in Sekunden (5 bis 600). Die Trennung eines längeren Ausschnitts dauert länger.",
    ),
    (
        "Export the excerpt",
        "Ausschnitt exportieren",
    ),
    (
        "Writes the excerpt to a file, with the current settings, as the export would write the whole file: to try it on your television or your amplifier. The file is named “<name>-voice-test-<length>” and goes in the folder of the output file. An earlier excerpt is never replaced.",
        "Schreibt den Ausschnitt mit den aktuellen Einstellungen in eine Datei, so wie der Export die ganze Datei schreiben würde: zum Ausprobieren auf Ihrem Fernseher oder Verstärker. Die Datei heißt „<Name>-Stimmtest-<Dauer>“ und liegt im Ordner der Ausgabedatei. Ein früherer Ausschnitt wird nie ersetzt.",
    ),
    (
        "voice-test",
        "Stimmtest",
    ),
    (
        "Export of an excerpt: {start} to {end}.",
        "Export eines Ausschnitts: {start} bis {end}.",
    ),
    (
        "Excerpt written: {file}",
        "Ausschnitt geschrieben: {file}",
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
        "Deletes the work files made for this file (about 5 GB for 2 hours) and unlocks the settings. Processing it again then starts from the beginning.",
        "Löscht die Arbeitsdateien zu dieser Datei (etwa 5 GB für 2 Stunden) und entsperrt die Einstellungen. Eine erneute Bearbeitung beginnt dann von vorn.",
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
        "Videos and audio",
        "Videos und Audio",
    ),
    (
        "Choose the file to process",
        "Zu bearbeitende Datei auswählen",
    ),
    (
        "Save the processed file",
        "Bearbeitete Datei speichern",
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
        "The work files of “{film}” have been cleaned up.",
        "Die Arbeitsdateien von „{film}“ wurden gelöscht.",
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
        "This file was separated by an earlier version, out of step with the picture: the voices are separated again.",
        "Diese Datei wurde von einer früheren Version getrennt, nicht synchron zum Bild: Die Stimmen werden erneut getrennt.",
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
        "The voice separation will run on the processor, much more slowly: about {total} for this file ({per} s per 6-second block).\n\nContinue on the processor?",
        "Die Stimmtrennung läuft auf dem Prozessor, viel langsamer: etwa {total} für diese Datei ({per} s pro 6-Sekunden-Block).\n\nAuf dem Prozessor fortfahren?",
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
        "{n} spoken passages, {pc} % of the duration: ambiance lowered by {db} dB during them.",
        "{n} gesprochene Passagen, {pc} % der Dauer: Atmosphäre währenddessen um {db} dB abgesenkt.",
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
        "no sound read from the file: {err}",
        "kein Ton aus der Datei gelesen: {err}",
    ),
    (
        "the output file must differ from the original file",
        "die Ausgabedatei muss sich von der Originaldatei unterscheiden",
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
        "Clearer dialogue in 5.1 soundtracks",
        "Klarere Dialoge in 5.1-Tonspuren",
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
        "Model {precision} not compatible with this graphics card: set aside, with no effect on the result. Detail: {err}",
        "Modell {precision} mit dieser Grafikkarte nicht kompatibel: nicht verwendet, ohne Auswirkung auf das Ergebnis. Einzelheiten: {err}",
    ),
    (
        "ONNX Runtime sent a message in an unreadable encoding.",
        "ONNX Runtime hat eine Meldung in einer nicht lesbaren Kodierung gesendet.",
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
        "This file has no 7.1, 5.1, stereo or mono track.",
        "Diese Datei hat keine 7.1-, 5.1-, Stereo- oder Mono-Spur.",
    ),
    (
        "Mono track: for a 5.1 or 7.1 output, the missing channels will be built from it.",
        "Monospur: Für eine Ausgabe in 5.1 oder 7.1 werden die fehlenden Kanäle daraus gebildet.",
    ),
    (
        "Stereo track: for a 5.1 or 7.1 output, the missing channels will be built from it.",
        "Stereospur: Für eine Ausgabe in 5.1 oder 7.1 werden die fehlenden Kanäle daraus gebildet.",
    ),
    (
        "Video or audio (7.1, 5.1, stereo or mono)",
        "Video oder Audio (7.1, 5.1, Stereo, Mono)",
    ),
    (
        "no 7.1, 5.1, stereo or mono track in this file",
        "keine 7.1-, 5.1-, Stereo- oder Mono-Spur in dieser Datei",
    ),
    (
        "This track cannot be used: choose a 7.1, 5.1, stereo or mono track.",
        "Diese Spur ist nicht verwendbar: Wählen Sie eine 7.1-, 5.1-, Stereo- oder Mono-Spur.",
    ),
    (
        "the chosen track has {n} channels: a 7.1, 5.1, stereo or mono track is needed",
        "die gewählte Spur hat {n} Kanäle: Es wird eine 7.1-, 5.1-, Stereo- oder Mono-Spur benötigt",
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
        "Quick listen: the voice level is measured on this excerpt only; the export measures it on the whole file.",
        "Schnelles Anhören: Der Stimmpegel wird nur in diesem Ausschnitt gemessen; der Export misst ihn in der ganzen Datei.",
    ),
    (
        "Quick listen: only this excerpt is separated ({start} to {end}). The export will separate the whole file.",
        "Schnelles Anhören: Nur dieser Ausschnitt wird getrennt ({start} bis {end}). Der Export trennt die ganze Datei.",
    ),
    (
        "Renders the excerpt with the current settings, then plays it. Only this excerpt is separated, not the whole file (about a minute for 30 seconds).",
        "Erzeugt den Ausschnitt mit den aktuellen Einstellungen und spielt ihn ab. Nur dieser Ausschnitt wird getrennt, nicht die ganze Datei (etwa eine Minute für 30 Sekunden).",
    ),
    (
        "Voice separation of the excerpt",
        "Stimmtrennung des Ausschnitts",
    ),
    (
        "The audio track to process. A 5.1 or 7.1 track is used as it is; a stereo or mono track becomes a pseudo 5.1 track.",
        "Die zu bearbeitende Tonspur. Eine 5.1- oder 7.1-Spur wird unverändert verwendet; aus einer Stereo- oder Mono-Spur wird eine Pseudo-5.1-Spur.",
    ),
    (
        "The file written with the processed track. You can also type another name or folder here.",
        "Die Datei, die mit der bearbeiteten Spur geschrieben wird. Sie können hier auch einen anderen Namen oder Ordner eingeben.",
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
        "Level of this channel in the final track, applied after every effect (ducking, limiter). 0 dB = unchanged. Above 0 dB the channel is made louder; a safety limiter then keeps it from clipping, but loud scenes may sound crushed.",
        "Pegel dieses Kanals in der fertigen Spur, angewendet nach allen Effekten (Ducking, Limiter). 0 dB = unverändert. Über 0 dB wird der Kanal lauter; ein Sicherheits-Limiter verhindert dann Übersteuerung, aber laute Szenen können gequetscht klingen.",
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
        "Also copies the original audio tracks into the output file, after the new track (which stays the default one).",
        "Kopiert auch die ursprünglichen Tonspuren in die erzeugte Datei, nach der neuen Spur (die die Standardspur bleibt).",
    ),
    (
        "Moment where the excerpt starts. With a picture, it can start a few seconds earlier: a video can only be cut on certain pictures.",
        "Stelle, an der der Ausschnitt beginnt. Mit Bild kann er einige Sekunden früher beginnen: Ein Video lässt sich nur an bestimmten Bildern schneiden.",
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
        "Processes the whole file and writes the output file. The voice separation by the AI, the longest step, comes first; it is done once per file. It locks the settings until “Clean up”: judge them first on an excerpt.",
        "Bearbeitet die ganze Datei und schreibt die Ausgabedatei. Zuerst kommt die KI-Stimmtrennung, der längste Schritt; sie wird einmal pro Datei ausgeführt. Sperrt die Einstellungen bis zum „Aufräumen“: Prüfen Sie sie zuerst an einem Ausschnitt.",
    ),
    (
        "Stops the running processing. An interrupted voice separation resumes where it stopped the next time.",
        "Beendet die laufende Bearbeitung. Eine unterbrochene Stimmtrennung wird beim nächsten Mal dort fortgesetzt, wo sie aufgehört hat.",
    ),
    (
        "Finer settings: voice loudness and compressor, ducking timings, name of the new track, work folder, and where the separation model is.",
        "Feinere Einstellungen: Lautheit und Kompressor der Stimme, Ducking-Zeiten, Name der neuen Spur, Arbeitsordner und Speicherort des Trennmodells.",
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
        "Average loudness given to the voice before the compressor. Higher: the voice is compressed more, its level is more even. Lower: it is compressed less. Original value: −23 LUFS.",
        "Durchschnittliche Lautheit, auf die die Stimme vor dem Kompressor gebracht wird. Höher: Die Stimme wird stärker komprimiert, ihr Pegel ist gleichmäßiger. Niedriger: Sie wird weniger komprimiert. Ursprünglicher Wert: −23 LUFS.",
    ),
    (
        "Level above which the compressor holds the voice back. Lower: quiet and loud lines come closer together. Higher: only the loudest lines are held back. Original value: −30 dB.",
        "Pegel, ab dem der Kompressor die Stimme zurückhält. Niedriger: Leise und laute Sätze rücken näher zusammen. Höher: Nur die lautesten werden zurückgehalten. Ursprünglicher Wert: −30 dB.",
    ),
    (
        "How strongly the voice is held back above the threshold: at 3 : 1, a line 3 dB louder comes out only 1 dB louder. 1 : 1 = no compression; very high, the voice loses its natural variations. Original value: 3 : 1.",
        "Wie stark die Stimme über der Schwelle zurückgehalten wird: Bei 3 : 1 kommt ein um 3 dB lauterer Satz nur 1 dB lauter heraus. 1 : 1 = keine Kompression; sehr hoch verliert die Stimme ihre natürlichen Nuancen. Ursprünglicher Wert: 3 : 1.",
    ),
    (
        "Time the compressor takes to react when the voice gets louder. Shorter: shouts are held back at once, but words can sound dull. Longer: words keep their bite, but the start of a shout gets through. Original value: 15 ms.",
        "Zeit, die der Kompressor braucht, um auf eine lauter werdende Stimme zu reagieren. Kürzer: Schreie werden sofort zurückgehalten, aber Wörter können matt klingen. Länger: Wörter bleiben klar, aber der Anfang eines Schreis kommt durch. Ursprünglicher Wert: 15 ms.",
    ),
    (
        "Time the compressor takes to let go when the voice gets quieter. Too short: the level wavers between words. Too long: a quiet line right after a shout stays too quiet. Original value: 250 ms.",
        "Zeit, die der Kompressor braucht, um loszulassen, wenn die Stimme leiser wird. Zu kurz: Der Pegel schwankt zwischen den Wörtern. Zu lang: Ein leiser Satz direkt nach einem Schrei bleibt zu leise. Ursprünglicher Wert: 250 ms.",
    ),
    (
        "Average loudness given to the voice after the compressor: the main setting for the volume of the dialogue. Raise it by 1 or 2 dB if the voices are still too quiet, lower it if they are too loud. Original value: −18 LUFS.",
        "Durchschnittliche Lautheit, auf die die Stimme nach dem Kompressor gebracht wird: die wichtigste Einstellung für die Lautstärke der Dialoge. Erhöhen Sie sie um 1 oder 2 dB, wenn die Stimmen noch zu leise sind, senken Sie sie, wenn sie zu laut sind. Ursprünglicher Wert: −18 LUFS.",
    ),
    (
        "Voice peaks above this level are held back; the whole voice is then moved so that this level becomes the “Voice peak level”. Lower: a louder, denser voice, crushed if too low. Original value: −3 dB.",
        "Stimmspitzen über diesem Pegel werden zurückgehalten; danach wird die ganze Stimme so verschoben, dass dieser Pegel zum „Spitzenpegel der Stimme“ wird. Niedriger: lautere, dichtere Stimme, bei zu niedrigem Wert gequetscht. Ursprünglicher Wert: −3 dB.",
    ),
    (
        "Highest peak of the processed voice. The whole voice moves with it: 1 dB lower here makes the dialogue 1 dB quieter. Original value: −1 dB.",
        "Höchste Spitze der bearbeiteten Stimme. Die ganze Stimme folgt dieser Einstellung: 1 dB weniger macht die Dialoge 1 dB leiser. Ursprünglicher Wert: −1 dB.",
    ),
    (
        "Longest silence between two lines during which the ambiance stays lowered. Longer: it stays low through the whole conversation. Shorter: it comes back up in each pause and may seem to pump. Original value: 1.5 s.",
        "Längste Stille zwischen zwei Sätzen, während der die Atmosphäre abgesenkt bleibt. Länger: Sie bleibt während des ganzen Gesprächs leise. Kürzer: Sie steigt in jeder Pause wieder an und kann „pumpen“. Ursprünglicher Wert: 1,5 s.",
    ),
    (
        "Time the ambiance takes to go down, just before the first word. Shorter: a more abrupt drop. Longer: a gentler drop, which starts earlier. Original value: 0.4 s.",
        "Zeit, in der die Atmosphäre unmittelbar vor dem ersten Wort abgesenkt wird. Kürzer: abruptere Absenkung. Länger: sanftere Absenkung, die früher beginnt. Ursprünglicher Wert: 0,4 s.",
    ),
    (
        "Time the ambiance takes to come back up after the last word. Shorter: a more abrupt return. Longer: a gentler, less noticeable one. Original value: 0.5 s.",
        "Zeit, in der die Atmosphäre nach dem letzten Wort wieder ansteigt. Kürzer: abruptere Rückkehr. Länger: sanftere, unauffälligere Rückkehr. Ursprünglicher Wert: 0,5 s.",
    ),
    (
        "Name of the new audio track, shown in the audio menu of players. If you empty this field, the program's own name is used again.",
        "Name der neuen Tonspur, wie er im Audiomenü der Player erscheint. Wenn Sie das Feld leeren, wird wieder der vom Programm vorgesehene Name verwendet.",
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
        "Folder of the work files (separated voice and ambiance: about 5 GB for 2 hours). Choose a disk with enough free space. After a change, the files already separated must be separated again.",
        "Ordner der Arbeitsdateien (getrennte Stimme und Atmosphäre: etwa 5 GB für 2 Stunden). Wählen Sie ein Laufwerk mit genügend freiem Platz. Nach einer Änderung müssen bereits getrennte Dateien erneut getrennt werden.",
    ),
    (
        "New track and output file",
        "Neue Spur und Ausgabedatei",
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
        "Bit rate too high for {codec}\n\nThe track to process ({track}) is above what {codec} allows ({max} kb/s). Choose the bit rate of the new track for this file: 640 kb/s sounds a little better, 448 kb/s is read by more players.",
        "Bitrate zu hoch für {codec}\n\nDie zu bearbeitende Spur ({track}) liegt über dem, was {codec} zulässt ({max} kb/s). Wählen Sie die Bitrate der neuen Spur für diese Datei: 640 kb/s klingt etwas besser, 448 kb/s wird von mehr Playern abgespielt.",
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
        "If the video has forced subtitles (those that translate only the foreign lines) in the language of the interface, puts them first and marks them “default” and “forced”, so that players show them by themselves.",
        "Hat das Video erzwungene Untertitel (die nur die fremdsprachigen Stellen übersetzen) in der Sprache der Oberfläche, werden sie an die erste Stelle gesetzt und als „Standard“ und „erzwungen“ markiert, damit Player sie von selbst anzeigen.",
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
    ("Choose the work folder", "Arbeitsordner auswählen"),
    (
        "Opens a window to choose the work folder.",
        "Öffnet ein Fenster zur Auswahl des Arbeitsordners.",
    ),
    (
        "Default folder",
        "Standardordner",
    ),
    (
        "Goes back to the work folder the program uses when none is chosen.",
        "Kehrt zu dem Arbeitsordner zurück, den das Programm ohne eigene Auswahl verwendet.",
    ),
    (
        "Separation model:",
        "Trennmodell:",
    ),
    (
        "The separation model used, supplied with the program. For information only: it cannot be changed. Its fp16 variants are in the same folder.",
        "Das verwendete Trennmodell, mit dem Programm geliefert. Nur zur Information: Es kann nicht geändert werden. Seine fp16-Varianten liegen im selben Ordner.",
    ),
    (
        "Voice (when “Even voice level” is ticked)",
        "Stimme (wenn „Gleichmäßiger Stimmpegel“ aktiv ist)",
    ),
    (
        "Ducking (when “Enable ducking” is ticked)",
        "Ducking (wenn „Ducking aktivieren“ aktiv ist)",
    ),
    (
        "New track and folders",
        "Neue Tonspur und Ordner",
    ),
    (
        "The folder window could not be opened ({err}).",
        "Das Fenster zur Ordnerauswahl konnte nicht geöffnet werden ({err}).",
    ),
    (
        "exported",
        "exportiert",
    ),
    (
        "voices separated, not exported yet",
        "Stimmen getrennt, noch nicht exportiert",
    ),
    (
        "processing unfinished",
        "Bearbeitung nicht abgeschlossen",
    ),
    ("excerpts or analysis only", "nur Ausschnitte oder Analyse"),
    (
        "{film}: {size}, {state}",
        "{film}: {size}, {state}",
    ),
    (
        "{n} MB",
        "{n} MB",
    ),
    (
        "{n} GB",
        "{n} GB",
    ),
    (
        "Clean up the work files?",
        "Arbeitsdateien aufräumen?",
    ),
    (
        "The work folder still holds data for these files. Tick those to clean up before quitting.",
        "Der Arbeitsordner enthält noch Daten zu diesen Dateien. Markieren Sie die, die vor dem Beenden aufgeräumt werden sollen.",
    ),
    (
        "After a clean-up, processing the file again starts from the beginning, voice separation included. The exported files are not deleted.",
        "Nach dem Aufräumen beginnt eine erneute Bearbeitung der Datei ganz von vorn, einschließlich der Stimmtrennung. Die exportierten Dateien werden nicht gelöscht.",
    ),
    (
        "Clean up and quit",
        "Aufräumen und beenden",
    ),
    (
        "Quit without cleaning up",
        "Beenden ohne Aufräumen",
    ),
    (
        "The work files could not be deleted: {err}",
        "Die Arbeitsdateien konnten nicht gelöscht werden: {err}",
    ),
    (
        "Settings locked while the processing runs.",
        "Einstellungen während der Bearbeitung gesperrt.",
    ),
    (
        "Settings locked: this file keeps those with which its processing began, so that the sound stays the same from beginning to end. To change them, click “Clean up”: the processing then starts again from the beginning.",
        "Einstellungen gesperrt: Diese Datei behält die Einstellungen vom Beginn ihrer Bearbeitung, damit der Ton von Anfang bis Ende gleich bleibt. Um sie zu ändern, klicken Sie auf „Aufräumen“: Die Bearbeitung beginnt dann von vorn.",
    ),
    ("Save the log", "Protokoll speichern"),
    ("Keeps this log, with the settings used, in the saved logs.", "Bewahrt dieses Protokoll mit den verwendeten Einstellungen in den gespeicherten Protokollen auf."),
    ("Saved logs…", "Gespeicherte Protokolle…"),
    ("Saved logs", "Gespeicherte Protokolle"),
    ("Opens the logs you saved, to read them again or delete them.", "Öffnet die von Ihnen gespeicherten Protokolle, um sie erneut zu lesen oder zu löschen."),
    ("Save the log of “{film}”?", "Protokoll zu „{film}“ speichern?"),
    ("It holds the settings used and each step of the processing: useful to compare settings or to report a problem. If you do not save it, it is lost when another file is processed or when the program closes.", "Es enthält die verwendeten Einstellungen und jeden Schritt der Verarbeitung: nützlich, um Einstellungen zu vergleichen oder ein Problem zu melden. Wenn Sie es nicht speichern, geht es bei der Verarbeitung einer anderen Datei oder beim Beenden des Programms verloren."),
    ("Do not save", "Nicht speichern"),
    ("Save", "Speichern"),
    ("Log saved: see “Saved logs…”.", "Protokoll gespeichert: siehe „Gespeicherte Protokolle…“."),
    ("The log could not be saved: {err}", "Das Protokoll konnte nicht gespeichert werden: {err}"),
    ("No saved log.", "Kein gespeichertes Protokoll."),
    ("Delete the ticked logs", "Angekreuzte Protokolle löschen"),
    ("Delete all", "Alle löschen"),
    ("Delete the ticked logs?", "Die angekreuzten Protokolle löschen?"),
    ("Delete all the saved logs?", "Alle gespeicherten Protokolle löschen?"),
    ("They cannot be brought back. Your files and their work files are not touched.", "Sie können nicht wiederhergestellt werden. Ihre Dateien und deren Arbeitsdateien bleiben unberührt."),
    ("Delete", "Löschen"),
    ("Close", "Schließen"),
    ("The logs could not be deleted: {err}", "Die Protokolle konnten nicht gelöscht werden: {err}"),
    ("Settings used:", "Verwendete Einstellungen:"),
    ("original value: {value}", "ursprünglicher Wert: {value}"),
    ("yes", "ja"),
    ("no", "nein"),
    ("Even voice level:", "Gleichmäßiger Stimmpegel:"),
    ("Compressor knee:", "Knie des Kompressors:"),
    ("Ducking:", "Ducking:"),
    ("Final levels:", "Endpegel:"),
    ("Graphics card:", "Grafikkarte:"),
    ("Original audio tracks kept:", "Originale Tonspuren behalten:"),
    ("Forced subtitles shown by default:", "Erzwungene Untertitel standardmäßig angezeigt:"),
    ("Other subtitles kept:", "Andere Untertitel behalten:"),
    (
        "File format:",
        "Dateiformat:",
    ),
    (
        "Channels:",
        "Kanäle:",
    ),
    (
        "Audio format:",
        "Audioformat:",
    ),
    (
        "Format of the output file. For a video, MKV keeps everything; MP4 and MOV are read by more devices, but keep neither subtitles made of pictures nor every audio track. For sound without picture, MKA keeps the original tracks; the other formats hold the new track alone. What the chosen format does not keep is written next to it. It does not touch the processing: it can still be changed when the settings are locked.",
        "Format der Ausgabedatei. Bei einem Video behält MKV alles; MP4 und MOV werden von mehr Geräten gelesen, behalten aber weder Untertitel aus Bildern noch jede Tonspur. Bei Ton ohne Bild behält MKA die Originalspuren; die anderen Formate enthalten nur die neue Spur. Was das gewählte Format nicht behält, steht daneben. Es berührt die Bearbeitung nicht: Sie können es auch bei gesperrten Einstellungen noch ändern.",
    ),
    (
        "Number of channels of the new track. 5.1: for a home cinema. As in the original: as many as the track you process. Stereo: for a television, a computer or headphones; the voices go to both sides, as loud as in 5.1. 7.1: from a track with fewer channels, the sides and the back share the two rears of the 5.1, so nothing more is heard; the sound is then written in FLAC, which fewer devices read.",
        "Anzahl der Kanäle der neuen Spur. 5.1: für ein Heimkino. Wie im Original: so viele wie die bearbeitete Spur. Stereo: für einen Fernseher, einen Computer oder Kopfhörer; die Stimmen kommen von beiden Seiten, so laut wie in 5.1. 7.1: Aus einer Spur mit weniger Kanälen teilen sich die Seiten und die hinteren Lautsprecher die beiden hinteren Kanäle des 5.1, es ist also nicht mehr zu hören; der Ton wird dann in FLAC geschrieben, das weniger Geräte lesen.",
    ),
    (
        "as in the original",
        "wie im Original",
    ),
    (
        "stereo",
        "Stereo",
    ),
    (
        "mono",
        "Mono",
    ),
    (
        "Boosted voices, mono",
        "Verstärkte Stimmen, Mono",
    ),
    (
        "Boosted voices, stereo",
        "Verstärkte Stimmen, Stereo",
    ),
    (
        "7.1 boosted voices",
        "7.1 verstärkte Stimmen",
    ),
    (
        "MKV (keeps everything)",
        "MKV (behält alles)",
    ),
    (
        "MKA (keeps every track)",
        "MKA (behält alle Spuren)",
    ),
    (
        "FLAC (lossless)",
        "FLAC (verlustfrei)",
    ),
    (
        "WAV (uncompressed)",
        "WAV (unkomprimiert)",
    ),
    (
        "MP3 (stereo)",
        "MP3 (Stereo)",
    ),
    (
        "MP3 has two channels at most: the new track is written in stereo.",
        "MP3 hat höchstens zwei Kanäle: Die neue Spur wird in Stereo geschrieben.",
    ),
    (
        "{format} holds one audio track: the picture, the original tracks and the subtitles are not kept.",
        "{format} enthält eine einzige Tonspur: Bild, Originalspuren und Untertitel bleiben nicht erhalten.",
    ),
    (
        "{format} holds one track: the original tracks are not kept.",
        "{format} enthält eine einzige Spur: Die Originalspuren bleiben nicht erhalten.",
    ),
    (
        "{format} cannot hold these original audio tracks, which are not kept: {tracks}.",
        "{format} kann diese Original-Tonspuren nicht enthalten, sie bleiben nicht erhalten: {tracks}.",
    ),
    (
        "{format} only holds text subtitles; these ones, made of pictures, are not kept: {tracks}.",
        "{format} nimmt nur Textuntertitel auf; diese bestehen aus Bildern und bleiben nicht erhalten: {tracks}.",
    ),
    (
        "MOV does not say which subtitles are forced.",
        "MOV gibt nicht an, welche Untertitel erzwungen sind.",
    ),
    (
        "7.1 sound is written in FLAC (in AAC in a MOV file): AC3 and E-AC3 stop at 5.1.",
        "7.1-Ton wird in FLAC geschrieben (in einer MOV-Datei in AAC): AC3 und E-AC3 enden bei 5.1.",
    ),
    (
        "This file cannot be written in {format}: choose {other}, which holds everything. ({err})",
        "Diese Datei kann nicht als {format} geschrieben werden: Wählen Sie {other}, das alles aufnimmt. ({err})",
    ),
    (
        "Track names…",
        "Spurnamen…",
    ),
    (
        "Names of the tracks",
        "Namen der Spuren",
    ),
    (
        "Name",
        "Name",
    ),
    (
        "Language",
        "Sprache",
    ),
    (
        "No name",
        "Kein Name",
    ),
    (
        "Not specified",
        "Nicht angegeben",
    ),
    (
        "Picture",
        "Bild",
    ),
    (
        "Sound",
        "Ton",
    ),
    (
        "Subtitles",
        "Untertitel",
    ),
    (
        "(not in the output file)",
        "(nicht in der Ausgabedatei)",
    ),
    (
        "Picture {n}: {codec} {size}",
        "Bild {n}: {codec} {size}",
    ),
    (
        "Original track {n}: {codec} {layout}",
        "Originalspur {n}: {codec} {layout}",
    ),
    (
        "Subtitles {n}: {codec}",
        "Untertitel {n}: {codec}",
    ),
    (
        "New track, boosted voices: {format}",
        "Neue Spur, verstärkte Stimmen: {format}",
    ),
    (
        "Restore the original names",
        "Ursprüngliche Namen wiederherstellen",
    ),
    (
        "Puts back the names and languages of the original file and, for the new track, the name of the advanced settings.",
        "Stellt die Namen und Sprachen der Originaldatei wieder her und für die neue Spur den Namen aus den erweiterten Einstellungen.",
    ),
    (
        "Changes the name and the language of each track of the output file: picture, sound, subtitles. They do not touch the sound: they can still be changed when the settings are locked.",
        "Ändert den Namen und die Sprache jeder Spur der Ausgabedatei: Bild, Ton, Untertitel. Der Ton bleibt davon unberührt: Sie lassen sich auch bei gesperrten Einstellungen ändern.",
    ),
    (
        "The names and languages that players show for each track of the output file. The original file is not changed, and neither is the sound.",
        "Die Namen und Sprachen, die Abspielgeräte für jede Spur der Ausgabedatei anzeigen. Weder die Originaldatei noch der Ton werden verändert.",
    ),
    (
        "The name shown in the menus of players. Empty: the track has no name.",
        "Der Name, der in den Menüs der Abspielgeräte steht. Leer: Die Spur hat keinen Namen.",
    ),
    (
        "The language of the track: many players use it to choose the sound and the subtitles by themselves.",
        "Die Sprache der Spur: Viele Abspielgeräte wählen danach Ton und Untertitel selbst aus.",
    ),
    (
        "{format} does not keep the names of the tracks: choose MKV or MKA to keep them.",
        "{format} behält die Namen der Spuren nicht: Wählen Sie MKV oder MKA, um sie zu behalten.",
    ),
    (
        "{format} keeps the names, but some players do not show them. MKV is the safest choice.",
        "{format} behält die Namen, aber manche Abspielgeräte zeigen sie nicht an. MKV ist die sicherste Wahl.",
    ),
    (
        "MOV does not know every language: Galician, for example, is not kept.",
        "MOV kennt nicht alle Sprachen: Galicisch zum Beispiel bleibt nicht erhalten.",
    ),
    (
        "This format may not keep the names of the tracks. MKV is the safest choice.",
        "Dieses Format behält die Namen der Spuren möglicherweise nicht. MKV ist die sicherste Wahl.",
    ),
    (
        "Track changed: {track} → “{name}” [{language}]",
        "Spur geändert: {track} → „{name}“ [{language}]",
    ),
    (
        "Several languages",
        "Mehrere Sprachen",
    ),
    (
        "No dialogue",
        "Ohne Dialog",
    ),
    (
        "Arabic",
        "Arabisch",
    ),
    (
        "Basque",
        "Baskisch",
    ),
    (
        "Bulgarian",
        "Bulgarisch",
    ),
    (
        "Catalan",
        "Katalanisch",
    ),
    (
        "Chinese",
        "Chinesisch",
    ),
    (
        "Croatian",
        "Kroatisch",
    ),
    (
        "Czech",
        "Tschechisch",
    ),
    (
        "Danish",
        "Dänisch",
    ),
    (
        "Dutch",
        "Niederländisch",
    ),
    (
        "Estonian",
        "Estnisch",
    ),
    (
        "Finnish",
        "Finnisch",
    ),
    (
        "Galician",
        "Galicisch",
    ),
    (
        "Greek",
        "Griechisch",
    ),
    (
        "Hebrew",
        "Hebräisch",
    ),
    (
        "Hindi",
        "Hindi",
    ),
    (
        "Hungarian",
        "Ungarisch",
    ),
    (
        "Icelandic",
        "Isländisch",
    ),
    (
        "Indonesian",
        "Indonesisch",
    ),
    (
        "Irish",
        "Irisch",
    ),
    (
        "Italian",
        "Italienisch",
    ),
    (
        "Japanese",
        "Japanisch",
    ),
    (
        "Korean",
        "Koreanisch",
    ),
    (
        "Latvian",
        "Lettisch",
    ),
    (
        "Lithuanian",
        "Litauisch",
    ),
    (
        "Malay",
        "Malaiisch",
    ),
    (
        "Norwegian",
        "Norwegisch",
    ),
    (
        "Persian",
        "Persisch",
    ),
    (
        "Polish",
        "Polnisch",
    ),
    (
        "Portuguese",
        "Portugiesisch",
    ),
    (
        "Romanian",
        "Rumänisch",
    ),
    (
        "Russian",
        "Russisch",
    ),
    (
        "Serbian",
        "Serbisch",
    ),
    (
        "Slovak",
        "Slowakisch",
    ),
    (
        "Slovenian",
        "Slowenisch",
    ),
    (
        "Swedish",
        "Schwedisch",
    ),
    (
        "Tamil",
        "Tamil",
    ),
    (
        "Telugu",
        "Telugu",
    ),
    (
        "Thai",
        "Thailändisch",
    ),
    (
        "Turkish",
        "Türkisch",
    ),
    (
        "Ukrainian",
        "Ukrainisch",
    ),
    (
        "Vietnamese",
        "Vietnamesisch",
    ),
    (
        "Welsh",
        "Walisisch",
    ),
    (
        "Raise the quiet voices:",
        "Leise Stimmen anheben:",
    ),
    (
        "Lower the loud voices:",
        "Laute Stimmen absenken:",
    ),
    (
        "Compares each line of dialogue with the usual level of the voices of the file and raises the quiet and whispered ones. 50 % = half of the difference is taken away: a whisper is still a whisper, but you understand it. 0 % = quiet lines left as they are.",
        "Vergleicht jede Dialogzeile mit dem üblichen Pegel der Stimmen der Datei und hebt die leisen und geflüsterten an. 50 % = die Hälfte des Unterschieds wird ausgeglichen: Ein Flüstern bleibt ein Flüstern, aber Sie verstehen es. 0 % = leise Zeilen unverändert.",
    ),
    (
        "Does the same for the loud lines and shouts: 50 % = half of the difference is taken away. The compressor (“Even voice level”) already holds them back: leave 0 % if you want shouts to stay strong.",
        "Macht dasselbe mit lauten Zeilen und Schreien: 50 % = die Hälfte des Unterschieds wird ausgeglichen. Der Kompressor („Gleichmäßiger Stimmpegel“) hält sie bereits zurück: Lassen Sie 0 %, wenn Schreie kräftig bleiben sollen.",
    ),
    (
        "Measuring the usual level of the voices on short samples of the file (once per file).",
        "Der übliche Pegel der Stimmen wird an kurzen Proben der Datei gemessen (einmal pro Datei).",
    ),
    (
        "Measuring the usual level of the voices",
        "Üblicher Pegel der Stimmen wird gemessen",
    ),
    (
        "Measuring the lines of dialogue",
        "Dialogzeilen werden gemessen",
    ),
    (
        "Quiet and loud voices: {n} lines of dialogue, {up} raised (by {max} dB at most), {down} lowered (by {min} dB at most).",
        "Stimmen angleichen: {n} Dialogzeilen, {up} angehoben (um höchstens {max} dB), {down} abgesenkt (um höchstens {min} dB).",
    ),
    (
        "Quiet and loud voices: too little dialogue to compare the lines, nothing changed.",
        "Stimmen angleichen: zu wenig Dialog, um die Zeilen zu vergleichen, nichts geändert.",
    ),
    (
        "Quick listen: the voice level is estimated on samples of the file; the export measures it on the whole file.",
        "Schnelles Anhören: Der Stimmpegel wird an Proben der Datei geschätzt; der Export misst ihn in der ganzen Datei.",
    ),
    (
        "Work files…",
        "Arbeitsdateien…",
    ),
    (
        "Work files",
        "Arbeitsdateien",
    ),
    (
        "The work files take {size} in all. Tick the files whose data you no longer need.",
        "Die Arbeitsdateien belegen insgesamt {size}. Markieren Sie die Dateien, deren Daten Sie nicht mehr brauchen.",
    ),
    (
        "Clean up the ticked files",
        "Markierte Dateien aufräumen",
    ),
    (
        "Clean up all",
        "Alles aufräumen",
    ),
    (
        "Clean up the ticked files?",
        "Markierte Dateien aufräumen?",
    ),
    (
        "Clean up all the work files?",
        "Alle Arbeitsdateien aufräumen?",
    ),
    (
        "The work files cannot be brought back: processing these files again starts from the beginning, voice separation included. Your files and the saved logs are not touched.",
        "Die Arbeitsdateien lassen sich nicht wiederherstellen: Eine erneute Bearbeitung dieser Dateien beginnt ganz von vorn, einschließlich der Stimmtrennung. Ihre Dateien und die gespeicherten Protokolle bleiben unberührt.",
    ),
    (
        "There are no work files.",
        "Es sind keine Arbeitsdateien vorhanden.",
    ),
    (
        "The work files have been cleaned up.",
        "Die Arbeitsdateien wurden aufgeräumt.",
    ),
    (
        "being processed: cannot be cleaned up now",
        "wird gerade bearbeitet: kann jetzt nicht aufgeräumt werden",
    ),
    (
        "voices separated by an earlier version of the program",
        "Stimmen von einer früheren Version des Programms getrennt",
    ),
    (
        "{state}, file not found",
        "{state}, Datei nicht gefunden",
    ),
    (
        "This file is being processed: its work files cannot be cleaned up now.",
        "Diese Datei wird gerade bearbeitet: Ihre Arbeitsdateien können jetzt nicht aufgeräumt werden.",
    ),
    ("Analyse and adjust", "Analysieren und einstellen"),
    ("Optional: finds the dialogue in samples of the file, measures the voices and the ambiance, and suggests the settings that suit them. You choose whether to use them, and can then change them. Takes a few minutes, once per file; the export takes as long as before.", "Optional: findet die Dialoge in Stichproben der Datei, misst Stimmen und Atmosphäre und schlägt passende Einstellungen vor. Sie entscheiden, ob Sie sie übernehmen, und können sie danach ändern. Dauert einige Minuten, einmal pro Datei; der Export dauert so lange wie zuvor."),
    ("Analysis of the file", "Analyse der Datei"),
    ("Analysis finished.", "Analyse abgeschlossen."),
    ("Keep my settings", "Meine Einstellungen behalten"),
    ("Use these settings", "Diese Einstellungen verwenden"),
    ("Suggested settings in place: listen to an excerpt, then change what you like.", "Vorgeschlagene Einstellungen übernommen: Hören Sie einen Ausschnitt an und ändern Sie dann, was Sie möchten."),
    ("File already analysed: measurements reused.", "Datei bereits analysiert: Messwerte werden wiederverwendet."),
    ("Reading samples of the file", "Stichproben der Datei werden gelesen"),
    ("Analysis: {n} samples of 6 seconds, spread over the file.", "Analyse: {n} Stichproben von 6 Sekunden, über die Datei verteilt."),
    ("{speech} of dialogue found in {listened} of samples spread over the file.", "{speech} Dialog in {listened} an Stichproben gefunden, die über die Datei verteilt sind."),
    ("This is too little to choose settings: yours have not been changed.", "Das ist zu wenig, um Einstellungen auszuwählen: Ihre wurden nicht geändert."),
    ("• The voices already stand out well: {n} dB above the ambiance.", "• Die Stimmen heben sich bereits gut ab: {n} dB über der Atmosphäre."),
    ("• The ambiance is rather loud: the voices are only {n} dB above it.", "• Die Atmosphäre ist recht laut: Die Stimmen liegen nur {n} dB darüber."),
    ("• The ambiance partly covers the voices, which are only {n} dB above it.", "• Die Atmosphäre verdeckt die Stimmen teilweise; sie liegen nur {n} dB darüber."),
    ("• The ambiance covers the voices: it is as loud as they are, or louder.", "• Die Atmosphäre verdeckt die Stimmen: Sie ist genauso laut wie sie oder lauter."),
    ("• The quiet lines are {below} dB below the usual level of the voices, the loud ones {above} dB above it.", "• Die leisen Dialogzeilen liegen {below} dB unter dem üblichen Pegel der Stimmen, die lauten {above} dB darüber."),
    ("Your settings already suit this file.", "Ihre Einstellungen passen bereits zu dieser Datei."),
    ("Suggested settings (current value → suggested value):", "Vorgeschlagene Einstellungen (aktueller Wert → vorgeschlagener Wert):"),
    ("They aim at clear dialogue in an ordinary, quiet room. It is a starting point: listen to an excerpt, then change what you like. They suit this file only: analyse each file.", "Sie zielen auf klare Dialoge in einem gewöhnlichen, ruhigen Raum ab. Es ist ein Ausgangspunkt: Hören Sie einen Ausschnitt an und ändern Sie dann, was Sie möchten. Sie passen nur zu dieser Datei: Analysieren Sie jede Datei."),
];
