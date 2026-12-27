//! Translation of the interface, the log and the messages.
//!
//! The English text itself is the key (as with gettext): `t("Quit")`.
//! Each other language is a plain table English -> translation in
//! `src/locales/` (no compilation step, no extra dependency, the same choice
//! as Planche-Contact). A text missing from a table stays in English, and a
//! system language with no table falls back to English with a warning shown
//! at start-up. Placeholders are named: `tf("Duration {d}", &[("d", x)])`.

use std::collections::HashMap;
use std::sync::OnceLock;

#[path = "locales/de.rs"]
mod de;
#[path = "locales/es.rs"]
mod es;
#[path = "locales/fr.rs"]
mod fr;

/// Choices offered in the Preferences, in display order.
pub const AVAILABLE: [&str; 5] = ["system", "en", "fr", "de", "es"];

const FALLBACK: &str = "en";

struct Active {
    code: &'static str,
    table: Option<HashMap<&'static str, &'static str>>,
}

static ACTIVE: OnceLock<Active> = OnceLock::new();

fn table_of(code: &str) -> Option<&'static [(&'static str, &'static str)]> {
    match code {
        "fr" => Some(fr::STRINGS),
        "de" => Some(de::STRINGS),
        "es" => Some(es::STRINGS),
        _ => None,
    }
}

fn supported(code: &str) -> bool {
    code == "en" || table_of(code).is_some()
}

/// Two-letter code of the system language ("fr", "de", "ja"…), if any.
pub fn detect_system_language() -> Option<String> {
    for k in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(k) {
            // LANGUAGE may hold a list "fr:en"
            let v = v.split(':').next().unwrap_or("").to_string();
            if !v.is_empty() && v != "C" && !v.starts_with("C.") && v != "POSIX" {
                return Some(
                    v.replace('-', "_")
                        .split(['_', '.', '@'])
                        .next()
                        .unwrap_or("")
                        .to_lowercase(),
                );
            }
        }
    }
    None
}

/// Resolves a preference ("system", "en", "fr", "de", "es") into the language
/// to use. The second value is the detected system language when it has no
/// translation ("?" if it could not be detected) and English is used instead.
/// `system`: the system language, when the window tells it: Windows does not
/// give it in the environment, where `detect_system_language` looks for it.
pub fn resolve(preference: &str, system: Option<&str>) -> (&'static str, Option<String>) {
    if preference != "system" {
        if let Some(c) = AVAILABLE
            .iter()
            .find(|c| **c == preference && **c != "system")
        {
            return (c, None);
        }
    }
    let detected = system
        .map(str::to_lowercase)
        .or_else(detect_system_language);
    match detected {
        Some(d) if supported(&d) => (AVAILABLE.iter().find(|c| **c == d).unwrap(), None),
        Some(d) => (FALLBACK, Some(d)),
        None => (FALLBACK, Some("?".into())),
    }
}

/// Activates the language for the rest of the process (first call wins).
/// Returns what `resolve` returned.
pub fn init(preference: &str, system: Option<&str>) -> (&'static str, Option<String>) {
    let env = std::env::var("BOOST_VOICES_LANG").ok();
    let r = resolve(env.as_deref().unwrap_or(preference), system);
    let _ = ACTIVE.set(Active {
        code: r.0,
        table: table_of(r.0).map(|t| t.iter().copied().collect()),
    });
    r
}

/// Active language code.
pub fn language() -> &'static str {
    ACTIVE.get().map(|a| a.code).unwrap_or(FALLBACK)
}

/// The whole table of the active language (English text -> translation);
/// empty in English. The window takes its texts from it.
pub fn table() -> HashMap<&'static str, &'static str> {
    ACTIVE
        .get()
        .and_then(|a| a.table.clone())
        .unwrap_or_default()
}

/// Translates an English text.
pub fn t(en: &'static str) -> &'static str {
    ACTIVE
        .get()
        .and_then(|a| a.table.as_ref())
        .and_then(|m| m.get(en).copied())
        .unwrap_or(en)
}

/// Translates an English text with named placeholders `{name}`.
pub fn tf(en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut s = t(en).to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), &v.to_string());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n_scan::{Scan, looks_like_text, scan_folder};
    use std::path::Path;

    /// No text may be written in the sources without going through the
    /// translation, except these: names, units, and words looked for in the
    /// files. Add a text here only if it is the same in every language.
    const NOT_TRANSLATED: &[&str] = &[
        "MOV (QuickTime)",
        "M4A (AAC)",
        "OGG (Vorbis)",
        "AAC {kbps} kb/s",
        "MP3 320 kb/s",
        "Vorbis",
        "PCM",
        "ALAC",
        "MKA",
        "MP4",
        "MKV",
        "Stereo",
        "ffmpeg {}",
        "film {}.mkv",
        "{v} dB",
        "{v} ms",
        "{} dB",
        " {} kb/s",
        "{} {k} kb/s",
        "boost-voices-engine {}",
        "usage: boost-voices-engine info|strings|probe|tracks|analyse|preview|export|export-excerpt|clean|work-files|clean-work-files ...",
        "{} ({}).txt",
        "non forc",
        "not forc",
        "no forz",
        "nicht erzw",
        "BPS",
        "LUFS",
        "CUDA",
        "══ {action} · Boost voices 5.1 {}",
        "%Y-%m-%d %H:%M:%S",
        "yyyy-MM-dd HH:mm:ss",
        "{v} LUFS",
        "{hz} Hz {gain:+}",
        "ONNX Runtime : {msg}",
        "ONNX Runtime : {e}",
        "<decode error>",
        "{details}, {file}.cpp:{line}",
        " (os error ",
        "HOME",
        "Model:",
        "fp16 (GRU fp32)",
        "AC3",
        "E-AC3",
        "FLAC",
        "640 kb/s",
        "448 kb/s",
        "Boost voices 5.1",
        "Gilles MAGNEVILLE",
        "English",
        "Français",
        "Deutsch",
        "Español",
        "\nffmpeg · ONNX Runtime (DirectML) · Windows App SDK",
        "Assets",
        "FL",
        "FR",
        "LFE",
        "BL",
        "BR",
        "Cascadia Mono, Consolas",
        "yyyy-MM-dd HH.mm.ss",
        "yyyy-MM-dd HH:mm",
        "Ac3",
        "Eac3",
        "Flac",
        "Source",
    ];

    fn sources() -> Scan {
        let mut scan = Scan::default();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        scan_folder(&root.join("src"), "rs", &mut scan);
        // The window takes its texts from the same tables (`_t.T("...")`).
        scan_folder(&root.join("../app"), "cs", &mut scan);
        scan
    }

    /// Every text the program asks the translation of.
    fn used_texts() -> Vec<String> {
        let mut v: Vec<String> = sources()
            .literals
            .into_iter()
            .filter(|l| l.translated)
            .map(|l| l.text)
            .collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn no_text_escapes_the_translation() {
        let scan = sources();
        assert!(
            scan.unreadable_calls.is_empty(),
            "write the text itself in the call, so that the tests see it: {:#?}",
            scan.unreadable_calls
        );
        let bare: Vec<_> = scan
            .literals
            .iter()
            .filter(|l| !l.translated && looks_like_text(&l.text))
            .collect();
        let escaped: Vec<String> = bare
            .iter()
            .filter(|l| !NOT_TRANSLATED.contains(&l.text.as_str()))
            .map(|l| format!("{}: {:?}", l.place, l.text))
            .collect();
        assert!(escaped.is_empty(), "not translated: {escaped:#?}");
        let unused: Vec<_> = NOT_TRANSLATED
            .iter()
            .filter(|n| !bare.iter().any(|l| l.text == **n))
            .collect();
        assert!(unused.is_empty(), "no longer in the sources: {unused:#?}");
    }

    /// "vous", "Sie", "usted": never the familiar address.
    #[test]
    fn formal_address() {
        for (code, table, familiar) in [
            ("fr", fr::STRINGS, "tu te toi ton ta tes"),
            (
                "de",
                de::STRINGS,
                "du dich dir dein deine deinen deinem deiner deines",
            ),
            (
                "es",
                es::STRINGS,
                "tú tu tus ti contigo puedes quieres debes tienes",
            ),
        ] {
            for (_, text) in table {
                // Without the {placeholders} ({dir} is a folder).
                let bare: String = text
                    .split('{')
                    .enumerate()
                    .map(|(i, p)| {
                        if i == 0 {
                            p
                        } else {
                            p.split_once('}').unwrap().1
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                for word in bare.to_lowercase().split(|c: char| !c.is_alphabetic()) {
                    assert!(
                        !familiar.split(' ').any(|f| f == word),
                        "{code}: familiar address ({word}) in {text}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_text_is_translated() {
        let used = used_texts();
        assert!(used.len() > 100, "found only {} texts", used.len());
        for (code, table) in [
            ("fr", fr::STRINGS),
            ("de", de::STRINGS),
            ("es", es::STRINGS),
        ] {
            let keys: std::collections::HashSet<&str> = table.iter().map(|p| p.0).collect();
            let missing: Vec<&String> =
                used.iter().filter(|u| !keys.contains(u.as_str())).collect();
            assert!(
                missing.is_empty(),
                "{code}: {} missing: {missing:#?}",
                missing.len()
            );
            let unused: Vec<&&str> = keys
                .iter()
                .filter(|k| !used.iter().any(|u| u == **k))
                .collect();
            assert!(unused.is_empty(), "{code}: unused: {unused:#?}");
            // placeholders kept
            for (en, tr) in table {
                for part in en.split('{').skip(1) {
                    let name = part.split('}').next().unwrap();
                    assert!(
                        tr.contains(&format!("{{{name}}}")),
                        "{code}: {{{name}}} lost in {tr}"
                    );
                }
            }
        }
    }

    #[test]
    fn fallback_to_english() {
        assert_eq!(resolve("de", None).0, "de");
        assert_eq!(resolve("xx", None).0, resolve("system", None).0);
        // The language told by the window, then the choice of the user.
        assert_eq!(resolve("system", Some("fr")), ("fr", None));
        assert_eq!(resolve("system", Some("ja")), ("en", Some("ja".into())));
        assert_eq!(resolve("es", Some("fr")), ("es", None));
    }
}
