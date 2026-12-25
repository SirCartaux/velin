//! Liedtext in der Schreibweise von LilyPond: `Mor -- gen -- licht __ _ am`.
//! ` -- ` trennt Silben, ` __ ` hält die letzte, `_` und `\skip` lassen eine
//! Note aus. Jeder Block `\lyricmode { … }` ist eine Strophe.
use super::lyrics::Item;
use super::*;

/// Gelesener Liedtext.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Song {
    pub verses: Vec<Vec<Item>>,
    /// Auch Töne unter einem Bogen tragen eigene Silben.
    pub free: bool,
}
#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    /// Text in Anführungszeichen, er gilt wörtlich.
    Quoted(String),
    Command(String),
    Scheme(String),
    Open,
    Close,
}
/// Woran sich ein Block mit Liedtext erkennen lässt.
const MODES: [&str; 4] = ["lyricmode", "addlyrics", "lyricsto", "lyrics"];

/// Liest den Text, sofern er LilyPond ist.
pub(super) fn read(text: &str) -> Option<Song> {
    let tokens = tokens(text);
    let known = |t: &Token| match t {
        Token::Command(name) => name == "skip" || MODES.contains(&name.as_str()),
        Token::Word(word) => word == "--" || word == "__",
        _ => false,
    };
    if !tokens.iter().any(known) {
        return None;
    }
    let mut song = Song::default();
    let mode = |t: &Token| matches!(t, Token::Command(c) if MODES.contains(&c.as_str()));
    if tokens.iter().any(mode) {
        let mut at = 0;
        while let Some(next) = tokens[at..].iter().position(mode) {
            at += next;
            // Bis zur Klammer folgt höchstens der Name der Singstimme.
            let Some(open) = tokens[at..].iter().position(|t| *t == Token::Open) else {
                break;
            };
            let from = at + open + 1;
            at = close(&tokens, from);
            let mut verse = Vec::new();
            song.sing(&tokens[from..at], &mut verse);
            song.verses.push(verse);
        }
    } else {
        let mut verse = Vec::new();
        song.sing(&tokens, &mut verse);
        song.verses.push(verse);
    }
    song.verses.retain(|v| !v.is_empty());
    Some(song)
}
/// Stelle der Klammer, die einen Block ab `from` schließt.
fn close(tokens: &[Token], from: usize) -> usize {
    let mut depth = 1;
    for (i, token) in tokens.iter().enumerate().skip(from) {
        match token {
            Token::Open => depth += 1,
            Token::Close => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return i;
        }
    }
    tokens.len()
}
impl Song {
    fn sing(&mut self, tokens: &[Token], verse: &mut Vec<Item>) {
        let word = |text: String| Item {
            text,
            ..Item::default()
        };
        let mut at = 0;
        while let Some(token) = tokens.get(at) {
            at += 1;
            match token {
                Token::Word(own) if own == "--" || own == "__" => {
                    let last = verse.iter_mut().rfind(|i| !i.text.is_empty());
                    if let Some(last) = last {
                        last.hyphen |= own == "--";
                        last.extend |= own == "__";
                    }
                }
                Token::Word(own) if own == "_" => verse.push(Item::default()),
                Token::Word(own) => {
                    let own = without_length(own);
                    if !own.is_empty() && own != "|" {
                        verse.push(word(own.replace('~', "\u{a0}")));
                    }
                }
                Token::Quoted(own) => {
                    verse.push(word(own.trim().replace(' ', "\u{a0}")));
                }
                Token::Command(name) => match name.as_str() {
                    "skip" => {
                        verse.push(Item::default());
                        at += 1;
                    }
                    "set" | "override" => {
                        let end = tokens[at..]
                            .iter()
                            .position(|t| *t == Token::Word("=".into()));
                        let Some(end) = end else { continue };
                        let named = |t: &Token| matches!(t, Token::Word(w) if w.ends_with("ignoreMelismata"));
                        let on = tokens.get(at + end + 1) == Some(&Token::Scheme("#t".into()));
                        self.free |= on && tokens[at..at + end].iter().any(named);
                        at += end + 2;
                    }
                    "unset" | "revert" => at += 1,
                    "markup" => {
                        let to = match tokens.get(at) {
                            Some(Token::Open) => close(tokens, at + 1),
                            _ => at + 1,
                        };
                        let own = tokens[at..to.min(tokens.len())].iter();
                        let own: Vec<_> = own
                            .filter_map(|t| match t {
                                Token::Word(w) | Token::Quoted(w) => Some(w.trim()),
                                _ => None,
                            })
                            .collect();
                        verse.push(word(own.join("\u{a0}")));
                        at = to;
                    }
                    "repeat" => {
                        let kind = tokens.get(at);
                        let count = match (kind, tokens.get(at + 1)) {
                            (Some(Token::Word(k)), Some(Token::Word(n))) if k == "unfold" => {
                                n.parse().unwrap_or(1).min(99)
                            }
                            _ => 1,
                        };
                        if tokens.get(at + 2) == Some(&Token::Open) {
                            let end = close(tokens, at + 3);
                            for _ in 0..count {
                                self.sing(&tokens[at + 3..end], verse);
                            }
                            at = end;
                        }
                    }
                    _ => {}
                },
                Token::Scheme(_) | Token::Open | Token::Close => {}
            }
        }
    }
}
/// Ein Wort ohne angehängten Notenwert wie in `gen8.` oder `licht2*3/4`.
fn without_length(word: &str) -> &str {
    let end = word.trim_end_matches(|c: char| c.is_ascii_digit() || "./*".contains(c));
    let length = &word[end.len()..];
    // Ein Satzzeichen allein ist kein Notenwert.
    let value = length.find(|c: char| c.is_ascii_digit());
    value.map_or(word, |at| &word[..end.len() + at])
}
fn tokens(text: &str) -> Vec<Token> {
    let all: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < all.len() {
        let from = at;
        let until = |at: usize, stop: &dyn Fn(char) -> bool| {
            all[at..]
                .iter()
                .position(|c| stop(*c))
                .map_or(all.len(), |n| at + n)
        };
        match all[at] {
            '%' if all.get(at + 1) == Some(&'{') => {
                let end = all[at..].windows(2).position(|w| w == ['%', '}']);
                at = end.map_or(all.len(), |n| at + n + 2);
            }
            '%' => at = until(at, &|c| c == '\n'),
            '{' => {
                found.push(Token::Open);
                at += 1;
            }
            '}' => {
                found.push(Token::Close);
                at += 1;
            }
            '"' => {
                let mut own = String::new();
                at += 1;
                while at < all.len() && all[at] != '"' {
                    at += usize::from(all[at] == '\\' && at + 1 < all.len());
                    own.push(all[at]);
                    at += 1;
                }
                at += 1;
                found.push(Token::Quoted(own));
            }
            '#' => {
                // Ein Ausdruck reicht bis zu seiner letzten Klammer.
                let mut depth = 0;
                at += 1;
                while at < all.len() {
                    match all[at] {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        '"' => at = until(at + 1, &|c| c == '"'),
                        c if depth <= 0 && (c.is_whitespace() || c == '}') => break,
                        _ => {}
                    }
                    at += 1;
                }
                at = at.min(all.len());
                found.push(Token::Scheme(all[from + 1..at].iter().collect()));
            }
            '\\' => {
                at = until(at + 1, &|c| !c.is_ascii_alphabetic());
                if at > from + 1 {
                    found.push(Token::Command(all[from + 1..at].iter().collect()));
                } else {
                    at += 1;
                }
            }
            c if c.is_whitespace() || c == '<' || c == '>' => at += 1,
            _ => {
                at = until(at, &|c| c.is_whitespace() || "{}\"\\%#<>".contains(c));
                found.push(Token::Word(all[from..at].iter().collect()));
            }
        }
    }
    found
}

/// Schreibt eine Strophe. `None` steht für eine Note ohne Silbe.
pub(super) fn verse(syllables: &[Option<&Syllable>], free: bool) -> String {
    let mut words = Vec::new();
    let mut held = false;
    for syllable in syllables {
        let Some(own) = syllable else {
            words.push(if held { "_".into() } else { "\\skip 1".into() });
            continue;
        };
        let plain = |c: char| c.is_alphabetic() || ",.;:!?'’…\u{a0}".contains(c);
        let text = &own.text;
        words.push(if text.chars().all(plain) {
            text.replace('\u{a0}', "~")
        } else {
            let text = text.replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{}\"", text.replace('\u{a0}', " "))
        });
        held = own.extend;
        if own.hyphen {
            words.push("--".into());
        }
        if own.extend {
            words.push("__".into());
        }
    }
    let mut out = String::from("\\lyricmode {\n");
    if free {
        out.push_str("  \\set ignoreMelismata = ##t\n");
    }
    // Umbruch nach zwölf Teilen, damit der Text lesbar bleibt.
    for line in words.chunks(12) {
        out.push_str("  ");
        out.push_str(&line.join(" "));
        out.push('\n');
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(verse: &[Item]) -> String {
        let all = verse.iter().map(|i| {
            let end = match (i.hyphen, i.extend) {
                (true, _) => "-",
                (_, true) => "_",
                _ => "",
            };
            format!("{}{end}", i.text)
        });
        all.collect::<Vec<_>>().join("|")
    }
    #[test]
    fn reads_the_usual_ways_to_write_lyrics() {
        let one = |text: &str| plain(&read(text).unwrap().verses[0]);
        assert_eq!(one("Mor -- gen -- licht __ _ am"), "Mor-|gen-|licht_||am");
        assert_eq!(one("\\lyricmode { Ky -- ri -- e }"), "Ky-|ri-|e");
        assert_eq!(
            one("\\addlyrics { O~du \\skip 4 \"1. so\" }"),
            "O\u{a0}du||1.\u{a0}so"
        );
        // Notenwerte, Taktstriche und Kommentare sind kein Text.
        assert_eq!(
            one("\\new Lyrics \\lyricmode { % Vers\n Glo4. -- ri8 -- a2 | %{ weg %} in, }"),
            "Glo-|ri-|a|in,"
        );
        assert_eq!(
            one("\\lyricsto \"alt\" { \\repeat unfold 2 { la -- } \\markup { \\italic ah } }"),
            "la-|la-|ah"
        );
        let two =
            read("a = \\lyricmode { eins }\nb = \\lyricmode { \\set ignoreMelismata = ##t zwei }");
        let two = two.unwrap();
        assert_eq!((two.verses.len(), two.free), (2, true));
        assert_eq!(plain(&two.verses[1]), "zwei");
        // Velins eigene Schreibweise bleibt, was sie ist.
        for text in ["Mor-gen-licht_ am", "Jahr 1999 --", "{so}"] {
            assert_eq!(read(text).is_some(), text.contains("--"), "{text}");
        }
        // Unvollständiges endet ohne Absturz.
        for text in [
            "\\lyricmode {",
            "\\lyricmode",
            "\\skip",
            "\"offen --",
            "-- \\markup",
            "a -- #(b",
        ] {
            let _ = read(text);
        }
    }
    #[test]
    fn writes_what_it_reads() {
        let text = "\\lyricmode { Sa -- \"3 x\" __ _ \\skip 1 o~du, \"a\\\"b\" }";
        let song = read(text).unwrap();
        let own: Vec<_> = song.verses[0]
            .iter()
            .map(|i| {
                (!i.text.is_empty()).then(|| Syllable {
                    verse: 1,
                    text: i.text.clone(),
                    hyphen: i.hyphen,
                    extend: i.extend,
                })
            })
            .collect();
        let own: Vec<_> = own.iter().map(Option::as_ref).collect();
        assert_eq!(read(&verse(&own, false)).unwrap(), song);
    }
}
