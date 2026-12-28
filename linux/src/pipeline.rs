//! The whole processing chain, from the film to the new 5.1 track.

use crate::analysis::{self, Measures};
use crate::balance::{self, Line};
use crate::dsp::{DuckDetector, Ducker, Limiter, db};
use crate::ffmpeg::{self, AudioStream, Cut, MediaInfo, s};
use crate::format::{self, Encoding, FileFormat};
use crate::i18n::{t, tf};
use crate::separate::{self, MODEL_SR, SepFiles};
use crate::settings::{Precision, Settings};
use anyhow::{Context, Result, anyhow, bail};
use std::collections::VecDeque;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct ProgressState {
    pub fraction: f64,
    pub message: String,
    pub log: Vec<String>,
    /// A yes/no question the interface must put to the user (see `Progress::confirm`).
    pub question: Option<String>,
    pub answer: Option<bool>,
    /// Set by the graphical interface; without it, questions get "yes".
    pub interactive: bool,
    step: Option<(String, std::time::Instant)>,
}

/// Shared between the worker thread and the interface.
#[derive(Clone, Default)]
pub struct Progress {
    pub state: Arc<Mutex<ProgressState>>,
    pub cancel: Arc<AtomicBool>,
}

impl Progress {
    /// Progress of the current step; the step's elapsed time is appended.
    pub fn set(&self, fraction: f64, message: &str) {
        let mut s = self.state.lock().unwrap();
        s.fraction = fraction;
        let elapsed = s
            .step
            .as_ref()
            .map(|(_, t)| {
                format!(
                    " · {}",
                    tf(
                        "elapsed {t}",
                        &[("t", &crate::hms(t.elapsed().as_secs_f64()))]
                    )
                )
            })
            .unwrap_or_default();
        s.message = format!("{message}{elapsed}");
        if std::env::var_os("BOOST_VOICES_VERBOSE").is_some() {
            eprint!("\r{}          ", s.message);
        }
    }
    pub fn log(&self, line: &str) {
        let stamp = now_stamp();
        self.state
            .lock()
            .unwrap()
            .log
            .push(format!("{stamp}  {line}"));
        if std::env::var_os("BOOST_VOICES_VERBOSE").is_some() {
            eprintln!("\n{stamp}  {line}");
        }
    }
    /// Starts a timed step: logged now, and with its duration by `end_step`.
    pub fn begin_step(&self, label: &str) {
        self.log(&format!("▶ {label}…"));
        self.state.lock().unwrap().step = Some((label.to_string(), std::time::Instant::now()));
    }
    pub fn end_step(&self) {
        let step = self.state.lock().unwrap().step.take();
        if let Some((label, t)) = step {
            self.log(&format!(
                "✔ {label} : {}",
                crate::hms(t.elapsed().as_secs_f64())
            ));
        }
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    /// Asks the user a yes/no question and waits for the answer (graphical
    /// interface). Without an interface, logs the question and answers yes.
    pub fn confirm(&self, question: &str) -> bool {
        {
            let mut s = self.state.lock().unwrap();
            if !s.interactive {
                drop(s);
                self.log(question);
                return true;
            }
            s.answer = None;
            s.question = Some(question.to_string());
        }
        loop {
            if self.cancelled() {
                return false;
            }
            if let Some(a) = self.state.lock().unwrap().answer.take() {
                return a;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}

/// Local date and time, as every line of the log shows them.
fn now_stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub struct Job {
    pub input: PathBuf,
    pub info: MediaInfo,
    pub stream: AudioStream,
    pub output: PathBuf,
    pub settings: Settings,
    /// The names and languages of tracks changed by the user.
    pub tracks: Vec<crate::tracks::Edit>,
}

impl Job {
    pub fn work_dir(&self) -> PathBuf {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.input.hash(&mut h);
        if let Ok(m) = fs::metadata(&self.input) {
            m.len().hash(&mut h);
            if let Ok(t) = m.modified() {
                t.hash(&mut h);
            }
        }
        self.stream.audio_index.hash(&mut h);
        let stem = self
            .input
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let stem: String = stem
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
            .take(40)
            .collect();
        self.settings
            .work_dir
            .join(format!("{} {:016x}", stem.trim(), h.finish()))
    }
    fn sr(&self) -> u32 {
        self.stream.sample_rate
    }
    fn format(&self) -> Option<FileFormat> {
        FileFormat::of(&self.output)
    }
    pub fn out_channels(&self) -> u32 {
        format::out_channels(self.format(), &self.settings, &self.stream)
    }
    fn out_layout(&self) -> String {
        self.stream.out_layout(self.out_channels())
    }
    pub fn encoding(&self) -> Encoding {
        format::encoding(self.format(), &self.settings, &self.stream)
    }
    /// The forced subtitles to put first: in `language`, unless the user
    /// declined or the output format cannot hold them.
    fn forced_subtitles(&self, language: &str) -> Option<&ffmpeg::SubtitleStream> {
        self.info.forced_subtitles(language).filter(|f| {
            self.settings.forced_subtitles
                && self.format().is_none_or(|o| o.keeps_subtitles(&f.codec))
        })
    }
    fn frames(&self) -> u64 {
        (self.info.duration * self.sr() as f64).round() as u64
    }
}

/// `set` holds the format chosen for films and the one for sound files.
pub fn default_output(input: &Path, has_video: bool, set: &Settings) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "film".into());
    let format = if has_video {
        set.video_format
    } else {
        set.sound_format
    };
    input.with_file_name(format!("{stem} {}.{}", t("[voices+]"), format.extension()))
}

/// Puts the decoded sound of the film at its place in time, silence included:
/// the raw samples that follow carry no time. Without it, a track that starts
/// after the picture, or has holes, came out ahead of the picture by all that
/// was missing. From 60 ms, silence is added (or an overlap removed). A
/// smaller difference that grows, as in a track stretched by its times alone
/// (mkvmerge can do it), is made up for by playing a little faster or slower:
/// cuts would be heard. Below 5 ms, the sound is left as it is. Always the
/// first filter, at the rate of the track, so that every reading of the film
/// gives the same samples.
const ON_TIME: &str = "aresample=async=1:min_comp=0.005:max_soft_comp=0.06:comp_duration=1\
:min_hard_comp=0.06:first_pts=0";

/// What `extraction.ok` holds when the Centre was extracted with `ON_TIME`.
const EXTRACTION: &[u8] = b"v2";

/// Whether the separation of the whole film is done, from a Centre in step
/// with the picture.
fn separated_on_time(job: &Job) -> bool {
    let work = job.work_dir();
    crate::work::separated(&work)
        && fs::read(work.join("extraction.ok")).is_ok_and(|b| b == EXTRACTION)
}

/// Whether two extractions hold the same sound, to within rounding.
fn same_sound(a: &Path, b: &Path) -> Result<bool> {
    if fs::metadata(a)?.len() != fs::metadata(b)?.len() {
        return Ok(false);
    }
    let mut files = [a, b].map(|p| File::open(p).map(|f| BufReader::with_capacity(1 << 20, f)));
    let [Ok(a), Ok(b)] = &mut files else {
        return Ok(false);
    };
    let (mut x, mut y) = (vec![0f32; 1 << 16], vec![0f32; 1 << 16]);
    loop {
        let (n, m) = (read_f32(a, &mut x)?, read_f32(b, &mut y)?);
        if n != m
            || x[..n]
                .iter()
                .zip(&y[..n])
                .any(|(x, y)| (x - y).abs() > 1e-3)
        {
            return Ok(false);
        }
        if n == 0 {
            return Ok(true);
        }
    }
}

/// Step 1: extract the Centre channel as raw f32 mono at 44.1 kHz.
pub fn extract_centre(job: &Job, progress: &Progress) -> Result<()> {
    let work = job.work_dir();
    fs::create_dir_all(&work)
        .with_context(|| tf("cannot create {dir}", &[("dir", &work.display())]))?;
    crate::work::remember(job)?;
    let files = SepFiles::in_dir(&work);
    let ok = work.join("extraction.ok");
    if files.input.exists() && fs::read(&ok).is_ok_and(|b| b == EXTRACTION) {
        progress.log(t("Centre channel already extracted: reused."));
        return Ok(());
    }
    if !job.stream.usable() {
        bail!(tf(
            "the chosen track has {n} channels: a 7.1, 5.1, stereo or mono track is needed",
            &[("n", &job.stream.channels)]
        ));
    }
    let pan = centre_pan(job);
    let fresh = files.input.with_extension("new");
    if job.stream.is_upmix() {
        progress.log(upmix_log(job.stream.channels));
    }
    let args = vec![
        s("-i"),
        job.input.to_string_lossy().into(),
        s("-map"),
        format!("0:a:{}", job.stream.audio_index),
        s("-af"),
        format!("{ON_TIME},{pan},aresample={MODEL_SR}"),
        s("-c:a"),
        s("pcm_f32le"),
        s("-f"),
        s("f32le"),
        fresh.to_string_lossy().into(),
    ];
    ffmpeg::run(
        &args,
        job.info.duration,
        progress,
        t("Extracting the Centre channel"),
    )?;
    // An earlier version may have separated a Centre out of step with the
    // picture: that separation is kept only if the sound is the same.
    if files.input.exists() && !same_sound(&files.input, &fresh)? {
        if files.done.exists() || files.state.exists() {
            progress.log(t(
                "This file was separated by an earlier version, out of step with the picture: the voices are separated again.",
            ));
        }
        // `done` first: without it, the rest is no longer used.
        for old in [&files.done, &files.state, &files.speech, &files.rest] {
            if old.exists() {
                fs::remove_file(old)?;
            }
        }
        let _ = fs::remove_file(work.join(LOUDNESS));
    }
    fs::rename(&fresh, &files.input)?;
    fs::write(ok, EXTRACTION)?;
    Ok(())
}

/// The channel given to the separation model. Stereo or mono: the voices are
/// separated from the sum of the channels, and become the Centre of the 5.1
/// track built (see `upmix_graph`).
fn centre_pan(job: &Job) -> &'static str {
    match job.stream.channels {
        1 => "pan=mono|c0=c0",
        2 => "pan=mono|c0=0.5*c0+0.5*c1",
        _ if job.stream.layout.starts_with("5.1") => "pan=mono|c0=FC",
        _ => "pan=mono|c0=c2",
    }
}

/// Where the separated voice and ambiance come from: the whole film (once
/// the export has separated it), or only an excerpt separated for a quick listen.
struct Source {
    dir: PathBuf,
    /// Time in the film of the first sample of the separated files.
    offset: f64,
    /// Length of the separated files, in seconds.
    duration: f64,
    excerpt: bool,
}

impl Source {
    fn whole(job: &Job) -> Self {
        Source {
            dir: job.work_dir(),
            offset: 0.0,
            duration: job.info.duration,
            excerpt: false,
        }
    }
    fn files(&self) -> SepFiles {
        SepFiles::in_dir(&self.dir)
    }
    /// The gain that levels the lines of dialogue (see `balance`).
    fn gain_file(&self) -> PathBuf {
        self.dir.join("equilibre.f32")
    }
    /// A stretch of the film, in the time of the separated files.
    fn local(&self, range: Option<(f64, f64)>) -> Option<(f64, f64)> {
        range.map(|(t0, len)| ((t0 - self.offset).max(0.0), len))
    }
}

/// Seconds of film separated on each side of an excerpt, so that its edges
/// are separated as well as the rest.
const EXCERPT_MARGIN: f64 = 3.0;

/// Separates only the stretch of the film around an excerpt, for a quick
/// listen before the whole film is separated. Kept in the work folder, so
/// listening again at the same place with other settings is immediate.
fn separate_excerpt(job: &Job, t0: f64, len: f64, progress: &Progress) -> Result<Source> {
    if !job.stream.usable() {
        bail!(tf(
            "the chosen track has {n} channels: a 7.1, 5.1, stereo or mono track is needed",
            &[("n", &job.stream.channels)]
        ));
    }
    let a = (t0 - EXCERPT_MARGIN).max(0.0);
    let b = (t0 + len + EXCERPT_MARGIN).min(job.info.duration.max(t0 + len));
    let dir = job.work_dir().join("extrait");
    let src = Source {
        dir: dir.clone(),
        offset: a,
        duration: b - a,
        excerpt: true,
    };
    let files = src.files();
    let key = format!(
        "v3|{a:.3}|{b:.3}|{}|{}|{}",
        job.settings.overlap,
        job.settings.precision.short(),
        job.settings.use_gpu
    );
    let key_file = dir.join("extrait.txt");
    if files.done.exists() && fs::read_to_string(&key_file).ok().as_deref() == Some(key.as_str()) {
        progress.log(t("Excerpt already separated: reused."));
        if !film_level_file(job).exists() {
            let (mut session, ..) = open_separation_model(job, progress)?;
            sample_film_level(job, &mut session, progress)?;
        }
        return Ok(src);
    }
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)
        .with_context(|| tf("cannot create {dir}", &[("dir", &dir.display())]))?;
    progress.log(&tf(
        "Quick listen: only this excerpt is separated ({start} to {end}). The export will separate the whole file.",
        &[("start", &crate::hms(a)), ("end", &crate::hms(b))],
    ));
    if job.stream.is_upmix() {
        progress.log(upmix_log(job.stream.channels));
    }
    ffmpeg::run(
        &[
            s("-ss"),
            format!("{a:.3}"),
            s("-t"),
            format!("{:.3}", b - a),
            s("-i"),
            job.input.to_string_lossy().into(),
            s("-map"),
            format!("0:a:{}", job.stream.audio_index),
            s("-af"),
            format!("{ON_TIME},{},aresample={MODEL_SR}", centre_pan(job)),
            s("-c:a"),
            s("pcm_f32le"),
            s("-f"),
            s("f32le"),
            files.input.to_string_lossy().into(),
        ],
        b - a,
        progress,
        t("Extracting the excerpt"),
    )?;
    let (mut session, device, precision) = open_separation_model(job, progress)?;
    progress.log(&tf(
        "Voice separation on: {device}",
        &[("device", &device.label)],
    ));
    progress.log(&tf(
        "Model precision: {precision}",
        &[("precision", &precision.short())],
    ));
    for w in separate::take_ort_warnings() {
        progress.log(&w);
    }
    progress.begin_step(t("Voice separation of the excerpt"));
    separate::separate(&mut session, &files, job.settings.overlap, progress)?;
    progress.end_step();
    for w in separate::take_ort_warnings() {
        progress.log(&w);
    }
    fs::write(&key_file, key)?;
    if !film_level_file(job).exists() {
        sample_film_level(job, &mut session, progress)?;
    }
    Ok(src)
}

/// Samples of the film separated to know the usual level of its dialogue.
const LEVEL_SAMPLES: usize = 24;

fn film_level_file(job: &Job) -> PathBuf {
    job.work_dir().join("niveau-film.json")
}

/// Before the whole film is separated, an excerpt alone does not tell whether
/// its voices are quiet or loud for this film: a whispered scene would be
/// brought to the level of ordinary dialogue. Short samples spread over the
/// film give its usual level, once per film. Each one is a block of the model,
/// computed once: this costs about as much as 30 seconds of excerpt.
fn sample_film_level(
    job: &Job,
    session: &mut ort::session::Session,
    progress: &Progress,
) -> Result<()> {
    let dir = job.work_dir().join("niveau");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)
        .with_context(|| tf("cannot create {dir}", &[("dir", &dir.display())]))?;
    let files = SepFiles::in_dir(&dir);
    progress.log(t(
        "Measuring the usual level of the voices on short samples of the file (once per file).",
    ));
    progress.begin_step(t("Measuring the usual level of the voices"));
    write_samples(job, &files.input, LEVEL_SAMPLES, progress, |_| {})?;
    separate::separate(session, &files, 1, progress)?;
    let lines = balance::lines(&balance::measure(&files.speech, progress)?);
    fs::write(film_level_file(job), serde_json::to_vec(&lines)?)?;
    fs::remove_dir_all(&dir)?;
    progress.end_step();
    Ok(())
}

/// Writes to `centre` the channel given to the model, for up to `most` samples
/// spread over the film: one block of the model each, so that no block holds
/// two samples. `each` receives every sample with all its channels. Returns
/// the number of samples.
fn write_samples(
    job: &Job,
    centre: &Path,
    most: usize,
    progress: &Progress,
    mut each: impl FnMut(&[f32]),
) -> Result<usize> {
    let channels = job.stream.channels as usize;
    let block = separate::CHUNK as f64 / MODEL_SR as f64;
    let count = ((job.info.duration / block).ceil() as usize).clamp(1, most);
    let part = job.info.duration / count as f64;
    let mut output = BufWriter::new(File::create(centre)?);
    let mut sound = vec![0f32; separate::CHUNK * channels];
    for i in 0..count {
        if progress.cancelled() {
            bail!(t("stopped by the user"));
        }
        let at = (part * i as f64 + (part - block) / 2.0).max(0.0);
        let mut child = ffmpeg::spawn_reader(&[
            s("-ss"),
            format!("{at:.3}"),
            s("-t"),
            format!("{block:.3}"),
            s("-i"),
            job.input.to_string_lossy().into(),
            s("-map"),
            format!("0:a:{}", job.stream.audio_index),
            s("-af"),
            format!("aresample={MODEL_SR}"),
            s("-c:a"),
            s("pcm_f32le"),
            s("-f"),
            s("f32le"),
            s("pipe:1"),
        ])?;
        let mut out = child.stdout.take().unwrap();
        let got = read_f32(&mut out, &mut sound)?;
        sound[got..].fill(0.0);
        std::io::copy(&mut out, &mut std::io::sink())?;
        child.wait()?;
        for frame in sound.chunks_exact(channels) {
            // As `centre_pan`.
            let x = match channels {
                1 => frame[0],
                2 => 0.5 * (frame[0] + frame[1]),
                _ => frame[2],
            };
            output.write_all(&x.to_le_bytes())?;
        }
        each(&sound);
    }
    output.flush()?;
    Ok(count)
}

/// Listens to samples of the film, separated as for the export, and measures
/// what the choice of the settings depends on (see `analysis`). Done once per
/// film; changes no setting.
pub fn analyse(job: &Job, progress: &Progress) -> Result<Measures> {
    if !job.stream.usable() {
        bail!(tf(
            "the chosen track has {n} channels: a 7.1, 5.1, stereo or mono track is needed",
            &[("n", &job.stream.channels)]
        ));
    }
    let kept = job.work_dir().join(crate::work::ANALYSIS);
    if let Some(m) = fs::read(&kept).ok().and_then(|b| Measures::read(&b)) {
        progress.log(t("File already analysed: measurements reused."));
        return Ok(m);
    }
    let dir = job.work_dir().join("analyse");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)
        .with_context(|| tf("cannot create {dir}", &[("dir", &dir.display())]))?;
    let files = SepFiles::in_dir(&dir);
    progress.set(0.0, t("Reading samples of the file"));
    let mut around = analysis::Around::new(job.stream.channels as usize);
    let count = write_samples(job, &files.input, analysis::SAMPLES, progress, |sound| {
        around.push(sound)
    })?;
    let (mut session, device, precision) = open_separation_model(job, progress)?;
    progress.log(&tf(
        "Voice separation on: {device}",
        &[("device", &device.label)],
    ));
    progress.log(&tf(
        "Model precision: {precision}",
        &[("precision", &precision.short())],
    ));
    progress.log(&tf(
        "Analysis: {n} samples of 6 seconds, spread over the file.",
        &[("n", &count)],
    ));
    progress.begin_step(t("Analysis of the file"));
    separate::separate(&mut session, &files, 1, progress)?;
    let voice = balance::measure(&files.speech, progress)?;
    let ambiance = balance::measure(&files.rest, progress)?;
    let lines = balance::lines(&voice);
    let tone = analysis::tone(&files.speech, &lines)?;
    let measures = Measures::new(&voice, &ambiance, &around, &lines, tone);
    progress.end_step();
    for w in separate::take_ort_warnings() {
        progress.log(&w);
    }
    fs::write(&kept, serde_json::to_vec(&measures)?)?;
    // More samples than an excerpt takes by itself: it uses these.
    fs::write(film_level_file(job), serde_json::to_vec(&lines)?)?;
    fs::remove_dir_all(&dir)?;
    Ok(measures)
}

/// The lines of dialogue of the samples of the film.
fn film_lines(job: &Job) -> Vec<Line> {
    fs::read(film_level_file(job))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// How loud the dialogue of a source is, and what it is levelled to.
struct VoiceLevel {
    /// Usual level of the dialogue of the film, None with too little speech.
    usual: Option<f32>,
    /// How much louder than the film the voices of the excerpt are (dB), once
    /// levelled; 0 when they can only be measured on the excerpt.
    above_film: f64,
    /// The level comes from the whole film, or from samples of it.
    whole_film: bool,
}

/// Finds the lines of dialogue of `src` and writes the gain that levels them.
fn level_voices(job: &Job, src: &Source, progress: &Progress) -> Result<VoiceLevel> {
    let shares = job.settings.shares();
    if !src.excerpt && !shares.any() {
        return Ok(VoiceLevel {
            usual: None,
            above_film: 0.0,
            whole_film: true,
        });
    }
    progress.begin_step(t("Measuring the lines of dialogue"));
    let lines = balance::lines(&balance::measure(&src.files().speech, progress)?);
    progress.end_step();
    let film = if src.excerpt {
        film_lines(job)
    } else {
        lines.clone()
    };
    let film_usual = balance::usual_level(&film);
    let usual = film_usual.or_else(|| balance::usual_level(&lines));
    let above_film = film_usual
        .and_then(|u| {
            let here = balance::loudness(&lines, u, shares)?;
            Some((here - balance::loudness(&film, u, shares)?) as f64)
        })
        .unwrap_or(0.0);
    if shares.any() {
        // Without a usual level, a gain of 1 everywhere.
        let (used, level) = match usual {
            Some(u) => (&lines[..], u),
            None => (&[][..], 0.0),
        };
        let curve = balance::curve(used, level, shares, src.duration);
        let bytes: Vec<u8> = curve.iter().flat_map(|g| g.to_le_bytes()).collect();
        fs::write(src.gain_file(), bytes)?;
        let gains: Vec<f32> = used
            .iter()
            .map(|l| balance::gain(l, level, shares))
            .collect();
        let max = gains.iter().copied().fold(0.0, f32::max);
        let min = gains.iter().copied().fold(0.0, f32::min);
        progress.log(&if usual.is_some() {
            tf(
                "Quiet and loud voices: {n} lines of dialogue, {up} raised (by {max} dB at most), {down} lowered (by {min} dB at most).",
                &[
                    ("n", &gains.len()),
                    ("up", &gains.iter().filter(|g| **g >= 1.0).count()),
                    ("max", &format!("{max:.1}")),
                    ("down", &gains.iter().filter(|g| **g <= -1.0).count()),
                    ("min", &format!("{:.1}", min.abs())),
                ],
            )
        } else {
            t("Quiet and loud voices: too little dialogue to compare the lines, nothing changed.").into()
        });
    }
    Ok(VoiceLevel {
        usual,
        above_film,
        whole_film: !src.excerpt || film_usual.is_some(),
    })
}

/// Opens the model in the precision asked for. In automatic mode on a
/// graphics card, a speed test of each variant available (a few seconds of
/// model per variant) picks the fastest, and its result is remembered for
/// this graphics card and this version of the program.
fn open_separation_model(
    job: &Job,
    progress: &Progress,
) -> Result<(ort::session::Session, separate::Device, Precision)> {
    let set = &job.settings;
    let fp32 = &set.model_path;
    if let Some(note) = set.ignored_model_note() {
        progress.log(&note);
    }
    if set.precision != Precision::Auto {
        let mut p = set.precision;
        let mut file = p.model_file(fp32);
        if !file.exists() {
            progress.log(&tf(
                "Model {precision} not found ({file}): the fp32 model is used.",
                &[("precision", &p.short()), ("file", &file.display())],
            ));
            p = Precision::Fp32;
            file = fp32.clone();
        }
        let (s, d) = separate::open_model(&file, set.use_gpu)?;
        return Ok((s, d, p));
    }
    let (mut session, device) = separate::open_model(fp32, set.use_gpu)?;
    let others: Vec<Precision> = Precision::VARIANTS[1..]
        .iter()
        .copied()
        .filter(|p| p.model_file(fp32).exists())
        .collect();
    // On the processor the fp16 variants are slower: fp32 without a test.
    if !on_gpu(&device) {
        return Ok((session, device, Precision::Fp32));
    }
    if others.is_empty() {
        progress.log(&tf(
            "The fp16 variants of the model were not found next to {file}: no speed test, the fp32 model is used.",
            &[("file", &fp32.display())],
        ));
        return Ok((session, device, Precision::Fp32));
    }
    let size = |p: Precision| {
        fs::metadata(p.model_file(fp32))
            .map(|m| m.len())
            .unwrap_or(0)
    };
    let key = format!(
        "{}|{}|{}|{}",
        env!("CARGO_PKG_VERSION"),
        if cfg!(windows) { "DirectML" } else { "CUDA" },
        separate::gpu_name(),
        Precision::VARIANTS
            .iter()
            .map(|&p| size(p).to_string())
            .collect::<Vec<_>>()
            .join(",")
    );
    let file = crate::settings::speed_test_file();
    let remembered = file
        .as_ref()
        .and_then(|f| fs::read_to_string(f).ok())
        .and_then(|c| {
            let mut l = c.lines();
            (l.next() == Some(key.as_str()))
                .then(|| l.next().and_then(Precision::from_short))
                .flatten()
        });
    let choice = match remembered {
        Some(p) => p,
        None => {
            progress.begin_step(t("Speed test of the graphics card"));
            progress.set(0.0, t("Speed test of the graphics card"));
            let mut times = vec![(Precision::Fp32, separate::time_one_chunk(&mut session, 2)?)];
            drop(session);
            for (k, &p) in others.iter().enumerate() {
                progress.set(
                    (k + 1) as f64 / (others.len() + 1) as f64,
                    t("Speed test of the graphics card"),
                );
                let r = separate::open_model(&p.model_file(fp32), true).and_then(|(mut s, d)| {
                    if !on_gpu(&d) {
                        bail!("{}", d.reason);
                    }
                    separate::time_one_chunk(&mut s, 2)
                });
                match r {
                    Ok(secs) => times.push((p, secs)),
                    Err(e) => {
                        let err = e.to_string();
                        let text = if separate::is_incompatible(&err) {
                            tf(
                                "Model {precision} not compatible with this graphics card: set aside, with no effect on the result. Detail: {err}",
                                &[("precision", &p.short()), ("err", &err)],
                            )
                        } else {
                            tf(
                                "Model {precision} unusable on this graphics card: {err}",
                                &[("precision", &p.short()), ("err", &err)],
                            )
                        };
                        progress.log(&text);
                        for w in separate::take_ort_warnings_besides(&err) {
                            progress.log(&w);
                        }
                    }
                }
                for w in separate::take_ort_warnings() {
                    progress.log(&w);
                }
            }
            progress.end_step();
            // The most precise variant is kept unless another one is
            // clearly faster (more than 5 %).
            let mut best = times[0];
            for &(p, secs) in &times[1..] {
                if secs < best.1 * 0.95 {
                    best = (p, secs);
                }
            }
            let list = times
                .iter()
                .map(|(p, secs)| format!("{} {secs:.2} s", p.short()))
                .collect::<Vec<_>>()
                .join(", ");
            progress.log(&tf(
                "Speed test (model time per 6-second block): {list}. Kept: {precision} (remembered; can be changed in ☰ → Preferences).",
                &[("list", &list), ("precision", &best.0.short())],
            ));
            if let Some(f) = &file {
                if let Some(d) = f.parent() {
                    let _ = fs::create_dir_all(d);
                }
                let _ = fs::write(f, format!("{key}\n{}\n{list}\n", best.0.short()));
            }
            // Reopened after the test sessions have freed the memory of the
            // graphics card.
            return match best.0 {
                Precision::Fp32 => {
                    let (s, d) = separate::open_model(fp32, true)?;
                    Ok((s, d, Precision::Fp32))
                }
                p => open_variant(fp32, p, device),
            };
        }
    };
    if choice == Precision::Fp32 {
        return Ok((session, device, choice));
    }
    drop(session);
    open_variant(fp32, choice, device)
}

/// Whether the model runs on the graphics card. BOOST_VOICES_SPEED_TEST_ON_CPU
/// lets the tests run the speed test on a machine without one.
fn on_gpu(d: &separate::Device) -> bool {
    d.gpu || std::env::var_os("BOOST_VOICES_SPEED_TEST_ON_CPU").is_some()
}

/// Opens an fp16 variant on the graphics card, or the fp32 model if it fails.
fn open_variant(
    fp32: &Path,
    p: Precision,
    device: separate::Device,
) -> Result<(ort::session::Session, separate::Device, Precision)> {
    match separate::open_model(&p.model_file(fp32), true) {
        Ok((s, d)) if on_gpu(&d) => Ok((s, d, p)),
        _ => Ok((separate::open_model(fp32, true)?.0, device, Precision::Fp32)),
    }
}

/// Step 2: AI separation of voices / ambiance.
pub fn separate(job: &Job, progress: &Progress) -> Result<separate::Device> {
    let files = SepFiles::in_dir(&job.work_dir());
    if files.done.exists() {
        progress.log(t("Separation already done: reused."));
        return Ok(separate::Device {
            label: String::new(),
            gpu: true,
            reason: String::new(),
        });
    }
    let (mut session, device, precision) = open_separation_model(job, progress)?;
    progress.log(&tf(
        "Voice separation on: {device}",
        &[("device", &device.label)],
    ));
    progress.log(&tf(
        "Model precision: {precision}",
        &[("precision", &precision.short())],
    ));
    for w in separate::take_ort_warnings() {
        progress.log(&w);
    }
    if job.settings.use_gpu && !device.gpu {
        progress.set(0.0, t("Measuring the processor speed…"));
        let per = separate::time_one_chunk(&mut session, 1)?;
        let total = separate::chunk_count(&files, job.settings.overlap)? as f64 * per;
        let reason = if device.reason.is_empty() {
            String::new()
        } else {
            format!(
                "{}\n\n",
                tf("Reason: {reason}", &[("reason", &device.reason)])
            )
        };
        let q = format!(
            "{}\n\n{reason}{}",
            t("The graphics card could not be used"),
            tf(
                "The voice separation will run on the processor, much more slowly: about {total} for this file ({per} s per 6-second block).\n\nContinue on the processor?",
                &[("total", &crate::hms(total)), ("per", &format!("{per:.1}"))]
            )
        );
        if !progress.confirm(&q) {
            bail!(t(
                "separation cancelled: the graphics card is not available"
            ));
        }
    }
    progress.begin_step(t("Voice separation"));
    separate::separate(&mut session, &files, job.settings.overlap, progress)?;
    progress.end_step();
    for w in separate::take_ort_warnings() {
        progress.log(&w);
    }
    Ok(device)
}

/// Voice EQ as an ffmpeg `firequalizer`. The curve is interpolated linearly
/// in log-frequency (like Audacity's Filter Curve) on a 1/12-octave grid.
fn eq_filter(points: &[(f32, f32)], strength: f32, sr: u32) -> String {
    let k = (strength.clamp(0.0, 200.0) / 100.0) as f64;
    let mut pts: Vec<(f64, f64)> = points
        .iter()
        .filter(|(f, _)| *f > 0.0)
        .map(|&(f, g)| ((f as f64).ln(), g as f64 * k))
        .collect();
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let gain = |lf: f64| -> f64 {
        if lf <= pts[0].0 {
            return pts[0].1;
        }
        for w in pts.windows(2) {
            if lf <= w[1].0 {
                let t = (lf - w[0].0) / (w[1].0 - w[0].0);
                return w[0].1 + t * (w[1].1 - w[0].1);
            }
        }
        pts[pts.len() - 1].1
    };
    // One point every 1/6 octave (firequalizer interpolates linearly between
    // them), without the inner points of flat stretches: recent ffmpeg
    // versions (8.x) refuse expressions with more than about a hundred
    // entries.
    let mut pts_out: Vec<(f64, f64)> = Vec::new();
    let mut f = 10.0f64;
    while f < sr as f64 / 2.0 {
        pts_out.push((f, (gain(f.ln()) * 100.0).round() / 100.0));
        f *= 2f64.powf(1.0 / 6.0);
    }
    let entries: Vec<String> = pts_out
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            *i == 0
                || *i == pts_out.len() - 1
                || !(pts_out[i - 1].1 == p.1 && pts_out[i + 1].1 == p.1)
        })
        .map(|(_, (f, g))| format!("entry({f:.1},{g:.2})"))
        .collect();
    format!(
        "firequalizer=gain_entry='{}':delay=0.1:zero_phase=on",
        entries.join(";")
    )
}

/// Centre chain up to a given stage, as an ffmpeg filter graph over the
/// two separated files. `gains` = (first loudness gain, second loudness gain).
fn centre_graph(set: &Settings, sr: u32, stage: u8, gains: (f64, f64)) -> String {
    format!(
        "{};[v][r]amerge=inputs=2,pan=mono|c0=c0+{:.6}*c1{}",
        centre_inputs(set, sr, false),
        db(set.ambiance_db),
        voice_chain(set, stage, gains)
    )
}

/// Full Centre chain (`[out]`) plus the same chain on the separated voice
/// alone (`[ctl]`): the ducking listens to the voice only. With the ambiance
/// put back into the Centre, the control signal never fell silent and the
/// whole film became one single "spoken passage".
fn centre_graph_with_control(set: &Settings, sr: u32, gains: (f64, f64)) -> String {
    let chain = voice_chain(set, 3, gains);
    format!(
        "{};[v][r]amerge=inputs=2,pan=mono|c0=c0+{:.6}*c1{chain}[out];[vc]anull{chain}[ctl]",
        centre_inputs(set, sr, true),
        db(set.ambiance_db)
    )
}

/// `[v]` = separated voice (with the clarity EQ), `[r]` = the rest;
/// with `control`, a copy of the voice is also given as `[vc]`.
fn centre_inputs(set: &Settings, sr: u32, control: bool) -> String {
    // The clarity EQ is applied to the separated voice only: the ambiance put
    // back into the Centre keeps its own tone (bass included).
    let eq = if set.eq_enabled && !set.eq_points.is_empty() && set.eq_strength > 0.0 {
        // firequalizer delays its output by its `delay` (0.1 s) and, with
        // zero_phase, only moves the timestamps back: the samples stay late,
        // and the raw output ignores timestamps. atrim drops the samples
        // before 0, so the voice stays aligned with the ambiance, the other
        // channels and the picture (otherwise: an echo 0.1 s late).
        format!(
            ",{},atrim=start=0",
            eq_filter(&set.eq_points, set.eq_strength, sr)
        )
    } else {
        String::new()
    };
    // Same format on both branches, or amerge cannot negotiate.
    let fmt = format!("aformat=sample_fmts=fltp:sample_rates={sr}:channel_layouts=mono");
    let split = if control { ",asplit=2[v][vc]" } else { "[v]" };
    // The gain that levels the lines, on the voice alone: the ambiance put
    // back into the Centre must not rise and fall with it.
    let level = if set.shares().any() {
        format!("[raw];[2:a]aresample={sr},{fmt}[gain];[raw][gain]amultiply,{fmt}")
    } else {
        String::new()
    };
    format!("[0:a]aresample={sr}{eq},{fmt}{level}{split};[1:a]aresample={sr},{fmt}[r]")
}

/// Loudness, compression and limiting of the Centre, up to `stage`.
fn voice_chain(set: &Settings, stage: u8, gains: (f64, f64)) -> String {
    let mut g = String::new();
    if set.voice_processing {
        if stage >= 2 {
            g += &format!(
                ",volume={:.3}dB,acompressor=threshold={:.6}:ratio={}:attack={}:release={}:knee={}:makeup=1:detection=peak",
                gains.0,
                db(set.comp_threshold_db).max(0.000_976_6),
                set.comp_ratio.clamp(1.0, 20.0),
                set.comp_attack_ms.clamp(0.01, 2000.0),
                set.comp_release_ms.clamp(0.01, 9000.0),
                set.comp_knee_db.clamp(1.0, 8.0)
            );
        }
        if stage >= 3 {
            g += &format!(
                ",volume={:.3}dB,alimiter=limit={:.6}:attack=5:release=50:level=0:latency=1,volume={:.3}dB",
                gains.1,
                db(set.voice_limit_db).clamp(0.0625, 1.0),
                set.voice_ceiling_db - set.voice_limit_db
            );
        }
    }
    g
}

/// The separated voice and ambiance, then the gain of `level_voices` when the
/// lines are levelled (`levelled`), as `centre_inputs` expects them.
fn raw_inputs(src: &Source, levelled: bool, range: Option<(f64, f64)>) -> Vec<String> {
    let files = src.files();
    let mut a = Vec::new();
    let mut inputs = vec![(files.speech, MODEL_SR), (files.rest, MODEL_SR)];
    if levelled {
        inputs.push((src.gain_file(), balance::GAIN_SR));
    }
    for (path, rate) in inputs {
        a.extend([s("-f"), s("f32le"), s("-ar"), s(rate), s("-ac"), s("1")]);
        if let Some((t0, len)) = range {
            a.extend([s("-ss"), format!("{t0:.3}"), s("-t"), format!("{len:.3}")]);
        }
        a.extend([s("-i"), path.to_string_lossy().into()]);
    }
    a
}

/// Settings of the Centre chain. For a stereo or mono film the ambiance is
/// already in the front channels built from it: the Centre gets the voice
/// alone (otherwise the whole music, raised with the voice, would sit in it).
fn centre_settings(job: &Job) -> Settings {
    let mut set = job.settings.clone();
    if job.stream.is_upmix() {
        set.ambiance_db = -120.0;
    }
    set
}

/// Loudness gains of the centre chain (measured on the whole film, cached).
fn centre_gains(
    job: &Job,
    src: &Source,
    level: &VoiceLevel,
    progress: &Progress,
) -> Result<(f64, f64)> {
    let set = &centre_settings(job);
    if !set.voice_processing {
        return Ok((0.0, 0.0));
    }
    let mut key = format!(
        "v2|{:?}|{}|{:?}|{}|{}|{}|{}|{}|{}|{}|{}",
        set.ambiance_db,
        set.eq_enabled,
        set.eq_points,
        set.eq_strength,
        set.loudness1_lufs,
        set.comp_threshold_db,
        set.comp_ratio,
        set.comp_knee_db,
        set.comp_attack_ms,
        set.comp_release_ms,
        set.loudness2_lufs
    );
    if set.shares().any() {
        key += &format!("|{:?}|{:?}", set.shares(), level.usual);
    }
    if src.excerpt {
        key += &format!("|{:.2}", level.above_film);
    }
    let cache = src.dir.join(LOUDNESS);
    if let Ok(c) = fs::read_to_string(&cache) {
        let mut l = c.lines();
        if l.next() == Some(key.as_str()) {
            if let (Some(a), Some(b)) = (
                l.next().and_then(|x| x.parse().ok()),
                l.next().and_then(|x| x.parse().ok()),
            ) {
                return Ok((a, b));
            }
        }
    }
    let dur = src.duration;
    let measure = |stage: u8, gains: (f64, f64), label: &str| -> Result<f64> {
        let mut args = raw_inputs(src, set.shares().any(), None);
        args.extend([
            s("-filter_complex"),
            format!(
                "{},ebur128=peak=none[out]",
                centre_graph(set, job.sr(), stage, gains)
            ),
            s("-map"),
            s("[out]"),
            s("-f"),
            s("null"),
            s("-"),
        ]);
        let err = ffmpeg::run(&args, dur, progress, label)?;
        ffmpeg::parse_integrated(&err)
    };
    // No voice at all (below −60 LUFS): no gain, rather than raising the
    // noise by 40 dB.
    let gain = |target: f32, i: f64| {
        if i < -60.0 {
            0.0
        } else {
            (target as f64 - i).clamp(-40.0, 40.0)
        }
    };
    let i1 = measure(1, (0.0, 0.0), t("Measuring the voice loudness (1/2)"))?;
    let g1 = gain(set.loudness1_lufs, i1);
    let i2 = measure(2, (g1, 0.0), t("Measuring the voice loudness (2/2)"))?;
    let g2 = gain(set.loudness2_lufs, i2);
    // The gain of the film: the voices of a quiet scene stay below the others.
    // The compressor, set for the usual level, keeps the gain that follows it.
    let g1 = (g1 + level.above_film).clamp(-40.0, 40.0);
    progress.log(&tf(
        "Voice: loudness {i1} LUFS, then {i2} LUFS after compression; gains {g1} dB and {g2} dB.",
        &[
            ("i1", &format!("{i1:.1}")),
            ("i2", &format!("{i2:.1}")),
            ("g1", &format!("{g1:+.1}")),
            ("g2", &format!("{g2:+.1}")),
        ],
    ));
    if src.excerpt {
        progress.log(if level.whole_film {
            t(
                "Quick listen: the voice level is estimated on samples of the file; the export measures it on the whole file.",
            )
        } else {
            t(
                "Quick listen: the voice level is measured on this excerpt only; the export measures it on the whole file.",
            )
        });
    }
    fs::write(&cache, format!("{key}\n{g1}\n{g2}\n"))?;
    Ok((g1, g2))
}

/// Loudness gains already measured, in the folder of the separated files.
const LOUDNESS: &str = "sonie.txt";

/// Ducking control file written next to a processed Centre file.
fn control_path(centre: &Path) -> PathBuf {
    centre.with_extension("voix.f32")
}

/// Renders the processed Centre (raw f32 at the film's rate) for the whole
/// film or for an excerpt, and the processed voice alone next to it
/// (`control_path`) for the ducking.
fn render_centre(
    job: &Job,
    src: &Source,
    out: &Path,
    range: Option<(f64, f64)>,
    progress: &Progress,
) -> Result<()> {
    let level = level_voices(job, src, progress)?;
    let gains = centre_gains(job, src, &level, progress)?;
    let mut args = raw_inputs(src, job.settings.shares().any(), src.local(range));
    args.extend([
        s("-filter_complex"),
        centre_graph_with_control(&centre_settings(job), job.sr(), gains),
    ]);
    for (label, path) in [("[out]", out.to_path_buf()), ("[ctl]", control_path(out))] {
        args.extend([
            s("-map"),
            s(label),
            s("-c:a"),
            s("pcm_f32le"),
            s("-f"),
            s("f32le"),
            path.to_string_lossy().into(),
        ]);
    }
    let dur = range.map(|r| r.1).unwrap_or(job.info.duration);
    ffmpeg::run(&args, dur, progress, t("Processing the voice (Centre)"))?;
    Ok(())
}

fn read_f32(r: &mut impl Read, buf: &mut [f32]) -> Result<usize> {
    let mut bytes = vec![0u8; buf.len() * 4];
    let mut got = 0;
    while got < bytes.len() {
        let n = r.read(&mut bytes[got..])?;
        if n == 0 {
            break;
        }
        got += n;
    }
    let n = got / 4;
    for (i, c) in bytes[..n * 4].chunks_exact(4).enumerate() {
        buf[i] = f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
    }
    Ok(n)
}

/// Finds the spoken passages on the processed voice alone (`control`).
fn duck_regions(job: &Job, control: &Path, frames: u64, progress: &Progress) -> Result<Ducker> {
    let set = &job.settings;
    if !set.duck_enabled {
        return Ok(Ducker::none());
    }
    progress.begin_step(t("Finding the spoken passages (ducking)"));
    let sr = job.sr() as f64;
    let mut det = DuckDetector::new(
        sr,
        frames as i64,
        set.duck_threshold_db,
        set.duck_max_pause,
        set.duck_fade_down,
        set.duck_fade_up,
    );
    let mut r = BufReader::with_capacity(1 << 20, File::open(control)?);
    let mut buf = vec![0f32; 1 << 16];
    let mut at = 0i64;
    loop {
        let n = read_f32(&mut r, &mut buf)?;
        if n == 0 {
            break;
        }
        det.feed(at, &buf[..n]);
        at += n as i64;
    }
    let regions = det.finish();
    progress.end_step();
    let spoken: i64 = regions.iter().map(|(a, b)| b - a).sum();
    progress.log(&tf(
        "{n} spoken passages, {pc} % of the duration: ambiance lowered by {db} dB during them.",
        &[
            ("n", &regions.len()),
            (
                "pc",
                &format!("{:.0}", 100.0 * spoken as f64 / frames.max(1) as f64),
            ),
            ("db", &-set.duck_db),
        ],
    ));
    Ok(Ducker::new(
        regions,
        sr,
        set.duck_db,
        set.duck_fade_down,
        set.duck_fade_up,
    ))
}

fn upmix_log(channels: u32) -> &'static str {
    if channels == 1 {
        t(
            "Mono track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        )
    } else {
        t(
            "Stereo track: a pseudo 5.1 track is built from it (voices in the Centre, ambiance around).",
        )
    }
}

/// Builds 6 channels (FL FR FC LFE BL BR) from a stereo or mono track and
/// the separated voice (`[1:a]`); the mixer then puts the processed Centre
/// in FC, as for a 5.1 film.
/// - Front: the original channels without the voice (it goes to the Centre).
/// - Rear: the difference of the two channels (what is not in the middle:
///   reverberation, width) and a little of the ambiance, slightly delayed
///   (15 / 22 ms, so that the sound stays anchored at the front) and softened
///   above 7 kHz. Mono: the ambiance alone, with two delays so that the two
///   rear channels differ.
/// - LFE: the bass of the sum below 120 Hz, 10 dB lower (players add 10 dB
///   to the LFE).
fn upmix_graph(channels: u32, sr: u32) -> String {
    let fmt =
        |layout: &str| format!("aresample={sr},aformat=sample_fmts=fltp:channel_layouts={layout}");
    let pan = if channels == 1 {
        // c0 = film, c1 = voice
        "pan=5.1|FL=0.707*c0-0.707*c1|FR=0.707*c0-0.707*c1|FC=0*c0|LFE=0.316*c0\
|BL=0.35*c0-0.35*c1|BR=0.35*c0-0.35*c1"
    } else {
        // c0 = left, c1 = right, c2 = voice
        "pan=5.1|FL=c0-c2|FR=c1-c2|FC=0*c0|LFE=0.158*c0+0.158*c1\
|BL=0.6*c0-0.3*c1-0.3*c2|BR=0.6*c1-0.3*c0-0.3*c2"
    };
    let (d1, d2) = if channels == 1 { (20, 31) } else { (15, 22) };
    format!(
        "[0:a]{ON_TIME},{}[s];[1:a]{}[v];[s][v]amerge=inputs=2,{pan},channelsplit=channel_layout=5.1[fl][fr][fc][lfe][bl][br];\
[lfe]lowpass=f=120,lowpass=f=120[lfe2];\
[bl]adelay={d1},lowpass=f=7000[bl2];[br]adelay={d2},lowpass=f=7000[br2];\
[fl][fr][fc][lfe2][bl2][br2]join=inputs=6:channel_layout=5.1:map=0.0-FL|1.0-FR|2.0-FC|3.0-LFE|4.0-BL|5.0-BR[up]",
        fmt(if channels == 1 { "mono" } else { "stereo" }),
        fmt("mono")
    )
}

/// From the channels processed (5.1 or 7.1) to those of the track written.
struct Mixer {
    /// For each channel written, the gain of each processed channel.
    gains: Vec<Vec<f32>>,
}

impl Mixer {
    /// Orders: FL FR FC LFE BL BR, then SL SR.
    /// - 7.1 from 5.1: the rears are shared between the sides and the back,
    ///   3 dB lower in each (nothing else is made up).
    /// - 5.1 from 7.1: the sides and the back are added, 3 dB lower.
    /// - Stereo, as players do it (ITU): the Centre and the rears go to both
    ///   sides 3 dB lower, the LFE is left out. The Centre is heard as loud as
    ///   in 5.1. From a 5.1 built from stereo, the rears are left out too:
    ///   they repeat what the fronts hold.
    fn new(stream: &AudioStream, outputs: usize) -> Self {
        const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
        let inputs = stream.work_channels();
        let row = |gains: &[(usize, f32)]| {
            let mut r = vec![0.0; inputs];
            for &(c, g) in gains.iter().filter(|(c, _)| *c < inputs) {
                r[c] = g;
            }
            r
        };
        let rear = if stream.is_upmix() { 0.0 } else { H };
        let side = |c: usize| row(&[(c, 1.0), (2, H), (c + 4, rear), (c + 6, rear)]);
        let gains = match (inputs, outputs) {
            (_, 1) => {
                let (l, r) = (side(0), side(1));
                vec![l.iter().zip(&r).map(|(l, r)| H * (l + r)).collect()]
            }
            (_, 2) => vec![side(0), side(1)],
            (6, 8) => (0..8)
                .map(|c| match c {
                    0..4 => row(&[(c, 1.0)]),
                    4 | 6 => row(&[(4, H)]),
                    _ => row(&[(5, H)]),
                })
                .collect(),
            (8, 6) => (0..6)
                .map(|c| match c {
                    0..4 => row(&[(c, 1.0)]),
                    _ => row(&[(c, H), (c + 2, H)]),
                })
                .collect(),
            _ => (0..inputs).map(|c| row(&[(c, 1.0)])).collect(),
        };
        Mixer { gains }
    }
    fn outputs(&self) -> usize {
        self.gains.len()
    }
    /// Whether a channel written is the sum of several.
    fn adds(&self) -> bool {
        self.gains
            .iter()
            .any(|r| r.iter().filter(|g| **g != 0.0).count() > 1)
    }
    fn output(&self, o: usize, frame: &[f32]) -> f32 {
        self.gains[o].iter().zip(frame).map(|(g, x)| g * x).sum()
    }
}

/// Mixes the original channels with the processed Centre, applies ducking,
/// limiter and final levels, and streams the result into `writer_args`.
fn mix(
    job: &Job,
    src: &Source,
    centre: &Path,
    range: Option<(f64, f64)>,
    writer_args: Vec<String>,
    progress: &Progress,
    label: &str,
) -> Result<()> {
    let set = &job.settings;
    let sr = job.sr() as f64;
    let frames = match range {
        Some((_, len)) => (len * sr).round() as u64,
        None => job.frames(),
    };
    let mut ducker = duck_regions(job, &control_path(centre), frames, progress)?;

    let mut dec_args = Vec::new();
    if let Some((t0, len)) = range {
        dec_args.extend([s("-ss"), format!("{t0:.3}"), s("-t"), format!("{len:.3}")]);
    }
    dec_args.extend([s("-i"), job.input.to_string_lossy().into()]);
    if job.stream.is_upmix() {
        // The separated voice, over the same stretch of the film.
        let files = src.files();
        dec_args.extend([s("-f"), s("f32le"), s("-ar"), s(MODEL_SR), s("-ac"), s("1")]);
        if let Some((t0, len)) = src.local(range) {
            dec_args.extend([s("-ss"), format!("{t0:.3}"), s("-t"), format!("{len:.3}")]);
        }
        dec_args.extend([
            s("-i"),
            files.speech.to_string_lossy().into(),
            s("-filter_complex"),
            upmix_graph(job.stream.channels, job.sr())
                .replace("[0:a]", &format!("[0:a:{}]", job.stream.audio_index)),
            s("-map"),
            s("[up]"),
        ]);
    } else {
        dec_args.extend([
            s("-map"),
            format!("0:a:{}", job.stream.audio_index),
            s("-af"),
            s(ON_TIME),
        ]);
    }
    dec_args.extend([s("-c:a"), s("pcm_f32le"), s("-f"), s("f32le"), s("pipe:1")]);
    let mut dec = ffmpeg::spawn_reader(&dec_args)?;
    let mut enc = ffmpeg::spawn_writer(&writer_args)?;
    let drain = |c: &mut std::process::Child| {
        let mut e = c.stderr.take().unwrap();
        std::thread::spawn(move || {
            let mut s = String::new();
            let _ = e.read_to_string(&mut s);
            s
        })
    };
    let dec_err = drain(&mut dec);
    let enc_err = drain(&mut enc);
    let mut din = BufReader::with_capacity(1 << 20, dec.stdout.take().unwrap());
    let mut cin = BufReader::with_capacity(1 << 20, File::open(centre)?);
    let mut eout = BufWriter::with_capacity(1 << 20, enc.stdin.take().unwrap());

    let la_main = 5.0f32;
    let la_lfe = 10.0f32;
    let delay = Limiter::lookahead(sr, la_main).max(Limiter::lookahead(sr, la_lfe));
    // Channels of the track (5.1 or 7.1), then of the track written.
    let nc = job.stream.work_channels();
    let mixer = Mixer::new(&job.stream, job.out_channels() as usize);
    let no = mixer.outputs();
    let mut lims: Vec<Limiter> = (0..nc)
        .map(|c| {
            if c == 3 {
                Limiter::new(sr, set.limiter_db, la_lfe, 250.0, delay)
            } else {
                Limiter::new(sr, set.limiter_db, la_main, 50.0, delay)
            }
        })
        .collect();
    // The rear levels also apply to the sides of a 7.1 track.
    let final_db: Vec<f32> = (0..nc)
        .map(|c| set.final_db[if c < 6 { c } else { c - 2 }])
        .collect();
    let finals: Vec<f32> = final_db.iter().map(|&d| db(d)).collect();
    // A safety limiter only for channels whose final level is raised above
    // the limiter ceiling; the others go through a plain delay to stay aligned.
    let sdelay = Limiter::lookahead(sr, 1.0);
    let mut safety: Vec<Option<Limiter>> = final_db
        .iter()
        .map(|&d| {
            if set.limiter_db + d > -0.1 {
                Some(Limiter::new(sr, -0.1, 1.0, 50.0, sdelay))
            } else {
                None
            }
        })
        .collect();
    let any_safety = safety.iter().any(|l| l.is_some());
    let mut delays: Vec<VecDeque<f32>> = vec![VecDeque::new(); nc];
    // Channels added together can exceed the ceiling: a last limiter.
    let mdelay = Limiter::lookahead(sr, la_main);
    let mut sums: Option<Vec<Limiter>> = mixer.adds().then(|| {
        (0..no)
            .map(|_| Limiter::new(sr, set.limiter_db.min(-0.1), la_main, 100.0, mdelay))
            .collect()
    });
    let mut frame = vec![0f32; nc];
    let mut outq: Vec<VecDeque<f32>> = vec![VecDeque::new(); no];

    const BLOCK: usize = 8192;
    let mut ib = vec![0f32; BLOCK * nc];
    let mut cb = vec![0f32; BLOCK];
    let mut ob: Vec<u8> = Vec::with_capacity(BLOCK * no * 4 * 2);
    let mut pos: u64 = 0;
    let mut emitted: u64 = 0;
    let total = frames;
    loop {
        if progress.cancelled() {
            let _ = dec.kill();
            let _ = enc.kill();
            bail!(t("stopped by the user"));
        }
        let n = read_f32(&mut din, &mut ib)? / nc;
        let m = if n > 0 {
            read_f32(&mut cin, &mut cb[..n])?
        } else {
            0
        };
        cb[m..n].fill(0.0);
        // after the input ends, flush the delay lines with zeros
        let feed_len = if n == 0 {
            delay
                + if any_safety { sdelay } else { 0 }
                + if sums.is_some() { mdelay } else { 0 }
                + 1
        } else {
            n
        };
        for k in 0..feed_len {
            let duck = if k < n {
                ducker.gain(pos as i64 + k as i64)
            } else {
                1.0
            };
            let mut full = true;
            for c in 0..nc {
                let x = if k >= n {
                    0.0
                } else if c == 2 {
                    cb[k]
                } else if c == 3 {
                    ib[k * nc + c]
                } else {
                    ib[k * nc + c] * duck
                };
                let Some(y) = lims[c].process(x) else {
                    full = false;
                    continue;
                };
                let y = y * finals[c];
                let z = if !any_safety {
                    Some(y)
                } else if let Some(l) = &mut safety[c] {
                    l.process(y)
                } else {
                    delays[c].push_back(y);
                    if delays[c].len() > sdelay {
                        delays[c].pop_front()
                    } else {
                        None
                    }
                };
                match z {
                    Some(z) => frame[c] = z,
                    None => full = false,
                }
            }
            // Every channel has the same delay: they are all there, or none.
            if !full {
                continue;
            }
            for (o, queue) in outq.iter_mut().enumerate() {
                let y = mixer.output(o, &frame);
                let y = match &mut sums {
                    Some(limiters) => limiters[o].process(y),
                    None => Some(y),
                };
                queue.extend(y);
            }
        }
        pos += n as u64;
        let ready = outq.iter().map(|q| q.len()).min().unwrap_or(0);
        let take = ready.min(pos.saturating_sub(emitted) as usize);
        ob.clear();
        for _ in 0..take {
            for q in outq.iter_mut() {
                ob.extend_from_slice(&q.pop_front().unwrap().to_le_bytes());
            }
        }
        emitted += take as u64;
        eout.write_all(&ob)?;
        let f = (pos as f64 / total.max(1) as f64).min(1.0);
        progress.set(f, &format!("{label} : {:.0} %", f * 100.0));
        if n == 0 {
            break;
        }
    }
    eout.flush()?;
    drop(eout);
    let _ = dec.wait();
    let st = enc.wait()?;
    let de = dec_err.join().unwrap_or_default();
    let ee = enc_err.join().unwrap_or_default();
    if !st.success() {
        bail!(tf(
            "ffmpeg failed while writing: {err}",
            &[("err", &ee.lines().last().unwrap_or(""))]
        ));
    }
    if pos == 0 {
        bail!(tf(
            "no sound read from the file: {err}",
            &[("err", &de.lines().last().unwrap_or(""))]
        ));
    }
    let _ = de;
    Ok(())
}

/// The original audio tracks to copy: all, or those the format can hold.
pub fn kept_audio(job: &Job) -> Vec<&AudioStream> {
    let format = job.format();
    job.info
        .audio
        .iter()
        .filter(|a| {
            job.settings.keep_original_audio && format.is_none_or(|f| f.keeps_audio(&a.codec))
        })
        .collect()
}

/// The subtitles to write, in order. When the film has forced subtitles in
/// `language` (and unless the user declined), they come first; the others
/// follow, if they are kept. Otherwise every subtitle is copied as it is.
pub fn kept_subtitles<'a>(job: &'a Job, language: &str) -> Vec<&'a ffmpeg::SubtitleStream> {
    let set = &job.settings;
    let format = job.format();
    let forced = job.forced_subtitles(language).map(|f| f.index);
    let mut tracks: Vec<_> = job
        .info
        .subtitles
        .iter()
        .filter(|t| forced.is_none() || Some(t.index) == forced || set.keep_other_subtitles)
        .filter(|t| format.is_none_or(|f| f.keeps_subtitles(&t.codec)))
        .collect();
    // Stable sort: the others keep their order.
    tracks.sort_by_key(|t| Some(t.index) != forced);
    tracks
}

/// What to map from the second opening of the film for the subtitles, and
/// the options of these tracks: the forced ones are marked "default" and
/// "forced", the others are no longer "default".
fn subtitle_args(job: &Job, language: &str) -> (Vec<String>, Vec<String>) {
    let format = job.format();
    let has_forced = job.forced_subtitles(language).is_some();
    let tracks = kept_subtitles(job, language);
    let mut options = Vec::new();
    for (i, track) in tracks.iter().enumerate() {
        if has_forced {
            let mark = if i == 0 {
                "+default+forced"
            } else {
                "-default"
            };
            options.extend([format!("-disposition:s:{i}"), s(mark)]);
        }
        if let Some(codec) = format.and_then(|f| f.subtitle_codec(&track.codec)) {
            options.extend([format!("-c:s:{i}"), s(codec)]);
        }
    }
    let maps = tracks.iter().map(|t| format!("2:s:{}", t.index)).collect();
    (maps, options)
}

/// `excerpt`: only this stretch of the film (where it starts, its length).
fn writer_for_export(job: &Job, language: &str, excerpt: Option<(Cut, f64)>) -> Vec<String> {
    let (subtitles, subtitle_options) = subtitle_args(job, language);
    let format = job.format();
    let alone = format.is_some_and(|f| f.only_new_track());
    let originals = kept_audio(job);
    let film = || {
        let mut f = Vec::new();
        if let Some((cut, len)) = excerpt {
            f.extend([
                s("-ss"),
                format!("{:.3}", cut.start + cut.lead),
                s("-t"),
                format!("{:.3}", len - cut.lead),
            ]);
        }
        f.extend([s("-i"), job.input.to_string_lossy().into()]);
        f
    };
    let mut a = film();
    if let Some((cut, _)) = excerpt {
        // The new track starts at `cut.start`, the film is read from `lead`
        // seconds later: without this, they would be out of step.
        a.extend([s("-itsoffset"), format!("{:.3}", -cut.lead)]);
    }
    a.extend([
        s("-f"),
        s("f32le"),
        s("-ar"),
        s(job.sr()),
        s("-ac"),
        s(job.out_channels()),
    ]);
    if !job.out_layout().is_empty() {
        a.extend([s("-ch_layout"), job.out_layout()]);
    }
    a.extend([s("-i"), s("pipe:0")]);
    // Only the picture is read from the first opening of the film. ffmpeg
    // reads on the input of the track that is the furthest behind: a track
    // without a packet for minutes (forced subtitles, a commentary that ends
    // early or starts late) or without any more (a font, a cover) makes it
    // write the whole picture without waiting for the new track, which ends
    // up minutes further in the file. This can hinder players that read the
    // file in order. So the subtitles, attached files and cover have their
    // own opening, and each original audio track too: with one for all of
    // them, a track that stops would carry the others minutes ahead.
    let extras = job.info.has_extras && !alone;
    if extras {
        a.extend(film());
    }
    let first_original = if extras { 3 } else { 2 };
    for _ in &originals {
        a.extend(film());
    }
    if !alone {
        a.extend([s("-map"), s("0:V?")]);
    }
    a.extend([s("-map"), s("1:a")]);
    for (i, o) in originals.iter().enumerate() {
        a.extend([
            s("-map"),
            format!("{}:a:{}", first_original + i, o.audio_index),
        ]);
    }
    if extras {
        // The cover is a video stream that is not in `V`.
        let cover = ["2:v?", "-2:V?"].map(String::from);
        // MP4 and MOV hold no attached files, MOV no cover.
        let cover = cover
            .into_iter()
            .filter(|_| format != Some(FileFormat::Mov));
        let files = [s("2:t?")]
            .into_iter()
            .filter(|_| format.is_none_or(|f| f.is_matroska()));
        for m in cover.chain(subtitles).chain(files) {
            a.extend([s("-map"), m]);
        }
    }
    a.extend([
        s("-map_metadata"),
        s("0"),
        s("-map_chapters"),
        s("0"),
        s("-c"),
        s("copy"),
    ]);
    if job.info.video_codec == "hevc" && matches!(format, Some(FileFormat::Mp4 | FileFormat::Mov)) {
        // The mark that Apple players and many televisions expect.
        a.extend([s("-tag:v:0"), s("hvc1")]);
    }
    a.extend(job.encoding().args);
    // Names and languages of every track.
    a.extend(crate::tracks::metadata(job, language));
    a.extend([s("-disposition:a:0"), s("default")]);
    for i in 0..originals.len() {
        a.extend([format!("-disposition:a:{}", i + 1), s("0")]);
    }
    a.extend(subtitle_options);
    a.push(job.output.to_string_lossy().into());
    a
}

/// Name of the file written while the export runs, renamed at the end.
fn partial_name(output: &Path) -> PathBuf {
    output.with_extension(format!(
        "en-cours.{}",
        output
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_else(|| "mkv".into())
    ))
}

/// A file name that every system accepts: characters Windows refuses
/// (`<>:"/\|?*` and control characters) become `_`.
pub fn safe_file_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let s = s.trim_end_matches([' ', '.']).to_string();
    if s.is_empty() {
        format!("film {}.mkv", t("[voices+]"))
    } else {
        s
    }
}

/// Where the export can really be written: the chosen file when its folder
/// accepts a new file, otherwise the same name in the Videos folder, the
/// home folder or the work folder (logged), so that the hours of work end
/// in a file.
fn writable_output(job: &Job, progress: &Progress) -> Result<PathBuf> {
    let try_dir = |path: &Path| -> std::io::Result<()> {
        if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(d)?;
        }
        let probe = partial_name(path);
        fs::File::create(&probe)?;
        fs::remove_file(&probe)
    };
    let mut output = job.output.clone();
    if cfg!(windows) {
        if let Some(name) = output.file_name().map(|n| n.to_string_lossy().to_string()) {
            output.set_file_name(safe_file_name(&name));
        }
    }
    let err = match try_dir(&output) {
        Ok(()) => return Ok(output),
        Err(e) => e,
    };
    let name = safe_file_name(
        &output
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
    );
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(u) = directories::UserDirs::new() {
        if let Some(v) = u.video_dir() {
            dirs.push(v.to_path_buf());
        }
        dirs.push(u.home_dir().to_path_buf());
    }
    dirs.push(job.work_dir());
    for d in dirs {
        let candidate = d.join(&name);
        if candidate != job.input && try_dir(&candidate).is_ok() {
            progress.log(&tf(
                "Cannot write in {dir} ({err}): the file is written to {file} instead.",
                &[
                    ("dir", &output.parent().unwrap_or(Path::new(".")).display()),
                    ("err", &err),
                    ("file", &candidate.display()),
                ],
            ));
            return Ok(candidate);
        }
    }
    Err(anyhow!(tf(
        "cannot write the output file {file}: {err}",
        &[("file", &output.display()), ("err", &err)]
    )))
}

/// Writes one second of the film with silence for the new track, in the
/// format of the output file, then deletes it: a film that this format cannot
/// hold is refused now, not after hours of separation. MKV and MKA hold
/// everything.
pub fn check_format(job: &Job) -> Result<()> {
    let Some(format) = job.format().filter(|f| !f.is_matroska()) else {
        return Ok(());
    };
    if job.output == job.input {
        bail!(t("the output file must differ from the original file"));
    }
    // Silent: the export says itself where it writes.
    let trial = partial_name(&writable_output(job, &Progress::default())?);
    let job = Job {
        input: job.input.clone(),
        info: job.info.clone(),
        stream: job.stream.clone(),
        output: trial.clone(),
        settings: job.settings.clone(),
        tracks: job.tracks.clone(),
    };
    let start = Cut {
        start: 0.0,
        lead: 0.0,
    };
    let args = writer_for_export(&job, crate::i18n::language(), Some((start, 1.0)));
    let result = ffmpeg::spawn_writer(&args).and_then(|mut c| {
        // ffmpeg can stop before it has read everything: its message tells why.
        let _ = c.stdin.take().unwrap().write_all(&vec![
            0;
            job.sr() as usize
                * job.out_channels() as usize
                * 4
        ]);
        Ok(c.wait_with_output()?)
    });
    let _ = fs::remove_file(&trial);
    let out = result?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!(tf(
            "This file cannot be written in {format}: choose {other}, which holds everything. ({err})",
            &[
                ("format", &format.short()),
                ("other", &if job.info.has_video { "MKV" } else { "MKA" }),
                ("err", &err.lines().next().unwrap_or("").trim()),
            ]
        ));
    }
    Ok(())
}

/// Steps 3 to 5 for the whole film. Returns the file really written.
pub fn export(job: &Job, progress: &Progress) -> Result<PathBuf> {
    if job.output == job.input {
        bail!(t("the output file must differ from the original file"));
    }
    let output = writable_output(job, progress)?;
    let centre = job.work_dir().join("centre_traite.f32");
    let output = write_output(job, &Source::whole(job), output, &centre, None, progress)?;
    crate::work::exported(job);
    Ok(output)
}

/// Processes the film, or an excerpt of it, and writes it to `output`.
fn write_output(
    job: &Job,
    src: &Source,
    output: PathBuf,
    centre: &Path,
    excerpt: Option<(Cut, f64)>,
    progress: &Progress,
) -> Result<PathBuf> {
    let range = excerpt.map(|(cut, len)| (cut.start, len));
    render_centre(job, src, centre, range, progress)?;
    let tmp_out = partial_name(&output);
    let mut job2 = Job {
        input: job.input.clone(),
        info: job.info.clone(),
        stream: job.stream.clone(),
        output: tmp_out.clone(),
        settings: job.settings.clone(),
        tracks: job.tracks.clone(),
    };
    let language = crate::i18n::language();
    let args = writer_for_export(&job2, language, excerpt);
    if let Some(notes) = job2.format().map(|f| f.notes(&job.info)) {
        if !notes.is_empty() {
            progress.log(&notes);
        }
    }
    for change in crate::tracks::changes(&job2, language) {
        progress.log(&change);
    }
    if let Some(f) = job2.forced_subtitles(language) {
        let track = f.describe();
        let track: &[(&str, &dyn std::fmt::Display)] = &[("track", &track)];
        progress.log(&if job.settings.keep_other_subtitles {
            tf(
                "Forced subtitles shown by default: {track}. The other subtitles are kept.",
                track,
            )
        } else {
            tf(
                "Forced subtitles shown by default: {track}. The other subtitles are removed.",
                track,
            )
        });
    }
    let label = tf(
        "Mixing and encoding ({codec})",
        &[("codec", &job2.encoding().name)],
    );
    progress.begin_step(&label);
    let r = mix(
        &job2,
        src,
        centre,
        range,
        args,
        progress,
        t("Mixing and encoding"),
    );
    progress.end_step();
    if let Err(e) = r {
        let _ = fs::remove_file(&tmp_out);
        return Err(e);
    }
    fs::rename(&tmp_out, &output).context(t("cannot rename the final file"))?;
    job2.output = output.clone();
    // check
    let out = ffmpeg::probe(&output)?;
    let first = out
        .audio
        .first()
        .context(t("the output file has no audio track"))?;
    let expected = range.map_or(job.info.duration, |r| r.1);
    let dd = (out.duration - expected).abs();
    // An excerpt can only be cut on certain pictures of the film.
    let allowed = if range.is_some() { 12.0 } else { 2.0 };
    progress.log(&tf(
        "Check: {track}; duration {d} (difference {dd} s).",
        &[
            ("track", &first.describe()),
            ("d", &crate::hms(out.duration)),
            ("dd", &format!("{dd:.1}")),
        ],
    ));
    if first.channels != job2.out_channels() || dd > allowed {
        bail!(t(
            "the output file does not look right (channels or duration): check it before using it"
        ));
    }
    let _ = fs::remove_file(centre);
    let _ = fs::remove_file(control_path(centre));
    progress.log(&format!(
        "✔ {}",
        tf("File written: {file}", &[("file", &output.display())])
    ));
    Ok(output)
}

/// Length of an excerpt in a file name: "45s", "2min", "1min30s".
fn length_name(seconds: f64) -> String {
    let s = seconds.round() as u64;
    match (s / 60, s % 60) {
        (0, s) => format!("{s}s"),
        (m, 0) => format!("{m}min"),
        (m, s) => format!("{m}min{s}s"),
    }
}

/// Name of the file of an excerpt, "<film>-voice-test-<length>", in the
/// folder and in the format of the output file.
fn excerpt_output(job: &Job, len: f64) -> PathBuf {
    let stem = job
        .input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "film".into());
    let ext = job
        .output
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_else(|| if job.info.has_video { "mkv" } else { "mka" }.into());
    let name = format!("{stem}-{}-{}.{ext}", t("voice-test"), length_name(len));
    job.output.with_file_name(name)
}

/// `path`, or "… (2)", "… (3)" when it exists: exporting an excerpt again
/// with other settings keeps the first one, to compare them.
fn free_name(path: PathBuf) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    std::iter::once(path.clone())
        .chain((2..).map(|n| path.with_file_name(format!("{stem} ({n}){ext}"))))
        .find(|p| !p.exists())
        .unwrap_or(path)
}

/// The stretch of the film for an excerpt asked at `t0`. With a picture, it
/// starts where the film can be cut without re-encoding it, up to a few
/// seconds earlier: what is listened to is then what is exported.
fn excerpt_range(job: &Job, t0: f64, len: f64) -> (Cut, f64) {
    let len = len.max(1.0).min(job.info.duration.max(1.0));
    let t0 = t0.clamp(0.0, (job.info.duration - len).max(0.0));
    let cut = if job.info.has_video {
        ffmpeg::cut_before(&job.input, t0)
    } else {
        Cut {
            start: t0,
            lead: 0.0,
        }
    };
    (cut, len)
}

/// The separated files for an excerpt: those of the whole film when they
/// are ready, else only the excerpt is separated (a minute or so).
fn excerpt_source(job: &Job, t0: f64, len: f64, progress: &Progress) -> Result<Source> {
    let work = job.work_dir();
    fs::create_dir_all(&work)
        .with_context(|| tf("cannot create {dir}", &[("dir", &work.display())]))?;
    if separated_on_time(job) {
        Ok(Source::whole(job))
    } else {
        separate_excerpt(job, t0, len, progress)
    }
}

/// Writes an excerpt of the film as the export would write the whole film
/// (picture, new track, other tracks), to try it on the real player.
/// Returns the file written.
pub fn export_excerpt(job: &Job, t0: f64, len: f64, progress: &Progress) -> Result<PathBuf> {
    let (cut, len) = excerpt_range(job, t0, len);
    let job = &Job {
        input: job.input.clone(),
        info: job.info.clone(),
        stream: job.stream.clone(),
        output: excerpt_output(job, len),
        settings: job.settings.clone(),
        tracks: job.tracks.clone(),
    };
    let output = free_name(writable_output(job, progress)?);
    progress.log(&tf(
        "Export of an excerpt: {start} to {end}.",
        &[
            ("start", &crate::hms(cut.start)),
            ("end", &crate::hms(cut.start + len)),
        ],
    ));
    let src = excerpt_source(job, cut.start, len, progress)?;
    let centre = job.work_dir().join("apercu_centre.f32");
    write_output(job, &src, output, &centre, Some((cut, len)), progress)
}

/// Renders an excerpt, original and processed, as WAV files to listen to.
/// Before the whole film is separated, only the excerpt is (a minute or so).
pub fn preview(job: &Job, t0: f64, len: f64, progress: &Progress) -> Result<(PathBuf, PathBuf)> {
    let (Cut { start: t0, .. }, len) = excerpt_range(job, t0, len);
    let src = excerpt_source(job, t0, len, progress)?;
    let work = job.work_dir();
    let centre = work.join("apercu_centre.f32");
    let orig = work.join("apercu_original.wav");
    let proc_ = work.join("apercu_traite.wav");
    ffmpeg::run(
        &[
            s("-ss"),
            format!("{t0:.3}"),
            s("-t"),
            format!("{len:.3}"),
            s("-i"),
            job.input.to_string_lossy().into(),
            s("-map"),
            format!("0:a:{}", job.stream.audio_index),
            s("-af"),
            s(ON_TIME),
            s("-c:a"),
            s("pcm_s16le"),
            orig.to_string_lossy().into(),
        ],
        len,
        progress,
        t("Original excerpt"),
    )?;
    render_centre(job, &src, &centre, Some((t0, len)), progress)?;
    let mut w = vec![
        s("-f"),
        s("f32le"),
        s("-ar"),
        s(job.sr()),
        s("-ac"),
        s(job.out_channels()),
    ];
    if !job.out_layout().is_empty() {
        w.extend([s("-ch_layout"), job.out_layout()]);
    }
    w.extend([
        s("-i"),
        s("pipe:0"),
        s("-c:a"),
        s("pcm_s16le"),
        proc_.to_string_lossy().into(),
    ]);
    mix(
        job,
        &src,
        &centre,
        Some((t0, len)),
        w,
        progress,
        t("Processed excerpt"),
    )?;
    let _ = fs::remove_file(&centre);
    let _ = fs::remove_file(control_path(&centre));
    Ok((orig, proc_))
}

pub fn clean(job: &Job) -> Result<()> {
    crate::work::clean_film(&job.work_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_variants_sit_next_to_the_fp32_model() {
        let m = Path::new("/opt/bv/bandit.onnx");
        assert_eq!(Precision::Fp32.model_file(m), m);
        assert_eq!(Precision::Auto.model_file(m), m);
        assert_eq!(
            Precision::Fp16.model_file(m),
            Path::new("/opt/bv/bandit-fp16.onnx")
        );
        assert_eq!(
            Precision::Fp16Gru32.model_file(m),
            Path::new("/opt/bv/bandit-fp16-gru32.onnx")
        );
        for p in Precision::ALL {
            assert_eq!(Precision::from_short(p.short()), Some(p));
        }
    }

    /// A film of 8 s whose 5.1 track starts 1 s after the picture and has a
    /// hole of 1 s, processed up to the export: the new track must have both.
    #[test]
    fn the_new_track_keeps_the_delay_and_the_holes_of_the_original() {
        if ffmpeg::check_tools().is_err() {
            eprintln!("ffmpeg not found: test skipped");
            return;
        }
        let dir = std::env::temp_dir().join(format!("bv-on-time-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let film = dir.join("film.mkv");
        let sound = "sine=frequency=1000:sample_rate=48000:duration=6,\
aselect='not(between(t,3,4))',pan=5.1|FL=c0|FR=c0|FC=c0|LFE=0*c0|BL=c0|BR=c0";
        let made = ffmpeg::command("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi"])
            .args(["-i", "testsrc2=size=160x90:rate=25:duration=8"])
            .args(["-itsoffset", "1", "-f", "lavfi", "-i", sound])
            .args(["-map", "0", "-map", "1"])
            .args(["-c:v", "mpeg4", "-c:a", "pcm_s16le"])
            .arg(&film)
            .status()
            .unwrap();
        assert!(made.success());

        let info = ffmpeg::probe(&film).unwrap();
        let job = Job {
            input: film,
            stream: info.audio[0].clone(),
            info,
            output: dir.join("out.mkv"),
            settings: Settings {
                work_dir: dir.join("work"),
                raise_quiet: 40.0,
                ..Default::default()
            },
            tracks: Vec::new(),
        };
        let progress = Progress::default();
        let work = job.work_dir();
        let files = SepFiles::in_dir(&work);
        // In place of the model: everything is voice.
        let separated = || {
            fs::copy(&files.input, &files.speech).unwrap();
            let silence = vec![0; fs::metadata(&files.input).unwrap().len() as usize];
            fs::write(&files.rest, silence).unwrap();
            fs::write(&files.done, b"ok").unwrap();
        };
        extract_centre(&job, &progress).unwrap();
        separated();

        // Work files of an earlier version: kept when the sound is the same,
        // separated again when it was out of step.
        fs::write(work.join("extraction.ok"), b"ok").unwrap();
        assert!(!separated_on_time(&job));
        extract_centre(&job, &progress).unwrap();
        assert!(separated_on_time(&job));
        let centre = fs::read(&files.input).unwrap();
        fs::write(&files.input, &centre[MODEL_SR as usize * 4..]).unwrap();
        fs::write(work.join("extraction.ok"), b"ok").unwrap();
        extract_centre(&job, &progress).unwrap();
        assert!(!files.done.exists() && !files.speech.exists());
        assert!(fs::read(&files.input).unwrap() == centre);
        separated();

        let output = export(&job, &progress).unwrap();
        let raw = ffmpeg::command("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(&output)
            .args(["-map", "0:a:0", "-af", ON_TIME, "-f", "f32le", "pipe:1"])
            .output()
            .unwrap()
            .stdout;
        // Loudest sample of each channel in the middle of each second.
        let samples: Vec<f32> = raw
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        for (second, heard) in [false, true, true, true, false, true, true]
            .into_iter()
            .enumerate()
        {
            for channel in [0, 2, 5] {
                let at = second * 48000 + 4800;
                let peak = samples[at * 6..(at + 38400) * 6]
                    .iter()
                    .skip(channel)
                    .step_by(6)
                    .fold(0f32, |m, x| m.max(x.abs()));
                assert_eq!(peak > 0.01, heard, "second {second}, channel {channel}");
            }
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A track whose times run 4 % slower than its samples (25/24, stretched
    /// without re-encoding): in step to the end, and without cuts.
    #[test]
    fn a_stretched_track_is_followed_without_cuts() {
        if ffmpeg::check_tools().is_err() {
            eprintln!("ffmpeg not found: test skipped");
            return;
        }
        let file = std::env::temp_dir().join(format!("bv-stretched-{}.mka", std::process::id()));
        let made = ffmpeg::command("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi"])
            .args(["-i", "sine=frequency=1000:sample_rate=48000:duration=24"])
            .args(["-c:a", "ac3", "-bsf:a", "setts=ts=TS*25/24"])
            .arg(&file)
            .status()
            .unwrap();
        assert!(made.success());
        let raw = ffmpeg::command("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(&file)
            .args(["-af", ON_TIME, "-f", "f32le", "pipe:1"])
            .output()
            .unwrap()
            .stdout;
        fs::remove_file(&file).unwrap();
        let samples: Vec<f32> = raw
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        let length = samples.len() as f64 / 48000.0;
        assert!((length - 25.0).abs() < 0.1, "{length} s");
        // Each 5 ms holds five periods of the tone: none is quiet.
        let peak = |c: &[f32]| c.iter().fold(0f32, |m, x| m.max(x.abs()));
        let whole = peak(&samples);
        let middle = &samples[48000..24 * 48000];
        assert!(middle.chunks_exact(240).all(|c| peak(c) > 0.8 * whole));
    }

    #[test]
    fn clarity_eq_does_not_delay_the_voice() {
        // firequalizer's delay must be cut off right after it (see centre_inputs).
        let g = centre_graph(&Settings::default(), 48000, 3, (0.0, 0.0));
        let eq = g.find("firequalizer").expect("EQ on by default");
        assert!(g[eq..].split_once(',').is_some());
        assert!(g[eq..].contains(":zero_phase=on,atrim=start=0,"));
    }

    #[test]
    fn upmix_builds_six_channels_from_stereo_and_mono() {
        for ch in [1, 2] {
            let g = upmix_graph(ch, 48000);
            assert!(g.contains("[s][v]amerge=inputs=2,pan=5.1|"));
            assert!(g.ends_with("[up]"));
            // The voice leaves the front channels for the Centre.
            let front = if ch == 1 {
                "FL=0.707*c0-0.707*c1"
            } else {
                "FL=c0-c2"
            };
            assert!(g.contains(front), "{g}");
        }
        let st = AudioStream {
            audio_index: 0,
            codec: "aac".into(),
            channels: 2,
            layout: "stereo".into(),
            sample_rate: 48000,
            bit_rate: 128_000,
            language: String::new(),
            title: String::new(),
        };
        assert!(st.usable() && st.is_upmix());
        assert_eq!(st.out_layout(6), "5.1");
    }

    #[test]
    fn ducking_listens_to_the_voice_without_the_ambiance() {
        let set = Settings::default();
        let g = centre_graph_with_control(&set, 48000, (3.0, 2.0));
        let (centre, control) = g.split_once("[out];").unwrap();
        // The ambiance [r] is mixed into the Centre only.
        assert!(centre.contains("[v][r]amerge"));
        assert!(!control.contains("[r]"));
        // Both branches get the same loudness chain.
        let chain = voice_chain(&set, 3, (3.0, 2.0));
        assert!(control.starts_with(&format!("[vc]anull{chain}[ctl]")));
        assert!(centre.ends_with(&chain));
        assert_eq!(
            control_path(Path::new("/w/c.f32")),
            Path::new("/w/c.voix.f32")
        );
    }

    #[test]
    fn safe_file_name_keeps_what_every_system_accepts() {
        assert_eq!(
            safe_file_name("John Wick : Chapitre 4 (2023) [voix+].mkv"),
            "John Wick _ Chapitre 4 (2023) [voix+].mkv"
        );
        assert_eq!(safe_file_name("a/b\\c?.mkv"), "a_b_c_.mkv");
        assert_eq!(safe_file_name(" . "), "film [voices+].mkv");
    }

    #[test]
    fn excerpt_files_are_named_after_the_film_and_the_length() {
        for (seconds, name) in [(45.0, "45s"), (120.0, "2min"), (90.0, "1min30s")] {
            assert_eq!(length_name(seconds), name);
        }
        let mut job = Job {
            input: "/films/John.Wick.2014.mp4".into(),
            info: MediaInfo {
                has_video: true,
                ..Default::default()
            },
            stream: AudioStream::default(),
            output: "/out/John Wick.mkv".into(),
            settings: Settings::default(),
            tracks: Vec::new(),
        };
        assert_eq!(
            excerpt_output(&job, 30.0),
            Path::new("/out/John.Wick.2014-voice-test-30s.mkv")
        );
        job.output = "/out/film".into();
        assert_eq!(
            excerpt_output(&job, 90.0),
            Path::new("/out/John.Wick.2014-voice-test-1min30s.mkv")
        );
    }

    #[test]
    fn channels_are_mixed_without_losing_the_voice() {
        let track = |channels| AudioStream {
            channels,
            layout: "7.1".into(),
            ..Default::default()
        };
        // What each channel written receives from one processed channel.
        let from = |source, outputs, c: usize| -> Vec<f32> {
            let s = track(source);
            let m = Mixer::new(&s, outputs);
            assert_eq!(m.outputs(), outputs);
            let mut frame = vec![0.0; s.work_channels()];
            frame[c] = 1.0;
            (0..outputs)
                .map(|o| (m.output(o, &frame) * 100.0).round() / 100.0)
                .collect()
        };
        for (source, outputs) in [(6, 6), (2, 6), (1, 6), (8, 8)] {
            assert!(!Mixer::new(&track(source), outputs).adds());
            for c in 0..outputs {
                let mut only = vec![0.0; outputs];
                only[c] = 1.0;
                assert_eq!(from(source, outputs, c), only);
            }
        }
        // The Centre goes to both sides, as loud as alone (3 dB lower twice).
        for source in [1, 2, 6, 8] {
            assert_eq!(from(source, 2, 2), [0.71, 0.71]);
            assert_eq!(from(source, 1, 2), [1.0]);
            assert_eq!(from(source, 2, 3), [0.0, 0.0]);
        }
        assert_eq!(from(6, 2, 4), [0.71, 0.0]);
        assert_eq!(from(8, 2, 7), [0.0, 0.71]);
        assert_eq!(from(2, 2, 4), [0.0, 0.0]);
        // The rears of 5.1 and 7.1.
        assert_eq!(from(6, 8, 5), [0., 0., 0., 0., 0., 0.71, 0., 0.71]);
        assert!(!Mixer::new(&track(6), 8).adds());
        assert_eq!(from(8, 6, 6), [0., 0., 0., 0., 0.71, 0.]);
    }

    #[test]
    fn exporting_an_excerpt_again_keeps_the_first_one() {
        let dir = std::env::temp_dir().join(format!("bv-free-name-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.b-voice-test-30s.mkv");
        assert_eq!(free_name(file.clone()), file);
        fs::write(&file, b"").unwrap();
        let second = dir.join("a.b-voice-test-30s (2).mkv");
        assert_eq!(free_name(file.clone()), second);
        fs::write(&second, b"").unwrap();
        assert_eq!(free_name(file), dir.join("a.b-voice-test-30s (3).mkv"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn export_puts_our_track_and_the_forced_subtitles_first() {
        let sub = |index, language: &str, forced| ffmpeg::SubtitleStream {
            index,
            language: language.into(),
            forced,
            ..Default::default()
        };
        let audio = |audio_index| AudioStream {
            audio_index,
            channels: 6,
            sample_rate: 48000,
            ..Default::default()
        };
        let mut job = Job {
            input: "film.mkv".into(),
            info: MediaInfo {
                has_video: true,
                has_extras: true,
                audio: vec![audio(0), audio(1)],
                subtitles: vec![
                    sub(0, "eng", false),
                    sub(1, "fre", false),
                    sub(2, "fre", true),
                ],
                ..Default::default()
            },
            stream: audio(1),
            output: "out.mkv".into(),
            settings: Settings::default(),
            tracks: Vec::new(),
        };
        let maps = |job: &Job, language: &str| -> Vec<String> {
            let a = writer_for_export(job, language, None);
            a.windows(2)
                .filter(|w| w[0] == "-map")
                .map(|w| w[1].clone())
                .collect()
        };
        let all = [
            "0:V?", "1:a", "3:a:0", "4:a:1", "2:v?", "-2:V?", "2:s:2", "2:s:0", "2:s:1", "2:t?",
        ];
        assert_eq!(maps(&job, "fr"), all);
        let args = writer_for_export(&job, "fr", None).join(" ");
        assert!(args.contains("-disposition:a:0 default -disposition:a:1 0 -disposition:a:2 0"));
        assert!(args.contains(
            "-disposition:s:0 +default+forced -disposition:s:1 -default -disposition:s:2 -default"
        ));
        job.settings.keep_other_subtitles = false;
        assert_eq!(
            maps(&job, "fr"),
            [
                "0:V?", "1:a", "3:a:0", "4:a:1", "2:v?", "-2:V?", "2:s:2", "2:t?"
            ]
        );
        // Nothing forced in this language, or not asked: nothing is removed.
        let untouched = [
            "0:V?", "1:a", "3:a:0", "4:a:1", "2:v?", "-2:V?", "2:s:0", "2:s:1", "2:s:2", "2:t?",
        ];
        assert_eq!(maps(&job, "de"), untouched);
        job.settings.forced_subtitles = false;
        assert_eq!(maps(&job, "fr"), untouched);
        let args = writer_for_export(&job, "fr", None).join(" ");
        assert!(!args.contains("-disposition:s") && !args.contains("-c:s"));
        // The text subtitles of MP4 are converted for Matroska.
        job.info.subtitles[1].codec = "mov_text".into();
        let args = writer_for_export(&job, "fr", None).join(" ");
        assert!(args.contains("-c:s:1 srt") && !args.contains("-c:s:0"));
        // Without subtitles or attached files, or without the original audio.
        let mut plain = Job {
            input: job.input.clone(),
            info: MediaInfo {
                has_extras: false,
                subtitles: vec![],
                ..job.info.clone()
            },
            stream: job.stream.clone(),
            output: job.output.clone(),
            settings: job.settings.clone(),
            tracks: Vec::new(),
        };
        assert_eq!(maps(&plain, "fr"), ["0:V?", "1:a", "2:a:0", "3:a:1"]);
        plain.settings.keep_original_audio = false;
        assert_eq!(maps(&plain, "fr"), ["0:V?", "1:a"]);
        // An excerpt: all the openings of the film are cut at the same place, and
        // the new track is moved by the difference.
        let cut = Cut {
            start: 60.0,
            lead: 0.15,
        };
        let args = writer_for_export(&job, "fr", Some((cut, 30.0))).join(" ");
        assert_eq!(args.matches("-ss 60.150 -t 29.850 -i film.mkv").count(), 4);
        assert!(args.contains("-itsoffset -0.150 -f f32le"));
        // MP4: text subtitles only, no attached file, no audio it cannot hold.
        job.settings.forced_subtitles = true;
        job.output = "out.mp4".into();
        job.info.video_codec = "hevc".into();
        job.info.audio[0].codec = "truehd".into();
        job.info.audio[1].codec = "ac3".into();
        job.info.subtitles[0].codec = "subrip".into();
        job.info.subtitles[2].codec = "hdmv_pgs_subtitle".into();
        assert_eq!(
            maps(&job, "fr"),
            ["0:V?", "1:a", "3:a:1", "2:v?", "-2:V?", "2:s:0", "2:s:1"]
        );
        let args = writer_for_export(&job, "fr", None).join(" ");
        assert!(args.contains("-c:s:0 mov_text") && !args.contains("-c:s:1"));
        assert!(args.contains("-tag:v:0 hvc1") && !args.contains("+forced"));
        job.output = "out.mov".into();
        let args = writer_for_export(&job, "fr", None).join(" ");
        assert!(args.contains("-metadata:s:s:1 language=fra"));
        // Sound formats: the new track alone.
        job.output = "out.mp3".into();
        assert_eq!(maps(&job, "fr"), ["1:a"]);
    }

    #[test]
    fn eq_filter_stays_short_enough_for_recent_ffmpeg() {
        let set = Settings::default();
        for sr in [44100, 48000, 96000] {
            let f = eq_filter(&set.eq_points, 100.0, sr);
            let n = f.matches("entry(").count();
            assert!(n > 20 && n <= 80, "{n} entries at {sr} Hz");
        }
    }
}
