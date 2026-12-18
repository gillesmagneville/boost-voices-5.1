//! Graphical interface (egui).

use crate::ffmpeg::{self, MediaInfo};
use crate::pipeline::{self, Job, Progress};
use crate::settings::{CHANNELS, Codec, Settings};
use crate::{ensure_ort, hms};
use anyhow::Result;
use eframe::egui;
use std::path::PathBuf;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

#[derive(Clone, Copy, PartialEq)]
enum Task {
    Prepare,
    Preview,
    Export,
}

struct Running {
    task: Task,
    handle: JoinHandle<Result<String>>,
}

pub struct App {
    settings: Settings,
    input: Option<PathBuf>,
    info: Option<MediaInfo>,
    track: usize,
    output: Option<PathBuf>,
    progress: Progress,
    running: Option<Running>,
    status: String,
    error: bool,
    preview_pos: f64,
    previews: Option<(PathBuf, PathBuf)>,
    player: Arc<Mutex<Option<Child>>>,
    tools_ok: Result<(), String>,
}

pub fn run() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([860.0, 900.0])
            .with_title("Boost voices 5.1"),
        ..Default::default()
    };
    eframe::run_native(
        "boost-voices",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

impl App {
    fn new() -> Self {
        App {
            settings: Settings::load(),
            input: None,
            info: None,
            track: 0,
            output: None,
            progress: Progress::default(),
            running: None,
            status: String::new(),
            error: false,
            preview_pos: 600.0,
            previews: None,
            player: Arc::new(Mutex::new(None)),
            tools_ok: ffmpeg::check_tools().map_err(|e| e.to_string()),
        }
    }

    fn open_film(&mut self, p: PathBuf) {
        self.previews = None;
        match ffmpeg::probe(&p) {
            Ok(info) => {
                self.track = info.audio.iter().position(|a| a.usable()).unwrap_or(0);
                self.output = Some(pipeline::default_output(&p, info.has_video));
                self.preview_pos = (info.duration / 3.0).floor();
                self.status = if info.audio.iter().any(|a| a.usable()) {
                    format!("Film chargé : {}", hms(info.duration))
                } else {
                    "Ce fichier n'a pas de piste 5.1 (6 canaux).".into()
                };
                self.error = !info.audio.iter().any(|a| a.usable());
                self.info = Some(info);
                self.input = Some(p);
            }
            Err(e) => {
                self.status = format!("{e:#}");
                self.error = true;
            }
        }
    }

    fn job(&self) -> Option<Job> {
        let info = self.info.clone()?;
        let stream = info.audio.get(self.track)?.clone();
        Some(Job {
            input: self.input.clone()?,
            info,
            stream,
            output: self.output.clone()?,
            settings: self.settings.clone(),
        })
    }

    fn separation_done(&self) -> bool {
        self.job()
            .map(|j| j.work_dir().join("separation.ok").exists())
            .unwrap_or(false)
    }

    fn start(&mut self, task: Task) {
        let Some(job) = self.job() else { return };
        self.settings.save();
        self.stop_player();
        self.progress = Progress::default();
        self.status.clear();
        self.error = false;
        let progress = self.progress.clone();
        let pos = self.preview_pos;
        let handle = std::thread::spawn(move || -> Result<String> {
            pipeline::extract_centre(&job, &progress)?;
            ensure_ort()?;
            pipeline::separate(&job, &progress)?;
            match task {
                Task::Prepare => Ok(
                    "Séparation prête : tu peux écouter des extraits et régler, puis exporter."
                        .into(),
                ),
                Task::Preview => {
                    let (a, b) = pipeline::preview(&job, pos, 30.0, &progress)?;
                    Ok(format!("APERCU\n{}\n{}", a.display(), b.display()))
                }
                Task::Export => {
                    pipeline::export(&job, &progress)?;
                    Ok(format!("Terminé : {}", job.output.display()))
                }
            }
        });
        self.running = Some(Running { task, handle });
    }

    fn poll(&mut self) {
        if self
            .running
            .as_ref()
            .map(|r| r.handle.is_finished())
            .unwrap_or(false)
        {
            let r = self.running.take().unwrap();
            match r.handle.join() {
                Ok(Ok(msg)) => {
                    if let Some(rest) = msg.strip_prefix("APERCU\n") {
                        let mut l = rest.lines();
                        let a = PathBuf::from(l.next().unwrap_or_default());
                        let b = PathBuf::from(l.next().unwrap_or_default());
                        self.previews = Some((a, b.clone()));
                        self.status = "Extrait prêt : l'écoute du résultat commence.".into();
                        self.play(&b);
                    } else {
                        self.status = msg;
                    }
                    self.error = false;
                    let _ = r.task;
                }
                Ok(Err(e)) => {
                    self.status = format!("{e:#}");
                    self.error = true;
                }
                Err(_) => {
                    self.status = "erreur interne".into();
                    self.error = true;
                }
            }
        }
    }

    fn play(&mut self, file: &PathBuf) {
        self.stop_player();
        let c = ffmpeg::command("ffplay")
            .args(["-nodisp", "-autoexit", "-loglevel", "error"])
            .arg(file)
            .stdin(std::process::Stdio::null())
            .spawn();
        match c {
            Ok(c) => *self.player.lock().unwrap() = Some(c),
            Err(_) => {
                // no ffplay: open with the system player
                let _ = open_with_system(file);
            }
        }
    }

    fn stop_player(&mut self) {
        if let Some(mut c) = self.player.lock().unwrap().take() {
            let _ = c.kill();
        }
    }
}

fn open_with_system(p: &PathBuf) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(p)
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(p)
            .spawn()
            .map(|_| ())
    }
}

fn db_slider(
    ui: &mut egui::Ui,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label: &str,
) -> egui::Response {
    ui.add(
        egui::Slider::new(v, range)
            .step_by(0.5)
            .suffix(" dB")
            .text(label),
    )
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        let busy = self.running.is_some();
        if busy {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        egui::CentralPanel::default_margins().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.heading("Boost voices 5.1 — voix plus claires dans les films");
                if let Err(e) = &self.tools_ok {
                    ui.colored_label(egui::Color32::RED, e);
                }
                ui.separator();

                // ---------------- 1. Film
                ui.strong("1. Film");
                ui.horizontal(|ui| {
                    if ui.add_enabled(!busy, egui::Button::new("Choisir le film…")).clicked() {
                        if let Some(p) = rfd::FileDialog::new()
                            .add_filter("Films et sons", &["mkv", "mka", "mp4", "m4v", "mov", "avi", "ts", "m2ts", "ac3", "eac3", "dts", "wav", "flac"])
                            .pick_file()
                        {
                            self.open_film(p);
                        }
                    }
                    if let Some(p) = &self.input {
                        ui.label(p.display().to_string());
                    }
                });
                if let Some(info) = self.info.clone() {
                    ui.label(format!("Durée : {}", hms(info.duration)));
                    egui::ComboBox::from_label("Piste son à traiter")
                        .selected_text(info.audio.get(self.track).map(|a| a.describe()).unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for a in &info.audio {
                                ui.add_enabled_ui(a.usable() && !busy, |ui| {
                                    ui.selectable_value(&mut self.track, a.audio_index, a.describe());
                                });
                            }
                        });
                    if let Some(st) = info.audio.get(self.track) {
                        let need = pipeline::needed_disk_bytes(&info, st) as f64 / 1e9;
                        ui.small(format!("Espace de travail nécessaire : environ {need:.1} Go dans {}", self.settings.work_dir.display()));
                    }
                }
                ui.separator();

                // ---------------- 2. Settings
                ui.strong("2. Réglages");
                let s = &mut self.settings;
                ui.add_enabled_ui(!busy, |ui| {
                    egui::CollapsingHeader::new("Voix (canal Centre)").default_open(true).show(ui, |ui| {
                        db_slider(ui, &mut s.ambiance_db, -40.0..=0.0, "Ambiance gardée dans le Centre (musique, bruits)");
                        ui.checkbox(&mut s.eq_enabled, "Égaliseur de clarté (coupe les graves, renforce 2 à 6 kHz)");
                        ui.checkbox(&mut s.voice_processing, "Niveau de voix régulier (normalisation, compresseur, limiteur)");
                        if s.voice_processing {
                            egui::CollapsingHeader::new("Détails du traitement de la voix").show(ui, |ui| {
                                ui.add(egui::Slider::new(&mut s.loudness1_lufs, -40.0..=-10.0).suffix(" LUFS").text("Sonie avant compression"));
                                db_slider(ui, &mut s.comp_threshold_db, -60.0..=0.0, "Seuil du compresseur");
                                ui.add(egui::Slider::new(&mut s.comp_ratio, 1.0..=10.0).text("Taux de compression"));
                                ui.add(egui::Slider::new(&mut s.comp_attack_ms, 1.0..=100.0).suffix(" ms").text("Attaque"));
                                ui.add(egui::Slider::new(&mut s.comp_release_ms, 20.0..=1000.0).suffix(" ms").text("Relâchement"));
                                ui.add(egui::Slider::new(&mut s.loudness2_lufs, -40.0..=-10.0).suffix(" LUFS").text("Sonie de la voix"));
                                db_slider(ui, &mut s.voice_limit_db, -12.0..=0.0, "Seuil du limiteur de voix");
                                db_slider(ui, &mut s.voice_ceiling_db, -6.0..=0.0, "Niveau max de la voix après limiteur");
                            });
                        }
                    });
                    egui::CollapsingHeader::new("Baisse de l'ambiance quand on parle (ducking, avant et arrière)").default_open(true).show(ui, |ui| {
                        ui.checkbox(&mut s.duck_enabled, "Activer");
                        if s.duck_enabled {
                            db_slider(ui, &mut s.duck_db, -30.0..=0.0, "Baisse pendant les dialogues");
                            db_slider(ui, &mut s.duck_threshold_db, -60.0..=-10.0, "Seuil de détection de la voix");
                            ui.add(egui::Slider::new(&mut s.duck_max_pause, 0.2..=5.0).suffix(" s").text("Pause maximale dans un dialogue"));
                            ui.add(egui::Slider::new(&mut s.duck_fade_down, 0.0..=2.0).suffix(" s").text("Durée de la baisse"));
                            ui.add(egui::Slider::new(&mut s.duck_fade_up, 0.0..=2.0).suffix(" s").text("Durée de la remontée"));
                        }
                    });
                    egui::CollapsingHeader::new("Niveau final de chaque piste (après tous les effets)").default_open(true).show(ui, |ui| {
                        for (i, name) in CHANNELS.iter().enumerate() {
                            db_slider(ui, &mut s.final_db[i], -24.0..=6.0, name);
                        }
                        db_slider(ui, &mut s.limiter_db, -6.0..=0.0, "Plafond anti-saturation (limiteur, avant le niveau final)");
                        ui.small("Un niveau final au-dessus de 0 dB passe par un second limiteur, pour ne jamais saturer.");
                    });
                    egui::CollapsingHeader::new("Séparation par l'IA").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Qualité :");
                            ui.radio_value(&mut s.overlap, 4, "maximale (comme l'outil d'origine)");
                            ui.radio_value(&mut s.overlap, 2, "rapide (2 fois plus court)");
                        });
                        ui.checkbox(&mut s.use_gpu, "Utiliser la carte graphique");
                        ui.horizontal(|ui| {
                            ui.label("Modèle :");
                            ui.label(s.model_path.display().to_string());
                            if ui.button("Changer…").clicked() {
                                if let Some(p) = rfd::FileDialog::new().add_filter("Modèle ONNX", &["onnx"]).pick_file() {
                                    s.model_path = p;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Dossier de travail :");
                            ui.label(s.work_dir.display().to_string());
                            if ui.button("Changer…").clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                    s.work_dir = p;
                                }
                            }
                        });
                    });
                    egui::CollapsingHeader::new("Fichier produit").default_open(true).show(ui, |ui| {
                        egui::ComboBox::from_label("Format de la nouvelle piste")
                            .selected_text(s.codec.label())
                            .show_ui(ui, |ui| {
                                for c in Codec::ALL {
                                    ui.selectable_value(&mut s.codec, c, c.label());
                                }
                            });
                        ui.checkbox(&mut s.keep_original_audio, "Garder aussi les pistes son d'origine");
                        ui.horizontal(|ui| {
                            ui.label("Nom de la piste :");
                            ui.text_edit_singleline(&mut s.track_title);
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Enregistrer sous…").clicked() {
                                let mut d = rfd::FileDialog::new().add_filter("Matroska", &["mkv", "mka"]);
                                if let Some(o) = &self.output {
                                    if let Some(n) = o.file_name() {
                                        d = d.set_file_name(n.to_string_lossy());
                                    }
                                    if let Some(p) = o.parent() {
                                        d = d.set_directory(p);
                                    }
                                }
                                if let Some(p) = d.save_file() {
                                    self.output = Some(p);
                                }
                            }
                            if let Some(o) = &self.output {
                                ui.label(o.display().to_string());
                            }
                        });
                    });
                    if ui.button("Remettre les réglages d'origine").clicked() {
                        let keep = (s.model_path.clone(), s.work_dir.clone());
                        *s = Settings::default();
                        s.model_path = keep.0;
                        s.work_dir = keep.1;
                    }
                });
                ui.separator();

                // ---------------- 3. Actions
                ui.strong("3. Traitement");
                let ready = self.job().is_some() && self.tools_ok.is_ok() && !busy;
                let sep_done = self.separation_done();
                ui.horizontal(|ui| {
                    let label = if sep_done { "Séparation : faite ✔" } else { "Préparer (séparation des voix, le plus long)" };
                    if ui.add_enabled(ready && !sep_done, egui::Button::new(label)).clicked() {
                        self.start(Task::Prepare);
                    }
                    if ui.add_enabled(ready, egui::Button::new("Exporter le film")).clicked() {
                        self.start(Task::Export);
                    }
                    if ui.add_enabled(busy, egui::Button::new("Arrêter")).clicked() {
                        self.progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                });
                if let Some(dur) = self.info.as_ref().map(|i| i.duration) {
                    ui.horizontal(|ui| {
                        ui.add_enabled(!busy, egui::Slider::new(&mut self.preview_pos, 0.0..=(dur - 30.0).max(0.0)).step_by(1.0).custom_formatter(|v, _| hms(v)).text("début de l'extrait"));
                        if ui.add_enabled(ready && sep_done, egui::Button::new("Écouter 30 s avec ces réglages")).clicked() {
                            self.start(Task::Preview);
                        }
                    });
                    if let Some((a, b)) = self.previews.clone() {
                        ui.horizontal(|ui| {
                            if ui.button("▶ Original").clicked() {
                                self.play(&a);
                            }
                            if ui.button("▶ Traité").clicked() {
                                self.play(&b);
                            }
                            if ui.button("■ Stop").clicked() {
                                self.stop_player();
                            }
                        });
                    }
                }
                if busy || self.progress.state.lock().unwrap().fraction > 0.0 {
                    let st = self.progress.state.lock().unwrap();
                    ui.add(egui::ProgressBar::new(st.fraction as f32).show_percentage());
                    ui.label(&st.message);
                }
                if !self.status.is_empty() {
                    let color = if self.error { egui::Color32::RED } else { ui.visuals().text_color() };
                    ui.colored_label(color, &self.status);
                }
                ui.add_enabled_ui(!busy && self.job().is_some(), |ui| {
                    if ui.button("Supprimer les fichiers de travail de ce film").clicked() {
                        if let Some(j) = self.job() {
                            self.status = match pipeline::clean(&j) {
                                Ok(()) => "Fichiers de travail supprimés.".into(),
                                Err(e) => format!("{e:#}"),
                            };
                        }
                    }
                });
                egui::CollapsingHeader::new("Journal").show(ui, |ui| {
                    for l in &self.progress.state.lock().unwrap().log {
                        ui.monospace(l);
                    }
                });
            });
        });
    }

    fn on_exit(&mut self) {
        self.settings.save();
        self.stop_player();
        self.progress
            .cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}
