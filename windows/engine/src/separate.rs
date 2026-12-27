//! Voice separation with the Bandit Plus model (ONNX), streamed over a raw
//! mono f32 file at 44.1 kHz, with the same chunking, fades and edge padding
//! as Music-Source-Separation-Training's `demix`. Resumable.

use crate::Progress;
use crate::i18n::{t, tf};
use crate::stft::{N_FREQ, Stft};
use anyhow::{Context, Result, anyhow, bail};
use ort::session::Session;
use ort::value::TensorRef;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub const MODEL_SR: u32 = 44100;
pub const CHUNK: usize = 264_600;
/// Changes with what is computed: a separation begun by an older version starts
/// again, so that a film sounds the same from beginning to end.
const STATE_MAGIC: u32 = 0x4256_3532; // "BV52"

/// Which device the model ended up running on.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Device {
    pub label: String,
    pub gpu: bool,
    /// Why the graphics card could not be used (empty otherwise).
    pub reason: String,
}

static ENV: std::sync::OnceLock<ort::environment::Environment> = std::sync::OnceLock::new();
/// Warnings printed by ONNX Runtime (e.g. nodes left on the CPU), shown in the log.
static ORT_WARNINGS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Takes the ONNX Runtime warnings collected since the last call.
pub fn take_ort_warnings() -> Vec<String> {
    std::mem::take(&mut *ORT_WARNINGS.lock().unwrap())
}

/// Same, after the error `reported` was written in the log: ONNX Runtime
/// also sends its errors as warnings, and they are not repeated.
pub fn take_ort_warnings_besides(reported: &str) -> Vec<String> {
    let mut warnings = take_ort_warnings();
    warnings.retain(|w| w != unreadable_message() && !w.contains(reported));
    warnings
}

/// Shown for a message whose text is lost: `ort` gives "<decode error>" when
/// a message is not in UTF-8, which happens on Windows with the texts of the
/// system that have accents.
fn unreadable_message() -> &'static str {
    t("ONNX Runtime sent a message in an unreadable encoding.")
}

/// The line of the log for a message of ONNX Runtime.
fn ort_warning(msg: &str) -> String {
    if msg == "<decode error>" {
        return unreadable_message().to_string();
    }
    let msg = readable_ort_error(msg);
    format!("ONNX Runtime : {msg}")
}

/// An error of ONNX Runtime, as an error to show.
fn ort_error(e: impl std::fmt::Display) -> anyhow::Error {
    anyhow!(readable_ort_error(&e.to_string()))
}

/// Makes the DirectML errors readable. They look like
/// "...\\DmlGraphFusionHelper.cpp(588)\\onnxruntime.dll!00007FFB8D13FA2F:
/// (caller: 00007FFB8D117C07) Exception(1) tid(2be4) 80070057 The parameter
/// is incorrect.", where the accents of the text of Windows are lost. The
/// text is asked again from Windows with the code, and the code and the
/// source line are kept to look the error up:
/// "The parameter is incorrect (0x80070057, DmlGraphFusionHelper.cpp:588)".
/// Any other message is returned as it is.
fn readable_ort_error(msg: &str) -> String {
    describe_hresult(msg, system_text).unwrap_or_else(|| msg.trim().to_string())
}

fn describe_hresult(msg: &str, text_of: impl Fn(u32) -> Option<String>) -> Option<String> {
    let (before, after) = msg.split_once(" tid(")?;
    let (_, after) = after.split_once(") ")?;
    let digits = after.get(..8)?;
    let code = u32::from_str_radix(digits, 16).ok()?;
    let mut details = format!("0x{code:08X}");
    // "E:\\...\\File.cpp(588)\\module.dll!address": the file and its line.
    if let Some((path, rest)) = before.split_once(".cpp(")
        && let Some((line, _)) = rest.split_once(')')
    {
        let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
        details = format!("{details}, {file}.cpp:{line}");
    }
    let text = text_of(code).unwrap_or_else(|| after[8..].trim().to_string());
    let text = text.trim().trim_end_matches('.');
    Some(if text.is_empty() {
        details
    } else {
        format!("{text} ({details})")
    })
}

/// The text of Windows for an error code, in Unicode.
#[cfg(windows)]
fn system_text(code: u32) -> Option<String> {
    let text = std::io::Error::from_raw_os_error(code as i32).to_string();
    // The standard library adds " (os error N)", and gives "OS Error N
    // (FormatMessageW() returned error ...)" for a code without a text.
    let (text, _) = text.rsplit_once(" (os error ")?;
    (!text.contains("FormatMessageW()")).then(|| text.to_string())
}

#[cfg(not(windows))]
fn system_text(_code: u32) -> Option<String> {
    None
}

/// Whether the graphics card or its driver refused the model itself:
/// invalid parameter (E_INVALIDARG) or unsupported operation
/// (DXGI_ERROR_UNSUPPORTED), and not, for example, a lack of memory.
pub fn is_incompatible(err: &str) -> bool {
    ["0x80070057", "0x887A0004"].iter().any(|c| err.contains(c))
}

pub fn ort_init(dylib: &Path) -> Result<()> {
    let env = ort::init_from(dylib)
        .map_err(|e| {
            anyhow!(
                "{}",
                tf(
                    "ONNX Runtime missing or invalid ({file}): {err}",
                    &[("file", &dylib.display()), ("err", &e)]
                )
            )
        })?
        .with_name("boost-voices")
        .with_logger(std::sync::Arc::new(
            |level: ort::logging::LogLevel, _cat: &str, _id: &str, _loc: &str, msg: &str| {
                if matches!(
                    level,
                    ort::logging::LogLevel::Warning
                        | ort::logging::LogLevel::Error
                        | ort::logging::LogLevel::Fatal
                ) {
                    ORT_WARNINGS.lock().unwrap().push(ort_warning(msg));
                }
            },
        ))
        .build()
        .map_err(|e| anyhow!("ONNX Runtime : {e}"))?;
    let _ = ENV.set(env);
    Ok(())
}

fn builder() -> Result<ort::session::builder::SessionBuilder> {
    let env = ENV
        .get()
        .ok_or_else(|| anyhow!(t("ONNX Runtime is not initialised")))?;
    Session::builder(env).map_err(|e| anyhow!("ONNX Runtime : {e}"))
}

/// Linux: loads the CUDA 12 / cuDNN 9 libraries ONNX Runtime needs from the
/// usual places, including a Python environment with PyTorch (pip "nvidia-*"
/// packages), so that no system-wide CUDA install is required.
#[cfg(not(windows))]
fn preload_cuda() -> Vec<String> {
    const LIBS: &[&str] = &[
        "libcudart.so.12",
        "libcublasLt.so.12",
        "libcublas.so.12",
        "libcurand.so.10",
        "libcufft.so.11",
        "libcudnn_graph.so.9",
        "libcudnn_ops.so.9",
        "libcudnn_heuristic.so.9",
        "libcudnn_adv.so.9",
        "libcudnn_cnn.so.9",
        "libcudnn_engines_precompiled.so.9",
        "libcudnn_engines_runtime_compiled.so.9",
        "libcudnn.so.9",
    ];
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(v) = std::env::var_os("BOOST_VOICES_CUDA_DIRS") {
        dirs.extend(std::env::split_paths(&v));
    }
    if let Some(d) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
    {
        dirs.push(d.join("cuda"));
        dirs.push(d);
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let mut sites: Vec<PathBuf> = Vec::new();
    for venv in [
        // Environment suggested by the README for the CUDA libraries.
        home.join(".local/share/boost-voices/cuda/lib"),
        home.join(".audacity-data/voix-centre/venv/lib"),
        home.join(".local/lib"),
    ] {
        if let Ok(rd) = fs::read_dir(&venv) {
            for e in rd.flatten() {
                sites.push(e.path().join("site-packages/nvidia"));
            }
        }
    }
    for site in sites {
        if let Ok(rd) = fs::read_dir(&site) {
            for e in rd.flatten() {
                dirs.push(e.path().join("lib"));
            }
        }
    }
    dirs.push("/usr/local/cuda/lib64".into());
    dirs.push("/usr/lib/x86_64-linux-gnu".into());
    let mut missing = Vec::new();
    for lib in LIBS {
        match dirs.iter().map(|d| d.join(lib)).find(|p| p.exists()) {
            Some(p) => {
                let _ = ort::util::preload_dylib(&p);
            }
            None => missing.push(lib.to_string()),
        }
    }
    missing
}

/// Opens the model, on the GPU when possible, otherwise on the CPU.
pub fn open_model(model: &Path, use_gpu: bool) -> Result<(Session, Device)> {
    if !model.exists() {
        bail!(tf("model not found: {file}", &[("file", &model.display())]));
    }
    let mut gpu_err = String::new();
    if use_gpu {
        let attempt = (|| -> Result<Session> {
            #[cfg(windows)]
            let b = builder()?
                .with_memory_pattern(false)
                .map_err(ort_error)?
                .with_parallel_execution(false)
                .map_err(ort_error)?
                .with_execution_providers([ort::ep::DirectML::default().build().error_on_failure()])
                .map_err(ort_error)?;
            #[cfg(not(windows))]
            {
                let missing = preload_cuda();
                if !missing.is_empty() {
                    bail!(tf(
                        "CUDA 12 / cuDNN 9 libraries not found ({libs})",
                        &[("libs", &missing.join(", "))]
                    ));
                }
            }
            // The graph runs almost entirely on the GPU: a couple of CPU
            // threads that do not spin are enough and leave the cores to the
            // STFT and file work done alongside.
            #[cfg(not(windows))]
            let b = builder()?
                .with_intra_threads(2)
                .map_err(ort_error)?
                .with_intra_op_spinning(false)
                .map_err(ort_error)?
                .with_execution_providers([ort::ep::CUDA::default()
                    .with_conv_max_workspace(true)
                    .build()
                    .error_on_failure()])
                .map_err(ort_error)?;
            let mut b = b;
            b.commit_from_file(model).map_err(ort_error)
        })();
        match attempt {
            Ok(s) => {
                let label = if cfg!(windows) {
                    t("graphics card (DirectML)")
                } else {
                    t("graphics card (CUDA)")
                };
                return Ok((
                    s,
                    Device {
                        label: label.into(),
                        gpu: true,
                        reason: String::new(),
                    },
                ));
            }
            Err(e) => gpu_err = format!("{e}"),
        }
    }
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let mut b = builder()?.with_intra_threads(threads).map_err(ort_error)?;
    let s = b.commit_from_file(model).map_err(ort_error)?;
    let label = if gpu_err.is_empty() {
        t("processor (slow)").to_string()
    } else {
        tf(
            "processor (slow); graphics card unavailable: {err}",
            &[("err", &gpu_err)],
        )
    };
    Ok((
        s,
        Device {
            label,
            gpu: false,
            reason: gpu_err,
        },
    ))
}

/// Number of model runs needed for `files.input` (same arithmetic as `separate`).
pub fn chunk_count(files: &SepFiles, overlap: usize) -> Result<usize> {
    let overlap = overlap.clamp(1, 8);
    let n = (fs::metadata(&files.input)
        .context(t("extracted Centre channel not found"))?
        .len()
        / 4) as usize;
    let step = CHUNK / overlap;
    let border = CHUNK - step;
    let pb = if n > 2 * border { border } else { 0 };
    Ok((n + 2 * pb).div_ceil(step))
}

/// Seconds the model takes for one chunk: the fastest of `runs` timed runs,
/// after one warm-up run (which also lets cuDNN choose its algorithms).
pub fn time_one_chunk(session: &mut Session, runs: usize) -> Result<f64> {
    let t = Stft::n_frames(CHUNK);
    let spec = vec![0.0f32; N_FREQ * t * 2];
    let mut best = f64::MAX;
    for k in 0..=runs.max(1) {
        let t0 = std::time::Instant::now();
        session
            .run(ort::inputs!["spec" => TensorRef::from_array_view(([1usize, 1, N_FREQ, t, 2], &spec[..]))?])
            .map_err(|e| anyhow!(tf("model: {err}", &[("err", &ort_error(e))])))?;
        if k > 0 {
            best = best.min(t0.elapsed().as_secs_f64());
        }
    }
    Ok(best)
}

/// Name of the graphics card(s), when the system tells it simply (Linux
/// NVIDIA driver); empty otherwise. Part of the key of the speed test.
pub fn gpu_name() -> String {
    let mut names = Vec::new();
    if let Ok(rd) = fs::read_dir("/proc/driver/nvidia/gpus") {
        for e in rd.flatten() {
            if let Ok(info) = fs::read_to_string(e.path().join("information")) {
                if let Some(l) = info.lines().find(|l| l.starts_with("Model:")) {
                    names.push(l["Model:".len()..].trim().to_string());
                }
            }
        }
    }
    names.sort();
    names.join(" + ")
}

pub struct SepFiles {
    pub input: PathBuf,  // raw f32 mono 44.1 kHz
    pub speech: PathBuf, // raw f32 mono 44.1 kHz
    pub rest: PathBuf,   // music + effects, raw f32 mono 44.1 kHz
    pub state: PathBuf,
    pub done: PathBuf,
}

impl SepFiles {
    pub fn in_dir(dir: &Path) -> Self {
        SepFiles {
            input: dir.join("centre_44k.f32"),
            speech: dir.join("voix_44k.f32"),
            rest: dir.join("ambiance_44k.f32"),
            state: dir.join("separation.state"),
            done: dir.join("separation.ok"),
        }
    }
}

struct Padded {
    file: File,
    n: usize,
    pb: usize,
}

impl Padded {
    fn len(&self) -> usize {
        self.n + 2 * self.pb
    }
    fn map(&self, p: usize) -> usize {
        let q = p as isize - self.pb as isize;
        let n = self.n as isize;
        let q = if q < 0 {
            -q
        } else if q >= n {
            2 * (n - 1) - q
        } else {
            q
        };
        q.clamp(0, n - 1) as usize
    }
    /// Reads padded samples [start, start+count).
    fn read(&mut self, start: usize, count: usize) -> Result<Vec<f32>> {
        let idx: Vec<usize> = (start..start + count).map(|p| self.map(p)).collect();
        let lo = *idx.iter().min().unwrap();
        let hi = *idx.iter().max().unwrap();
        let mut raw = vec![0u8; (hi - lo + 1) * 4];
        self.file.seek(SeekFrom::Start(lo as u64 * 4))?;
        self.file.read_exact(&mut raw)?;
        Ok(idx
            .iter()
            .map(|&q| {
                let o = (q - lo) * 4;
                f32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]])
            })
            .collect())
    }
}

fn write_f32(f: &mut File, v: &[f32]) -> Result<()> {
    let mut b = Vec::with_capacity(v.len() * 4);
    for x in v {
        b.extend_from_slice(&x.to_le_bytes());
    }
    f.write_all(&b)?;
    Ok(())
}

/// Level given to each block before the model, in dBFS (RMS), and the most it
/// is raised for that.
const MODEL_LEVEL_DB: f32 = 6.0;
const MODEL_MAX_GAIN_DB: f32 = 50.0;

/// What a block is multiplied by before the model, and its result divided by.
/// The model finds no voice at all in quiet sound: whispers, and even ordinary
/// dialogue of a film with a low level, went whole into the ambiance. Nothing
/// is lost at a higher level, and loud sound comes out the same. Above 0 dBFS so
/// that a whisper is still found next to a shout in the same block (nothing
/// clips: these are floating-point numbers), but not much more, because the
/// squares summed in the fp16 variants must stay below 65504.
fn model_gain(block: &[f32]) -> f32 {
    let power = block.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / block.len().max(1) as f64;
    let level = 10.0 * power.max(1e-20).log10() as f32;
    crate::dsp::db((MODEL_LEVEL_DB - level).clamp(0.0, MODEL_MAX_GAIN_DB))
}

struct State {
    next: usize,
    written: usize,
    acc: Vec<f32>, // [speech C][rest C][counter C]
}

fn save_state(path: &Path, n: usize, overlap: usize, st: &State) -> Result<()> {
    let mut b = Vec::new();
    for v in [
        STATE_MAGIC as u64,
        n as u64,
        overlap as u64,
        st.next as u64,
        st.written as u64,
    ] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for x in &st.acc {
        b.extend_from_slice(&x.to_le_bytes());
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, &b)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn load_state(path: &Path, n: usize, overlap: usize) -> Option<State> {
    let b = fs::read(path).ok()?;
    if b.len() != 40 + 3 * CHUNK * 4 {
        return None;
    }
    let u = |i: usize| u64::from_le_bytes(b[i * 8..i * 8 + 8].try_into().unwrap()) as usize;
    if u(0) != STATE_MAGIC as usize || u(1) != n || u(2) != overlap {
        return None;
    }
    let acc = b[40..]
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    Some(State {
        next: u(3),
        written: u(4),
        acc,
    })
}

/// Separates `files.input` into `files.speech` and `files.rest`.
/// `overlap` is 4 (as the original tool) or 2 (twice as fast).
pub fn separate(
    session: &mut Session,
    files: &SepFiles,
    overlap: usize,
    progress: &Progress,
) -> Result<()> {
    if files.done.exists() {
        progress.log(t("Separation already done: reused."));
        return Ok(());
    }
    let overlap = overlap.clamp(1, 8);
    let n = (fs::metadata(&files.input)
        .context(t("extracted Centre channel not found"))?
        .len()
        / 4) as usize;
    if n == 0 {
        bail!(t("the extracted Centre channel is empty"));
    }
    let step = CHUNK / overlap;
    let border = CHUNK - step;
    let fade = CHUNK / 10;
    let pb = if n > 2 * border { border } else { 0 };
    let mut src = Padded {
        file: File::open(&files.input)?,
        n,
        pb,
    };
    let np = src.len();

    let mut st = match load_state(&files.state, n, overlap) {
        Some(s) => {
            progress.log(&tf(
                "Resuming the separation at {pc} %.",
                &[("pc", &format!("{:.0}", 100.0 * s.next as f64 / np as f64))],
            ));
            s
        }
        None => State {
            next: 0,
            written: 0,
            acc: vec![0.0; 3 * CHUNK],
        },
    };
    let open = |p: &Path, len: usize| -> Result<File> {
        let f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(p)?;
        f.set_len(len as u64 * 4)?;
        let mut f = f;
        f.seek(SeekFrom::End(0))?;
        Ok(f)
    };
    let mut out_s = open(&files.speech, st.written)?;
    let mut out_r = open(&files.rest, st.written)?;

    let window: Vec<f32> = (0..CHUNK)
        .map(|j| {
            if fade > 1 && j < fade {
                j as f32 / (fade - 1) as f32
            } else if fade > 1 && j >= CHUNK - fade {
                (CHUNK - 1 - j) as f32 / (fade - 1) as f32
            } else {
                1.0
            }
        })
        .collect();
    let stft = Stft::new();
    let nt = Stft::n_frames(CHUNK);
    let plane = N_FREQ * nt * 2;
    let total_chunks = np.div_ceil(step);
    let started = std::time::Instant::now();
    let first_chunk = st.next / step;
    let mut since_save = 0;
    let mut model_secs = 0.0f64;
    let mut prep_secs = 0.0f64;
    let mut done_here = 0usize;

    // Emits finalized padded positions [st.next, upto) from the accumulator front.
    let emit = |st: &mut State, upto: usize, out_s: &mut File, out_r: &mut File| -> Result<()> {
        let cnt = upto - st.next;
        let mut vs = Vec::with_capacity(cnt);
        let mut vr = Vec::with_capacity(cnt);
        for j in 0..cnt {
            let p = st.next + j;
            if p < pb || p >= pb + n {
                continue;
            }
            let c = st.acc[2 * CHUNK + j];
            let (a, b) = if c > 0.0 {
                (st.acc[j] / c, st.acc[CHUNK + j] / c)
            } else {
                (0.0, 0.0)
            };
            vs.push(if a.is_finite() { a } else { 0.0 });
            vr.push(if b.is_finite() { b } else { 0.0 });
        }
        write_f32(out_s, &vs)?;
        write_f32(out_r, &vr)?;
        st.written += vs.len();
        for k in 0..3 {
            let buf = &mut st.acc[k * CHUNK..(k + 1) * CHUNK];
            buf.copy_within(cnt.., 0);
            buf[CHUNK - cnt..].fill(0.0);
        }
        st.next = upto;
        Ok(())
    };

    // Reads chunk at padded position i (reflect-padding the tail) and returns
    // its spectrum, with the gain given to it.
    let mut prepare = |i: usize| -> Result<(Vec<f32>, f32)> {
        let len = (np - i).min(CHUNK);
        let mut part = src.read(i, len)?;
        if len < CHUNK {
            let reflect = len > CHUNK / 2;
            for j in len..CHUNK {
                let v = if reflect {
                    part[2 * (len - 1) - j]
                } else {
                    0.0
                };
                part.push(v);
            }
        }
        let gain = model_gain(&part);
        part.iter_mut().for_each(|x| *x *= gain);
        Ok((stft.forward(&part), gain))
    };

    // The model runs on its own thread, so that reading, STFT, inverse STFT
    // and writing of the neighbouring chunks happen while the GPU computes.
    let (to_model, model_in) = std::sync::mpsc::sync_channel::<(Vec<f32>, f32)>(1);
    let (model_out, from_model) = std::sync::mpsc::sync_channel::<Result<(Vec<f32>, f32, f64)>>(1);
    std::thread::scope(|scope| -> Result<()> {
        // Owned here so that both ends are dropped on any early return
        // (stop, error), which ends the model thread instead of blocking it.
        let to_model = to_model;
        let from_model = from_model;
        let session = &mut *session;
        scope.spawn(move || {
            for (spec, gain) in model_in {
                let t0 = std::time::Instant::now();
                let r = (|| -> Result<Vec<f32>> {
                    let tensor =
                        TensorRef::from_array_view(([1usize, 1, N_FREQ, nt, 2], &spec[..]))?;
                    let outputs = session
                        .run(ort::inputs!["spec" => tensor])
                        .map_err(|e| anyhow!(tf("model: {err}", &[("err", &ort_error(e))])))?;
                    let (_, y) = outputs["stems"]
                        .try_extract_tensor::<f32>()
                        .map_err(|e| anyhow!(tf("model: {err}", &[("err", &ort_error(e))])))?;
                    if y.len() != 3 * plane {
                        bail!(tf(
                            "unexpected model output ({n} values)",
                            &[("n", &y.len())]
                        ));
                    }
                    Ok(y.to_vec())
                })();
                let r = r.map(|y| (y, gain, t0.elapsed().as_secs_f64()));
                if model_out.send(r).is_err() {
                    break;
                }
            }
        });

        let mut queued = st.next; // padded position of the next chunk to send
        let tp = std::time::Instant::now();
        if queued < np {
            to_model.send(prepare(queued)?).ok();
            queued += step;
        }
        prep_secs += tp.elapsed().as_secs_f64();
        while st.next < np {
            if progress.cancelled() {
                out_s.flush()?;
                out_r.flush()?;
                save_state(&files.state, n, overlap, &st)?;
                drop(to_model);
                bail!(t(
                    "stopped by the user: the separation will resume where it stopped"
                ));
            }
            let tp = std::time::Instant::now();
            if queued < np {
                to_model.send(prepare(queued)?).ok();
                queued += step;
            }
            prep_secs += tp.elapsed().as_secs_f64();
            let (y, gain, secs) = from_model
                .recv()
                .map_err(|_| anyhow!(t("the model computation stopped")))??;
            model_secs += secs;
            done_here += 1;
            let tp = std::time::Instant::now();
            let i = st.next;
            let len = (np - i).min(CHUNK);
            let speech = stft.inverse(&y[..plane], nt, CHUNK);
            let rest_spec: Vec<f32> = (0..plane)
                .map(|k| y[plane + k] + y[2 * plane + k])
                .collect();
            let rest = stft.inverse(&rest_spec, nt, CHUNK);

            let first = i == 0;
            let last = i + step >= np;
            for j in 0..len {
                let mut w = window[j];
                if (first && j < fade) || (last && j >= CHUNK - fade) {
                    w = 1.0;
                }
                st.acc[j] += speech[j] / gain * w;
                st.acc[CHUNK + j] += rest[j] / gain * w;
                st.acc[2 * CHUNK + j] += w;
            }
            let upto = if last { np } else { i + step };
            emit(&mut st, upto, &mut out_s, &mut out_r)?;
            prep_secs += tp.elapsed().as_secs_f64();

            let done_chunks = st.next.div_ceil(step);
            let frac = st.next as f64 / np as f64;
            let elapsed = started.elapsed().as_secs_f64();
            let per = elapsed / (done_chunks - first_chunk).max(1) as f64;
            let eta = per * total_chunks.saturating_sub(done_chunks) as f64;
            progress.set(
                frac,
                &tf(
                    "Voice separation: {pc} %, about {eta} left",
                    &[
                        ("pc", &format!("{:.1}", frac * 100.0)),
                        ("eta", &crate::hms(eta)),
                    ],
                ),
            );
            if done_here == 3 || done_here % 100 == 0 {
                progress.log(&tf(
                    "Separation: {model} s of model computation per 6-second block, {prep} s of preparation; about {eta} left.",
                    &[
                        ("model", &format!("{:.2}", model_secs / done_here as f64)),
                        ("prep", &format!("{:.2}", prep_secs / done_here as f64)),
                        ("eta", &crate::hms(eta)),
                    ]
                ));
            }
            since_save += 1;
            if since_save >= 10 {
                out_s.flush()?;
                out_r.flush()?;
                save_state(&files.state, n, overlap, &st)?;
                since_save = 0;
            }
        }
        drop(to_model);
        Ok(())
    })?;
    out_s.flush()?;
    out_r.flush()?;
    if st.written != n {
        bail!(tf(
            "incomplete separation: {got} samples instead of {n}",
            &[("got", &st.written), ("n", &n)]
        ));
    }
    fs::write(&files.done, b"ok")?;
    let _ = fs::remove_file(&files.state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_blocks_are_raised_for_the_model_and_loud_ones_never_lowered() {
        let db = |g: f32| 20.0 * g.log10();
        // A square wave: its RMS is its peak.
        let block = |level: f32| vec![crate::dsp::db(level); 1000];
        assert!((db(model_gain(&block(-40.0))) - 46.0).abs() < 0.01);
        assert!((db(model_gain(&block(-10.0))) - 16.0).abs() < 0.01);
        assert!((db(model_gain(&block(-80.0))) - MODEL_MAX_GAIN_DB).abs() < 0.01);
        assert!((db(model_gain(&[0.0; 1000])) - MODEL_MAX_GAIN_DB).abs() < 0.01);
        assert_eq!(model_gain(&block(10.0)), 1.0);
    }

    /// From the log of a Titan X Pascal on a French Windows (2.2.1).
    const DML: &str = "Exception during initialization: E:\\_work\\1\\s\\onnxruntime\\core\\providers\\dml\\DmlExecutionProvider\\src\\DmlGraphFusionHelper.cpp(588)\\onnxruntime.dll!00007FFB8D13FA2F: (caller: 00007FFB8D117C07) Exception(1) tid(2be4) 80070057 Param\u{fffd}tre incorrect.\r\n";

    #[test]
    fn directml_errors_are_readable() {
        let french = |code| (code == 0x8007_0057).then(|| "Paramètre incorrect.".to_string());
        let text = describe_hresult(DML, french).unwrap();
        assert_eq!(
            text,
            "Paramètre incorrect (0x80070057, DmlGraphFusionHelper.cpp:588)"
        );
        assert!(is_incompatible(&text));
        // Without the text of the system, the one of the message is kept.
        assert!(
            describe_hresult(DML, |_| None)
                .unwrap()
                .ends_with("tre incorrect (0x80070057, DmlGraphFusionHelper.cpp:588)")
        );
    }

    #[test]
    fn other_errors_are_kept_as_they_are() {
        for msg in ["Load model failed", "a tid(1) é", "x tid(1) 8007"] {
            assert_eq!(readable_ort_error(msg), msg);
        }
        assert!(!is_incompatible("Not enough memory (0x8007000E)"));
    }

    #[test]
    fn no_decode_error_in_the_log() {
        assert_eq!(ort_warning("<decode error>"), unreadable_message());
    }

    #[cfg(windows)]
    #[test]
    fn windows_gives_the_text_of_an_error() {
        let text = readable_ort_error(DML);
        assert!(!text.contains('\u{fffd}'), "{text}");
        assert!(!text.starts_with("0x"), "{text}");
        assert!(
            text.ends_with("(0x80070057, DmlGraphFusionHelper.cpp:588)"),
            "{text}"
        );
        assert_eq!(system_text(0x8FFF_FFFF), None);
    }
}
