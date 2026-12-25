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
pub fn resolve(preference: &str) -> (&'static str, Option<String>) {
    if preference != "system" {
        if let Some(c) = AVAILABLE
            .iter()
            .find(|c| **c == preference && **c != "system")
        {
            return (c, None);
        }
    }
    match detect_system_language() {
        Some(d) if supported(&d) => (AVAILABLE.iter().find(|c| **c == d).unwrap(), None),
        Some(d) => (FALLBACK, Some(d)),
        None => (FALLBACK, Some("?".into())),
    }
}

/// Activates the language for the rest of the process (first call wins).
/// Returns what `resolve` returned.
pub fn init(preference: &str) -> (&'static str, Option<String>) {
    let env = std::env::var("BOOST_VOICES_LANG").ok();
    let r = resolve(env.as_deref().unwrap_or(preference));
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

    /// Reads Rust string literals the way the compiler does (enough for our texts).
    fn unescape(raw: &str) -> String {
        let mut out = String::new();
        let mut it = raw.chars().peekable();
        while let Some(c) = it.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('\'') => out.push('\''),
                Some('\n') => {
                    while it.peek().map(|c| c.is_whitespace()).unwrap_or(false) {
                        it.next();
                    }
                }
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => {}
            }
        }
        out
    }

    /// The C# files of the window (app/), which take their texts from the
    /// same tables (`_t.T("...")`, through the engine's `strings` command).
    fn window_sources() -> Vec<String> {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    let name = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    if name != "bin" && name != "obj" && !name.ends_with(".Tests") {
                        walk(&p, out);
                    }
                } else if p.extension().is_some_and(|x| x == "cs") {
                    out.push(std::fs::read_to_string(&p).unwrap());
                }
            }
        }
        let mut v = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app"),
            &mut v,
        );
        assert!(!v.is_empty(), "the C# sources of the window were not found");
        v
    }

    /// Every literal passed to t( or tf( in the sources of the engine, and to
    /// T( in those of the window.
    fn used_texts() -> Vec<String> {
        let mut sources: Vec<(String, bool)> = [
            include_str!("main.rs"),
            include_str!("pipeline.rs"),
            include_str!("work.rs"),
            include_str!("report.rs"),
            include_str!("separate.rs"),
            include_str!("ffmpeg.rs"),
            include_str!("format.rs"),
            include_str!("settings.rs"),
            include_str!("tracks.rs"),
            include_str!("events.rs"),
        ]
        .iter()
        .map(|s| (s.to_string(), false))
        .collect();
        sources.extend(window_sources().into_iter().map(|s| (s, true)));
        let mut v = Vec::new();
        for (src, csharp) in &sources {
            let src = src.as_str();
            let b = src.as_bytes();
            let mut i = 0;
            while i + 3 < b.len() {
                let after = if *csharp {
                    if b[i..].starts_with(b"T(") { i + 2 } else { 0 }
                } else if b[i..].starts_with(b"tf(") {
                    i + 3
                } else if b[i..].starts_with(b"t(") {
                    i + 2
                } else {
                    0
                };
                let is_call = after > 0
                    && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
                    && src[after..].trim_start().starts_with('"');
                if !is_call {
                    i += 1;
                    continue;
                }
                let start = src[after..].find('"').unwrap() + after + 1;
                let mut j = start;
                while j < b.len() {
                    if b[j] == b'\\' {
                        j += 2;
                        continue;
                    }
                    if b[j] == b'"' {
                        break;
                    }
                    j += 1;
                }
                v.push(unescape(&src[start..j]));
                i = j + 1;
            }
        }
        v.sort();
        v.dedup();
        v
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
        assert_eq!(resolve("de").0, "de");
        assert_eq!(resolve("xx").0, resolve("system").0);
    }
}
