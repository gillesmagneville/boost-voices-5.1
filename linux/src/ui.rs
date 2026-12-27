//! GTK 4 interface, in the style of Planche-Contact.

use crate::analysis;
use crate::ffmpeg::{self, MediaInfo};
use crate::format::{self, FileFormat};
use crate::i18n::{t, tf};
use crate::pipeline::{self, Job, Progress};
use crate::settings::{Bitrate, Channels, Codec, Precision, Settings, channel_names};
use crate::tracks::Edit;
use crate::{ensure_ort, hms, logs, report, tracks_ui, version, work};
use anyhow::Result;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub const APP_ID: &str = "io.github.gillesmagneville.BoostVoices";

const CSS: &str = "
.accent-progress progress { background-color: #e95420; border-radius: 3px; min-height: 6px; }
.accent-progress trough { min-height: 6px; }
scale trough highlight { background-image: none; background-color: #e95420; border-color: #e95420; }
checkbutton check:checked { background-color: #e95420; border-color: #e95420; color: white; }
checkbutton check:checked:disabled { background-image: none; background-color: alpha(#e95420, 0.6); border-color: transparent; color: white; }
notebook > header tab:checked { box-shadow: inset 0 -3px #e95420; }
button.start { background-image: none; background-color: #26a269; color: white; font-weight: bold; }
button.start:hover { background-color: #2ec27e; }
button.start:disabled { background-color: alpha(#26a269, 0.4); }
.section-title { font-weight: bold; margin-top: 6px; }
.settings scale { padding-top: 5px; padding-bottom: 5px; }
.log { font-family: monospace; font-size: 9pt; }
.big-title { font-size: 20pt; font-weight: bold; }
.dim { opacity: 0.7; }
";

#[derive(Clone, Copy, PartialEq)]
enum Task {
    Analyse,
    Preview,
    ExportExcerpt,
    Export,
}

struct State {
    /// The settings in use: the user's own or, for a film whose processing
    /// has begun, those of that film (see `update_lock`).
    settings: Settings,
    /// The user's own settings while those of a film are in use.
    own: Option<Settings>,
    input: Option<PathBuf>,
    info: Option<MediaInfo>,
    output: Option<PathBuf>,
    /// The names and languages of tracks changed for this film.
    tracks: Vec<Edit>,
    /// The last file written for this film, an excerpt or the whole film.
    written: Option<PathBuf>,
    running: Option<(Task, JoinHandle<Result<String>>)>,
    progress: Progress,
    log_len: usize,
    log_of: Option<FilmLog>,
    /// The window of the saved logs, and what refreshes its list.
    logs_window: Option<(gtk::Window, Rc<dyn Fn()>)>,
    /// The window is closing: it asks itself about the log.
    closing: bool,
    /// What the analysis found and suggests, until the user is shown it.
    suggestion: Suggestion,
    previews: Option<(PathBuf, PathBuf)>,
    player: Option<Child>,
    loading: bool,
    /// The window may close.
    quit: bool,
}

/// The text to show, and the settings when there was enough dialogue.
type Suggestion = Arc<Mutex<Option<(String, Option<Settings>)>>>;

/// The film whose log is in the window.
struct FilmLog {
    film: PathBuf,
    start: chrono::DateTime<chrono::Local>,
    /// Its file, once saved: saved again, the log replaces it.
    file: Option<PathBuf>,
    /// Something was logged since the user was last asked about saving it.
    unanswered: bool,
}

impl Task {
    /// The name of its button.
    fn name(self) -> &'static str {
        match self {
            Task::Analyse => t("Analyse and adjust"),
            Task::Preview => t("Listen to the excerpt"),
            Task::ExportExcerpt => t("Export the excerpt"),
            Task::Export => t("Start the export"),
        }
    }
    fn whole_film(self) -> bool {
        self == Task::Export
    }
}

impl State {
    fn locked(&self) -> bool {
        self.own.is_some()
    }
    /// Saves the user's own settings, never those of a film in progress.
    fn save_settings(&self) {
        self.own.as_ref().unwrap_or(&self.settings).save();
    }
    /// Changes a preference, which does not depend on the film.
    fn set_preference(&mut self, change: impl Fn(&mut Settings)) {
        change(&mut self.settings);
        if let Some(own) = &mut self.own {
            change(own);
        }
        self.save_settings();
    }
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
    eq_strength: gtk::Scale,
    raise_quiet: gtk::Scale,
    lower_loud: gtk::Scale,
    voice: gtk::CheckButton,
    duck: gtk::CheckButton,
    duck_db: gtk::Scale,
    duck_thr: gtk::Scale,
    finals: Vec<gtk::Scale>,
    ceiling: gtk::Scale,
    file_format: gtk::DropDown,
    /// What the format of the file does not keep.
    format_note: gtk::Label,
    /// Opens the window of the names of the tracks.
    track_names: gtk::Button,
    channels: gtk::DropDown,
    codec: gtk::DropDown,
    bitrate: gtk::DropDown,
    quality: gtk::DropDown,
    gpu: gtk::CheckButton,
    keep: gtk::CheckButton,
    forced_subs: gtk::CheckButton,
    keep_subs: gtk::CheckButton,
    subs_note: gtk::Label,
    preview_pos: gtk::Scale,
    preview_len: gtk::SpinButton,
    preview_btn: gtk::Button,
    export_excerpt: gtk::Button,
    play_orig: gtk::Button,
    play_proc: gtk::Button,
    stop_play: gtk::Button,
    analyse: gtk::Button,
    start: gtk::Button,
    stop: gtk::Button,
    advanced: gtk::Button,
    save_defaults: gtk::Button,
    reset: gtk::Button,
    results: gtk::Button,
    clean: gtk::Button,
    status: gtk::Label,
    bar: gtk::ProgressBar,
    log: gtk::TextView,
    save_log: gtk::Button,
    saved_logs: gtk::Button,
    lock_note: gtk::Label,
    /// Usable except during a processing.
    inputs: Vec<gtk::Widget>,
    /// The settings: also locked once the processing of the film has begun.
    tunables: Vec<gtk::Widget>,
}

/// Why the settings of a film are locked, and how to unlock them.
fn lock_note() -> String {
    format!(
        "🔒 {}",
        t(
            "Settings locked: this file keeps those with which its processing began, so that the sound stays the same from beginning to end. To change them, click “Clean up”: the processing then starts again from the beginning.",
        )
    )
}

type App = Rc<(W, RefCell<State>)>;

pub fn run(film: Option<PathBuf>, unsupported_language: Option<String>) -> Result<()> {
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
        apply_theme(&Settings::load().theme);
    });
    app.connect_activate(move |app| build(app, film.clone(), unsupported_language.clone()));
    let code = app.run_with_args::<&str>(&[]);
    if code != glib::ExitCode::SUCCESS {
        anyhow::bail!("GTK");
    }
    Ok(())
}

/// Theme names offered in the Preferences, as saved in the settings.
const THEMES: [&str; 3] = ["system", "dark", "light"];

/// Applies the interface theme. "system" follows the desktop (GTK theme and
/// the light / dark style of GNOME, also when it changes); "dark" and
/// "light" use the same GTK theme in its dark or light variant.
fn apply_theme(theme: &str) {
    let Some(gs) = gtk::Settings::default() else {
        return;
    };
    THEME.with(|th| {
        let mut th = th.borrow_mut();
        if th.original.is_none() {
            th.original = Some(
                gs.gtk_theme_name()
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
            );
            // GNOME's light / dark choice (Ubuntu also switches Yaru to
            // Yaru-dark); followed while "system" is chosen.
            th.desktop = gio::SettingsSchemaSource::default()
                .and_then(|src| src.lookup("org.gnome.desktop.interface", true))
                .filter(|schema| schema.has_key("color-scheme"))
                .map(|_| gio::Settings::new("org.gnome.desktop.interface"));
            if let Some(d) = &th.desktop {
                d.connect_changed(Some("color-scheme"), |d, _| {
                    let follow = THEME.with(|th| th.borrow().current == "system");
                    if let (true, Some(gs)) = (follow, gtk::Settings::default()) {
                        gs.set_gtk_application_prefer_dark_theme(
                            d.string("color-scheme") == "prefer-dark",
                        );
                    }
                });
            }
        }
        let original = th.original.clone().unwrap_or_default();
        let base = if original.to_lowercase().ends_with("-dark") {
            original[..original.len() - 5].to_string()
        } else {
            original.clone()
        };
        match theme {
            "dark" | "light" => {
                if !base.is_empty() {
                    gs.set_gtk_theme_name(Some(&base));
                }
                gs.set_gtk_application_prefer_dark_theme(theme == "dark");
            }
            _ => {
                if !original.is_empty() {
                    gs.set_gtk_theme_name(Some(&original));
                }
                let dark = th
                    .desktop
                    .as_ref()
                    .map(|d| d.string("color-scheme") == "prefer-dark")
                    .unwrap_or(false);
                gs.set_gtk_application_prefer_dark_theme(dark);
            }
        }
        th.current = theme.to_string();
    });
}

#[derive(Default)]
struct ThemeState {
    /// GTK theme of the desktop when the program started.
    original: Option<String>,
    desktop: Option<gio::Settings>,
    current: String,
}

thread_local! {
    static THEME: RefCell<ThemeState> = RefCell::new(ThemeState::default());
}

fn icon_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(a) = std::env::var_os("APPDIR") {
        v.push(PathBuf::from(a).join("share/icons"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("../share/icons"));
            v.push(d.join("../../share/icons"));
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
    let digits = match step {
        s if s < 0.1 => 2,
        s if s < 1.0 => 1,
        _ => 0,
    };
    s.set_digits(digits);
    s.set_format_value_func(move |_, v| format!("{v:.0$} {unit}", digits as usize));
    s
}

/// A labelled row; the tooltip goes on the label and on the control.
fn row(grid: &gtk::Grid, r: i32, text: &str, w: &impl IsA<gtk::Widget>, tip: &str) {
    let l = label(text);
    l.set_tooltip_text(Some(tip));
    w.as_ref().set_tooltip_text(Some(tip));
    grid.attach(&l, 0, r, 1, 1);
    grid.attach(w, 1, r, 1, 1);
}

/// The same tooltip on several widgets (a control and its label).
fn tip(widgets: &[&gtk::Widget], text: &str) {
    for w in widgets {
        w.set_tooltip_text(Some(text));
    }
}

/// Shows each string of a drop-down on one line, cut with “…” if needed.
fn ellipsized_items() -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
            let text = label("");
            text.set_ellipsize(gtk::pango::EllipsizeMode::End);
            item.set_child(Some(&text));
        }
    });
    factory.connect_bind(|_, item| {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>()
            && let Some(string) = item.item().and_downcast::<gtk::StringObject>()
            && let Some(text) = item.child().and_downcast::<gtk::Label>()
        {
            text.set_text(&string.string());
        }
    });
    factory
}

/// Calls `arrange(false)` when the window becomes too narrow for `content` as
/// `arrange(true)` lays it out (it depends on the language and the font), and
/// `arrange(true)` when it is wide enough again. At first, `content` is laid
/// out as wide.
fn fit_width(content: &gtk::Box, arrange: impl Fn(bool) + 'static) -> gtk::ScrolledWindow {
    // No scroll bar, but lets the window become narrower than its content.
    let area = gtk::ScrolledWindow::builder()
        .child(content)
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_width(true)
        .build();
    let wide = Cell::new(true);
    let needed = Cell::new(0);
    let content = content.clone();
    let weak = area.downgrade();
    let check = Rc::new(move || {
        let Some(area) = weak.upgrade() else { return };
        let least = || content.measure(gtk::Orientation::Horizontal, -1).0;
        if wide.get() {
            needed.set(least());
        }
        let fits = area.hadjustment().page_size() as i32 >= needed.get();
        if fits != wide.replace(fits) {
            arrange(fits);
            // The narrow layout is the smallest one.
            if !fits {
                area.set_min_content_width(least());
            }
        }
    });
    // Its width, or that of its content (a film with a long track name).
    let pending = Rc::new(Cell::new(false));
    area.hadjustment().connect_changed(move |_| {
        if !pending.replace(true) {
            // Once the layout in progress is over.
            let (check, pending) = (check.clone(), pending.clone());
            glib::idle_add_local_once(move || {
                pending.set(false);
                check();
            });
        }
    });
    area
}

fn build(app: &gtk::Application, film_arg: Option<PathBuf>, unsupported_language: Option<String>) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Boost Voices 5.1")
        // Every setting without scrolling; GTK reduces it to a smaller screen.
        .default_width(1360)
        .default_height(880)
        .icon_name("boost-voices")
        .build();
    // Title bar with a menu giving access to the Preferences: deliberately
    // not in the About tab, which stays purely informative (as in
    // Planche-Contact).
    let header = gtk::HeaderBar::new();
    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .tooltip_text(t("Menu"))
        .build();
    let popover = gtk::Popover::new();
    let menu_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    menu_box.set_margin_top(6);
    menu_box.set_margin_bottom(6);
    menu_box.set_margin_start(6);
    menu_box.set_margin_end(6);
    let prefs_item = gtk::Button::with_label(t("Preferences"));
    let work_item = gtk::Button::with_label(t("Work files…"));
    for item in [&prefs_item, &work_item] {
        item.add_css_class("flat");
        if let Some(lb) = item.child().and_then(|c| c.downcast::<gtk::Label>().ok()) {
            lb.set_xalign(0.0);
        }
        menu_box.append(item);
    }
    popover.set_child(Some(&menu_box));
    menu_button.set_popover(Some(&popover));
    header.pack_end(&menu_button);
    window.set_titlebar(Some(&header));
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
        .width_request(260)
        .placeholder_text(t("Video or audio (7.1, 5.1, stereo or mono)"))
        .build();
    let film_btn = gtk::Button::with_label(t("Choose…"));
    let film_label = label(t("File to process:"));
    let track_list = gtk::StringList::new(&[]);
    let track = gtk::DropDown::builder()
        .model(&track_list)
        .hexpand(true)
        .build();
    // A long track name is cut in the window, and whole in the list.
    track.set_list_factory(track.factory().as_ref());
    track.set_factory(Some(&ellipsized_items()));
    let film_info = label("");
    film_info.add_css_class("dim");
    let track_label = label(t("Audio track:"));
    tip(
        &[track_label.upcast_ref(), track.upcast_ref()],
        t(
            "The audio track to process. A 5.1 or 7.1 track is used as it is; a stereo or mono track becomes a pseudo 5.1 track.",
        ),
    );
    let output = gtk::Entry::builder().hexpand(true).build();
    let out_btn = gtk::Button::with_label(t("Choose…"));
    let output_label = label(t("Output file:"));
    tip(
        &[output_label.upcast_ref(), output.upcast_ref()],
        t(
            "The file written with the processed track. You can also type another name or folder here.",
        ),
    );
    let format_label = label(t("File format:"));
    // Its list depends on the film (see `show_format`).
    let file_format = gtk::DropDown::from_strings(&[]);
    tip(
        &[format_label.upcast_ref(), file_format.upcast_ref()],
        t(
            "Format of the output file. For a video, MKV keeps everything; MP4 and MOV are read by more devices, but keep neither subtitles made of pictures nor every audio track. For sound without picture, MKA keeps the original tracks; the other formats hold the new track alone. What the chosen format does not keep is written next to it. It does not touch the processing: it can still be changed when the settings are locked.",
        ),
    );
    let format_note = label("");
    format_note.set_wrap(true);
    format_note.set_visible(false);
    let track_names = gtk::Button::with_label(t("Track names…"));
    track_names.set_tooltip_text(Some(t(
        "Changes the name and the language of each track of the output file: picture, sound, subtitles. They do not touch the sound: they can still be changed when the settings are locked.",
    )));
    // Placed by `arrange`, below.
    let file_widgets: [gtk::Widget; 13] = [
        film_label.upcast(),
        film.clone().upcast(),
        film_btn.clone().upcast(),
        track_label.upcast(),
        track.clone().upcast(),
        film_info.clone().upcast(),
        output_label.upcast(),
        output.clone().upcast(),
        out_btn.clone().upcast(),
        format_label.upcast(),
        file_format.clone().upcast(),
        track_names.clone().upcast(),
        format_note.clone().upcast(),
    ];
    page.append(&files);

    let s = Settings::load();
    let settings_grid = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(14)
        .column_homogeneous(false)
        .build();
    settings_grid.add_css_class("settings");
    // column 1: voice + ducking
    let left = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .hexpand(true)
        .build();
    left.attach(&title(t("Voice (Centre channel)")), 0, 0, 2, 1);
    let ambiance = db_scale(-40.0, 0.0, 0.5, s.ambiance_db as f64, "dB");
    row(
        &left,
        1,
        t("Ambiance kept in the Centre:"),
        &ambiance,
        t(
            "How much of the music and effects stays in the Centre channel, under the voice. Lower = clearer voice; higher = closer to the original Centre.",
        ),
    );
    let eq = gtk::CheckButton::with_label(t("Clarity EQ on the voice:"));
    eq.set_active(s.eq_enabled);
    let eq_tip = t(
        "Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.",
    );
    eq.set_tooltip_text(Some(eq_tip));
    left.attach(&eq, 0, 2, 1, 1);
    let eq_strength = db_scale(0.0, 100.0, 5.0, s.eq_strength as f64, "%");
    eq_strength.set_format_value_func(|_, v| format!("{v:.0} %"));
    eq_strength.set_tooltip_text(Some(eq_tip));
    left.attach(&eq_strength, 1, 2, 1, 1);
    let raise_quiet = db_scale(0.0, 100.0, 5.0, s.raise_quiet as f64, "%");
    raise_quiet.set_format_value_func(|_, v| format!("{v:.0} %"));
    row(
        &left,
        3,
        t("Raise the quiet voices:"),
        &raise_quiet,
        t(
            "Compares each line of dialogue with the usual level of the voices of the file and raises the quiet and whispered ones. 50 % = half of the difference is taken away: a whisper is still a whisper, but you understand it. 0 % = quiet lines left as they are.",
        ),
    );
    let lower_loud = db_scale(0.0, 100.0, 5.0, s.lower_loud as f64, "%");
    lower_loud.set_format_value_func(|_, v| format!("{v:.0} %"));
    row(
        &left,
        4,
        t("Lower the loud voices:"),
        &lower_loud,
        t(
            "Does the same for the loud lines and shouts: 50 % = half of the difference is taken away. The compressor (“Even voice level”) already holds them back: leave 0 % if you want shouts to stay strong.",
        ),
    );
    let voice =
        gtk::CheckButton::with_label(t("Even voice level (normalisation, compressor, limiter)"));
    voice.set_active(s.voice_processing);
    voice.set_tooltip_text(Some(t("Brings the voice to an even loudness (normalisation, compressor, limiter): quiet lines are raised, loud ones held back.")));
    left.attach(&voice, 0, 5, 2, 1);
    left.attach(
        &title(t(
            "Lower the ambiance while people speak (fronts and rears)",
        )),
        0,
        6,
        2,
        1,
    );
    let duck = gtk::CheckButton::with_label(t("Enable ducking"));
    duck.set_active(s.duck_enabled);
    duck.set_tooltip_text(Some(t("Lowers the music and effects of the other channels (fronts and rears) while someone speaks, so that the voice stands out.")));
    left.attach(&duck, 0, 7, 2, 1);
    let duck_db = db_scale(-30.0, 0.0, 0.5, s.duck_db as f64, "dB");
    row(
        &left,
        8,
        t("Reduction during dialogue:"),
        &duck_db,
        t("How much the fronts and rears are lowered during the dialogue. 0 dB = no lowering."),
    );
    let duck_thr = db_scale(-60.0, -10.0, 1.0, s.duck_threshold_db as f64, "dB");
    row(
        &left,
        9,
        t("Voice detection threshold:"),
        &duck_thr,
        t(
            "Level of the separated voice above which it counts as speech. Lower it if quiet lines are missed; raise it if the ambiance drops while nobody speaks.",
        ),
    );
    // The default settings, under the settings they concern.
    let save_defaults = gtk::Button::with_label(t("Save as default"));
    save_defaults.set_tooltip_text(Some(t("Keeps the current settings, advanced ones included, as your default settings: the program starts with them, and “Reset” brings them back.")));
    let reset = gtk::Button::with_label(t("Reset"));
    reset.set_tooltip_text(Some(t("Puts every setting back to its default value: yours if you saved some, or the original ones (the Preferences and the work folder are kept).")));
    let defaults_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    defaults_row.append(&save_defaults);
    defaults_row.append(&reset);
    left.attach(&defaults_row, 0, 10, 2, 1);
    // column 2: final levels
    let right = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .hexpand(true)
        .build();
    right.attach(
        &title(t("Final level of each channel (after every effect)")),
        0,
        0,
        2,
        1,
    );
    let mut finals = Vec::new();
    for (i, name) in channel_names().iter().enumerate() {
        let sc = db_scale(-24.0, 6.0, 0.5, s.final_db[i] as f64, "dB");
        row(
            &right,
            1 + i as i32,
            &tf("{name}:", &[("name", name)]),
            &sc,
            t(
                "Level of this channel in the final track, applied after every effect (ducking, limiter). 0 dB = unchanged. Above 0 dB the channel is made louder; a safety limiter then keeps it from clipping, but loud scenes may sound crushed.",
            ),
        );
        finals.push(sc);
    }
    let ceiling = db_scale(-6.0, 0.0, 0.1, s.limiter_db as f64, "dBFS");
    row(
        &right,
        7,
        t("Anti-clipping ceiling:"),
        &ceiling,
        t(
            "Highest peak allowed on every channel: a limiter keeps the sound below it so that it never clips.",
        ),
    );
    // column 3: the output file, then the separation
    let file_grid = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .hexpand(true)
        .build();
    file_grid.attach(&title(t("New track and output file")), 0, 0, 2, 1);
    let channel_choices = Channels::ALL.map(|c| c.label());
    let channels = gtk::DropDown::from_strings(&channel_choices);
    channels.set_selected(channels_index(s.channels));
    let channels_label = label(t("Channels:"));
    tip(
        &[channels_label.upcast_ref(), channels.upcast_ref()],
        t(
            "Number of channels of the new track. 5.1: for a home cinema. As in the original: as many as the track you process. Stereo: for a television, a computer or headphones; the voices go to both sides, as loud as in 5.1. 7.1: from a track with fewer channels, the sides and the back share the two rears of the 5.1, so nothing more is heard; the sound is then written in FLAC, which fewer devices read.",
        ),
    );
    file_grid.attach(&channels_label, 0, 1, 1, 1);
    channels.set_hexpand(true);
    file_grid.attach(&channels, 1, 1, 1, 1);
    let codec_names: Vec<&str> = Codec::ALL.iter().map(|c| c.label()).collect();
    let codec = gtk::DropDown::from_strings(&codec_names);
    codec.set_selected(Codec::ALL.iter().position(|c| *c == s.codec).unwrap_or(0) as u32);
    let codec_label = label(t("Audio format:"));
    tip(
        &[codec_label.upcast_ref(), codec.upcast_ref()],
        t(
            "Audio format of the new track. AC3 is read by every player and TV; E-AC3 sounds better but some older devices cannot read it; FLAC is lossless but makes a large file.",
        ),
    );
    codec.set_hexpand(true);
    file_grid.attach(&codec_label, 0, 2, 1, 1);
    file_grid.attach(&codec, 1, 2, 1, 1);
    let bitrate_names: Vec<&str> = Bitrate::ALL.iter().map(|b| b.label()).collect();
    let bitrate = gtk::DropDown::from_strings(&bitrate_names);
    bitrate.set_selected(bitrate_index(s.bitrate));
    let bitrate_label = label(t("Bit rate:"));
    tip(
        &[bitrate_label.upcast_ref(), bitrate.upcast_ref()],
        t(
            "Bit rate of the new track, for AC3 and E-AC3. Same as the original track: that of the track you process, but at least 384 kb/s. If it is above what the format allows (640 kb/s in AC3, 1024 kb/s in E-AC3), a window asks you to choose. If a player cannot read the new track, try 448 kb/s.",
        ),
    );
    file_grid.attach(&bitrate_label, 0, 3, 1, 1);
    file_grid.attach(&bitrate, 1, 3, 1, 1);
    let quality = gtk::DropDown::from_strings(&[t("best"), t("fast (2× shorter)")]);
    quality.set_selected(if s.overlap >= 4 { 0 } else { 1 });
    let quality_label = label(t("Separation quality:"));
    tip(
        &[quality_label.upcast_ref(), quality.upcast_ref()],
        t(
            "Best: each moment is separated in 4 overlapping blocks, for the cleanest voice. Fast: 2 blocks, about twice as fast, slightly less clean.",
        ),
    );
    let gpu = gtk::CheckButton::with_label(t("Graphics card"));
    gpu.set_active(s.use_gpu);
    gpu.set_tooltip_text(Some(t("Runs the voice separation on the graphics card (much faster). Unticked, or if the card cannot be used, the processor does it.")));
    let separation = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .build();
    separation.attach(&title(t("Voice separation")), 0, 0, 2, 1);
    quality.set_hexpand(true);
    separation.attach(&quality_label, 0, 1, 1, 1);
    separation.attach(&quality, 1, 1, 1, 1);
    separation.attach(&gpu, 0, 2, 2, 1);
    // What goes in the output file next to the new track. The choices about
    // the subtitles are greyed out for a sound file, or when the film has no
    // forced subtitles in the language of the interface (see `refresh`).
    let keep = gtk::CheckButton::with_label(t("Keep the original audio tracks"));
    keep.set_active(s.keep_original_audio);
    keep.set_tooltip_text(Some(t("Also copies the original audio tracks into the output file, after the new track (which stays the default one).")));
    let kept = gtk::Box::new(gtk::Orientation::Vertical, 6);
    kept.append(&keep);
    let forced_subs = gtk::CheckButton::with_label(t("Forced subtitles shown by default"));
    forced_subs.set_active(s.forced_subtitles);
    forced_subs.set_tooltip_text(Some(t("If the video has forced subtitles (those that translate only the foreign lines) in the language of the interface, puts them first and marks them “default” and “forced”, so that players show them by themselves.")));
    kept.append(&forced_subs);
    let keep_subs = gtk::CheckButton::with_label(t("Keep the other subtitles"));
    keep_subs.set_active(s.keep_other_subtitles);
    keep_subs.set_tooltip_text(Some(t("Also copies the other subtitle tracks, after the forced ones. Unticked, only the forced subtitles are kept in the output file.")));
    let subs_note = label("");
    subs_note.add_css_class("dim");
    subs_note.set_ellipsize(gtk::pango::EllipsizeMode::End);
    subs_note.set_hexpand(true);
    let keep_subs_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    keep_subs_row.append(&keep_subs);
    keep_subs_row.append(&subs_note);
    kept.append(&keep_subs_row);
    let third = gtk::Box::new(gtk::Orientation::Vertical, 6);
    third.append(&file_grid);
    third.append(&kept);
    third.append(&separation);
    let separator = gtk::Separator::new(gtk::Orientation::Vertical);
    settings_grid.attach(&left, 0, 0, 1, 1);
    settings_grid.attach(&gtk::Separator::new(gtk::Orientation::Vertical), 1, 0, 1, 1);
    settings_grid.attach(&right, 2, 0, 1, 1);
    settings_grid.attach(&separator, 3, 0, 1, 1);
    page.append(&settings_grid);

    // The excerpt: where and how long, then what to do with it.
    let prev = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let pos_label = label(t("Excerpt from:"));
    prev.append(&pos_label);
    let preview_pos = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
    preview_pos.set_hexpand(true);
    preview_pos.set_draw_value(true);
    preview_pos.set_value_pos(gtk::PositionType::Right);
    preview_pos.set_format_value_func(|_, v| hms(v));
    tip(
        &[pos_label.upcast_ref(), preview_pos.upcast_ref()],
        t(
            "Moment where the excerpt starts. With a picture, it can start a few seconds earlier: a video can only be cut on certain pictures.",
        ),
    );
    prev.append(&preview_pos);
    let len_label = label(t("Length (s):"));
    let (shortest, longest) = EXCERPT_LENGTHS;
    let preview_len = gtk::SpinButton::with_range(shortest, longest, 5.0);
    preview_len.set_value(s.excerpt_seconds as f64);
    tip(
        &[len_label.upcast_ref(), preview_len.upcast_ref()],
        t(
            "Length of the excerpt, in seconds (5 to 600). A longer excerpt takes longer to separate.",
        ),
    );
    prev.append(&len_label);
    prev.append(&preview_len);
    let excerpt_place = prev;
    let prev = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let preview_btn = gtk::Button::with_label(t("Listen to the excerpt"));
    preview_btn.set_tooltip_text(Some(t(
        "Renders the excerpt with the current settings, then plays it. Only this excerpt is separated, not the whole file (about a minute for 30 seconds).",
    )));
    let play_orig = gtk::Button::with_label(t("▶ Original"));
    let play_proc = gtk::Button::with_label(t("▶ Processed"));
    let stop_play = gtk::Button::with_label("■");
    play_orig.set_tooltip_text(Some(t("Plays the original excerpt, to compare.")));
    play_proc.set_tooltip_text(Some(t("Plays the processed excerpt.")));
    stop_play.set_tooltip_text(Some(t("Stops playback.")));
    let export_excerpt = gtk::Button::with_label(t("Export the excerpt"));
    export_excerpt.set_tooltip_text(Some(t(
        "Writes the excerpt to a file, with the current settings, as the export would write the whole file: to try it on your television or your amplifier. The file is named “<name>-voice-test-<length>” and goes in the folder of the output file. An earlier excerpt is never replaced.",
    )));
    for b in [
        &preview_btn,
        &play_orig,
        &play_proc,
        &stop_play,
        &export_excerpt,
    ] {
        prev.append(b);
    }
    let excerpt_buttons = prev;

    // buttons
    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let analyse = gtk::Button::with_label(t("Analyse and adjust"));
    analyse.set_tooltip_text(Some(t("Optional: finds the dialogue in samples of the file, measures the voices and the ambiance, and suggests the settings that suit them. You choose whether to use them, and can then change them. Takes a few minutes, once per file; the export takes as long as before.")));
    let start = gtk::Button::with_label(t("Start the export"));
    start.add_css_class("start");
    start.set_tooltip_text(Some(t("Processes the whole file and writes the output file. The voice separation by the AI, the longest step, comes first; it is done once per file. It locks the settings until “Clean up”: judge them first on an excerpt.")));
    let stop = gtk::Button::with_label(t("Stop"));
    stop.set_tooltip_text(Some(t("Stops the running processing. An interrupted voice separation resumes where it stopped the next time.")));
    let advanced = gtk::Button::with_label(t("Advanced settings…"));
    advanced.set_tooltip_text(Some(t("Finer settings: voice loudness and compressor, ducking timings, name of the new track, work folder, and where the separation model is.")));
    let results = gtk::Button::with_label(t("Show the result"));
    results.set_tooltip_text(Some(t(
        "Opens the folder of the file produced by the last export.",
    )));
    let clean = gtk::Button::with_label(t("Clean up"));
    clean.set_tooltip_text(Some(t(
        "Deletes the work files made for this file (about 5 GB for 2 hours) and unlocks the settings. Processing it again then starts from the beginning.",
    )));
    let quit = gtk::Button::with_label(t("Quit"));
    for b in [&analyse, &start, &stop, &advanced, &results, &clean] {
        btns.append(b);
    }
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    btns.append(&spacer);
    btns.append(&quit);
    // Bottom part, always visible (outside the scrolling form): excerpt, buttons,
    // status, progress and log.
    let bottom = gtk::Box::new(gtk::Orientation::Vertical, 8);
    bottom.set_margin_top(6);
    bottom.set_margin_bottom(14);
    bottom.set_margin_start(20);
    bottom.set_margin_end(20);
    let excerpt = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    excerpt_place.set_hexpand(true);
    excerpt.append(&excerpt_place);
    excerpt.append(&excerpt_buttons);
    bottom.append(&excerpt);
    // Says why the settings are greyed out, and how to change them.
    let lock_note = label("");
    lock_note.set_wrap(true);
    lock_note.set_visible(false);
    bottom.append(&lock_note);
    bottom.append(&btns);
    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_selectable(true);
    status.set_visible(false);
    bottom.append(&status);
    let bar = gtk::ProgressBar::new();
    bar.add_css_class("accent-progress");
    bottom.append(&bar);
    let log_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    log_head.append(&title(t("Log")));
    let log_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    log_spacer.set_hexpand(true);
    log_head.append(&log_spacer);
    let copy_log = gtk::Button::with_label(t("Copy the log"));
    let save_log = gtk::Button::with_label(t("Save the log"));
    save_log.set_tooltip_text(Some(t(
        "Keeps this log, with the settings used, in the saved logs.",
    )));
    let saved_logs = gtk::Button::with_label(t("Saved logs…"));
    saved_logs.set_tooltip_text(Some(t(
        "Opens the logs you saved, to read them again or delete them.",
    )));
    log_head.append(&save_log);
    log_head.append(&copy_log);
    log_head.append(&saved_logs);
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
        .min_content_height(54)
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
    copy_on_click(&copy_log, &log);
    // Three columns of settings; two on a window too narrow for three, with
    // the third one below.
    let arrange = move |wide: bool| {
        // Column, row and number of columns of each of `file_widgets`.
        let places = if wide {
            [
                (0, 0, 1),
                (1, 0, 1),
                (2, 0, 1),
                (3, 0, 1),
                (4, 0, 1),
                (5, 0, 1),
                (0, 1, 1),
                (1, 1, 1),
                (2, 1, 1),
                (3, 1, 1),
                (4, 1, 1),
                (5, 1, 1),
                (1, 2, 5),
            ]
        } else {
            [
                (0, 0, 1),
                (1, 0, 2),
                (3, 0, 1),
                (0, 1, 1),
                (1, 1, 1),
                (2, 1, 2),
                (0, 2, 1),
                (1, 2, 2),
                (3, 2, 1),
                (0, 3, 1),
                (1, 3, 1),
                (2, 3, 2),
                (1, 4, 3),
            ]
        };
        for widget in &file_widgets {
            if widget.parent().is_some() {
                files.remove(widget);
            }
        }
        for (widget, (column, row, columns)) in file_widgets.iter().zip(places) {
            files.attach(widget, column, row, columns, 1);
        }
        if third.parent().is_some() {
            settings_grid.remove(&third);
        }
        if wide {
            settings_grid.attach(&third, 4, 0, 1, 1);
        } else {
            settings_grid.attach(&third, 0, 1, 3, 1);
        }
        separator.set_visible(wide);
        let (column, line) = (gtk::Orientation::Vertical, gtk::Orientation::Horizontal);
        third.set_orientation(if wide { column } else { line });
        third.set_spacing(if wide { 6 } else { 20 });
        excerpt.set_orientation(if wide { line } else { column });
    };
    arrange(true);
    let tab = fit_width(&tab, arrange);
    notebook.append_page(&tab, Some(&gtk::Label::new(Some(t("Processing")))));
    notebook.append_page(&help_page(&window), Some(&gtk::Label::new(Some(t("Help")))));
    notebook.append_page(&about_page(), Some(&gtk::Label::new(Some(t("About")))));

    let inputs: Vec<gtk::Widget> = vec![
        film_btn.clone().upcast(),
        track.clone().upcast(),
        output.clone().upcast(),
        file_format.clone().upcast(),
        out_btn.clone().upcast(),
        preview_pos.clone().upcast(),
        preview_len.clone().upcast(),
        advanced.clone().upcast(),
    ];
    let mut tunables: Vec<gtk::Widget> = vec![
        ambiance.clone().upcast(),
        eq.clone().upcast(),
        eq_strength.clone().upcast(),
        raise_quiet.clone().upcast(),
        lower_loud.clone().upcast(),
        voice.clone().upcast(),
        duck.clone().upcast(),
        duck_db.clone().upcast(),
        duck_thr.clone().upcast(),
        ceiling.clone().upcast(),
        channels.clone().upcast(),
        codec.clone().upcast(),
        quality.clone().upcast(),
        gpu.clone().upcast(),
        keep.clone().upcast(),
        save_defaults.clone().upcast(),
        reset.clone().upcast(),
    ];
    tunables.extend(finals.iter().map(|f| f.clone().upcast::<gtk::Widget>()));

    let w = W {
        window: window.clone(),
        film,
        track,
        track_list,
        film_info,
        output,
        ambiance,
        eq,
        eq_strength,
        raise_quiet,
        lower_loud,
        voice,
        duck,
        duck_db,
        duck_thr,
        finals,
        ceiling,
        file_format,
        format_note,
        track_names,
        channels,
        codec,
        bitrate,
        quality,
        gpu,
        keep,
        forced_subs,
        keep_subs,
        subs_note,
        preview_pos,
        preview_len,
        preview_btn,
        export_excerpt,
        play_orig,
        play_proc,
        stop_play,
        analyse,
        start,
        stop,
        advanced,
        save_defaults,
        reset,
        results,
        clean,
        status,
        bar,
        log,
        save_log,
        saved_logs,
        lock_note,
        inputs,
        tunables,
    };
    let st = State {
        settings: s,
        own: None,
        input: None,
        info: None,
        output: None,
        tracks: Vec::new(),
        written: None,
        running: None,
        progress: Progress::default(),
        log_len: 0,
        log_of: None,
        logs_window: None,
        closing: false,
        suggestion: Suggestion::default(),
        previews: None,
        player: None,
        loading: false,
        quit: false,
    };
    let a: App = Rc::new((w, RefCell::new(st)));

    connect(&a, &film_btn, &out_btn, &quit);
    {
        let a = a.clone();
        let popover = popover.clone();
        prefs_item.connect_clicked(move |_| {
            popover.popdown();
            preferences_dialog(&a);
        });
    }
    {
        let a = a.clone();
        let popover = popover.clone();
        work_item.connect_clicked(move |_| {
            popover.popdown();
            work_files_window(&a);
        });
    }
    if let Some(note) = a.1.borrow().settings.ignored_model_note() {
        a.1.borrow().progress.log(&note);
    }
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
    // System language with no translation: said once, after the window is shown.
    if let Some(code) = unsupported_language {
        let dlg = gtk::AlertDialog::builder()
            .modal(true)
            .message(t("Language not available"))
            .detail(tf(
                "No translation is available for the language of your system ({code}). English is used instead.",
                &[("code", &code)],
            ))
            .buttons([t("OK")])
            .build();
        dlg.show(Some(&window));
    }
}

fn log_text(log: &gtk::TextView) -> String {
    let buf = log.buffer();
    buf.text(&buf.start_iter(), &buf.end_iter(), false).into()
}

fn copy_on_click(button: &gtk::Button, log: &gtk::TextView) {
    let log = log.clone();
    button.connect_clicked(move |b| b.clipboard().set_text(&log_text(&log)));
}

fn preferences_dialog(a: &App) {
    let win = gtk::Window::builder()
        .title(t("Preferences"))
        .transient_for(&a.0.window)
        .modal(true)
        .default_width(360)
        .build();
    let b = gtk::Box::new(gtk::Orientation::Vertical, 14);
    b.set_margin_top(20);
    b.set_margin_bottom(20);
    b.set_margin_start(20);
    b.set_margin_end(20);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let lang_label = gtk::Label::new(Some(t("Language:")));
    row.append(&lang_label);
    // Language names in their own language (usual convention for language pickers).
    let names: Vec<&str> = crate::i18n::AVAILABLE
        .iter()
        .map(|c| match *c {
            "system" => t("System language"),
            "en" => "English",
            "fr" => "Français",
            "de" => "Deutsch",
            "es" => "Español",
            other => other,
        })
        .collect();
    let dd = gtk::DropDown::from_strings(&names);
    let current = a.1.borrow().settings.language.clone();
    dd.set_selected(
        crate::i18n::AVAILABLE
            .iter()
            .position(|c| *c == current)
            .unwrap_or(0) as u32,
    );
    dd.set_hexpand(true);
    tip(
        &[lang_label.upcast_ref(), dd.upcast_ref()],
        t("Language of the interface and of the manual."),
    );
    row.append(&dd);
    b.append(&row);
    let notice = gtk::Label::new(Some(t(
        "Restart the application to apply this change of language.",
    )));
    notice.add_css_class("dim");
    notice.set_wrap(true);
    notice.set_xalign(0.0);
    notice.set_visible(false);
    b.append(&notice);
    {
        let a = a.clone();
        let notice = notice.clone();
        dd.connect_selected_notify(move |d| {
            let code = crate::i18n::AVAILABLE
                [(d.selected() as usize).min(crate::i18n::AVAILABLE.len() - 1)];
            read_settings(&a);
            let mut st = a.1.borrow_mut();
            if st.settings.language != code {
                st.set_preference(|s| s.language = code.to_string());
                notice.set_visible(true);
            }
        });
    }
    // Interface theme, applied at once.
    let trow = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let theme_label = gtk::Label::new(Some(t("Theme:")));
    trow.append(&theme_label);
    let tdd = gtk::DropDown::from_strings(&[t("System theme"), t("Dark"), t("Light")]);
    let cur_theme = a.1.borrow().settings.theme.clone();
    tdd.set_selected(THEMES.iter().position(|x| *x == cur_theme).unwrap_or(0) as u32);
    tdd.set_hexpand(true);
    tip(
        &[theme_label.upcast_ref(), tdd.upcast_ref()],
        t("Colours of the interface: those of the system, dark or light."),
    );
    trow.append(&tdd);
    b.append(&trow);
    {
        let a = a.clone();
        tdd.connect_selected_notify(move |d| {
            let theme = THEMES[(d.selected() as usize).min(THEMES.len() - 1)];
            apply_theme(theme);
            read_settings(&a);
            let mut st = a.1.borrow_mut();
            if st.settings.theme != theme {
                st.set_preference(|s| s.theme = theme.to_string());
            }
        });
    }
    // Number format of the model on the graphics card.
    let prow = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let prec_label = gtk::Label::new(Some(t("Calculation precision:")));
    prow.append(&prec_label);
    let plabels: Vec<&str> = Precision::ALL.iter().map(|p| p.label()).collect();
    let pdd = gtk::DropDown::from_strings(&plabels);
    let cur = a.1.borrow().settings.precision;
    pdd.set_selected(Precision::ALL.iter().position(|p| *p == cur).unwrap_or(0) as u32);
    pdd.set_hexpand(true);
    // It changes the sound: locked like the settings of the film.
    pdd.set_sensitive(!a.1.borrow().locked() && a.1.borrow().running.is_none());
    tip(
        &[prec_label.upcast_ref(), pdd.upcast_ref()],
        t(
            "Number format used by the separation model on the graphics card. Automatic picks the fastest one for this computer.",
        ),
    );
    prow.append(&pdd);
    b.append(&prow);
    let explain = gtk::Label::new(Some(t(
        "In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB).",
    )));
    explain.add_css_class("dim");
    explain.set_wrap(true);
    explain.set_xalign(0.0);
    explain.set_max_width_chars(50);
    b.append(&explain);
    let last = crate::settings::speed_test_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|c| {
            let l: Vec<&str> = c.lines().collect();
            (l.len() >= 3).then(|| {
                tf(
                    "Last speed test: {list}. Kept: {precision}.",
                    &[("list", &l[2]), ("precision", &l[1])],
                )
            })
        });
    if let Some(last) = last {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let lbl = gtk::Label::new(Some(&last));
        lbl.set_wrap(true);
        lbl.set_xalign(0.0);
        lbl.set_hexpand(true);
        lbl.set_max_width_chars(40);
        row.append(&lbl);
        let again = gtk::Button::with_label(t("Test again"));
        again.set_tooltip_text(Some(t(
            "The speed test will be made again at the next separation.",
        )));
        {
            let lbl = lbl.clone();
            again.connect_clicked(move |btn| {
                if let Some(f) = crate::settings::speed_test_file() {
                    let _ = std::fs::remove_file(f);
                }
                lbl.set_text(t(
                    "The speed test will be made again at the next separation.",
                ));
                btn.set_sensitive(false);
            });
        }
        row.append(&again);
        b.append(&row);
    }
    {
        let a = a.clone();
        pdd.connect_selected_notify(move |d| {
            let p = Precision::ALL[(d.selected() as usize).min(Precision::ALL.len() - 1)];
            read_settings(&a);
            let mut st = a.1.borrow_mut();
            if st.settings.precision != p {
                st.settings.precision = p;
                st.save_settings();
            }
        });
    }
    win.set_child(Some(&b));
    win.present();
}

pub const AUTHOR_NAME: &str = "Gilles MAGNEVILLE";

/// Folders where the manuals may be (installed package, AppImage, sources).
fn docs_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("docs"));
            v.push(d.join("../share/boost-voices/docs"));
            v.push(d.join("../../share/boost-voices/docs"));
            v.push(d.join("../../docs"));
            v.push(d.join("../../../docs"));
        }
    }
    if let Some(a) = std::env::var_os("APPDIR") {
        v.push(PathBuf::from(a).join("share/boost-voices/docs"));
    }
    v.push(PathBuf::from("/usr/share/boost-voices/docs"));
    v
}

/// The manual in the interface language, or the English one.
fn manual_path() -> Option<PathBuf> {
    // French is the reference manual (no suffix), as in Planche-Contact.
    let name_of = |l: &str| {
        if l == "fr" {
            "boost-voices-manual.html".to_string()
        } else {
            format!("boost-voices-manual.{l}.html")
        }
    };
    let lang = crate::i18n::language();
    for name in [name_of(lang), name_of("en"), name_of("fr")] {
        for d in docs_dirs() {
            let p = d.join(&name);
            if p.exists() {
                // Shown under the button: without the "../" of the search.
                return Some(p.canonicalize().unwrap_or(p));
            }
        }
    }
    None
}

/// Opens a file with its default application (`folder`: opens the folder
/// that holds it instead). Through the desktop portal when there is one: it
/// hands the file itself to the application, which also works for sandboxed
/// browsers (Snap, Flatpak) that cannot read /usr/share or the AppImage.
/// If that fails: the default application directly, then xdg-open; `on_error`
/// gets the error when nothing worked.
fn open_file(
    window: &gtk::ApplicationWindow,
    path: &Path,
    folder: bool,
    on_error: impl Fn(String) + 'static,
) {
    let launcher = gtk::FileLauncher::new(Some(&gio::File::for_path(path)));
    let target = if folder {
        path.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.to_path_buf())
    } else {
        path.to_path_buf()
    };
    let done = move |r: Result<(), glib::Error>| {
        let Err(e) = r else { return };
        if e.matches(gtk::DialogError::Dismissed) {
            return;
        }
        let uri = gio::File::for_path(&target).uri();
        if gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>).is_ok() {
            return;
        }
        if std::process::Command::new("xdg-open")
            .arg(&target)
            .stdin(std::process::Stdio::null())
            .spawn()
            .is_ok()
        {
            return;
        }
        on_error(e.to_string());
    };
    if folder {
        launcher.open_containing_folder(Some(window), None::<&gio::Cancellable>, done);
    } else {
        launcher.launch(Some(window), None::<&gio::Cancellable>, done);
    }
}

fn help_page(window: &gtk::ApplicationWindow) -> gtk::Widget {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 15);
    b.set_margin_top(20);
    b.set_margin_start(30);
    b.set_margin_end(30);
    let title = gtk::Label::new(None);
    title.set_markup(&format!(
        "<big><b>{}</b></big>",
        t("Help - Boost Voices 5.1")
    ));
    b.append(&title);
    let info = gtk::Label::new(Some(t(
        "Click the button below to open the full manual in your browser.",
    )));
    info.set_wrap(true);
    b.append(&info);
    let button = gtk::Button::with_label(t("Open the full manual in the browser"));
    button.set_halign(gtk::Align::Center);
    let fallback = gtk::Label::new(None);
    fallback.set_wrap(true);
    fallback.add_css_class("dim");
    // Selectable (the path can be copied with the mouse) but never focused:
    // a focused selectable label shows all its text selected.
    fallback.set_selectable(true);
    fallback.set_focusable(false);
    fallback.set_justify(gtk::Justification::Center);
    {
        let window = window.clone();
        let fallback = fallback.clone();
        button.connect_clicked(move |_| match manual_path() {
            Some(p) => {
                fallback.set_text(&tf("Manual: {path}", &[("path", &p.display())]));
                let fallback = fallback.clone();
                let shown = p.clone();
                open_file(&window, &p, false, move |err| {
                    fallback.set_text(&tf(
                        "The manual could not be opened ({err}). Open this file in your browser: {path}",
                        &[("err", &err), ("path", &shown.display())],
                    ))
                });
            }
            None => fallback.set_text(&tf(
                "The detailed manual should be in {path}.",
                &[("path", &"docs/boost-voices-manual.html")],
            )),
        });
    }
    b.append(&button);
    b.append(&fallback);
    b.upcast()
}

fn about_page() -> gtk::Widget {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 6);
    b.set_margin_top(30);
    b.set_margin_start(30);
    b.set_margin_end(30);
    let img = gtk::Image::from_icon_name("boost-voices");
    img.set_pixel_size(128);
    b.append(&img);
    let name = gtk::Label::new(None);
    name.set_markup("<span size='large'><b>Boost Voices 5.1</b></span>");
    name.set_margin_top(10);
    b.append(&name);
    let ver = gtk::Label::new(Some(&tf("Version {version}", &[("version", &version())])));
    ver.set_margin_top(6);
    b.append(&ver);
    let small = |markup: String, top: i32| {
        let l = gtk::Label::new(None);
        l.set_markup(&format!("<span size='small'>{markup}</span>"));
        l.set_justify(gtk::Justification::Center);
        l.set_wrap(true);
        l.set_margin_top(top);
        b.append(&l);
    };
    small(
        glib::markup_escape_text(t("Clearer dialogue in 5.1 soundtracks")).to_string(),
        16,
    );
    small(
        glib::markup_escape_text(&tf("Developed by {name}", &[("name", &AUTHOR_NAME)])).to_string(),
        22,
    );
    small(
        tf(
            "Designed with the help of {link} (Anthropic)",
            &[("link", &"<a href=\"https://claude.ai\">Claude.ai</a>")],
        ),
        4,
    );
    small(
        glib::markup_escape_text(t("Distributed under the GNU GPL v3 license")).to_string(),
        10,
    );
    small(
        "<a href=\"https://github.com/gillesmagneville/boost-voices-5.1\">github.com/gillesmagneville/boost-voices-5.1</a>".into(),
        4,
    );
    small(
        glib::markup_escape_text(t("Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).")).to_string()
            + "\nffmpeg · ONNX Runtime · GTK 4",
        22,
    );
    b.upcast()
}

fn set_status(a: &App, msg: &str, error: bool) {
    let st = &a.0.status;
    st.set_text(msg);
    // An empty line would take room from the settings.
    st.set_visible(!msg.is_empty());
    if error {
        st.add_css_class("error");
    } else {
        st.remove_css_class("error");
    }
}

fn codec_index(c: Codec) -> usize {
    Codec::ALL.iter().position(|x| *x == c).unwrap_or(0)
}

fn channels_index(c: Channels) -> u32 {
    Channels::ALL.iter().position(|x| *x == c).unwrap_or(0) as u32
}

/// The formats offered: those of films until a sound file is opened.
fn format_choices(a: &App) -> &'static [FileFormat] {
    FileFormat::choices(a.1.borrow().info.as_ref().is_none_or(|i| i.has_video))
}

/// Remembers the format chosen, as the one of films or of sound files.
fn set_format(s: &mut Settings, f: FileFormat) {
    if FileFormat::VIDEO.contains(&f) {
        s.video_format = f;
    } else {
        s.sound_format = f;
    }
}

/// The format of the settings for the file opened.
fn wanted_format(a: &App, s: &Settings) -> FileFormat {
    if format_choices(a) == FileFormat::VIDEO {
        s.video_format
    } else {
        s.sound_format
    }
}

/// Shows the format of the output file, the one its extension says (nothing
/// for an extension that is not in the list), and what it does not keep.
/// Returns it, with the number of channels of the new track.
fn show_format(a: &App) -> (Option<FileFormat>, u32) {
    let w = &a.0;
    let choices = format_choices(a);
    let (format, note, channels) = {
        let st = a.1.borrow();
        let format = match &st.output {
            Some(o) => FileFormat::of(o),
            None => Some(wanted_format(a, &st.settings)),
        };
        let mut note = match (&st.info, format) {
            (Some(info), Some(f)) => f.notes(info),
            _ => String::new(),
        };
        // With no film yet, that of a 5.1 track.
        let stream = st
            .info
            .as_ref()
            .and_then(|i| i.audio.get(w.track.selected() as usize).cloned())
            .unwrap_or(ffmpeg::AudioStream {
                channels: 6,
                ..Default::default()
            });
        let channels = format::out_channels(format, &st.settings, &stream);
        note += if note.is_empty() { "" } else { " " };
        note += format::channels_note(format, channels);
        (format, note, channels)
    };
    a.1.borrow_mut().loading = true;
    let labels: Vec<&str> = choices.iter().map(|f| f.label()).collect();
    let shown: Vec<String> = w
        .file_format
        .model()
        .and_downcast::<gtk::StringList>()
        .map(|l| {
            (0..l.n_items())
                .filter_map(|i| l.string(i))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    if shown != labels {
        w.file_format
            .set_model(Some(&gtk::StringList::new(&labels)));
    }
    w.file_format.set_selected(
        choices
            .iter()
            .position(|c| Some(*c) == format)
            .map_or(gtk::INVALID_LIST_POSITION, |i| i as u32),
    );
    a.1.borrow_mut().loading = false;
    let note = note.trim_end();
    w.format_note.set_visible(!note.is_empty());
    w.format_note.set_text(&if note.is_empty() {
        String::new()
    } else {
        format!("⚠ {note}")
    });
    (format, channels)
}

fn bitrate_index(b: Bitrate) -> u32 {
    Bitrate::ALL.iter().position(|x| *x == b).unwrap_or(0) as u32
}

fn read_settings(a: &App) {
    let w = &a.0;
    let mut st = a.1.borrow_mut();
    if st.loading {
        return;
    }
    let out = w.output.text().to_string();
    st.output = if out.is_empty() {
        None
    } else {
        Some(PathBuf::from(out))
    };
    // Where and how long the excerpt is does not touch the sound of the film.
    let seconds = w.preview_len.value() as u32;
    st.settings.excerpt_seconds = seconds;
    // Nor does the format of the file.
    let format = st.output.as_deref().and_then(FileFormat::of);
    let format = format
        .filter(|f| FileFormat::choices(st.info.as_ref().is_none_or(|i| i.has_video)).contains(f));
    if let Some(f) = format {
        set_format(&mut st.settings, f);
    }
    if let Some(own) = &mut st.own {
        own.excerpt_seconds = seconds;
        if let Some(f) = format {
            set_format(own, f);
        }
        return;
    }
    let s = &mut st.settings;
    s.ambiance_db = w.ambiance.value() as f32;
    s.eq_enabled = w.eq.is_active();
    s.eq_strength = w.eq_strength.value() as f32;
    s.raise_quiet = w.raise_quiet.value() as f32;
    s.lower_loud = w.lower_loud.value() as f32;
    s.voice_processing = w.voice.is_active();
    s.duck_enabled = w.duck.is_active();
    s.duck_db = w.duck_db.value() as f32;
    s.duck_threshold_db = w.duck_thr.value() as f32;
    for (i, f) in w.finals.iter().enumerate() {
        s.final_db[i] = f.value() as f32;
    }
    s.limiter_db = w.ceiling.value() as f32;
    s.channels = Channels::ALL[(w.channels.selected() as usize).min(Channels::ALL.len() - 1)];
    s.codec = Codec::ALL[(w.codec.selected() as usize).min(Codec::ALL.len() - 1)];
    s.bitrate = Bitrate::ALL[(w.bitrate.selected() as usize).min(Bitrate::ALL.len() - 1)];
    s.overlap = if w.quality.selected() == 0 { 4 } else { 2 };
    s.use_gpu = w.gpu.is_active();
    s.keep_original_audio = w.keep.is_active();
    s.forced_subtitles = w.forced_subs.is_active();
    s.keep_other_subtitles = w.keep_subs.is_active();
}

/// The folder of the work files of the film and track shown.
fn film_work_dir(a: &App) -> Option<PathBuf> {
    let st = a.1.borrow();
    let info = st.info.as_ref()?;
    let stream = info.audio.get(a.0.track.selected() as usize)?;
    let job = Job {
        input: st.input.clone()?,
        info: info.clone(),
        stream: stream.clone(),
        output: PathBuf::new(),
        settings: st.settings.clone(),
        tracks: Vec::new(),
    };
    Some(job.work_dir())
}

/// One film, one set of settings: once the processing of the film has begun,
/// the window shows the settings it began with, locked, until its work files
/// are cleaned up. The user's own settings come back with another film.
fn update_lock(a: &App) {
    read_settings(a);
    let dir = film_work_dir(a);
    let shown = {
        let mut st = a.1.borrow_mut();
        match dir.and_then(|d| work::remembered(&d, &st.settings)) {
            Some(film) => {
                let current = std::mem::replace(&mut st.settings, film);
                st.own.get_or_insert(current);
            }
            None => match st.own.take() {
                Some(own) => st.settings = own,
                None => return,
            },
        }
        st.settings.clone()
    };
    load_settings_into_widgets(a, &shown);
}

fn load_settings_into_widgets(a: &App, s: &Settings) {
    let w = &a.0;
    a.1.borrow_mut().loading = true;
    w.ambiance.set_value(s.ambiance_db as f64);
    w.eq.set_active(s.eq_enabled);
    w.eq_strength.set_value(s.eq_strength as f64);
    w.raise_quiet.set_value(s.raise_quiet as f64);
    w.lower_loud.set_value(s.lower_loud as f64);
    w.voice.set_active(s.voice_processing);
    w.duck.set_active(s.duck_enabled);
    w.duck_db.set_value(s.duck_db as f64);
    w.duck_thr.set_value(s.duck_threshold_db as f64);
    for (i, f) in w.finals.iter().enumerate() {
        f.set_value(s.final_db[i] as f64);
    }
    w.ceiling.set_value(s.limiter_db as f64);
    w.channels.set_selected(channels_index(s.channels));
    w.codec
        .set_selected(Codec::ALL.iter().position(|c| *c == s.codec).unwrap_or(0) as u32);
    w.bitrate.set_selected(bitrate_index(s.bitrate));
    w.quality.set_selected(if s.overlap >= 4 { 0 } else { 1 });
    w.gpu.set_active(s.use_gpu);
    w.keep.set_active(s.keep_original_audio);
    w.forced_subs.set_active(s.forced_subtitles);
    w.keep_subs.set_active(s.keep_other_subtitles);
    a.1.borrow_mut().loading = false;
}

fn reset_to(a: &App, s: Settings) {
    use_settings(a, s);
    set_status(a, t("Default settings restored."), false);
}

/// Shows what the analysis found; the user decides whether to use the
/// settings it suggests.
fn suggestion_window(a: &App, text: &str, suggested: Option<Settings>) {
    let win = gtk::Window::builder()
        .title(t("Analysis of the file"))
        .transient_for(&a.0.window)
        .modal(true)
        .destroy_with_parent(true)
        .default_width(680)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 14);
    content.set_margin_top(18);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);
    let found = paragraph(text);
    found.set_selectable(true);
    content.append(
        &gtk::ScrolledWindow::builder()
            .child(&found)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(560)
            .vexpand(true)
            .build(),
    );
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    buttons.set_halign(gtk::Align::End);
    // Nothing to choose without a suggestion, or when nothing changes.
    let current = a.1.borrow().settings.clone();
    let suggested = suggested.filter(|s| *s != current);
    let keep = gtk::Button::with_label(if suggested.is_some() {
        t("Keep my settings")
    } else {
        t("OK")
    });
    buttons.append(&keep);
    {
        let win = win.clone();
        keep.connect_clicked(move |_| win.close());
    }
    if let Some(s) = suggested {
        let window = win.clone();
        let accept = gtk::Button::with_label(t("Use these settings"));
        accept.add_css_class("start");
        buttons.append(&accept);
        win.set_default_widget(Some(&accept));
        let a = a.clone();
        accept.connect_clicked(move |_| {
            use_settings(&a, s.clone());
            set_status(
                &a,
                t("Suggested settings in place: listen to an excerpt, then change what you like."),
                false,
            );
            window.close();
        });
    }
    content.append(&buttons);
    win.set_child(Some(&content));
    // Not on the text, which would open all selected.
    if let Some(button) = buttons.last_child() {
        button.grab_focus();
    }
    win.present();
}

/// Puts `s` in the window; the Preferences and the folders do not change.
fn use_settings(a: &App, s: Settings) {
    let s = s.with_preferences_of(&a.1.borrow().settings);
    load_settings_into_widgets(a, &s);
    // The format of the file is that of its name.
    let output = {
        let mut st = a.1.borrow_mut();
        st.settings = s;
        st.output.clone()
    };
    if let Some(o) = output {
        let format = wanted_format(a, &a.1.borrow().settings);
        a.0.output.set_text(&format.apply_to(&o).to_string_lossy());
    }
    refresh(a);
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
        tracks: st.tracks.clone(),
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
            let first = info.best_track().unwrap_or(0);
            w.track.set_selected(first as u32);
            let out = pipeline::default_output(&p, info.has_video, &a.1.borrow().settings);
            w.output.set_text(&out.to_string_lossy());
            limit_excerpt_start(w, info.duration);
            w.preview_pos.set_value((info.duration / 3.0).floor());
            let usable = info.audio.iter().any(|t| t.usable());
            w.film_info
                .set_text(&tf("Duration {d}", &[("d", &hms(info.duration))]));
            match info.audio.get(first) {
                Some(tr) if tr.is_upmix() => set_status(a, upmix_note(tr.channels), false),
                _ if usable => set_status(a, "", false),
                _ => set_status(
                    a,
                    t("This file has no 7.1, 5.1, stereo or mono track."),
                    true,
                ),
            }
            let mut st = a.1.borrow_mut();
            st.info = Some(info);
            st.input = Some(p);
            st.output = Some(out);
            st.previews = None;
            st.written = None;
            st.tracks.clear();
            drop(st);
            // Those of the last processing of this film.
            let edits = job(a).map(|j| work::track_edits(&j.work_dir()));
            a.1.borrow_mut().tracks = edits.unwrap_or_default();
            update_lock(a);
            // By an export that was interrupted, or by an earlier version.
            if job(a).is_some_and(|j| work::separated(&j.work_dir())) {
                set_status(a, t("Separation done ✔"), false);
            }
        }
        Err(e) => set_status(a, &format!("{e:#}"), true),
    }
    refresh(a);
}

/// Shortest and longest excerpt that the window offers, in seconds.
const EXCERPT_LENGTHS: (f64, f64) = (5.0, 600.0);

/// The excerpt must end before the film does.
fn limit_excerpt_start(w: &W, duration: f64) {
    let last = (duration - w.preview_len.value()).max(1.0);
    w.preview_pos.set_range(0.0, last);
}

/// Says that a 5.1 track will be built from a stereo or mono track.
fn upmix_note(channels: u32) -> &'static str {
    if channels == 1 {
        t("Mono track: for a 5.1 or 7.1 output, the missing channels will be built from it.")
    } else {
        t("Stereo track: for a 5.1 or 7.1 output, the missing channels will be built from it.")
    }
}

/// Enables / disables widgets from the current state.
fn refresh(a: &App) {
    let w = &a.0;
    let (busy, locked, has_job, has_prev) = {
        let st = a.1.borrow();
        (
            st.running.is_some(),
            st.locked(),
            st.info
                .as_ref()
                .map(|i| i.audio.iter().any(|t| t.usable()))
                .unwrap_or(false),
            st.previews.is_some(),
        )
    };
    for i in &w.inputs {
        i.set_sensitive(!busy);
    }
    let tunable = !busy && !locked;
    for i in &w.tunables {
        i.set_sensitive(tunable);
    }
    w.lock_note.set_visible(!tunable);
    w.lock_note.set_text(&if busy {
        format!("🔒 {}", t("Settings locked while the processing runs."))
    } else {
        lock_note()
    });
    let (format, channels) = show_format(a);
    // Some formats hold the new track alone, in a sound of their own; MP3
    // stops at stereo, AC3 and E-AC3 at 5.1.
    let alone = format.is_some_and(|f| f.only_new_track());
    let codec = tunable && !alone && channels != 8;
    w.channels
        .set_sensitive(tunable && format != Some(FileFormat::Mp3));
    w.codec.set_sensitive(codec);
    w.keep.set_sensitive(tunable && !alone);
    // FLAC is lossless: it has no bit rate to choose.
    w.bitrate
        .set_sensitive(codec && w.codec.selected() as usize != codec_index(Codec::Flac));
    // The choices about the subtitles only mean something for a film that
    // has forced ones; with no film yet, they can be set for the defaults.
    let (has_forced, note) = match &a.1.borrow().info {
        Some(i) => {
            let l = crate::i18n::language();
            (i.forced_subtitles(l).is_some(), i.subtitles_note(l))
        }
        None => (true, String::new()),
    };
    w.forced_subs.set_sensitive(tunable && has_forced);
    w.keep_subs
        .set_sensitive(tunable && has_forced && w.forced_subs.is_active());
    w.subs_note.set_text(&note);
    w.subs_note.set_tooltip_text(Some(&note));
    w.start.set_sensitive(!busy && has_job);
    // Its settings could not be used once those of the film are locked.
    w.analyse.set_sensitive(tunable && has_job);
    w.preview_btn.set_sensitive(!busy && has_job);
    w.export_excerpt.set_sensitive(!busy && has_job);
    w.track_names.set_sensitive(!busy && has_job);
    w.play_orig.set_sensitive(has_prev);
    w.play_proc.set_sensitive(has_prev);
    w.stop.set_sensitive(busy);
    w.clean.set_sensitive(!busy && has_job);
    w.save_log.set_sensitive(a.1.borrow().log_of.is_some());
    w.results.set_sensitive(result_file(a).is_some());
}

/// The file “Show the result” opens the folder of: the last one written,
/// else the output file of an earlier session.
fn result_file(a: &App) -> Option<PathBuf> {
    let st = a.1.borrow();
    [&st.written, &st.output]
        .into_iter()
        .flatten()
        .find(|f| f.exists())
        .cloned()
}

/// Starts an export (`task`: the film or the excerpt), after asking for the bit rate when that of the track
/// to process is too high for the format. The answer is for this film only:
/// the setting does not change.
fn start_export(a: &App, task: Task) {
    let Some(job) = job(a) else { return };
    // The question is about 5.1, in the audio format of the settings.
    let asks =
        job.out_channels() == 6 && !FileFormat::of(&job.output).is_some_and(|f| f.only_new_track());
    let Some(q) = job.settings.bitrate_question(&job.stream).filter(|_| asks) else {
        return start(a, task);
    };
    let (head, detail) = q.split_once("\n\n").unwrap_or((&q, ""));
    let dlg = gtk::AlertDialog::builder()
        .modal(true)
        .message(head)
        .detail(detail)
        .buttons([t("Cancel"), Bitrate::K448.label(), Bitrate::K640.label()])
        .cancel_button(0)
        .default_button(2)
        .build();
    let a2 = a.clone();
    dlg.choose(Some(&a.0.window), None::<&gio::Cancellable>, move |r| {
        let chosen = match r {
            Ok(1) => Bitrate::K448,
            Ok(2) => Bitrate::K640,
            _ => return,
        };
        start_with(&a2, task, Some(chosen));
    });
}

fn start(a: &App, task: Task) {
    start_with(a, task, None);
}

/// `bitrate`: replaces the setting for this run.
fn start_with(a: &App, task: Task, bitrate: Option<Bitrate>) {
    if a.1.borrow().running.is_some() {
        return;
    }
    let Some(mut job) = job(a) else { return };
    if let Some(b) = bitrate {
        job.settings.bitrate = b;
    }
    let other_film = {
        let st = a.1.borrow();
        st.log_of.as_ref().is_some_and(|l| l.film != job.input)
    };
    // Another film: the log in the window is about to be cleared.
    if other_film && log_unanswered(a) {
        return offer_to_save_log(a, move |a| start_with(a, task, bitrate));
    }
    stop_player(a);
    drain_log(a);
    {
        let mut st = a.1.borrow_mut();
        st.save_settings();
        st.progress = Progress::default();
        st.log_len = 0;
        // The log goes on as long as the film stays the same.
        match &mut st.log_of {
            Some(log) if !other_film => log.unanswered = true,
            log => {
                *log = Some(FilmLog {
                    film: job.input.clone(),
                    start: chrono::Local::now(),
                    file: None,
                    unanswered: true,
                })
            }
        }
    }
    if other_film {
        a.0.log.buffer().set_text("");
    } else if a.0.log.buffer().char_count() > 0 {
        append_log(a, "");
    }
    a.0.bar.set_fraction(0.0);
    a.0.bar.set_text(Some(""));
    a.0.bar.set_show_text(true);
    set_status(a, "", false);
    let progress = a.1.borrow().progress.clone();
    let suggestion = a.1.borrow().suggestion.clone();
    let pos = a.0.preview_pos.value();
    progress.state.lock().unwrap().interactive = true;
    let len = job.settings.excerpt_seconds as f64;
    let handle = std::thread::spawn(move || -> Result<String> {
        // An excerpt is separated alone when the whole film is not separated
        // yet (see `pipeline::preview`).
        let whole = task.whole_film();
        let _in_use = work::hold(&job);
        let excerpt = matches!(task, Task::Preview | Task::ExportExcerpt).then_some(pos);
        report::log_start(&job, task.name(), excerpt, &progress);
        if whole {
            pipeline::check_format(&job)?;
            pipeline::extract_centre(&job, &progress)?;
        }
        ensure_ort()?;
        if whole {
            pipeline::separate(&job, &progress)?;
        }
        match task {
            Task::Analyse => {
                let found = pipeline::analyse(&job, &progress)?;
                let suggested = analysis::suggest(&found, &job.settings);
                let text = analysis::explain(&found, &job.settings, suggested.as_ref());
                progress.log(&text);
                *suggestion.lock().unwrap() = Some((text, suggested));
                Ok(t("Analysis finished.").into())
            }
            Task::Preview => {
                let (o, p) = pipeline::preview(&job, pos, len, &progress)?;
                Ok(format!("APERCU\n{}\n{}", o.display(), p.display()))
            }
            Task::ExportExcerpt => {
                let out = pipeline::export_excerpt(&job, pos, len, &progress)?;
                Ok(format!("EXTRAIT\n{}", out.display()))
            }
            Task::Export => {
                let out = pipeline::export(&job, &progress)?;
                Ok(format!(
                    "EXPORT\n{}\n{}",
                    out.display(),
                    tf("Finished successfully: {file}", &[("file", &out.display())])
                ))
            }
        }
    });
    a.1.borrow_mut().running = Some((task, handle));
    refresh(a);
}

/// Shows the lines logged since the last call.
fn drain_log(a: &App) {
    let new_lines = {
        let mut st = a.1.borrow_mut();
        let ps = st.progress.state.lock().unwrap();
        let lines = ps.log[st.log_len.min(ps.log.len())..].to_vec();
        drop(ps);
        st.log_len += lines.len();
        lines
    };
    if !new_lines.is_empty() {
        append_log(a, &new_lines.join("\n"));
    }
}

/// Adds a line (or several) to the log of the window.
fn append_log(a: &App, text: &str) {
    let buf = a.0.log.buffer();
    // Follow the end only if the user has not scrolled up to read.
    let at_end =
        a.0.log
            .vadjustment()
            .map(|v| v.value() + v.page_size() >= v.upper() - 30.0)
            .unwrap_or(true);
    buf.insert(&mut buf.end_iter(), &format!("{text}\n"));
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

fn append_error(a: &App, msg: &str) {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    append_log(a, &format!("{now}  ✖ {msg}"));
}

fn log_unanswered(a: &App) -> bool {
    a.1.borrow().log_of.as_ref().is_some_and(|l| l.unanswered)
}

/// Asks whether to save the log, then goes on with `then`; goes on at once
/// when there is nothing new to save. If the log cannot be saved, says so and
/// stops there: the question comes back the next time.
fn offer_to_save_log(a: &App, then: impl FnOnce(&App) + 'static) {
    let film = {
        let mut st = a.1.borrow_mut();
        match &mut st.log_of {
            Some(l) if l.unanswered => {
                l.unanswered = false;
                Some(l.film.file_stem().unwrap_or_default().to_owned())
            }
            _ => None,
        }
    };
    let Some(film) = film else { return then(a) };
    let dlg = gtk::AlertDialog::builder()
        .modal(true)
        .message(tf(
            "Save the log of “{film}”?",
            &[("film", &film.to_string_lossy())],
        ))
        .detail(t(
            "It holds the settings used and each step of the processing: useful to compare settings or to report a problem. If you do not save it, it is lost when another file is processed or when the program closes.",
        ))
        .buttons([t("Do not save"), t("Save")])
        .cancel_button(0)
        .default_button(1)
        .build();
    let a = a.clone();
    let window = a.0.window.clone();
    dlg.choose(Some(&window), None::<&gio::Cancellable>, move |r| {
        if !matches!(r, Ok(1)) || save_log(&a) {
            then(&a);
        }
    });
}

/// Saves the log of the window; false (and the reason shown) if it failed.
fn save_log(a: &App) -> bool {
    drain_log(a);
    let result = {
        let mut st = a.1.borrow_mut();
        let Some(log) = &mut st.log_of else {
            return true;
        };
        let file = log
            .file
            .clone()
            .or_else(|| logs::folder().map(|folder| logs::new_file(&folder, &log.film, log.start)));
        let result = match &file {
            Some(file) => logs::write(file, &log_text(&a.0.log)),
            None => Err(std::io::ErrorKind::NotFound.into()),
        };
        log.unanswered = result.is_err();
        if result.is_ok() {
            log.file = file;
        }
        result
    };
    if let Err(e) = result {
        let text = tf("The log could not be saved: {err}", &[("err", &e)]);
        set_status(a, &text, true);
        return false;
    }
    let reload = a.1.borrow().logs_window.as_ref().map(|w| w.1.clone());
    if let Some(reload) = reload {
        reload();
    }
    true
}

/// The saved logs: a list to choose from, the text of the chosen one, and
/// what deletes them. The main window can still be used, so that its settings
/// can be compared with those of a log.
fn logs_window(a: &App) {
    let open = a.1.borrow().logs_window.as_ref().map(|w| w.0.clone());
    if let Some(open) = open {
        return open.present();
    }
    let win = gtk::Window::builder()
        .title(t("Saved logs"))
        .transient_for(&a.0.window)
        .destroy_with_parent(true)
        .default_width(960)
        .default_height(620)
        .build();
    let list = gtk::ListBox::new();
    let none = label(t("No saved log."));
    none.set_margin_top(12);
    none.set_margin_start(12);
    none.set_margin_end(12);
    none.add_css_class("dim");
    list.set_placeholder(Some(&none));
    let text = gtk::TextView::builder()
        .editable(false)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .left_margin(6)
        .right_margin(6)
        .top_margin(4)
        .bottom_margin(4)
        .build();
    text.add_css_class("log");
    let panes = gtk::Paned::new(gtk::Orientation::Horizontal);
    panes.set_position(320);
    panes.set_vexpand(true);
    panes.set_start_child(Some(&gtk::ScrolledWindow::builder().child(&list).build()));
    panes.set_end_child(Some(&gtk::ScrolledWindow::builder().child(&text).build()));
    let error = label("");
    error.set_wrap(true);
    error.add_css_class("error");
    error.set_visible(false);
    let delete = gtk::Button::with_label(t("Delete the ticked logs"));
    let delete_all = gtk::Button::with_label(t("Delete all"));
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    let copy = gtk::Button::with_label(t("Copy the log"));
    copy_on_click(&copy, &text);
    let close = gtk::Button::with_label(t("Close"));
    {
        let win = win.clone();
        close.connect_clicked(move |_| win.close());
    }
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    buttons.append(&delete);
    buttons.append(&delete_all);
    buttons.append(&spacer);
    buttons.append(&copy);
    buttons.append(&close);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(16);
    content.set_margin_bottom(16);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.append(&panes);
    content.append(&error);
    content.append(&buttons);
    win.set_child(Some(&content));

    // The logs of the list, in its order, with their boxes.
    type Shown = Rc<RefCell<Vec<(logs::SavedLog, gtk::CheckButton)>>>;
    let shown: Shown = Rc::default();
    let update_delete = {
        let (shown, delete) = (shown.clone(), delete.clone());
        move || delete.set_sensitive(shown.borrow().iter().any(|(_, c)| c.is_active()))
    };
    {
        let (shown, text, copy) = (shown.clone(), text.clone(), copy.clone());
        list.connect_row_selected(move |_, row| {
            let path = row.and_then(|r| {
                let logs = shown.borrow();
                logs.get(r.index() as usize).map(|(l, _)| l.path.clone())
            });
            copy.set_sensitive(path.is_some());
            let read = path.map(std::fs::read_to_string);
            text.buffer().set_text(&match read {
                Some(Ok(log)) => log,
                Some(Err(e)) => e.to_string(),
                None => String::new(),
            });
        });
    }
    // Reads the folder again; the log being read and the ticks stay.
    let reload: Rc<dyn Fn()> = {
        let (shown, list, delete_all) = (shown.clone(), list.clone(), delete_all.clone());
        let update_delete = update_delete.clone();
        Rc::new(move || {
            let read = list.selected_row().and_then(|r| {
                let logs = shown.borrow();
                logs.get(r.index() as usize).map(|(l, _)| l.path.clone())
            });
            let ticked: Vec<PathBuf> = shown
                .borrow()
                .iter()
                .filter(|(_, c)| c.is_active())
                .map(|(l, _)| l.path.clone())
                .collect();
            list.unselect_all();
            // Not `remove_all`, which takes the placeholder away too.
            while let Some(row) = list.row_at_index(0) {
                list.remove(&row);
            }
            let saved = logs::folder().map(|f| logs::list(&f)).unwrap_or_default();
            let mut rows = Vec::new();
            for log in saved {
                let tick = gtk::CheckButton::new();
                tick.set_active(ticked.contains(&log.path));
                {
                    let update_delete = update_delete.clone();
                    tick.connect_toggled(move |_| update_delete());
                }
                let name = label(&log.film);
                name.set_ellipsize(gtk::pango::EllipsizeMode::End);
                name.set_tooltip_text(Some(&log.film));
                let date = label(&log.date);
                date.add_css_class("dim");
                let texts = gtk::Box::new(gtk::Orientation::Vertical, 2);
                texts.append(&name);
                texts.append(&date);
                let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                line.set_margin_top(4);
                line.set_margin_bottom(4);
                line.append(&tick);
                line.append(&texts);
                list.append(&line);
                rows.push((log, tick));
            }
            let row = rows
                .iter()
                .position(|(l, _)| Some(&l.path) == read.as_ref())
                .unwrap_or(0);
            delete_all.set_sensitive(!rows.is_empty());
            *shown.borrow_mut() = rows;
            update_delete();
            list.select_row(list.row_at_index(row as i32).as_ref());
        })
    };
    copy.set_sensitive(false);
    reload();
    for (button, all) in [(&delete, false), (&delete_all, true)] {
        let (win, shown, error) = (win.clone(), shown.clone(), error.clone());
        let reload = reload.clone();
        button.connect_clicked(move |_| {
            let paths: Vec<PathBuf> = shown
                .borrow()
                .iter()
                .filter(|(_, c)| all || c.is_active())
                .map(|(l, _)| l.path.clone())
                .collect();
            let dlg = gtk::AlertDialog::builder()
                .modal(true)
                .message(if all {
                    t("Delete all the saved logs?")
                } else {
                    t("Delete the ticked logs?")
                })
                .detail(t(
                    "They cannot be brought back. Your files and their work files are not touched.",
                ))
                .buttons([t("Cancel"), t("Delete")])
                .cancel_button(0)
                .default_button(0)
                .build();
            let (error, reload) = (error.clone(), reload.clone());
            dlg.choose(Some(&win), None::<&gio::Cancellable>, move |r| {
                if !matches!(r, Ok(1)) {
                    return;
                }
                let result = logs::delete(&paths);
                error.set_visible(result.is_err());
                if let Err(e) = result {
                    error.set_text(&tf("The logs could not be deleted: {err}", &[("err", &e)]));
                }
                reload();
            });
        });
    }
    {
        let a = a.clone();
        win.connect_destroy(move |_| a.1.borrow_mut().logs_window = None);
    }
    a.1.borrow_mut().logs_window = Some((win.clone(), reload));
    win.present();
}

fn tick(a: &App) {
    drain_log(a);
    let (frac, msg) = {
        let st = a.1.borrow();
        let ps = st.progress.state.lock().unwrap();
        (ps.fraction, ps.message.clone())
    };
    if a.1.borrow().running.is_some() {
        a.0.bar.set_fraction(frac);
        a.0.bar.set_text(Some(&msg));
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
            .buttons([t("Cancel"), t("Continue on the processor")])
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
        // What it logged while the lines above were read.
        drain_log(a);
        let (task, handle) = a.1.borrow_mut().running.take().unwrap();
        match handle.join() {
            Ok(Ok(msg)) => {
                if let Some(rest) = msg.strip_prefix("APERCU\n") {
                    let mut it = rest.lines();
                    let o = PathBuf::from(it.next().unwrap_or_default());
                    let p = PathBuf::from(it.next().unwrap_or_default());
                    a.1.borrow_mut().previews = Some((o, p.clone()));
                    set_status(a, t("Excerpt ready: playing the processed result."), false);
                    play(a, &p);
                } else if let Some(path) = msg.strip_prefix("EXTRAIT\n") {
                    a.1.borrow_mut().written = Some(PathBuf::from(path));
                    set_status(a, &tf("Excerpt written: {file}", &[("file", &path)]), false);
                } else if let Some(rest) = msg.strip_prefix("EXPORT\n") {
                    let (path, text) = rest.split_once('\n').unwrap_or((rest, rest));
                    // The file really written (it can differ from the one chosen).
                    a.0.output.set_text(path);
                    let mut st = a.1.borrow_mut();
                    st.output = Some(PathBuf::from(path));
                    st.written = st.output.clone();
                    drop(st);
                    set_status(a, text, false);
                } else {
                    set_status(a, &msg, false);
                }
                a.0.bar.set_fraction(1.0);
                a.0.bar.set_text(Some("100 %"));
            }
            Ok(Err(e)) => {
                let msg = format!("{e:#}");
                append_error(a, &msg);
                set_status(a, &msg, true);
            }
            Err(panic) => {
                // A bug: say it in the log too, with its message.
                let what = panic
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                let msg = tf("internal error: {err}", &[("err", &what)]);
                append_error(a, &msg);
                set_status(a, &msg, true);
            }
        }
        update_lock(a);
        refresh(a);
        let found = a.1.borrow().suggestion.lock().unwrap().take();
        if let Some((text, suggested)) = found.filter(|_| !a.1.borrow().closing) {
            suggestion_window(a, &text, suggested);
        }
        // Finished, failed or stopped. Not after each excerpt: the question
        // then comes before their log is lost.
        if task.whole_film() && !a.1.borrow().closing {
            offer_to_save_log(a, |_| {});
        }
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

/// A file chooser drawn by the program itself. The system one (desktop
/// portal) opens the selected file when Space is typed in its search, which
/// keeps searching for a name with several words from working; here a Space
/// typed while the search has the results selected goes to the search.
#[allow(deprecated)]
fn file_chooser(
    parent: &impl IsA<gtk::Window>,
    title: &str,
    action: gtk::FileChooserAction,
    accept: &str,
) -> gtk::FileChooserDialog {
    let dlg = gtk::FileChooserDialog::new(
        Some(title),
        Some(parent),
        action,
        &[
            (t("Cancel"), gtk::ResponseType::Cancel),
            (accept, gtk::ResponseType::Accept),
        ],
    );
    dlg.set_modal(true);
    dlg.set_default_response(gtk::ResponseType::Accept);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let d = dlg.clone();
    keys.connect_key_pressed(move |_, key, _, state| {
        let mods = gtk::accelerator_get_default_mod_mask();
        if key != gtk::gdk::Key::space || state.intersects(mods) {
            return glib::Propagation::Proceed;
        }
        // Space typed in a text field: nothing to do.
        if gtk::prelude::GtkWindowExt::focus(&d)
            .map(|f| f.is::<gtk::Text>() || f.ancestor(gtk::Text::static_type()).is_some())
            .unwrap_or(false)
        {
            return glib::Propagation::Proceed;
        }
        match search_entry(d.upcast_ref()) {
            Some(e) if !e.text().is_empty() => {
                let mut pos = e.text().chars().count() as i32;
                e.insert_text(" ", &mut pos);
                e.grab_focus();
                e.set_position(-1);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    dlg.add_controller(keys);
    dlg
}

/// Makes, in the background, the missing thumbnails of the films of the
/// folder shown (see `thumbs`), and reloads the folder to show them: once
/// the first screen is done, then when the folder is done.
#[allow(deprecated)]
fn make_thumbnails(dlg: &gtk::FileChooserDialog) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    struct Job {
        folder: PathBuf,
        stop: Arc<AtomicBool>,
        made: Arc<AtomicUsize>,
        thread: std::thread::JoinHandle<()>,
        shown: usize,
    }
    const FIRST_SCREEN: usize = 18;
    let mut job: Option<Job> = None;
    let weak = dlg.downgrade();
    glib::timeout_add_local(std::time::Duration::from_millis(500), move || {
        let Some(d) = weak.upgrade().filter(|d| d.is_visible()) else {
            if let Some(j) = &job {
                j.stop.store(true, Ordering::Relaxed);
            }
            return glib::ControlFlow::Break;
        };
        let folder = d.current_folder().and_then(|f| f.path());
        if job.as_ref().map(|j| Some(&j.folder)) != Some(folder.as_ref()) {
            if let Some(j) = job.take() {
                j.stop.store(true, Ordering::Relaxed);
            }
            if let Some(folder) = folder {
                let stop = Arc::new(AtomicBool::new(false));
                let made = Arc::new(AtomicUsize::new(0));
                let (f, s, m) = (folder.clone(), stop.clone(), made.clone());
                let thread = std::thread::spawn(move || crate::thumbs::fill_folder(&f, &s, &m));
                job = Some(Job {
                    folder,
                    stop,
                    made,
                    thread,
                    shown: 0,
                });
            }
        }
        if let Some(j) = &mut job {
            let made = j.made.load(Ordering::Relaxed);
            let done = j.thread.is_finished();
            let searching = search_entry(d.upcast_ref())
                .map(|e| !e.text().is_empty())
                .unwrap_or(false);
            if made > j.shown && (done || (j.shown == 0 && made >= FIRST_SCREEN)) && !searching {
                j.shown = made;
                reload_folder(&d, &j.folder);
            }
        }
        glib::ControlFlow::Continue
    });
}

/// GTK 4.22 (Ubuntu 26.04) reads every thumbnail of its file chooser as an
/// SVG image (`gdk_texture_new_from_filename_at_scale`): a PNG thumbnail
/// then gives an empty picture, and the films that have a thumbnail show
/// an empty cell. Until GTK is fixed, the picture of each thumbnail shown
/// is replaced by the PNG file read properly.
#[allow(deprecated)]
fn repair_thumbnails(dlg: &gtk::FileChooserDialog) {
    if (gtk::major_version(), gtk::minor_version()) < (4, 21) {
        return;
    }
    let mut cache: std::collections::HashMap<String, Option<gtk::gdk::Texture>> =
        std::collections::HashMap::new();
    let weak = dlg.downgrade();
    glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
        let Some(d) = weak.upgrade().filter(|d| d.is_visible()) else {
            return glib::ControlFlow::Break;
        };
        repair_in(d.upcast_ref(), &mut cache);
        glib::ControlFlow::Continue
    });
}

fn repair_in(
    w: &gtk::Widget,
    cache: &mut std::collections::HashMap<String, Option<gtk::gdk::Texture>>,
) {
    if w.type_().name() == "GtkFileThumbnail" {
        if !w.is_mapped() {
            return;
        }
        let Some(path) = w
            .property::<Option<gio::FileInfo>>("file-info")
            .and_then(|i| i.attribute_byte_string("thumbnail::path"))
        else {
            return;
        };
        let texture = cache
            .entry(path.to_string())
            .or_insert_with(|| gtk::gdk::Texture::from_filename(path.as_str()).ok());
        let Some(texture) = texture else { return };
        let Some(image) = w.first_child().and_downcast::<gtk::Image>() else {
            return;
        };
        let ours: &gio::Icon = texture.upcast_ref();
        if image.gicon().as_ref() != Some(ours) {
            image.set_from_gicon(ours);
        }
        return;
    }
    let mut c = w.first_child();
    while let Some(child) = c {
        repair_in(&child, cache);
        c = child.next_sibling();
    }
}

/// Reloads the folder shown, so that new thumbnails appear, keeping the
/// selected file.
#[allow(deprecated)]
fn reload_folder(d: &gtk::FileChooserDialog, folder: &Path) {
    let selected = d.file();
    let _ = d.set_current_folder(Some(&gio::File::for_path(folder)));
    if let Some(f) = selected {
        let _ = d.set_file(&f);
    }
}

/// The search field of a file chooser, when it is shown.
fn search_entry(w: &gtk::Widget) -> Option<gtk::SearchEntry> {
    if let Some(e) = w.downcast_ref::<gtk::SearchEntry>() {
        if e.is_mapped() {
            return Some(e.clone());
        }
    }
    let mut c = w.first_child();
    while let Some(child) = c {
        if let Some(e) = search_entry(&child) {
            return Some(e);
        }
        c = child.next_sibling();
    }
    None
}

// The file choosers use the GtkFileChooser API, deprecated since GTK 4.10
// (see `file_chooser`).
#[allow(deprecated)]
fn connect(a: &App, film_btn: &gtk::Button, out_btn: &gtk::Button, quit: &gtk::Button) {
    let w = &a.0;
    {
        let a = a.clone();
        w.track_names.connect_clicked(move |_| {
            let Some(job) = job(&a) else { return };
            let a2 = a.clone();
            tracks_ui::dialog(&a.0.window, &job, move |edits| {
                a2.1.borrow_mut().tracks = edits;
            });
        });
    }
    {
        let a = a.clone();
        film_btn.connect_clicked(move |_| {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(t("Videos and audio")));
            for e in [
                "mkv", "mka", "mp4", "m4v", "mov", "avi", "ts", "m2ts", "ac3", "eac3", "dts",
                "wav", "flac", "MKV", "MP4",
            ] {
                filter.add_suffix(e);
            }
            let dlg = file_chooser(
                &a.0.window,
                t("Choose the file to process"),
                gtk::FileChooserAction::Open,
                t("Open"),
            );
            dlg.add_filter(&filter);
            make_thumbnails(&dlg);
            repair_thumbnails(&dlg);
            // Starts in the folder of the current film.
            let cur = PathBuf::from(a.0.film.text().to_string());
            if let Some(d) = cur.parent().filter(|d| d.is_dir()) {
                let _ = dlg.set_current_folder(Some(&gio::File::for_path(d)));
            }
            let a2 = a.clone();
            dlg.connect_response(move |d, r| {
                let path = (r == gtk::ResponseType::Accept)
                    .then(|| d.file().and_then(|f| f.path()))
                    .flatten();
                d.destroy();
                if let Some(p) = path {
                    open_film(&a2, p);
                }
            });
            dlg.present();
        });
    }
    {
        let a = a.clone();
        out_btn.connect_clicked(move |_| {
            let dlg = file_chooser(
                &a.0.window,
                t("Save the processed file"),
                gtk::FileChooserAction::Save,
                t("Save"),
            );
            let cur = PathBuf::from(a.0.output.text().to_string());
            if let Some(d) = cur.parent().filter(|d| d.is_dir()) {
                let _ = dlg.set_current_folder(Some(&gio::File::for_path(d)));
            }
            if let Some(n) = cur.file_name() {
                dlg.set_current_name(&n.to_string_lossy());
            }
            let a2 = a.clone();
            dlg.connect_response(move |d, r| {
                let path = (r == gtk::ResponseType::Accept)
                    .then(|| d.file().and_then(|f| f.path()))
                    .flatten();
                d.destroy();
                if let Some(p) = path {
                    a2.0.output.set_text(&p.to_string_lossy());
                    read_settings(&a2);
                    refresh(&a2);
                }
            });
            dlg.present();
        });
    }
    {
        let a = a.clone();
        w.codec.connect_selected_notify(move |_| refresh(&a));
    }
    {
        let a = a.clone();
        w.channels.connect_selected_notify(move |_| refresh(&a));
    }
    {
        let a = a.clone();
        w.file_format.connect_selected_notify(move |d| {
            let chosen = format_choices(&a).get(d.selected() as usize).copied();
            let (Some(f), false) = (chosen, a.1.borrow().loading) else {
                return;
            };
            {
                let st = &mut *a.1.borrow_mut();
                set_format(&mut st.settings, f);
                if let Some(own) = &mut st.own {
                    set_format(own, f);
                }
            }
            let output = a.0.output.text().to_string();
            if !output.is_empty() {
                let output = f.apply_to(Path::new(&output));
                a.0.output.set_text(&output.to_string_lossy());
            }
            refresh(&a);
        });
    }
    {
        // A format typed at the end of the name is shown in the list.
        let a = a.clone();
        w.output.connect_changed(move |_| {
            if a.1
                .try_borrow()
                .is_ok_and(|st| !st.loading && st.info.is_some())
            {
                read_settings(&a);
                refresh(&a);
            }
        });
    }
    {
        let a = a.clone();
        w.forced_subs.connect_toggled(move |_| refresh(&a));
    }
    {
        let a = a.clone();
        w.track.connect_selected_notify(move |d| {
            a.1.borrow_mut().previews = None;
            let chosen =
                a.1.borrow()
                    .info
                    .as_ref()
                    .and_then(|i| i.audio.get(d.selected() as usize).cloned());
            if a.1.borrow().running.is_none() {
                update_lock(&a);
                match chosen {
                    Some(tr) if tr.is_upmix() => set_status(&a, upmix_note(tr.channels), false),
                    Some(tr) if tr.usable() => set_status(&a, "", false),
                    Some(_) => set_status(
                        &a,
                        t("This track cannot be used: choose a 7.1, 5.1, stereo or mono track."),
                        true,
                    ),
                    None => {}
                }
            }
            refresh(&a);
        });
    }
    {
        let a = a.clone();
        w.preview_len.connect_value_changed(move |_| {
            let duration = a.1.borrow().info.as_ref().map(|i| i.duration);
            if let Some(d) = duration {
                limit_excerpt_start(&a.0, d);
            }
        });
    }
    for b in [
        (&w.analyse, Task::Analyse),
        (&w.start, Task::Export),
        (&w.preview_btn, Task::Preview),
        (&w.export_excerpt, Task::ExportExcerpt),
    ] {
        let a = a.clone();
        let t = b.1;
        b.0.connect_clicked(move |_| match t {
            Task::Export | Task::ExportExcerpt => start_export(&a, t),
            _ => start(&a, t),
        });
    }
    {
        let a = a.clone();
        w.stop.connect_clicked(move |_| {
            a.1.borrow()
                .progress
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            set_status(&a, t("Stopping…"), false);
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
        w.save_defaults.connect_clicked(move |_| {
            read_settings(&a);
            let saved = a.1.borrow().settings.save_as_defaults();
            match saved {
                Ok(()) => set_status(
                    &a,
                    t("Current settings saved as your default settings."),
                    false,
                ),
                Err(e) => set_status(
                    &a,
                    &tf(
                        "The default settings could not be saved: {err}",
                        &[("err", &e)],
                    ),
                    true,
                ),
            }
        });
    }
    {
        let a = a.clone();
        w.reset.connect_clicked(move |_| {
            let Some(mine) = Settings::user_defaults() else {
                return reset_to(&a, Settings::default());
            };
            let dlg = gtk::AlertDialog::builder()
                .modal(true)
                .message(t("Which default settings?"))
                .detail(t(
                    "You saved your own default settings. Bring them back, or go back to the original settings of the program? Your saved settings are not deleted.",
                ))
                .buttons([t("Cancel"), t("Original settings"), t("My settings")])
                .cancel_button(0)
                .default_button(2)
                .build();
            let a2 = a.clone();
            dlg.choose(Some(&a.0.window), None::<&gio::Cancellable>, move |r| {
                match r {
                    Ok(1) => reset_to(&a2, Settings::default()),
                    Ok(2) => reset_to(&a2, mine.clone()),
                    _ => {}
                }
            });
        });
    }
    {
        let a = a.clone();
        w.results.connect_clicked(move |_| {
            if let Some(o) = result_file(&a) {
                let log = a.1.borrow().progress.clone();
                open_file(&a.0.window, &o, true, move |err| {
                    log.log(&format!(
                        "✖ {}",
                        tf("Cannot open the folder: {err}", &[("err", &err)])
                    ))
                });
            }
        });
    }
    {
        let a = a.clone();
        w.clean.connect_clicked(move |_| {
            if let Some(j) = job(&a) {
                let result = pipeline::clean(&j);
                {
                    let mut st = a.1.borrow_mut();
                    st.previews = None;
                    // The settings of the film stay in the window, now
                    // unlocked: usually only one of them is to be changed.
                    if result.is_ok() {
                        st.own = None;
                    }
                }
                refresh(&a);
                match result {
                    Ok(()) => {
                        let film = j.input.file_stem().unwrap_or_default().to_string_lossy();
                        let text = tf(
                            "The work files of “{film}” have been cleaned up.",
                            &[("film", &film)],
                        );
                        set_status(&a, &text, false);
                        // The status line alone is easy to miss: say it in a dialog too.
                        gtk::AlertDialog::builder()
                            .modal(true)
                            .message(t("Clean-up complete"))
                            .detail(text)
                            .buttons([t("OK")])
                            .build()
                            .show(Some(&a.0.window));
                    }
                    Err(e) => set_status(&a, &format!("{e:#}"), true),
                }
            }
        });
    }
    {
        let a = a.clone();
        w.save_log.connect_clicked(move |_| {
            if save_log(&a) {
                set_status(&a, t("Log saved: see “Saved logs…”."), false);
            }
        });
    }
    {
        let a = a.clone();
        w.saved_logs.connect_clicked(move |_| logs_window(&a));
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
            if a.1.borrow().quit {
                return glib::Propagation::Proceed;
            }
            if a.1.borrow().running.is_some() {
                confirm_stop_and_quit(&a);
            } else {
                offer_to_save_log(&a, offer_clean_up_and_quit);
            }
            glib::Propagation::Stop
        });
    }
}

/// Closing during a processing asks first, stops it, then goes on closing.
fn confirm_stop_and_quit(a: &App) {
    let dlg = gtk::AlertDialog::builder()
        .modal(true)
        .message(t("A processing is running"))
        .detail(t(
            "If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time.",
        ))
        .buttons([t("Continue the processing"), t("Quit")])
        .cancel_button(0)
        .default_button(0)
        .build();
    let a = a.clone();
    a.1.borrow_mut().closing = true;
    dlg.choose(
        Some(&a.0.window.clone()),
        None::<&gio::Cancellable>,
        move |r| {
            if !matches!(r, Ok(1)) {
                a.1.borrow_mut().closing = false;
                if a.1.borrow().running.is_none() {
                    // It ended while the question was in the window.
                    offer_to_save_log(&a, |_| {});
                }
                return;
            }
            a.1.borrow()
                .progress
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            set_status(&a, t("Stopping…"), false);
            // `tick` notices the end of the task.
            glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
                if a.1.borrow().running.is_some() {
                    return glib::ControlFlow::Continue;
                }
                a.1.borrow_mut().closing = false;
                offer_to_save_log(&a, offer_clean_up_and_quit);
                glib::ControlFlow::Break
            });
        },
    );
}

fn quit_now(a: &App) {
    read_settings(a);
    a.1.borrow().save_settings();
    stop_player(a);
    a.1.borrow_mut().quit = true;
    a.0.window.close();
}

/// Before quitting, offers to delete the work files left in the work folder:
/// ticked for the films that need them no more.
fn offer_clean_up_and_quit(a: &App) {
    let roots = work::folders(&a.1.borrow().settings);
    let films = work::list(&roots);
    if films.is_empty() {
        return quit_now(a);
    }
    let win = gtk::Window::builder()
        .title(t("Clean up the work files?"))
        .transient_for(&a.0.window)
        .modal(true)
        .default_width(640)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(16);
    content.set_margin_bottom(16);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.append(&paragraph(t(
        "The work folder still holds data for these files. Tick those to clean up before quitting.",
    )));
    let (list, checks) = film_list(&films);
    content.append(&list);
    content.append(&paragraph(t(
        "After a clean-up, processing the file again starts from the beginning, voice separation included. The exported files are not deleted.",
    )));
    let cancel = gtk::Button::with_label(t("Cancel"));
    let leave = gtk::Button::with_label(t("Quit without cleaning up"));
    let clean = gtk::Button::with_label(t("Clean up and quit"));
    clean.add_css_class("suggested-action");
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    buttons.set_halign(gtk::Align::End);
    for b in [&cancel, &leave, &clean] {
        buttons.append(b);
    }
    content.append(&buttons);
    win.set_child(Some(&content));
    needs_a_tick(&clean, &checks);
    {
        let win = win.clone();
        cancel.connect_clicked(move |_| win.close());
    }
    {
        let (a, win) = (a.clone(), win.clone());
        leave.connect_clicked(move |_| {
            win.destroy();
            quit_now(&a);
        });
    }
    {
        let (a, win) = (a.clone(), win.clone());
        clean.connect_clicked(move |_| {
            let dirs = ticked(&checks);
            win.destroy();
            if clean_films(&a, &roots, &dirs, true) {
                quit_now(&a);
            }
        });
    }
    win.present();
}

fn paragraph(text: &str) -> gtk::Label {
    let l = label(text);
    l.set_wrap(true);
    l.set_max_width_chars(70);
    l
}

type FilmChecks = Rc<Vec<(gtk::CheckButton, PathBuf)>>;

/// A box to tick for each film that has work files, already ticked for those
/// that need them no more, and greyed out for one being processed.
fn film_list(films: &[work::FilmFiles]) -> (gtk::ScrolledWindow, FilmChecks) {
    let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let checks = films
        .iter()
        .map(|f| {
            let c = gtk::CheckButton::new();
            c.set_child(Some(&paragraph(&f.describe())));
            c.set_active(f.finished());
            c.set_sensitive(!f.in_use);
            list.append(&c);
            (c, f.dir.clone())
        })
        .collect();
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(300)
        .build();
    (scroll, Rc::new(checks))
}

fn ticked(checks: &FilmChecks) -> Vec<PathBuf> {
    checks
        .iter()
        .filter(|(c, _)| c.is_active())
        .map(|(_, d)| d.clone())
        .collect()
}

/// The button can be used while at least one film is ticked.
fn needs_a_tick(button: &gtk::Button, checks: &FilmChecks) {
    button.set_sensitive(!ticked(checks).is_empty());
    for (c, _) in checks.iter() {
        let button = button.clone();
        let checks = Rc::downgrade(checks);
        c.connect_toggled(move |_| {
            if let Some(checks) = checks.upgrade() {
                button.set_sensitive(!ticked(&checks).is_empty());
            }
        });
    }
}

/// Deletes the work files of these films; false, with the reason in the
/// status line, when some could not be.
fn clean_films(a: &App, roots: &[PathBuf], dirs: &[PathBuf], quitting: bool) -> bool {
    stop_player(a);
    let result = work::clean(roots, dirs);
    // When quitting, the settings of the film must not become those of the user.
    if a.1.borrow().running.is_none() && !(quitting && result.is_ok()) {
        if !quitting && film_work_dir(a).is_some_and(|d| dirs.contains(&d) && !d.exists()) {
            // As with “Clean up”: its settings stay, now unlocked.
            let mut st = a.1.borrow_mut();
            st.previews = None;
            st.own = None;
        }
        update_lock(a);
        refresh(a);
    }
    if let Err(e) = &result {
        let err = format!("{e:#}");
        let text = tf(
            "The work files could not be deleted: {err}",
            &[("err", &err)],
        );
        set_status(a, &text, true);
    }
    result.is_ok()
}

/// ☰ → Work files…: every film that still has work files, whatever version
/// of the program made them, to clean up some or all at any time.
fn work_files_window(a: &App) {
    let roots = work::folders(&a.1.borrow().settings);
    let films = work::list(&roots);
    if films.is_empty() {
        gtk::AlertDialog::builder()
            .modal(true)
            .message(t("Work files"))
            .detail(t("There are no work files."))
            .buttons([t("OK")])
            .build()
            .show(Some(&a.0.window));
        return;
    }
    let win = gtk::Window::builder()
        .title(t("Work files"))
        .transient_for(&a.0.window)
        .modal(true)
        .default_width(680)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(16);
    content.set_margin_bottom(16);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.append(&paragraph(&tf(
        "The work files take {size} in all. Tick the files whose data you no longer need.",
        &[("size", &work::total(&films))],
    )));
    let (list, checks) = film_list(&films);
    content.append(&list);
    content.append(&paragraph(t(
        "After a clean-up, processing the file again starts from the beginning, voice separation included. The exported files are not deleted.",
    )));
    let some = gtk::Button::with_label(t("Clean up the ticked files"));
    let all = gtk::Button::with_label(t("Clean up all"));
    let close = gtk::Button::with_label(t("Close"));
    needs_a_tick(&some, &checks);
    let cleanable: Vec<PathBuf> = films
        .iter()
        .filter(|f| !f.in_use)
        .map(|f| f.dir.clone())
        .collect();
    all.set_sensitive(!cleanable.is_empty());
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    buttons.append(&some);
    buttons.append(&all);
    buttons.append(&spacer);
    buttons.append(&close);
    content.append(&buttons);
    win.set_child(Some(&content));
    {
        let win = win.clone();
        close.connect_clicked(move |_| win.close());
    }
    for (button, every) in [(&some, false), (&all, true)] {
        let (a, win, roots) = (a.clone(), win.clone(), roots.clone());
        let (checks, cleanable) = (checks.clone(), cleanable.clone());
        button.connect_clicked(move |_| {
            let dirs = if every {
                cleanable.clone()
            } else {
                ticked(&checks)
            };
            let dlg = gtk::AlertDialog::builder()
                .modal(true)
                .message(if every {
                    t("Clean up all the work files?")
                } else {
                    t("Clean up the ticked files?")
                })
                .detail(t(
                    "The work files cannot be brought back: processing these files again starts from the beginning, voice separation included. Your files and the saved logs are not touched.",
                ))
                .buttons([t("Cancel"), t("Clean up")])
                .cancel_button(0)
                .default_button(0)
                .build();
            let (a, win2, roots) = (a.clone(), win.clone(), roots.clone());
            dlg.choose(Some(&win), None::<&gio::Cancellable>, move |r| {
                if !matches!(r, Ok(1)) {
                    return;
                }
                win2.destroy();
                if clean_films(&a, &roots, &dirs, false) {
                    let text = t("The work files have been cleaned up.");
                    if a.1.borrow().running.is_none() {
                        set_status(&a, text, false);
                    }
                    gtk::AlertDialog::builder()
                        .modal(true)
                        .message(t("Clean-up complete"))
                        .detail(text)
                        .buttons([t("OK")])
                        .build()
                        .show(Some(&a.0.window));
                }
            });
        });
    }
    win.present();
}

/// Lets the user choose a folder, shown in `field`; starts in the current one
/// (or in its closest parent that exists: it is only created when used).
#[allow(deprecated)]
fn choose_folder(parent: &gtk::Window, field: &gtk::Entry) {
    let dlg = file_chooser(
        parent,
        t("Choose the work folder"),
        gtk::FileChooserAction::SelectFolder,
        t("Choose the work folder"),
    );
    let current = PathBuf::from(field.text().to_string());
    if let Some(d) = current.ancestors().find(|d| d.is_dir()) {
        let _ = dlg.set_current_folder(Some(&gio::File::for_path(d)));
    }
    let field = field.clone();
    dlg.connect_response(move |d, r| {
        let path = (r == gtk::ResponseType::Accept)
            .then(|| d.file().and_then(|f| f.path()))
            .flatten();
        d.destroy();
        if let Some(p) = path {
            field.set_text(&p.to_string_lossy());
        }
    });
    dlg.present();
}

fn advanced_dialog(a: &App) {
    read_settings(a);
    let s = a.1.borrow().settings.clone();
    let win = gtk::Window::builder()
        .title(t("Advanced settings"))
        .transient_for(&a.0.window)
        .modal(true)
        .default_width(960)
        .build();
    let g = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(10)
        .margin_top(16)
        .margin_bottom(16)
        .margin_start(16)
        .margin_end(16)
        .build();
    let r = std::cell::Cell::new(0);
    // Settings of a film whose processing has begun: shown, not changed.
    let locked = a.1.borrow().locked();
    if locked {
        let note = label(&lock_note());
        note.set_wrap(true);
        g.attach(&note, 0, 0, 2, 1);
        r.set(1);
    }
    let section = |text: &str| {
        g.attach(&title(text), 0, r.get(), 2, 1);
        r.set(r.get() + 1);
    };
    let add = |text: &str, w: &gtk::Widget, tip_text: &str| {
        let l = label(text);
        tip(&[l.upcast_ref(), w], tip_text);
        w.set_sensitive(!locked);
        g.attach(&l, 0, r.get(), 1, 1);
        g.attach(w, 1, r.get(), 1, 1);
        r.set(r.get() + 1);
    };
    section(t("Voice (when “Even voice level” is ticked)"));
    let l1 = db_scale(-40.0, -10.0, 0.5, s.loudness1_lufs as f64, "LUFS");
    add(
        t("Voice loudness before compression:"),
        l1.upcast_ref(),
        t(
            "Average loudness given to the voice before the compressor. Higher: the voice is compressed more, its level is more even. Lower: it is compressed less. Original value: −23 LUFS.",
        ),
    );
    let ct = db_scale(-60.0, 0.0, 0.5, s.comp_threshold_db as f64, "dB");
    add(
        t("Compressor threshold:"),
        ct.upcast_ref(),
        t(
            "Level above which the compressor holds the voice back. Lower: quiet and loud lines come closer together. Higher: only the loudest lines are held back. Original value: −30 dB.",
        ),
    );
    let cr = db_scale(1.0, 10.0, 0.1, s.comp_ratio as f64, ": 1");
    add(
        t("Compression ratio:"),
        cr.upcast_ref(),
        t(
            "How strongly the voice is held back above the threshold: at 3 : 1, a line 3 dB louder comes out only 1 dB louder. 1 : 1 = no compression; very high, the voice loses its natural variations. Original value: 3 : 1.",
        ),
    );
    let ca = db_scale(1.0, 100.0, 1.0, s.comp_attack_ms as f64, "ms");
    add(
        t("Attack:"),
        ca.upcast_ref(),
        t(
            "Time the compressor takes to react when the voice gets louder. Shorter: shouts are held back at once, but words can sound dull. Longer: words keep their bite, but the start of a shout gets through. Original value: 15 ms.",
        ),
    );
    let crl = db_scale(20.0, 1000.0, 10.0, s.comp_release_ms as f64, "ms");
    add(
        t("Release:"),
        crl.upcast_ref(),
        t(
            "Time the compressor takes to let go when the voice gets quieter. Too short: the level wavers between words. Too long: a quiet line right after a shout stays too quiet. Original value: 250 ms.",
        ),
    );
    let l2 = db_scale(-40.0, -10.0, 0.5, s.loudness2_lufs as f64, "LUFS");
    add(
        t("Final voice loudness:"),
        l2.upcast_ref(),
        t(
            "Average loudness given to the voice after the compressor: the main setting for the volume of the dialogue. Raise it by 1 or 2 dB if the voices are still too quiet, lower it if they are too loud. Original value: −18 LUFS.",
        ),
    );
    let vl = db_scale(-12.0, 0.0, 0.5, s.voice_limit_db as f64, "dB");
    add(
        t("Voice limiter threshold:"),
        vl.upcast_ref(),
        t(
            "Voice peaks above this level are held back; the whole voice is then moved so that this level becomes the “Voice peak level”. Lower: a louder, denser voice, crushed if too low. Original value: −3 dB.",
        ),
    );
    let vc = db_scale(-6.0, 0.0, 0.1, s.voice_ceiling_db as f64, "dB");
    add(
        t("Voice peak level:"),
        vc.upcast_ref(),
        t(
            "Highest peak of the processed voice. The whole voice moves with it: 1 dB lower here makes the dialogue 1 dB quieter. Original value: −1 dB.",
        ),
    );
    section(t("Ducking (when “Enable ducking” is ticked)"));
    let mp = db_scale(0.2, 5.0, 0.1, s.duck_max_pause as f64, "s");
    add(
        t("Ducking: longest pause within dialogue:"),
        mp.upcast_ref(),
        t(
            "Longest silence between two lines during which the ambiance stays lowered. Longer: it stays low through the whole conversation. Shorter: it comes back up in each pause and may seem to pump. Original value: 1.5 s.",
        ),
    );
    let fd = db_scale(0.0, 2.0, 0.05, s.duck_fade_down as f64, "s");
    add(
        t("Ducking: fade-down time:"),
        fd.upcast_ref(),
        t(
            "Time the ambiance takes to go down, just before the first word. Shorter: a more abrupt drop. Longer: a gentler drop, which starts earlier. Original value: 0.4 s.",
        ),
    );
    let fu = db_scale(0.0, 2.0, 0.05, s.duck_fade_up as f64, "s");
    add(
        t("Ducking: fade-up time:"),
        fu.upcast_ref(),
        t(
            "Time the ambiance takes to come back up after the last word. Shorter: a more abrupt return. Longer: a gentler, less noticeable one. Original value: 0.5 s.",
        ),
    );
    section(t("New track and folders"));
    // The name given by default depends on the number of channels.
    let default_title = Settings::default_title(job(a).map_or(6, |j| j.out_channels()));
    let title_e = gtk::Entry::builder()
        .text(if s.track_title.trim().is_empty() {
            default_title
        } else {
            &s.track_title
        })
        .hexpand(true)
        .build();
    add(
        t("Name of the new track:"),
        title_e.upcast_ref(),
        t(
            "Name of the new audio track, shown in the audio menu of players. If you empty this field, the program's own name is used again.",
        ),
    );
    // Chosen in a dialog, never typed: the field only shows the folder.
    let work_e = gtk::Entry::builder()
        .text(s.work_dir.to_string_lossy().as_ref())
        .editable(false)
        .hexpand(true)
        .build();
    let work_btn = gtk::Button::with_label(t("Choose…"));
    let work_default = gtk::Button::with_label(t("Default folder"));
    let work_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    work_row.append(&work_e);
    work_row.append(&work_btn);
    work_row.append(&work_default);
    add(
        t("Work folder:"),
        work_row.upcast_ref(),
        t(
            "Folder of the work files (separated voice and ambiance: about 5 GB for 2 hours). Choose a disk with enough free space. After a change, the files already separated must be separated again.",
        ),
    );
    work_btn.set_tooltip_text(Some(t("Opens a window to choose the work folder.")));
    work_default.set_tooltip_text(Some(t(
        "Goes back to the work folder the program uses when none is chosen.",
    )));
    {
        let work_e = work_e.clone();
        let win = win.clone();
        work_btn.connect_clicked(move |_| choose_folder(&win, &work_e));
    }
    {
        let work_e = work_e.clone();
        work_default.connect_clicked(move |_| {
            work_e.set_text(&crate::settings::default_work_dir().to_string_lossy());
        });
    }
    // For information: the model is the one supplied with the program.
    let model_e = gtk::Entry::builder()
        .text(s.model_path.to_string_lossy().as_ref())
        .editable(false)
        .hexpand(true)
        .build();
    add(
        t("Separation model:"),
        model_e.upcast_ref(),
        t(
            "The separation model used, supplied with the program. For information only: it cannot be changed. Its fp16 variants are in the same folder.",
        ),
    );
    let ok = gtk::Button::with_label(t("OK"));
    ok.add_css_class("suggested-action");
    ok.set_sensitive(!locked);
    let cancel = gtk::Button::with_label(t("Cancel"));
    let bb = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    bb.set_halign(gtk::Align::End);
    bb.append(&cancel);
    bb.append(&ok);
    // The settings scroll on a small screen; the buttons stay visible.
    let scroll = gtk::ScrolledWindow::builder()
        .child(&g)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .vexpand(true)
        .build();
    bb.set_margin_top(10);
    bb.set_margin_bottom(16);
    bb.set_margin_end(16);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&scroll);
    content.append(&bb);
    win.set_child(Some(&content));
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
                let title = title_e.text().to_string();
                s.track_title = if title == default_title {
                    String::new()
                } else {
                    title
                };
                s.work_dir = PathBuf::from(work_e.text().to_string());
                st.save_settings();
            }
            update_lock(&a);
            refresh(&a);
            w2.close();
        });
    }
    win.present();
}
