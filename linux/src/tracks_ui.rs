//! The window that shows and changes the names and languages of the tracks of
//! the output file (see `tracks.rs`).

use crate::format::FileFormat;
use crate::i18n::{language, t};
use crate::pipeline::Job;
use crate::tracks::{self, Edit, Kind, Row};
use gtk::prelude::*;
use std::rc::Rc;

/// The longest name that can be typed: enough for any player.
const NAME_LENGTH: i32 = 200;

fn text(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .build()
}

/// Shows the tracks of `job`; `done` receives the changes when the user
/// confirms.
pub fn dialog(parent: &gtk::ApplicationWindow, job: &Job, done: impl Fn(Vec<Edit>) + 'static) {
    let format = FileFormat::of(&job.output);
    let editable = tracks::editable(format);
    let rows = tracks::rows(job, language());
    let languages = tracks::languages(&rows);
    let win = gtk::Window::builder()
        .title(t("Names of the tracks"))
        .transient_for(parent)
        .modal(true)
        .default_width(900)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(16);
    content.set_margin_bottom(16);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.append(&text(t(
        "The names and languages that players show for each track of the output file. The original file is not changed, and neither is the sound.",
    )));
    let note = tracks::format_note(format);
    if !note.is_empty() {
        content.append(&text(&format!("⚠ {note}")));
    }

    let grid = gtk::Grid::builder()
        .row_spacing(6)
        .column_spacing(12)
        .margin_end(12)
        .build();
    let mut line = 0;
    let mut section = "";
    let fields: Rc<Vec<(Row, gtk::Entry, gtk::DropDown)>> = Rc::new(
        rows.into_iter()
            .map(|row| {
                let of_row = match row.kind {
                    Kind::Video => t("Picture"),
                    Kind::New | Kind::Audio => t("Sound"),
                    Kind::Subtitle => t("Subtitles"),
                };
                if of_row != section {
                    section = of_row;
                    let title = text(section);
                    title.add_css_class("section-title");
                    grid.attach(&title, 0, line, 1, 1);
                    // The titles of the columns, once.
                    if line == 0 {
                        for (column, name) in [(1, t("Name")), (2, t("Language"))] {
                            let title = text(name);
                            title.add_css_class("section-title");
                            grid.attach(&title, column, 0, 1, 1);
                        }
                    }
                    line += 1;
                }
                let label = text(&if row.kept {
                    row.label.clone()
                } else {
                    format!("{}\n{}", row.label, t("(not in the output file)"))
                });
                label.set_max_width_chars(34);
                let name = gtk::Entry::builder()
                    .text(&row.name)
                    .hexpand(true)
                    .max_length(NAME_LENGTH)
                    .placeholder_text(t("No name"))
                    .activates_default(true)
                    .valign(gtk::Align::Center)
                    .build();
                name.set_tooltip_text(Some(t(
                    "The name shown in the menus of players. Empty: the track has no name.",
                )));
                let names: Vec<&str> = languages.iter().map(|(_, n)| n.as_str()).collect();
                let list = gtk::DropDown::from_strings(&names);
                // A search field in the list, which is long.
                list.set_expression(Some(gtk::PropertyExpression::new(
                    gtk::StringObject::static_type(),
                    gtk::Expression::NONE,
                    "string",
                )));
                list.set_enable_search(true);
                list.set_valign(gtk::Align::Center);
                list.set_tooltip_text(Some(t(
                    "The language of the track: many players use it to choose the sound and the subtitles by themselves.",
                )));
                select(&list, &languages, &row.language);
                for (column, w) in [
                    (0, label.upcast_ref::<gtk::Widget>()),
                    (1, name.upcast_ref()),
                    (2, list.upcast_ref()),
                ] {
                    w.set_sensitive(row.kept && editable);
                    grid.attach(w, column, line, 1, 1);
                }
                line += 1;
                (row, name, list)
            })
            .collect(),
    );
    // The tracks scroll on a small screen; the buttons stay visible.
    content.append(
        &gtk::ScrolledWindow::builder()
            .child(&grid)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(560)
            .vexpand(true)
            .build(),
    );

    let restore = gtk::Button::with_label(t("Restore the original names"));
    restore.set_tooltip_text(Some(t(
        "Puts back the names and languages of the original file and, for the new track, the name of the advanced settings.",
    )));
    restore.set_hexpand(true);
    restore.set_halign(gtk::Align::Start);
    restore.set_sensitive(editable);
    let cancel = gtk::Button::with_label(t("Cancel"));
    let ok = gtk::Button::with_label(t("OK"));
    ok.add_css_class("suggested-action");
    ok.set_sensitive(editable);
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    for b in [&restore, &cancel, &ok] {
        buttons.append(b);
    }
    content.append(&buttons);
    win.set_child(Some(&content));
    win.set_default_widget(Some(&ok));

    let languages = Rc::new(languages);
    {
        let (fields, languages) = (fields.clone(), languages.clone());
        restore.connect_clicked(move |_| {
            for (row, name, list) in fields.iter() {
                name.set_text(&row.original_name);
                select(list, &languages, &row.original_language);
            }
        });
    }
    {
        let win = win.clone();
        cancel.connect_clicked(move |_| win.close());
    }
    {
        let win = win.clone();
        ok.connect_clicked(move |_| {
            let edits = fields.iter().filter_map(|(row, name, list)| {
                let code = languages
                    .get(list.selected() as usize)
                    .map_or(row.language.as_str(), |(code, _)| code);
                row.edit(&name.text(), code)
            });
            done(edits.collect());
            win.close();
        });
    }
    win.present();
}

fn select(list: &gtk::DropDown, languages: &[(String, String)], code: &str) {
    let position = languages.iter().position(|(c, _)| c == code).unwrap_or(0);
    list.set_selected(position as u32);
}
