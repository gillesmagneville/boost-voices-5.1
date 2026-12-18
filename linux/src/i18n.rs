//! French / English texts, chosen from the system language
//! (LANGUAGE, LC_ALL, LC_MESSAGES, LANG; Windows: user locale through the
//! same variables when set, French otherwise if the locale is French).

use std::sync::OnceLock;

fn is_french() -> bool {
    static FR: OnceLock<bool> = OnceLock::new();
    *FR.get_or_init(|| {
        if let Ok(v) = std::env::var("BOOST_VOICES_LANG") {
            return v.starts_with("fr");
        }
        for k in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(v) = std::env::var(k) {
                if !v.is_empty() && v != "C" && v != "C.UTF-8" && v != "POSIX" {
                    return v.to_lowercase().starts_with("fr");
                }
            }
        }
        false
    })
}

/// Picks the French or the English text.
pub fn l(fr: &'static str, en: &'static str) -> &'static str {
    if is_french() { fr } else { en }
}

/// Same for formatted texts.
pub fn lf(fr: String, en: String) -> String {
    if is_french() { fr } else { en }
}
