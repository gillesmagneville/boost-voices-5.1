//! Spanish texts (key: the English text used in the sources).

pub const STRINGS: &[(&str, &str)] = &[
    ("Choose…", "Elegir…"),
    ("Film:", "Película:"),
    ("Audio track:", "Pista de audio:"),
    ("Output file:", "Archivo de salida:"),
    ("Voice (Centre channel)", "Voz (canal central)"),
    (
        "Ambiance kept in the Centre:",
        "Ambiente conservado en el central:",
    ),
    (
        "Even voice level (normalisation, compressor, limiter)",
        "Nivel de voz uniforme (normalización, compresor, limitador)",
    ),
    (
        "Lower the ambiance while people speak (fronts and rears)",
        "Bajar el ambiente mientras se habla (frontales y traseros)",
    ),
    ("Enable ducking", "Activar el ducking"),
    (
        "Reduction during dialogue:",
        "Reducción durante los diálogos:",
    ),
    (
        "Voice detection threshold:",
        "Umbral de detección de la voz:",
    ),
    (
        "Final level of each channel (after every effect)",
        "Nivel final de cada canal (después de todos los efectos)",
    ),
    ("Anti-clipping ceiling:", "Techo anti-saturación:"),
    ("Format:", "Formato:"),
    ("best", "máxima"),
    ("fast (2× shorter)", "rápida (2× más corta)"),
    ("Separation quality:", "Calidad de separación:"),
    ("Graphics card", "Tarjeta gráfica"),
    (
        "Keep the original audio tracks",
        "Conservar las pistas de audio originales",
    ),
    ("Excerpt from:", "Fragmento a partir de:"),
    ("Listen to 30 s", "Escuchar 30 s"),
    ("▶ Original", "▶ Original"),
    ("▶ Processed", "▶ Procesado"),
    ("Start the export", "Iniciar la exportación"),
    ("Prepare", "Preparar"),
    (
        "AI voice separation: the longest step, done once per film",
        "Separación de voces por IA: el paso más largo, se hace una vez por película",
    ),
    ("Stop", "Detener"),
    ("Advanced settings…", "Ajustes avanzados…"),
    ("Reset", "Restablecer"),
    ("Show the result", "Mostrar el resultado"),
    ("Clean up", "Limpiar"),
    (
        "Delete this film's work files (about 5 GB for 2 hours)",
        "Eliminar los archivos de trabajo de esta película (unos 5 GB para 2 horas)",
    ),
    ("Quit", "Salir"),
    ("Log", "Registro"),
    ("Copy the log", "Copiar el registro"),
    ("Processing", "Procesamiento"),
    ("Help", "Ayuda"),
    ("About", "Acerca de"),
    ("Separation done ✔", "Separación hecha ✔"),
    (
        "Separation ready: listen to excerpts, adjust, then start the export.",
        "Separación lista: escuche fragmentos, ajuste y luego inicie la exportación.",
    ),
    ("Cancel", "Cancelar"),
    ("Continue on the processor", "Continuar con el procesador"),
    (
        "Excerpt ready: playing the processed result.",
        "Fragmento listo: se reproduce el resultado procesado.",
    ),
    ("Films and audio", "Películas y audio"),
    ("Choose the film", "Elegir la película"),
    ("Save the processed film", "Guardar la película procesada"),
    ("Stopping…", "Deteniendo…"),
    (
        "Default settings restored.",
        "Ajustes predeterminados restablecidos.",
    ),
    ("Work files deleted.", "Archivos de trabajo eliminados."),
    ("Advanced settings", "Ajustes avanzados"),
    (
        "Voice loudness before compression:",
        "Sonoridad de la voz antes de la compresión:",
    ),
    ("Compressor threshold:", "Umbral del compresor:"),
    ("Compression ratio:", "Relación de compresión:"),
    ("Attack:", "Ataque:"),
    ("Release:", "Liberación:"),
    ("Final voice loudness:", "Sonoridad final de la voz:"),
    ("Voice limiter threshold:", "Umbral del limitador de voz:"),
    ("Voice peak level:", "Nivel de pico de la voz:"),
    (
        "Ducking: longest pause within dialogue:",
        "Ducking: pausa máxima dentro de un diálogo:",
    ),
    (
        "Ducking: fade-down time:",
        "Ducking: duración de la bajada:",
    ),
    ("Ducking: fade-up time:", "Ducking: duración de la subida:"),
    ("Name of the new track:", "Nombre de la nueva pista:"),
    ("Model (bandit.onnx):", "Modelo (bandit.onnx):"),
    ("Work folder:", "Carpeta de trabajo:"),
    ("OK", "Aceptar"),
    ("Front left", "Delantero izquierdo"),
    ("Front right", "Delantero derecho"),
    ("Centre", "Central"),
    ("LFE (bass)", "LFE (graves)"),
    ("Rear left", "Trasero izquierdo"),
    ("Rear right", "Trasero derecho"),
    (
        "AC3 640 kb/s (plays everywhere)",
        "AC3 640 kb/s (se reproduce en todas partes)",
    ),
    (
        "E-AC3 1024 kb/s (better quality)",
        "E-AC3 1024 kb/s (mejor calidad)",
    ),
    (
        "FLAC (lossless, large file)",
        "FLAC (sin pérdidas, archivo grande)",
    ),
    ("5.1 boosted voices", "5.1 voces realzadas"),
    (
        "Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).",
        "Separación de voces: modelo Bandit Plus (K. N. Watcharasupat et al.),\npesos publicados por Music-Source-Separation-Training (ZFTurbo).",
    ),
    ("Duration {d}", "Duración {d}"),
    (
        "Finished successfully: {file}",
        "Terminado con éxito: {file}",
    ),
    ("elapsed {t}", "transcurrido {t}"),
    ("[voices+]", "[voces+]"),
    ("cannot create {dir}", "no se puede crear {dir}"),
    (
        "Centre channel already extracted: reused.",
        "Canal central ya extraído: reutilizado.",
    ),
    (
        "Extracting the Centre channel",
        "Extracción del canal central",
    ),
    (
        "Separation already done: reused.",
        "Separación ya hecha: reutilizada.",
    ),
    (
        "Voice separation on: {device}",
        "Separación de voces en: {device}",
    ),
    (
        "Measuring the processor speed…",
        "Midiendo la velocidad del procesador…",
    ),
    ("Reason: {reason}", "Motivo: {reason}"),
    (
        "The graphics card could not be used",
        "No se ha podido usar la tarjeta gráfica",
    ),
    (
        "The voice separation will run on the processor, much more slowly: about {total} for this film ({per} s per 6-second block).\n\nContinue on the processor?",
        "La separación de voces se ejecutará en el procesador, mucho más despacio: unos {total} para esta película ({per} s por bloque de 6 segundos).\n\n¿Continuar con el procesador?",
    ),
    (
        "separation cancelled: the graphics card is not available",
        "separación cancelada: la tarjeta gráfica no está disponible",
    ),
    ("Voice separation", "Separación de voces"),
    (
        "Voice: loudness {i1} LUFS, then {i2} LUFS after compression; gains {g1} dB and {g2} dB.",
        "Voz: sonoridad {i1} LUFS, luego {i2} LUFS tras la compresión; ganancias {g1} dB y {g2} dB.",
    ),
    (
        "Measuring the voice loudness (1/2)",
        "Midiendo la sonoridad de la voz (1/2)",
    ),
    (
        "Measuring the voice loudness (2/2)",
        "Midiendo la sonoridad de la voz (2/2)",
    ),
    (
        "Processing the voice (Centre)",
        "Procesando la voz (central)",
    ),
    (
        "Finding the spoken passages (ducking)",
        "Buscando los pasajes hablados (ducking)",
    ),
    (
        "{n} spoken passages, {pc} % of the film: ambiance lowered by {db} dB during them.",
        "{n} pasajes hablados, {pc} % de la película: ambiente bajado {db} dB durante ellos.",
    ),
    ("stopped by the user", "detenido por el usuario"),
    (
        "ffmpeg failed while writing: {err}",
        "ffmpeg ha fallado al escribir: {err}",
    ),
    (
        "no sound read from the film: {err}",
        "no se ha leído ningún sonido de la película: {err}",
    ),
    (
        "the output file must differ from the original film",
        "el archivo de salida debe ser distinto de la película original",
    ),
    (
        "Mixing and encoding ({codec})",
        "Mezcla y codificación ({codec})",
    ),
    ("Mixing and encoding", "Mezcla y codificación"),
    (
        "cannot rename the final file",
        "no se puede cambiar el nombre del archivo final",
    ),
    (
        "the output file has no audio track",
        "el archivo de salida no tiene pista de audio",
    ),
    (
        "Check: {track}; duration {d} (difference {dd} s).",
        "Control: {track}; duración {d} (diferencia {dd} s).",
    ),
    (
        "the output file does not look right (channels or duration): check it before using it",
        "el archivo de salida no parece correcto (canales o duración): compruébelo antes de usarlo",
    ),
    ("Original excerpt", "Fragmento original"),
    ("Processed excerpt", "Fragmento procesado"),
    (
        "ONNX Runtime missing or invalid ({file}): {err}",
        "ONNX Runtime ausente o no válido ({file}): {err}",
    ),
    (
        "ONNX Runtime is not initialised",
        "ONNX Runtime no está inicializado",
    ),
    ("model not found: {file}", "modelo no encontrado: {file}"),
    (
        "CUDA 12 / cuDNN 9 libraries not found ({libs})",
        "bibliotecas CUDA 12 / cuDNN 9 no encontradas ({libs})",
    ),
    ("graphics card (DirectML)", "tarjeta gráfica (DirectML)"),
    ("graphics card (CUDA)", "tarjeta gráfica (CUDA)"),
    ("processor (slow)", "procesador (lento)"),
    (
        "processor (slow); graphics card unavailable: {err}",
        "procesador (lento); tarjeta gráfica no disponible: {err}",
    ),
    (
        "extracted Centre channel not found",
        "canal central extraído no encontrado",
    ),
    (
        "the extracted Centre channel is empty",
        "el canal central extraído está vacío",
    ),
    (
        "Resuming the separation at {pc} %.",
        "Reanudando la separación en el {pc} %.",
    ),
    (
        "unexpected model output ({n} values)",
        "salida del modelo inesperada ({n} valores)",
    ),
    (
        "stopped by the user: the separation will resume where it stopped",
        "detenido por el usuario: la separación se reanudará donde se detuvo",
    ),
    (
        "the model computation stopped",
        "el cálculo del modelo se ha detenido",
    ),
    (
        "Voice separation: {pc} %, about {eta} left",
        "Separación de voces: {pc} %, quedan unos {eta}",
    ),
    (
        "Separation: {model} s of model computation per 6-second block, {prep} s of preparation; about {eta} left.",
        "Separación: {model} s de cálculo del modelo por bloque de 6 segundos, {prep} s de preparación; quedan unos {eta}.",
    ),
    (
        "incomplete separation: {got} samples instead of {n}",
        "separación incompleta: {got} muestras en lugar de {n}",
    ),
    (
        "{tool} not found: put {tool} next to the program or install ffmpeg",
        "{tool} no encontrado: coloque {tool} junto al programa o instale ffmpeg",
    ),
    (
        "Track {n}: {codec} {layout} ({ch} channels, {sr} Hz)",
        "Pista {n}: {codec} {layout} ({ch} canales, {sr} Hz)",
    ),
    ("cannot start ffprobe", "no se puede iniciar ffprobe"),
    (
        "ffprobe cannot read this file: {err}",
        "ffprobe no puede leer este archivo: {err}",
    ),
    ("unreadable ffprobe answer", "respuesta de ffprobe ilegible"),
    ("cannot start ffmpeg", "no se puede iniciar ffmpeg"),
    (
        "ffmpeg failed ({step}): {err}",
        "ffmpeg ha fallado ({step}): {err}",
    ),
    (
        "loudness measurement missing from the ffmpeg output",
        "falta la medida de sonoridad en la salida de ffmpeg",
    ),
    (
        "ONNX Runtime library not found next to the program",
        "biblioteca ONNX Runtime no encontrada junto al programa",
    ),
    (
        "missing value after {arg}",
        "falta un valor después de {arg}",
    ),
    ("unknown codec: {c}", "códec desconocido: {c}"),
    ("unknown argument: {arg}", "argumento desconocido: {arg}"),
    (
        "usage: boost-voices --cli FILM [--out OUTPUT] [--track N] [--ambiance dB] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDS] [--language en|fr|de|es]",
        "uso: boost-voices --cli PELÍCULA [--out SALIDA] [--track N] [--ambiance dB] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SEGUNDOS] [--language en|fr|de|es]",
    ),
    ("track {n} does not exist", "la pista {n} no existe"),
    ("Work folder: {dir}", "Carpeta de trabajo: {dir}"),
    ("Excerpts: {a} and {b}", "Fragmentos: {a} y {b}"),
    ("Finished: {file}", "Terminado: {file}"),
    ("ERROR:", "ERROR:"),
    ("Menu", "Menú"),
    ("Preferences", "Preferencias"),
    ("Language not available", "Idioma no disponible"),
    (
        "No translation is available for the language of your system ({code}). English is used instead.",
        "No hay ninguna traducción disponible para el idioma de su sistema ({code}). Se utilizará el inglés en su lugar.",
    ),
    ("Language:", "Idioma:"),
    ("System language", "Idioma del sistema"),
    (
        "Restart the application to apply this change of language.",
        "Reinicie la aplicación para que este cambio de idioma tenga efecto.",
    ),
    ("Help - Boost Voices 5.1", "Ayuda - Boost Voices 5.1"),
    (
        "Click the button below to open the full manual in your browser.",
        "Haga clic en el botón de abajo para abrir el manual completo en su navegador.",
    ),
    (
        "Open the full manual in the browser",
        "Abrir el manual completo en el navegador",
    ),
    (
        "The detailed manual should be in {path}.",
        "El manual detallado se encuentra en {path}.",
    ),
    ("Version {version}", "Versión {version}"),
    (
        "Clearer dialogue in 5.1 film soundtracks",
        "Diálogos más claros en las bandas sonoras 5.1 de las películas",
    ),
    ("Developed by {name}", "Desarrollado por {name}"),
    (
        "Designed with the help of {link} (Anthropic)",
        "Diseñado con la ayuda de {link} (Anthropic)",
    ),
    (
        "Distributed under the GNU GPL v3 license",
        "Distribuido bajo la licencia GNU GPL v3",
    ),
    ("model: {err}", "modelo: {err}"),
    ("{name}:", "{name}:"),
    (
        "Clarity EQ on the voice:",
        "Ecualizador de claridad en la voz:",
    ),
    (
        "Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.",
        "Corta los graves de la voz y realza la zona de 2 a 6 kHz. 100 % = la curva de las macros de Audacity; redúzcala si el resultado suena demasiado agudo.",
    ),
    (
        "Separation ready. No file has been written yet: click “{button}” to create the film with the new track.",
        "Separación lista. Todavía no se ha escrito ningún archivo: haga clic en «{button}» para crear la película con la nueva pista.",
    ),
    ("File written: {file}", "Archivo escrito: {file}"),
    (
        "Cannot write in {dir} ({err}): the file is written to {file} instead.",
        "No se puede escribir en {dir} ({err}): el archivo se escribe en {file} en su lugar.",
    ),
    (
        "cannot write the output file {file}: {err}",
        "no se puede escribir el archivo de salida {file}: {err}",
    ),
    ("internal error: {err}", "error interno: {err}"),
    (
        "Automatic (speed test on this computer)",
        "Automática (prueba de velocidad en este ordenador)",
    ),
    ("fp32 (most precise)", "fp32 (la más precisa)"),
    ("fp16, GRU layers in fp32", "fp16, capas GRU en fp32"),
    (
        "fp16 (fastest on recent graphics cards)",
        "fp16 (la más rápida en tarjetas gráficas recientes)",
    ),
    (
        "Model precision: {precision}",
        "Precisión del modelo: {precision}",
    ),
    (
        "Model {precision} not found ({file}): the fp32 model is used.",
        "Modelo {precision} no encontrado ({file}): se usa el modelo fp32.",
    ),
    (
        "Speed test of the graphics card",
        "Prueba de velocidad de la tarjeta gráfica",
    ),
    (
        "Model {precision} unusable on this graphics card: {err}",
        "Modelo {precision} inutilizable en esta tarjeta gráfica: {err}",
    ),
    (
        "Speed test (model time per 6-second block): {list}. Kept: {precision} (remembered; can be changed in ☰ → Preferences).",
        "Prueba de velocidad (tiempo del modelo por bloque de 6 segundos): {list}. Elegida: {precision} (guardada; se puede cambiar en ☰ → Preferencias).",
    ),
    ("Calculation precision:", "Precisión del cálculo:"),
    (
        "In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB).",
        "En modo automático, la primera separación en una tarjeta gráfica empieza con una prueba de velocidad de cada precisión (alrededor de un minuto), y se guarda la más rápida. fp16 da el mismo sonido (diferencia inferior a −60 dB).",
    ),
    (
        "Last speed test: {list}. Kept: {precision}.",
        "Última prueba de velocidad: {list}. Elegida: {precision}.",
    ),
    ("Test again", "Repetir la prueba"),
    (
        "The speed test will be made again at the next separation.",
        "La prueba de velocidad se repetirá en la próxima separación.",
    ),
    ("Manual: {path}", "Manual: {path}"),
    (
        "The manual could not be opened ({err}). Open this file in your browser: {path}",
        "No se pudo abrir el manual ({err}). Abra este archivo en su navegador: {path}",
    ),
    (
        "Cannot open the folder: {err}",
        "No se puede abrir la carpeta: {err}",
    ),
    ("A processing is running", "Hay un procesamiento en curso"),
    (
        "If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time.",
        "Si sale ahora, se detiene. Una separación de voces interrumpida se reanuda donde se quedó la próxima vez.",
    ),
    ("Continue the processing", "Continuar el procesamiento"),
    ("Theme:", "Tema:"),
    ("System theme", "Tema del sistema"),
    ("Dark", "Oscuro"),
    ("Light", "Claro"),
    (
        "This file has no 5.1, stereo or mono track.",
        "Este archivo no tiene ninguna pista 5.1, estéreo o mono.",
    ),
    (
        "Mono track: a pseudo 5.1 track will be built from it.",
        "Pista mono: a partir de ella se creará una pista pseudo 5.1.",
    ),
    (
        "Stereo track: a pseudo 5.1 track will be built from it.",
        "Pista estéreo: a partir de ella se creará una pista pseudo 5.1.",
    ),
    (
        "Choose a film (5.1, stereo or mono track)",
        "Elija una película (pista 5.1, estéreo o mono)",
    ),
    (
        "no 5.1, stereo or mono track in this file",
        "ninguna pista 5.1, estéreo o mono en este archivo",
    ),
    (
        "This track cannot be used: choose a 5.1, stereo or mono track.",
        "Esta pista no se puede usar: elija una pista 5.1, estéreo o mono.",
    ),
    (
        "the chosen track has {n} channels: a 5.1, stereo or mono track is needed",
        "la pista elegida tiene {n} canales: se necesita una pista 5.1, estéreo o mono",
    ),
    (
        "Mono track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        "Pista mono: a partir de ella se crea una pista pseudo 5.1 (voces en el Centro, ambiente alrededor).",
    ),
    (
        "Stereo track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        "Pista estéreo: a partir de ella se crea una pista pseudo 5.1 (voces en el Centro, ambiente alrededor).",
    ),
    (
        "Excerpt already separated: reused.",
        "Fragmento ya separado: reutilizado.",
    ),
    ("Extracting the excerpt", "Extrayendo el fragmento"),
    (
        "Quick listen: the voice level is measured on this excerpt only; the export measures it on the whole film.",
        "Escucha rápida: el nivel de la voz se mide solo en este fragmento; la exportación lo mide en toda la película.",
    ),
    (
        "Quick listen: the whole film is not separated yet, so only this excerpt is ({start} to {end}). “Prepare” or the export separate the whole film.",
        "Escucha rápida: la película entera aún no está separada, así que solo se separa este fragmento ({start} a {end}). «Preparar» o la exportación separan toda la película.",
    ),
    (
        "Renders a 30-second excerpt with the current settings, then plays it. Before “Prepare”, only this excerpt is separated (about a minute).",
        "Genera un fragmento de 30 segundos con los ajustes actuales y luego lo reproduce. Antes de «Preparar», solo se separa este fragmento (alrededor de un minuto).",
    ),
    (
        "Voice separation of the excerpt",
        "Separación de voces del fragmento",
    ),
];
