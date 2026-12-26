//! Reads the sources for the translation tests (`i18n.rs`): finds every
//! string literal, and tells those that go through the translation from
//! those that do not. Compiled for the tests only; the same file serves the
//! Linux window, the Windows engine and the C# sources of its window.

use std::path::Path;

/// A string literal of a source file.
pub struct Literal {
    /// "ui.rs:120", for the messages of the tests.
    pub place: String,
    /// The text, with its escapes resolved.
    pub text: String,
    /// First argument of `t(`, `tf(` (Rust) or `T(` (C#).
    pub translated: bool,
}

#[derive(Default)]
pub struct Scan {
    pub literals: Vec<Literal>,
    /// Translation calls whose text is not a literal: the tests could not
    /// tell whether it is translated.
    pub unreadable_calls: Vec<String>,
}

/// Every `.rs` or `.cs` file under `dir`, whatever its name: a new file is
/// checked without being listed anywhere. Left out: the translation tables
/// and the translation functions themselves, the unit tests and the build
/// folders.
pub fn scan_folder(dir: &Path, extension: &str, scan: &mut Scan) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            if !["bin", "obj", "locales"].contains(&name.as_str()) && !name.ends_with(".Tests") {
                scan_folder(&p, extension, scan);
            }
        } else if p.extension().is_some_and(|x| x == extension)
            && !["i18n.rs", "i18n_scan.rs"].contains(&name.as_str())
        {
            let source = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
            scan_source(&name, &source, extension == "cs", scan);
        }
    }
}

pub fn scan_source(name: &str, source: &str, csharp: bool, scan: &mut Scan) {
    let code = match source.find("#[cfg(test)]\nmod tests") {
        Some(tests) if !csharp => &source[..tests],
        _ => source,
    };
    let mut reader = Reader {
        name,
        chars: code.chars().collect(),
        at: 0,
        csharp,
        scan,
    };
    reader.code(false);
}

struct Reader<'a> {
    name: &'a str,
    chars: Vec<char>,
    at: usize,
    csharp: bool,
    scan: &'a mut Scan,
}

impl Reader<'_> {
    fn peek(&self, ahead: usize) -> char {
        self.chars.get(self.at + ahead).copied().unwrap_or('\0')
    }
    fn starts_with(&self, s: &str) -> bool {
        s.chars().enumerate().all(|(i, c)| self.peek(i) == c)
    }
    fn skip_to(&mut self, end: &str) {
        while self.at < self.chars.len() && !self.starts_with(end) {
            self.at += 1;
        }
        self.at += end.chars().count();
    }
    fn place(&self, at: usize) -> String {
        let line = self.chars[..at].iter().filter(|c| **c == '\n').count() + 1;
        format!("{}:{line}", self.name)
    }

    /// Reads code up to its end, or up to the `}` that closes a hole of an
    /// interpolated C# string.
    fn code(&mut self, in_hole: bool) {
        let mut depth = 0;
        // The next literal is the first argument of a translation call.
        let mut translated = false;
        let mut previous_word = String::new();
        while self.at < self.chars.len() {
            let c = self.peek(0);
            if self.starts_with("//") {
                self.skip_to("\n");
            } else if self.starts_with("/*") {
                self.skip_to("*/");
            } else if self.string(translated) {
                translated = false;
            } else if c == '\'' {
                self.character();
            } else if c.is_alphanumeric() || c == '_' {
                let start = self.at;
                while self.peek(0).is_alphanumeric() || self.peek(0) == '_' {
                    self.at += 1;
                }
                let word: String = self.chars[start..self.at].iter().collect();
                let call = if self.csharp {
                    word == "T"
                } else {
                    word == "t" || word == "tf"
                };
                // Not the declaration of the function.
                if call && self.peek(0) == '(' && !["fn", "string"].contains(&&*previous_word) {
                    self.at += 1;
                    while self.peek(0).is_whitespace() {
                        self.at += 1;
                    }
                    translated = self.peek(0) == '"';
                    if !translated {
                        let place = self.place(start);
                        self.scan.unreadable_calls.push(place);
                    }
                }
                previous_word = word;
            } else {
                if in_hole && c == '{' {
                    depth += 1;
                } else if in_hole && c == '}' {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                self.at += 1;
            }
        }
    }

    /// 'x', '\n', '\u{e9}' - or a Rust lifetime, which has no closing quote.
    fn character(&mut self) {
        if self.peek(1) == '\\' {
            self.at += 3;
            self.skip_to("'");
        } else if self.peek(2) == '\'' {
            self.at += 3;
        } else {
            self.at += 1;
        }
    }

    /// Reads the literal that begins here, if any.
    fn string(&mut self, translated: bool) -> bool {
        let start = self.at;
        let mut i = 0;
        let mut raw = false;
        let mut interpolated = false;
        if self.csharp {
            while ['$', '@'].contains(&self.peek(i)) {
                raw |= self.peek(i) == '@';
                interpolated |= self.peek(i) == '$';
                i += 1;
            }
        } else {
            if self.peek(i) == 'b' {
                i += 1;
            }
            if self.peek(i) == 'r' {
                raw = true;
                i += 1;
            }
        }
        let mut hashes = 0;
        while raw && !self.csharp && self.peek(i) == '#' {
            hashes += 1;
            i += 1;
        }
        if self.peek(i) != '"' {
            return false;
        }
        self.at += i;
        let mut text = String::new();
        if self.csharp && self.starts_with("\"\"\"") {
            self.at += 3;
            let from = self.at;
            self.skip_to("\"\"\"");
            text.extend(&self.chars[from..self.at - 3]);
        } else if raw && !self.csharp {
            self.at += 1;
            let from = self.at;
            let end = format!("\"{}", "#".repeat(hashes));
            self.skip_to(&end);
            text.extend(&self.chars[from..self.at - end.len()]);
        } else {
            self.at += 1;
            while self.at < self.chars.len() {
                let c = self.peek(0);
                if raw && self.starts_with("\"\"") {
                    text.push('"');
                    self.at += 2;
                } else if c == '"' {
                    self.at += 1;
                    break;
                } else if c == '\\' && !raw {
                    self.at += 1;
                    self.escape(&mut text);
                } else if interpolated && c == '{' && self.peek(1) != '{' {
                    self.at += 1;
                    self.code(true);
                    self.at += 1;
                    text.push_str("{}");
                } else {
                    if interpolated && c == '{' {
                        self.at += 1;
                    }
                    text.push(c);
                    self.at += 1;
                }
            }
        }
        let place = self.place(start);
        self.scan.literals.push(Literal {
            place,
            text,
            translated,
        });
        true
    }

    fn escape(&mut self, text: &mut String) {
        let c = self.peek(0);
        self.at += 1;
        match c {
            'n' => text.push('\n'),
            'r' => text.push('\r'),
            't' => text.push('\t'),
            '0' => text.push('\0'),
            '\n' => {
                while self.peek(0).is_whitespace() {
                    self.at += 1;
                }
            }
            'u' | 'x' => {
                let mut code = String::new();
                if self.peek(0) == '{' {
                    self.at += 1;
                    while self.peek(0) != '}' {
                        code.push(self.peek(0));
                        self.at += 1;
                    }
                    self.at += 1;
                } else {
                    for _ in 0..if c == 'u' { 4 } else { 2 } {
                        code.push(self.peek(0));
                        self.at += 1;
                    }
                }
                let value = u32::from_str_radix(&code.replace('_', ""), 16).ok();
                text.push(value.and_then(char::from_u32).unwrap_or('?'));
            }
            other => text.push(other),
        }
    }
}

/// Whether a literal looks like a text for the user rather than a name for
/// the program: several words, or one that starts with a capital. Names in
/// one piece (`--track`, `BOOST_VOICES_LANG`, `AccentButtonStyle`,
/// `libcudart.so.12`) are not. A single word in lower case cannot be told
/// from a name: it is not reported.
pub fn looks_like_text(text: &str) -> bool {
    // The style sheet of the window, and the options of ffmpeg.
    let option = text.starts_with('-') && text[1..].starts_with(char::is_alphabetic);
    if option || text.contains("; }") {
        return false;
    }
    // Each {placeholder} becomes a 0.
    let mut bare = String::new();
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                bare.push('0');
            }
            _ if depth == 0 => bare.push(c),
            _ => {}
        }
    }
    let words: Vec<&str> = bare
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 2)
        .collect();
    match words[..] {
        [] => false,
        [_] if bare.split_whitespace().count() == 1 => {
            let word = bare.trim().trim_end_matches([':', '.', '…', '!', '?']);
            let letters: Vec<char> = word.chars().collect();
            let in_one_piece = letters
                .iter()
                .any(|c| !c.is_alphanumeric() && !['-', '\'', '’'].contains(c))
                || letters
                    .windows(2)
                    .any(|w| w[0].is_lowercase() && w[1].is_uppercase());
            letters[0].is_uppercase() && !in_one_piece
        }
        _ => true,
    }
}

#[test]
fn the_reader_finds_the_texts() {
    let read = |source: &str, csharp| {
        let mut scan = Scan::default();
        scan_source("x", source, csharp, &mut scan);
        let found: Vec<(String, bool)> = scan
            .literals
            .into_iter()
            .map(|l| (l.text, l.translated))
            .collect();
        (found, scan.unreadable_calls.len())
    };
    let (found, unreadable) = read(
        "fn t(en: &'static str) {}\n// t(\"no\")\nt(\n \"One \\\n   two\"); f('\"', \"Three\"); tf(\"{a}\", b); t(label); r#\"a \"b\"\"#;\n#[cfg(test)]\nmod tests { \"no\" }",
        false,
    );
    let expected = [
        ("One two", true),
        ("Three", false),
        ("{a}", true),
        ("a \"b\"", false),
    ];
    assert_eq!(found, expected.map(|(s, t)| (s.to_string(), t)));
    assert_eq!(unreadable, 1);
    let (found, unreadable) = read(
        "public string T(string english) => $\"{_t.T(\"In\")} {{x}} out\"; _t.T(a ? \"b\" : \"c\"); First<T>(); @\"C:\\\"",
        true,
    );
    let expected = [
        ("In", true),
        ("{} {x}} out", false),
        ("b", false),
        ("c", false),
        ("C:\\", false),
    ];
    assert_eq!(found, expected.map(|(s, t)| (s.to_string(), t)));
    assert_eq!(unreadable, 1);

    for text in [
        "Front left",
        "Stop",
        "{n} films",
        "fast (2× shorter)",
        "ERROR:",
    ] {
        assert!(looks_like_text(text), "{text}");
    }
    for name in [
        "{a} {b}",
        "best",
        "--track",
        "GTK_THEME",
        "AppIcon.ico",
        "../../VERSION",
        "{name}.mkv",
        "-c:a:0 flac",
        "ContentDialogMaxWidth",
        "%",
        "0:00",
    ] {
        assert!(!looks_like_text(name), "{name}");
    }
}
