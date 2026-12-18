//! GTK 4 interface, in the style of Planche-Contact.

use crate::ffmpeg::{self, MediaInfo};
use crate::i18n::{l, lf};
use crate::pipeline::{self, Job, Progress};
use crate::settings::{Codec, Settings, channel_names};
use crate::{ensure_ort, hms, version};
use anyhow::Result;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Child;
use std::rc::Rc;
use std::thread::JoinHandle;

pub const APP_ID: &str = "io.github.gillesmagneville.BoostVoices";

const CSS: &str = "
.accent-progress progress { background-color: #e95420; border-radius: 3px; min-height: 6px; }
.accent-progress trough { min-height: 6px; }
scale trough highlight { background-image: none; background-color: #e95420; border-color: #e95420; }
checkbutton check:checked { background-color: #e95420; border-color: #e95420; color: white; }
notebook > header tab:checked { box-shadow: inset 0 -3px #e95420; }
button.start { background-image: none; background-color: #26a269; color: white; font-weight: bold; }
button.start:hover { background-color: #2ec27e; }
button.start:disabled { background-color: alpha(#26a269, 0.4); }
.section-title { font-weight: bold; margin-top: 6px; }
.log { font-family: monospace; font-size: 9pt; }
.big-title { font-size: 20pt; font-weight: bold; }
.dim { opacity: 0.7; }
";

#[derive(Clone, Copy, PartialEq)]
enum Task {
    Prepare,
    Preview,
    Export,
}

struct State {
    settings: Settings,
    input: Option<PathBuf>,
    info: Option<MediaInfo>,
    output: Option<PathBuf>,
    running: Option<(Task, JoinHandle<Result<String>>)>,
    progress: Progress,
    log_len: usize,
    previews: Option<(PathBuf, PathBuf)>,
    player: Option<Child>,
    loading: bool,
}

/// Every widget whose value is read or changed after construction.
struct W {
    window: gtk::ApplicationWindow,
    film: gtk::Entry,
    track: gtk::DropDown,
    track_list: gtk::StringList,
    film_info: gtk::Label,
    output: gtk::Entry,
    ambiance: gtk::Scale,
    eq: gtk::CheckButton,
    voice: gtk::CheckButton,
    duck: gtk::CheckButton,
    duck_db: gtk::Scale,
    duck_thr: gtk::Scale,
    finals: Vec<gtk::Scale>,
    ceiling: gtk::Scale,
    codec: gtk::DropDown,
    quality: gtk::DropDown,
    gpu: gtk::CheckButton,
    keep: gtk::CheckButton,
    preview_pos: gtk::Scale,
    preview_btn: gtk::Button,
    play_orig: gtk::Button,
    play_proc: gtk::Button,
    stop_play: gtk::Button,
    start: gtk::Button,
    prepare: gtk::Button,
    stop: gtk::Button,
    advanced: gtk::Button,
    reset: gtk::Button,
    results: gtk::Button,
    clean: gtk::Button,
    status: gtk::Label,
    bar: gtk::ProgressBar,
    log: gtk::TextView,
    inputs: Vec<gtk::Widget>,
}

type App = Rc<(W, RefCell<State>)>;

pub fn run(film: Option<PathBuf>) -> Result<()> {
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_startup(|_| {
        let provider = gtk::CssProvider::new();
        provider.load_from_string(CSS);
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
            let theme = gtk::IconTheme::for_display(&display);
            for dir in icon_dirs() {
                theme.add_search_path(dir);
            }
        }
        gtk::Window::set_default_icon_name("boost-voices");
    });
    app.connect_activate(move |app| build(app, film.clone()));
    let code = app.run_with_args::<&str>(&[]);
    if code != glib::ExitCode::SUCCESS {
        anyhow::bail!("GTK");
    }
    Ok(())
}

fn icon_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("../share/icons"));
            v.push(d.join("icons"));
            v.push(d.join("../../assets/icons"));
            v.push(d.join("../../../assets/icons"));
        }
    }
    v
}

fn label(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).build()
}

fn title(text: &str) -> gtk::Label {
    let lb = label(text);
    lb.add_css_class("section-title");
    lb
}

fn db_scale(min: f64, max: f64, step: f64, value: f64, unit: &'static str) -> gtk::Scale {
    let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, step);
    s.set_value(value);
    s.set_draw_value(true);
    s.set_value_pos(gtk::PositionType::Right);
    s.set_hexpand(true);
    s.set_width_request(120);
    s.set_digits(if step < 1.0 { 1 } else { 0 });
    s.set_format_value_func(move |_, v| format!("{v:.1} {unit}"));
    s
}

fn row(grid: &gtk::Grid, r: i32, text: &str, w: &impl IsA<gtk::Widget>) {
    grid.attach(&label(text), 0, r, 1, 1);
    grid.attach(w, 1, r, 1, 1);
}

fn build(app: &gtk::Application, film_arg: Option<PathBuf>) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Boost Voices 5.1")
        .default_width(1000)
        .default_height(940)
        .icon_name("boost-voices")
        .build();
    let notebook = gtk::Notebook::new();
    window.set_child(Some(&notebook));

    // ------------------------------------------------------------ Processing tab
    let page = gtk::Box::new(gtk::Orientation::Vertical, 10);
    page.set_margin_top(14);
    page.set_margin_bottom(6);
    page.set_margin_start(20);
    page.set_margin_end(20);

    let files = gtk::Grid::builder()
        .row_spacing(8)
        .column_spacing(10)
        .build();
    let film = gtk::Entry::builder()
        .hexpand(true)
        .editable(false)
        .placeholder_text(l(
            "Choisis un film avec une piste 5.1",
            "Choose a film with a 5.1 track",
        ))
        .build();
    let film_btn = gtk::Button::with_label(l("Choisir…", "Choose…"));
    files.attach(&label(l("Film :", "Film:")), 0, 0, 1, 1);
    files.attach(&film, 1, 0, 3, 1);
    files.attach(&film_btn, 4, 0, 1, 1);
    let track_list = gtk::StringList::new(&[]);
    let track = gtk::DropDown::builder()
        .model(&track_list)
        .hexpand(true)
        .build();
    let film_info = label("");
    film_info.add_css_class("dim");
    files.attach(&label(l("Piste son :", "Audio track:")), 0, 1, 1, 1);
    files.attach(&track, 1, 1, 2, 1);
    files.attach(&film_info, 3, 1, 2, 1);
    let output = gtk::Entry::builder().hexpand(true).build();
    let out_btn = gtk::Button::with_label(l("Choisir…", "Choose…"));
    files.attach(&label(l("Fichier produit :", "Output file:")), 0, 2, 1, 1);
    files.attach(&output, 1, 2, 3, 1);
    files.attach(&out_btn, 4, 2, 1, 1);
    page.append(&files);

    let s = Settings::load();
    let settings_grid = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(14)
        .column_homogeneous(false)
        .build();
    // column 1: voice + ducking
    let left = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .hexpand(true)
        .build();
    left.attach(
        &title(l("Voix (canal Centre)", "Voice (Centre channel)")),
        0,
        0,
        2,
        1,
    );
    let ambiance = db_scale(-40.0, 0.0, 0.5, s.ambiance_db as f64, "dB");
    row(
        &left,
        1,
        l(
            "Ambiance gardée dans le Centre :",
            "Ambiance kept in the Centre:",
        ),
        &ambiance,
    );
    let eq = gtk::CheckButton::with_label(l(
        "Égaliseur de clarté (coupe les graves, renforce 2 à 6 kHz)",
        "Clarity EQ (low cut, 2–6 kHz boost)",
    ));
    eq.set_active(s.eq_enabled);
    left.attach(&eq, 0, 2, 2, 1);
    let voice = gtk::CheckButton::with_label(l(
        "Niveau de voix régulier (normalisation, compresseur, limiteur)",
        "Even voice level (normalisation, compressor, limiter)",
    ));
    voice.set_active(s.voice_processing);
    left.attach(&voice, 0, 3, 2, 1);
    left.attach(
        &title(l(
            "Baisse de l'ambiance quand on parle (avant et arrière)",
            "Lower the ambiance while people speak (fronts and rears)",
        )),
        0,
        4,
        2,
        1,
    );
    let duck = gtk::CheckButton::with_label(l("Activer le ducking", "Enable ducking"));
    duck.set_active(s.duck_enabled);
    left.attach(&duck, 0, 5, 2, 1);
    let duck_db = db_scale(-30.0, 0.0, 0.5, s.duck_db as f64, "dB");
    row(
        &left,
        6,
        l(
            "Baisse pendant les dialogues :",
            "Reduction during dialogue:",
        ),
        &duck_db,
    );
    let duck_thr = db_scale(-60.0, -10.0, 1.0, s.duck_threshold_db as f64, "dB");
    row(
        &left,
        7,
        l(
            "Seuil de détection de la voix :",
            "Voice detection threshold:",
        ),
        &duck_thr,
    );
    // column 2: final levels
    let right = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .hexpand(true)
        .build();
    right.attach(
        &title(l(
            "Niveau final de chaque piste (après tous les effets)",
            "Final level of each channel (after every effect)",
        )),
        0,
        0,
        2,
        1,
    );
    let mut finals = Vec::new();
    for (i, name) in channel_names().iter().enumerate() {
        let sc = db_scale(-24.0, 6.0, 0.5, s.final_db[i] as f64, "dB");
        row(&right, 1 + i as i32, &format!("{name} :"), &sc);
        finals.push(sc);
    }
    let ceiling = db_scale(-6.0, 0.0, 0.1, s.limiter_db as f64, "dBFS");
    row(
        &right,
        7,
        l("Plafond anti-saturation :", "Anti-clipping ceiling:"),
        &ceiling,
    );
    settings_grid.attach(&left, 0, 0, 1, 1);
    settings_grid.attach(&gtk::Separator::new(gtk::Orientation::Vertical), 1, 0, 1, 1);
    settings_grid.attach(&right, 2, 0, 1, 1);
    page.append(&settings_grid);

    // options row
    let opts = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let codec_names: Vec<&str> = Codec::ALL.iter().map(|c| c.label()).collect();
    let codec = gtk::DropDown::from_strings(&codec_names);
    codec.set_selected(Codec::ALL.iter().position(|c| *c == s.codec).unwrap_or(0) as u32);
    opts.append(&label(l("Format :", "Format:")));
    opts.append(&codec);
    let quality = gtk::DropDown::from_strings(&[
        l("maximale", "best"),
        l("rapide (2× plus court)", "fast (2× shorter)"),
    ]);
    quality.set_selected(if s.overlap >= 4 { 0 } else { 1 });
    opts.append(&label(l("Qualité de séparation :", "Separation quality:")));
    opts.append(&quality);
    let gpu = gtk::CheckButton::with_label(l("Carte graphique", "Graphics card"));
    gpu.set_active(s.use_gpu);
    opts.append(&gpu);
    let keep = gtk::CheckButton::with_label(l(
        "Garder les pistes son d'origine",
        "Keep the original audio tracks",
    ));
    keep.set_active(s.keep_original_audio);
    opts.append(&keep);
    page.append(&opts);

    // preview row
    let prev = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    prev.append(&label(l("Extrait à partir de :", "Excerpt from:")));
    let preview_pos = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
    preview_pos.set_hexpand(true);
    preview_pos.set_draw_value(true);
    preview_pos.set_value_pos(gtk::PositionType::Right);
    preview_pos.set_format_value_func(|_, v| hms(v));
    prev.append(&preview_pos);
    let preview_btn = gtk::Button::with_label(l("Écouter 30 s", "Listen to 30 s"));
    preview_btn.set_tooltip_text(Some(l(
        "Prépare un extrait de 30 s avec les réglages actuels, puis le joue",
        "Renders a 30-second excerpt with the current settings, then plays it",
    )));
    let play_orig = gtk::Button::with_label(l("▶ Original", "▶ Original"));
    let play_proc = gtk::Button::with_label(l("▶ Traité", "▶ Processed"));
    let stop_play = gtk::Button::with_label("■");
    for b in [&preview_btn, &play_orig, &play_proc, &stop_play] {
        prev.append(b);
    }
    page.append(&prev);

    // buttons
    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let start = gtk::Button::with_label(l("Lancer l'export", "Start the export"));
    start.add_css_class("start");
    let prepare = gtk::Button::with_label(l("Préparer", "Prepare"));
    prepare.set_tooltip_text(Some(l(
        "Séparation des voix par l'IA : l'étape la plus longue, faite une seule fois par film",
        "AI voice separation: the longest step, done once per film",
    )));
    let stop = gtk::Button::with_label(l("Arrêter", "Stop"));
    let advanced = gtk::Button::with_label(l("Réglages avancés…", "Advanced settings…"));
    let reset = gtk::Button::with_label(l("Réinitialiser", "Reset"));
    let results = gtk::Button::with_label(l("Afficher le résultat", "Show the result"));
    let clean = gtk::Button::with_label(l("Nettoyer", "Clean up"));
    clean.set_tooltip_text(Some(l(
        "Supprimer les fichiers de travail de ce film (environ 5 Go pour 2 h)",
        "Delete this film's work files (about 5 GB for 2 hours)",
    )));
    let quit = gtk::Button::with_label(l("Quitter", "Quit"));
    for b in [&start, &prepare, &stop, &advanced, &reset, &results, &clean] {
        btns.append(b);
    }
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    btns.append(&spacer);
    btns.append(&quit);
    // Bottom part, always visible (outside the scrolling form): buttons,
    // status, progress and log.
    let bottom = gtk::Box::new(gtk::Orientation::Vertical, 8);
    bottom.set_margin_bottom(14);
    bottom.set_margin_start(20);
    bottom.set_margin_end(20);
    bottom.append(&btns);
    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_selectable(true);
    bottom.append(&status);
    let bar = gtk::ProgressBar::new();
    bar.set_show_text(true);
    bar.add_css_class("accent-progress");
    bottom.append(&bar);
    let log_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    log_head.append(&title(l("Journal", "Log")));
    let log_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    log_spacer.set_hexpand(true);
    log_head.append(&log_spacer);
    let copy_log = gtk::Button::with_label(l("Copier le journal", "Copy the log"));
    log_head.append(&copy_log);
    bottom.append(&log_head);
    // Read-only but selectable: the cursor stays visible so that text can be
    // selected with the mouse or the keyboard and copied (Ctrl+C).
    let log = gtk::TextView::builder()
        .editable(false)
        .cursor_visible(true)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .left_margin(6)
        .right_margin(6)
        .top_margin(4)
        .bottom_margin(4)
        .build();
    log.add_css_class("log");
    let scroll = gtk::ScrolledWindow::builder()
        .child(&log)
        .vexpand(true)
        .min_content_height(160)
        .build();
    bottom.append(&scroll);

    let page_scroll = gtk::ScrolledWindow::builder()
        .child(&page)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .vexpand(false)
        .build();
    let tab = gtk::Box::new(gtk::Orientation::Vertical, 0);
    tab.append(&page_scroll);
    tab.append(&bottom);
    {
        let log = log.clone();
        copy_log.connect_clicked(move |b| {
            let buf = log.buffer();
            let text = buf.text(&buf.start_iter(), &buf.end_iter(), false);
            b.clipboard().set_text(&text);
        });
    }
    notebook.append_page(
        &tab,
        Some(&gtk::Label::new(Some(l("Traitement", "Processing")))),
    );
    notebook.append_page(
        &help_page(),
        Some(&gtk::Label::new(Some(l("Aide", "Help")))),
    );
    notebook.append_page(
        &about_page(),
        Some(&gtk::Label::new(Some(l("À propos", "About")))),
    );

    let inputs: Vec<gtk::Widget> = vec![
        film_btn.clone().upcast(),
        track.clone().upcast(),
        output.clone().upcast(),
        out_btn.clone().upcast(),
        ambiance.clone().upcast(),
        eq.clone().upcast(),
        voice.clone().upcast(),
        duck.clone().upcast(),
        duck_db.clone().upcast(),
        duck_thr.clone().upcast(),
        ceiling.clone().upcast(),
        codec.clone().upcast(),
        quality.clone().upcast(),
        gpu.clone().upcast(),
        keep.clone().upcast(),
        preview_pos.clone().upcast(),
        advanced.clone().upcast(),
        reset.clone().upcast(),
    ];
    let mut inputs = inputs;
    inputs.extend(finals.iter().map(|f| f.clone().upcast::<gtk::Widget>()));

    let w = W {
        window: window.clone(),
        film,
        track,
        track_list,
        film_info,
        output,
        ambiance,
        eq,
        voice,
        duck,
        duck_db,
        duck_thr,
        finals,
        ceiling,
        codec,
        quality,
        gpu,
        keep,
        preview_pos,
        preview_btn,
        play_orig,
        play_proc,
        stop_play,
        start,
        prepare,
        stop,
        advanced,
        reset,
        results,
        clean,
        status,
        bar,
        log,
        inputs,
    };
    let st = State {
        settings: s,
        input: None,
        info: None,
        output: None,
        running: None,
        progress: Progress::default(),
        log_len: 0,
        previews: None,
        player: None,
        loading: false,
    };
    let a: App = Rc::new((w, RefCell::new(st)));

    connect(&a, &film_btn, &out_btn, &quit);
    if let Err(e) = ffmpeg::check_tools() {
        set_status(&a, &format!("{e:#}"), true);
    }
    refresh(&a);
    if let Some(p) = film_arg {
        open_film(&a, p);
    }
    let a2 = a.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
        tick(&a2);
        glib::ControlFlow::Continue
    });
    window.present();
}

fn help_page() -> gtk::Widget {
    let text = l(
        "<b>À quoi sert Boost Voices 5.1 ?</b>\n\
Dans beaucoup de films, les dialogues sont couverts par la musique et les bruitages. Boost Voices crée une nouvelle piste 5.1 où les voix sont plus claires, sans toucher à l'image ni aux pistes d'origine.\n\n\
<b>Ce que fait le traitement</b>\n\
1. Le canal Centre, celui des dialogues, est séparé par une IA (modèle Bandit Plus) en voix d'un côté, musique et effets de l'autre. L'ambiance est remise moins fort (−12 dB par défaut).\n\
2. La voix passe par un égaliseur de clarté, une normalisation de sonie, un compresseur et un limiteur.\n\
3. Les pistes avant et arrière baissent pendant les dialogues (ducking, −12 dB par défaut).\n\
4. Chaque piste passe par un limiteur (plafond −1 dBFS), puis reçoit son niveau final réglable.\n\n\
<b>Utilisation</b>\n\
1. <b>Choisir…</b> le film, puis la piste son 5.1 si le film en a plusieurs.\n\
2. <b>Préparer</b> lance la séparation des voix : c'est l'étape la plus longue. Si tu l'arrêtes, elle reprend où elle en était.\n\
3. Choisis un moment du film et clique sur <b>Écouter 30 s avec ces réglages</b>. Compare <b>▶ Original</b> et <b>▶ Traité</b>, change les réglages et réécoute autant que tu veux : seule la séparation est longue, le reste prend quelques secondes à quelques minutes.\n\
4. <b>Lancer l'export</b> crée le fichier « … [voix+].mkv » à côté du film : nouvelle piste en premier (par défaut), pistes d'origine ensuite, vidéo, sous-titres et chapitres copiés tels quels.\n\
5. Quand le résultat te convient, <b>Supprimer les fichiers de travail</b> libère environ 5 Go pour un film de 2 h.\n\n\
<b>Carte graphique</b>\n\
Sous Linux, une carte NVIDIA est utilisée si les bibliothèques CUDA 12 et cuDNN 9 sont présentes. Sinon la séparation tourne sur le processeur, beaucoup plus lentement ; le journal indique pourquoi.\n\n\
<b>Ligne de commande</b>\n\
<tt>boost-voices --cli FILM [--out SORTIE] [--track N] [--ambiance -12] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--preview SECONDES]</tt>",
        "<b>What is Boost Voices 5.1 for?</b>\n\
In many films, dialogue is buried under music and sound effects. Boost Voices creates a new 5.1 track where voices are clearer, without touching the picture or the original tracks.\n\n\
<b>What the processing does</b>\n\
1. The Centre channel, where dialogue lives, is split by an AI (Bandit Plus model) into voice on one side, music and effects on the other. The ambiance is put back at a lower level (−12 dB by default).\n\
2. The voice goes through a clarity EQ, loudness normalisation, a compressor and a limiter.\n\
3. Front and rear channels are lowered while people speak (ducking, −12 dB by default).\n\
4. Every channel goes through a limiter (ceiling −1 dBFS), then gets its adjustable final level.\n\n\
<b>How to use it</b>\n\
1. <b>Choose…</b> the film, then the 5.1 audio track if there are several.\n\
2. <b>Prepare</b> runs the voice separation, the longest step. If you stop it, it resumes where it was.\n\
3. Pick a moment of the film and click <b>Listen to 30 s with these settings</b>. Compare <b>▶ Original</b> and <b>▶ Processed</b>, change the settings and listen again as often as you like: only the separation is long.\n\
4. <b>Start the export</b> writes “… [voix+].mkv” next to the film: new track first (default), original tracks next, video, subtitles and chapters copied as they are.\n\
5. Once you are happy with the result, <b>Delete the work files</b> frees about 5 GB for a 2-hour film.\n\n\
<b>Graphics card</b>\n\
On Linux an NVIDIA card is used when the CUDA 12 and cuDNN 9 libraries are present. Otherwise the separation runs on the processor, much more slowly; the log says why.\n\n\
<b>Command line</b>\n\
<tt>boost-voices --cli FILM [--out OUTPUT] [--track N] [--ambiance -12] [--overlap 4|2] [--codec ac3|eac3|flac] [--cpu] [--preview SECONDS]</tt>",
    );
    let lb = gtk::Label::new(None);
    lb.set_markup(text);
    lb.set_wrap(true);
    lb.set_xalign(0.0);
    lb.set_yalign(0.0);
    lb.set_margin_top(20);
    lb.set_margin_start(24);
    lb.set_margin_end(24);
    lb.set_selectable(true);
    gtk::ScrolledWindow::builder().child(&lb).build().upcast()
}

fn about_page() -> gtk::Widget {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 12);
    b.set_valign(gtk::Align::Center);
    b.set_halign(gtk::Align::Center);
    let img = gtk::Image::from_icon_name("boost-voices");
    img.set_pixel_size(160);
    b.append(&img);
    let t = gtk::Label::new(Some("Boost Voices 5.1"));
    t.add_css_class("big-title");
    b.append(&t);
    b.append(&gtk::Label::new(Some(&format!("Version {}", version()))));
    let d = gtk::Label::new(Some(l(
        "Des voix plus claires dans les films en 5.1",
        "Clearer voices in 5.1 films",
    )));
    b.append(&d);
    let lic = gtk::Label::new(None);
    lic.set_markup(&lf(
        "Licence GNU GPL v3\n<a href=\"https://github.com/gillesmagneville/boost-voices-5.1-linux\">github.com/gillesmagneville/boost-voices-5.1-linux</a>\n\nSéparation des voix : modèle Bandit Plus (K. N. Watcharasupat et al.),\npoids publiés par Music-Source-Separation-Training (ZFTurbo).\nffmpeg, ONNX Runtime, GTK 4.".into(),
        "GNU GPL v3 license\n<a href=\"https://github.com/gillesmagneville/boost-voices-5.1-linux\">github.com/gillesmagneville/boost-voices-5.1-linux</a>\n\nVoice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).\nffmpeg, ONNX Runtime, GTK 4.".into(),
    ));
    lic.set_justify(gtk::Justification::Center);
    b.append(&lic);
    b.upcast()
}

fn set_status(a: &App, msg: &str, error: bool) {
    let st = &a.0.status;
    st.set_text(msg);
    if error {
        st.add_css_class("error");
    } else {
        st.remove_css_class("error");
    }
}

fn read_settings(a: &App) {
    let w = &a.0;
    let mut st = a.1.borrow_mut();
    if st.loading {
        return;
    }
    let s = &mut st.settings;
    s.ambiance_db = w.ambiance.value() as f32;
    s.eq_enabled = w.eq.is_active();
    s.voice_processing = w.voice.is_active();
    s.duck_enabled = w.duck.is_active();
    s.duck_db = w.duck_db.value() as f32;
    s.duck_threshold_db = w.duck_thr.value() as f32;
    for (i, f) in w.finals.iter().enumerate() {
        s.final_db[i] = f.value() as f32;
    }
    s.limiter_db = w.ceiling.value() as f32;
    s.codec = Codec::ALL[(w.codec.selected() as usize).min(Codec::ALL.len() - 1)];
    s.overlap = if w.quality.selected() == 0 { 4 } else { 2 };
    s.use_gpu = w.gpu.is_active();
    s.keep_original_audio = w.keep.is_active();
    let out = w.output.text().to_string();
    st.output = if out.is_empty() {
        None
    } else {
        Some(PathBuf::from(out))
    };
}

fn load_settings_into_widgets(a: &App, s: &Settings) {
    let w = &a.0;
    a.1.borrow_mut().loading = true;
    w.ambiance.set_value(s.ambiance_db as f64);
    w.eq.set_active(s.eq_enabled);
    w.voice.set_active(s.voice_processing);
    w.duck.set_active(s.duck_enabled);
    w.duck_db.set_value(s.duck_db as f64);
    w.duck_thr.set_value(s.duck_threshold_db as f64);
    for (i, f) in w.finals.iter().enumerate() {
        f.set_value(s.final_db[i] as f64);
    }
    w.ceiling.set_value(s.limiter_db as f64);
    w.codec
        .set_selected(Codec::ALL.iter().position(|c| *c == s.codec).unwrap_or(0) as u32);
    w.quality.set_selected(if s.overlap >= 4 { 0 } else { 1 });
    w.gpu.set_active(s.use_gpu);
    w.keep.set_active(s.keep_original_audio);
    a.1.borrow_mut().loading = false;
}

fn job(a: &App) -> Option<Job> {
    read_settings(a);
    let st = a.1.borrow();
    let info = st.info.clone()?;
    let idx = a.0.track.selected() as usize;
    let stream = info.audio.get(idx)?.clone();
    Some(Job {
        input: st.input.clone()?,
        info,
        stream,
        output: st.output.clone()?,
        settings: st.settings.clone(),
    })
}

fn open_film(a: &App, p: PathBuf) {
    let w = &a.0;
    match ffmpeg::probe(&p) {
        Ok(info) => {
            w.film.set_text(&p.to_string_lossy());
            let n = w.track_list.n_items();
            w.track_list.splice(0, n, &[]);
            for t in &info.audio {
                w.track_list.append(&t.describe());
            }
            let first = info.audio.iter().position(|t| t.usable()).unwrap_or(0);
            w.track.set_selected(first as u32);
            let out = pipeline::default_output(&p, info.has_video);
            w.output.set_text(&out.to_string_lossy());
            w.preview_pos
                .set_range(0.0, (info.duration - 30.0).max(1.0));
            w.preview_pos.set_value((info.duration / 3.0).floor());
            let usable = info.audio.iter().any(|t| t.usable());
            w.film_info.set_text(&lf(
                format!("Durée {}", hms(info.duration)),
                format!("Duration {}", hms(info.duration)),
            ));
            if usable {
                set_status(a, "", false);
            } else {
                set_status(
                    a,
                    l(
                        "Ce fichier n'a pas de piste 5.1 (6 canaux).",
                        "This file has no 5.1 track (6 channels).",
                    ),
                    true,
                );
            }
            let mut st = a.1.borrow_mut();
            st.info = Some(info);
            st.input = Some(p);
            st.output = Some(out);
            st.previews = None;
        }
        Err(e) => set_status(a, &format!("{e:#}"), true),
    }
    refresh(a);
}

/// Enables / disables widgets from the current state.
fn refresh(a: &App) {
    let w = &a.0;
    let (busy, has_job, has_prev) = {
        let st = a.1.borrow();
        (
            st.running.is_some(),
            st.info
                .as_ref()
                .map(|i| i.audio.iter().any(|t| t.usable()))
                .unwrap_or(false),
            st.previews.is_some(),
        )
    };
    let sep_done = !busy
        && job(a)
            .map(|j| j.work_dir().join("separation.ok").exists())
            .unwrap_or(false);
    for i in &w.inputs {
        i.set_sensitive(!busy);
    }
    w.start.set_sensitive(!busy && has_job);
    w.prepare.set_sensitive(!busy && has_job && !sep_done);
    w.prepare.set_label(if sep_done {
        l("Séparation faite ✔", "Separation done ✔")
    } else {
        l("Préparer", "Prepare")
    });
    w.preview_btn.set_sensitive(!busy && sep_done);
    w.play_orig.set_sensitive(has_prev);
    w.play_proc.set_sensitive(has_prev);
    w.stop.set_sensitive(busy);
    w.clean.set_sensitive(!busy && has_job);
    let out_exists =
        a.1.borrow()
            .output
            .as_ref()
            .map(|o| o.exists())
            .unwrap_or(false);
    w.results.set_sensitive(out_exists);
}

fn start(a: &App, task: Task) {
    let Some(job) = job(a) else { return };
    stop_player(a);
    {
        let mut st = a.1.borrow_mut();
        st.settings.save();
        st.progress = Progress::default();
        st.log_len = 0;
    }
    a.0.log.buffer().set_text("");
    a.0.bar.set_fraction(0.0);
    a.0.bar.set_text(Some(""));
    set_status(a, "", false);
    let progress = a.1.borrow().progress.clone();
    let pos = a.0.preview_pos.value();
    progress.state.lock().unwrap().interactive = true;
    let handle = std::thread::spawn(move || -> Result<String> {
        pipeline::extract_centre(&job, &progress)?;
        ensure_ort()?;
        pipeline::separate(&job, &progress)?;
        match task {
            Task::Prepare => Ok(l(
                "Séparation prête : écoute des extraits, règle, puis lance l'export.",
                "Separation ready: listen to excerpts, adjust, then start the export.",
            )
            .into()),
            Task::Preview => {
                let (o, p) = pipeline::preview(&job, pos, 30.0, &progress)?;
                Ok(format!("APERCU\n{}\n{}", o.display(), p.display()))
            }
            Task::Export => {
                pipeline::export(&job, &progress)?;
                Ok(lf(
                    format!("Terminé avec succès : {}", job.output.display()),
                    format!("Finished successfully: {}", job.output.display()),
                ))
            }
        }
    });
    a.1.borrow_mut().running = Some((task, handle));
    refresh(a);
}

fn tick(a: &App) {
    // progress and log
    let (frac, msg, new_lines) = {
        let mut st = a.1.borrow_mut();
        let ps = st.progress.state.lock().unwrap();
        let lines: Vec<String> = ps.log[st.log_len.min(ps.log.len())..].to_vec();
        let r = (ps.fraction, ps.message.clone(), lines);
        drop(ps);
        st.log_len += r.2.len();
        r
    };
    if a.1.borrow().running.is_some() {
        a.0.bar.set_fraction(frac);
        a.0.bar.set_text(Some(&msg));
    }
    if !new_lines.is_empty() {
        let buf = a.0.log.buffer();
        // Follow the end only if the user has not scrolled up to read.
        let adj = a.0.log.vadjustment();
        let at_end = adj
            .as_ref()
            .map(|v| v.value() + v.page_size() >= v.upper() - 30.0)
            .unwrap_or(true);
        let mut end = buf.end_iter();
        for line in new_lines {
            buf.insert(&mut end, &format!("{line}\n"));
        }
        if at_end {
            let mark = buf
                .mark("end")
                .unwrap_or_else(|| buf.create_mark(Some("end"), &buf.end_iter(), false));
            buf.move_mark(&mark, &buf.end_iter());
            let log = a.0.log.clone();
            // After GTK has laid out the new lines.
            glib::idle_add_local_once(move || log.scroll_to_mark(&mark, 0.0, true, 0.0, 1.0));
        }
    }
    // question from the worker (e.g. continue on the processor?)
    let question = a.1.borrow().progress.state.lock().unwrap().question.take();
    if let Some(q) = question {
        let progress = a.1.borrow().progress.clone();
        let mut lines = q.splitn(2, "\n\n");
        let head = lines.next().unwrap_or_default().to_string();
        let detail = lines.next().unwrap_or_default().to_string();
        let dlg = gtk::AlertDialog::builder()
            .modal(true)
            .message(head)
            .detail(detail)
            .buttons([
                l("Annuler", "Cancel"),
                l("Continuer sur le processeur", "Continue on the processor"),
            ])
            .cancel_button(0)
            .default_button(0)
            .build();
        dlg.choose(Some(&a.0.window), None::<&gio::Cancellable>, move |r| {
            progress.state.lock().unwrap().answer = Some(matches!(r, Ok(1)));
        });
    }
    // finished?
    let done =
        a.1.borrow()
            .running
            .as_ref()
            .map(|r| r.1.is_finished())
            .unwrap_or(false);
    if done {
        let (_task, handle) = a.1.borrow_mut().running.take().unwrap();
        match handle.join() {
            Ok(Ok(msg)) => {
                if let Some(rest) = msg.strip_prefix("APERCU\n") {
                    let mut it = rest.lines();
                    let o = PathBuf::from(it.next().unwrap_or_default());
                    let p = PathBuf::from(it.next().unwrap_or_default());
                    a.1.borrow_mut().previews = Some((o, p.clone()));
                    set_status(
                        a,
                        l(
                            "Extrait prêt : écoute du résultat traité.",
                            "Excerpt ready: playing the processed result.",
                        ),
                        false,
                    );
                    play(a, &p);
                } else {
                    set_status(a, &msg, false);
                }
                a.0.bar.set_fraction(1.0);
                a.0.bar.set_text(Some("100 %"));
            }
            Ok(Err(e)) => {
                let msg = format!("{e:#}");
                let buf = a.0.log.buffer();
                buf.insert(
                    &mut buf.end_iter(),
                    &format!("{}  ✖ {msg}\n", chrono::Local::now().format("%H:%M:%S")),
                );
                set_status(a, &msg, true);
            }
            Err(_) => set_status(a, "internal error", true),
        }
        refresh(a);
    }
}

fn play(a: &App, f: &PathBuf) {
    stop_player(a);
    let c = ffmpeg::command("ffplay")
        .args(["-nodisp", "-autoexit", "-loglevel", "error"])
        .arg(f)
        .stdin(std::process::Stdio::null())
        .spawn();
    match c {
        Ok(c) => a.1.borrow_mut().player = Some(c),
        Err(_) => {
            let _ = gio::AppInfo::launch_default_for_uri(
                &gio::File::for_path(f).uri(),
                None::<&gio::AppLaunchContext>,
            );
        }
    }
}

fn stop_player(a: &App) {
    if let Some(mut c) = a.1.borrow_mut().player.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

fn connect(a: &App, film_btn: &gtk::Button, out_btn: &gtk::Button, quit: &gtk::Button) {
    let w = &a.0;
    {
        let a = a.clone();
        film_btn.connect_clicked(move |_| {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(l("Films et sons", "Films and audio")));
            for e in [
                "mkv", "mka", "mp4", "m4v", "mov", "avi", "ts", "m2ts", "ac3", "eac3", "dts",
                "wav", "flac", "MKV", "MP4",
            ] {
                filter.add_suffix(e);
            }
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            let dlg = gtk::FileDialog::builder()
                .title(l("Choisir le film", "Choose the film"))
                .filters(&filters)
                .build();
            let a2 = a.clone();
            dlg.open(Some(&a.0.window), None::<&gio::Cancellable>, move |r| {
                if let Ok(f) = r {
                    if let Some(p) = f.path() {
                        open_film(&a2, p);
                    }
                }
            });
        });
    }
    {
        let a = a.clone();
        out_btn.connect_clicked(move |_| {
            let dlg = gtk::FileDialog::builder()
                .title(l("Enregistrer le film traité", "Save the processed film"))
                .build();
            let cur = PathBuf::from(a.0.output.text().to_string());
            if let Some(n) = cur.file_name() {
                dlg.set_initial_name(Some(&n.to_string_lossy()));
            }
            if let Some(d) = cur.parent() {
                dlg.set_initial_folder(Some(&gio::File::for_path(d)));
            }
            let a2 = a.clone();
            dlg.save(Some(&a.0.window), None::<&gio::Cancellable>, move |r| {
                if let Ok(f) = r {
                    if let Some(p) = f.path() {
                        a2.0.output.set_text(&p.to_string_lossy());
                        read_settings(&a2);
                        refresh(&a2);
                    }
                }
            });
        });
    }
    {
        let a = a.clone();
        w.track.connect_selected_notify(move |_| {
            a.1.borrow_mut().previews = None;
            refresh(&a);
        });
    }
    for b in [
        (&w.start, Task::Export),
        (&w.prepare, Task::Prepare),
        (&w.preview_btn, Task::Preview),
    ] {
        let a = a.clone();
        let t = b.1;
        b.0.connect_clicked(move |_| start(&a, t));
    }
    {
        let a = a.clone();
        w.stop.connect_clicked(move |_| {
            a.1.borrow()
                .progress
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            set_status(&a, l("Arrêt en cours…", "Stopping…"), false);
        });
    }
    {
        let a2 = a.clone();
        w.play_orig.connect_clicked(move |_| {
            let p = a2.1.borrow().previews.clone();
            if let Some((o, _)) = p {
                play(&a2, &o);
            }
        });
        let a3 = a.clone();
        w.play_proc.connect_clicked(move |_| {
            let p = a3.1.borrow().previews.clone();
            if let Some((_, t)) = p {
                play(&a3, &t);
            }
        });
        let a4 = a.clone();
        w.stop_play.connect_clicked(move |_| stop_player(&a4));
    }
    {
        let a = a.clone();
        w.reset.connect_clicked(move |_| {
            let mut s = Settings::default();
            {
                let st = a.1.borrow();
                s.model_path = st.settings.model_path.clone();
                s.work_dir = st.settings.work_dir.clone();
            }
            load_settings_into_widgets(&a, &s);
            a.1.borrow_mut().settings = s;
            set_status(
                &a,
                l("Réglages d'origine rétablis.", "Default settings restored."),
                false,
            );
        });
    }
    {
        let a = a.clone();
        w.results.connect_clicked(move |_| {
            let out = a.1.borrow().output.clone();
            if let Some(o) = out {
                let target = o.parent().map(|p| p.to_path_buf()).unwrap_or(o);
                let _ = gio::AppInfo::launch_default_for_uri(
                    &gio::File::for_path(target).uri(),
                    None::<&gio::AppLaunchContext>,
                );
            }
        });
    }
    {
        let a = a.clone();
        w.clean.connect_clicked(move |_| {
            if let Some(j) = job(&a) {
                match pipeline::clean(&j) {
                    Ok(()) => set_status(
                        &a,
                        l("Fichiers de travail supprimés.", "Work files deleted."),
                        false,
                    ),
                    Err(e) => set_status(&a, &format!("{e:#}"), true),
                }
                a.1.borrow_mut().previews = None;
                refresh(&a);
            }
        });
    }
    {
        let a = a.clone();
        w.advanced.connect_clicked(move |_| advanced_dialog(&a));
    }
    {
        let win = w.window.clone();
        quit.connect_clicked(move |_| win.close());
    }
    {
        let a = a.clone();
        w.window.connect_close_request(move |_| {
            read_settings(&a);
            a.1.borrow().settings.save();
            a.1.borrow()
                .progress
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            stop_player(&a);
            glib::Propagation::Proceed
        });
    }
}

fn advanced_dialog(a: &App) {
    read_settings(a);
    let s = a.1.borrow().settings.clone();
    let win = gtk::Window::builder()
        .title(l("Réglages avancés", "Advanced settings"))
        .transient_for(&a.0.window)
        .modal(true)
        .default_width(620)
        .build();
    let g = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .margin_top(16)
        .margin_bottom(16)
        .margin_start(16)
        .margin_end(16)
        .build();
    let mut r = 0;
    let mut add = |text: &str, w: &gtk::Widget| {
        g.attach(&label(text), 0, r, 1, 1);
        g.attach(w, 1, r, 1, 1);
        r += 1;
    };
    let l1 = db_scale(-40.0, -10.0, 0.5, s.loudness1_lufs as f64, "LUFS");
    add(
        l(
            "Sonie de la voix avant compression :",
            "Voice loudness before compression:",
        ),
        l1.upcast_ref(),
    );
    let ct = db_scale(-60.0, 0.0, 0.5, s.comp_threshold_db as f64, "dB");
    add(
        l("Seuil du compresseur :", "Compressor threshold:"),
        ct.upcast_ref(),
    );
    let cr = db_scale(1.0, 10.0, 0.1, s.comp_ratio as f64, ": 1");
    add(
        l("Taux de compression :", "Compression ratio:"),
        cr.upcast_ref(),
    );
    let ca = db_scale(1.0, 100.0, 1.0, s.comp_attack_ms as f64, "ms");
    add(l("Attaque :", "Attack:"), ca.upcast_ref());
    let crl = db_scale(20.0, 1000.0, 10.0, s.comp_release_ms as f64, "ms");
    add(l("Relâchement :", "Release:"), crl.upcast_ref());
    let l2 = db_scale(-40.0, -10.0, 0.5, s.loudness2_lufs as f64, "LUFS");
    add(
        l("Sonie finale de la voix :", "Final voice loudness:"),
        l2.upcast_ref(),
    );
    let vl = db_scale(-12.0, 0.0, 0.5, s.voice_limit_db as f64, "dB");
    add(
        l("Seuil du limiteur de voix :", "Voice limiter threshold:"),
        vl.upcast_ref(),
    );
    let vc = db_scale(-6.0, 0.0, 0.1, s.voice_ceiling_db as f64, "dB");
    add(
        l("Niveau maximal de la voix :", "Voice peak level:"),
        vc.upcast_ref(),
    );
    let mp = db_scale(0.2, 5.0, 0.1, s.duck_max_pause as f64, "s");
    add(
        l(
            "Ducking : pause maximale dans un dialogue :",
            "Ducking: longest pause within dialogue:",
        ),
        mp.upcast_ref(),
    );
    let fd = db_scale(0.0, 2.0, 0.05, s.duck_fade_down as f64, "s");
    add(
        l("Ducking : durée de la baisse :", "Ducking: fade-down time:"),
        fd.upcast_ref(),
    );
    let fu = db_scale(0.0, 2.0, 0.05, s.duck_fade_up as f64, "s");
    add(
        l("Ducking : durée de la remontée :", "Ducking: fade-up time:"),
        fu.upcast_ref(),
    );
    let title_e = gtk::Entry::builder()
        .text(&s.track_title)
        .hexpand(true)
        .build();
    add(
        l("Nom de la nouvelle piste :", "Name of the new track:"),
        title_e.upcast_ref(),
    );
    let model_e = gtk::Entry::builder()
        .text(s.model_path.to_string_lossy().as_ref())
        .hexpand(true)
        .build();
    add(
        l("Modèle (bandit.onnx) :", "Model (bandit.onnx):"),
        model_e.upcast_ref(),
    );
    let work_e = gtk::Entry::builder()
        .text(s.work_dir.to_string_lossy().as_ref())
        .hexpand(true)
        .build();
    add(
        l("Dossier de travail :", "Work folder:"),
        work_e.upcast_ref(),
    );
    let ok = gtk::Button::with_label(l("Valider", "OK"));
    ok.add_css_class("suggested-action");
    let cancel = gtk::Button::with_label(l("Annuler", "Cancel"));
    let bb = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    bb.set_halign(gtk::Align::End);
    bb.append(&cancel);
    bb.append(&ok);
    g.attach(&bb, 0, r, 2, 1);
    win.set_child(Some(&g));
    {
        let w2 = win.clone();
        cancel.connect_clicked(move |_| w2.close());
    }
    {
        let a = a.clone();
        let w2 = win.clone();
        ok.connect_clicked(move |_| {
            {
                let mut st = a.1.borrow_mut();
                let s = &mut st.settings;
                s.loudness1_lufs = l1.value() as f32;
                s.comp_threshold_db = ct.value() as f32;
                s.comp_ratio = cr.value() as f32;
                s.comp_attack_ms = ca.value() as f32;
                s.comp_release_ms = crl.value() as f32;
                s.loudness2_lufs = l2.value() as f32;
                s.voice_limit_db = vl.value() as f32;
                s.voice_ceiling_db = vc.value() as f32;
                s.duck_max_pause = mp.value() as f32;
                s.duck_fade_down = fd.value() as f32;
                s.duck_fade_up = fu.value() as f32;
                s.track_title = title_e.text().to_string();
                s.model_path = PathBuf::from(model_e.text().to_string());
                s.work_dir = PathBuf::from(work_e.text().to_string());
                s.save();
            }
            refresh(&a);
            w2.close();
        });
    }
    win.present();
}
