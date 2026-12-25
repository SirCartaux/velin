//! Gesangstext in MIDI-Dateien: Liedtextereignisse und das Karaokeformat KAR.
use super::{File, Message};

/// Eine gesungene Silbe mit ihrer Zeit in Schritten.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sung {
    /// Zeit seit Beginn.
    pub time: u64,
    /// Text ohne Leerraum und Trennstrich am Rand.
    pub text: String,
    /// Das Wort geht mit der nächsten Silbe weiter.
    pub hyphen: bool,
}
/// Der ganze Gesangstext einer Datei.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Song {
    /// Titel aus der ersten Zeile `@T`.
    pub title: Option<String>,
    /// Alle weiteren Zeilen `@T`, meist die Urheber.
    pub author: Option<String>,
    /// Spur mit dem Text.
    pub track: usize,
    /// Silben in Zeitfolge.
    pub words: Vec<Sung>,
}
impl Song {
    /// Sammelt den Gesangstext. Liedtextereignisse gehen vor, freier Text
    /// zählt nur in Dateien mit den Kopfzeilen des Karaokeformats.
    #[must_use]
    pub fn of(file: &File) -> Self {
        let mut song = Self::default();
        let texts = |t: usize, sung: bool| {
            file.tracks[t].iter().filter_map(move |(time, m)| match m {
                Message::Text(kind, text) if *kind == sung => Some((*time, text.as_str())),
                _ => None,
            })
        };
        let tracks = 0..file.tracks.len();
        let heads: Vec<_> = tracks
            .clone()
            .flat_map(|t| texts(t, false))
            .filter_map(|(_, text)| text.strip_prefix('@'))
            .collect();
        let mut lines = heads.iter().filter_map(|h| h.strip_prefix('T'));
        let mut lines = lines
            .by_ref()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty());
        song.title = lines.next();
        let rest: Vec<_> = lines.collect();
        song.author = (!rest.is_empty()).then(|| rest.join(", "));
        let count = |t: usize, sung: bool| {
            let own = texts(t, sung).filter(|(_, x)| !x.starts_with('@') && !trimmed(x).is_empty());
            own.count()
        };
        // Bei gleich viel Text gilt die frühere Spur.
        let best = |sung: bool| {
            let all = tracks.clone().map(|t| (count(t, sung), t));
            all.filter(|a| a.0 > 0)
                .max_by_key(|a| (a.0, usize::MAX - a.1))
        };
        let found = best(true).map(|b| (b.1, true));
        let found = found.or_else(|| {
            let known = !heads.is_empty();
            best(false).filter(|_| known).map(|b| (b.1, false))
        });
        let Some((track, sung)) = found else {
            return song;
        };
        song.track = track;
        let all: Vec<_> = texts(track, sung)
            .filter(|(_, x)| !x.starts_with('@'))
            .collect();
        // Ohne jeden Leerraum trennt nur der Strich die Silben eines Worts.
        let spaced = all
            .iter()
            .any(|(_, x)| x.starts_with(gap) || x.ends_with(gap));
        for (time, raw) in all {
            let text = trimmed(raw);
            if raw.starts_with(gap)
                && let Some(last) = song.words.last_mut()
            {
                last.hyphen = false;
            }
            if text.is_empty() {
                continue;
            }
            let (own, joined) = match text.strip_suffix('-') {
                Some(own) if !own.trim().is_empty() => (own.trim_end(), true),
                _ => (text, spaced && !raw.ends_with(gap)),
            };
            song.words.push(Sung {
                time,
                text: own.to_owned(),
                hyphen: joined,
            });
        }
        if let Some(last) = song.words.last_mut() {
            last.hyphen = false;
        }
        song
    }
}
/// Leerraum sowie Zeichen für eine neue Zeile oder Seite.
fn gap(c: char) -> bool {
    c.is_whitespace() || c.is_control() || matches!(c, '/' | '\\')
}
fn trimmed(text: &str) -> &str {
    text.trim_matches(gap)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(sung: bool, texts: &[&str]) -> Vec<(String, bool)> {
        let track = texts.iter().enumerate();
        let track = track.map(|(i, t)| (i as u64, Message::Text(sung, (*t).to_owned())));
        let file = File {
            division: 96,
            tracks: vec![track.collect()],
        };
        let file = File::read(&file.write()).unwrap();
        let words = Song::of(&file).words.into_iter();
        words.map(|w| (w.text, w.hyphen)).collect()
    }
    fn plain(words: &[(&str, bool)]) -> Vec<(String, bool)> {
        words.iter().map(|w| (w.0.to_owned(), w.1)).collect()
    }
    #[test]
    fn karaoke_lines_become_syllables() {
        let words = song(
            false,
            &[
                "@KMIDI KARAOKE FILE",
                "\\Mor",
                "gen",
                "/licht",
                " am",
                " See",
            ],
        );
        let expected = [
            ("Mor", true),
            ("gen", false),
            ("licht", false),
            ("am", false),
            ("See", false),
        ];
        assert_eq!(words, plain(&expected));
    }
    #[test]
    fn both_habits_for_lyrics_are_understood() {
        let expected = plain(&[("Mor", true), ("gen", false), ("licht", false)]);
        assert_eq!(song(true, &["Mor-", "gen", "licht"]), expected);
        assert_eq!(song(true, &["Mor", "gen ", "licht\r"]), expected);
        assert_eq!(song(true, &["Mor", "gen", "\r", "licht"]), expected);
    }
    /// Bemerkungen in gewöhnlichen Dateien sind kein Gesang.
    #[test]
    fn comments_are_not_lyrics() {
        assert_eq!(song(false, &["Copyright", "Spur 1"]), []);
    }
}
