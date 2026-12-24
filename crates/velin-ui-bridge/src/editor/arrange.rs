//! Anfragen zum Verteilen und Zusammenfassen von Zeilen.
use super::Result;
use serde::Deserialize;
use velin_command::{ArrangeOptions, DocumentSession, distribute, merge};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Action {
    Distribute,
    Merge,
}
#[derive(Deserialize)]
pub(super) struct Arrange {
    action: Action,
    /// Quelle beim Verteilen, Ziel beim Zusammenfassen.
    staff: usize,
    /// Ziele beim Verteilen, Quellen beim Zusammenfassen.
    lines: Vec<usize>,
    /// Erster und letzter Takt.
    first: usize,
    last: usize,
    #[serde(default)]
    chords: bool,
    #[serde(default)]
    double: bool,
    #[serde(default)]
    clear: bool,
    #[serde(default)]
    replace: bool,
}

pub(super) fn run(session: &mut DocumentSession, wanted: &Arrange) -> Result<()> {
    let score = &session.document().scores[0];
    let options = ArrangeOptions {
        chords: wanted.chords,
        double: wanted.double,
        clear: wanted.clear,
        replace: wanted.replace,
    };
    let bars = (wanted.first, wanted.last);
    let command = match wanted.action {
        Action::Distribute => distribute(score, wanted.staff, bars, &wanted.lines, options)?,
        Action::Merge => merge(score, &wanted.lines, bars, wanted.staff, options)?,
    };
    super::execute_visible(session, Box::new(command))
}

#[cfg(test)]
mod tests {
    use super::super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ask(e: &mut Editor, command: Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = ask(e, command.clone());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn create(ensemble: &[&str]) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Probe","ensemble":ensemble}),
        );
        e
    }
    fn note(e: &mut Editor, staff: usize, slot: usize, pitch: i32, length: i32, triplet: bool) {
        ok(
            e,
            json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch,"length":length,"triplet":triplet}),
        );
    }
    /// Zeile, Stimme, Einsatz in Achteln und Tonhöhen aller Noten.
    fn heard(state: &Value) -> Vec<(u64, u64, u64, Vec<i64>)> {
        let events = state["events"].as_array().unwrap().iter();
        let mut list: Vec<_> = events
            .filter(|x| !x["pitches"].as_array().unwrap().is_empty())
            .map(|x| {
                let n = |key: &str| x[key].as_u64().unwrap();
                let mut pitches: Vec<_> = x["pitches"].as_array().unwrap().iter().collect();
                pitches.sort_by_key(|p| p.as_i64());
                let pitches = pitches.iter().map(|p| p.as_i64().unwrap()).collect();
                (n("staff"), n("voice"), n("slot") / E as u64, pitches)
            })
            .collect();
        list.sort();
        list
    }
    fn sounds(e: &Editor) -> Vec<i64> {
        let mut list = Vec::new();
        for staff in e.session.document().scores[0].staves() {
            for event in staff
                .measures
                .iter()
                .flat_map(|m| m.voices.voices.iter().flatten())
            {
                if let EventKind::Chord { heads } = &event.kind {
                    list.extend(heads.iter().map(|h| h.sounding.semitones().numerator()));
                }
            }
        }
        list.sort_unstable();
        list
    }

    /// MS-073: Vier gleichzeitige Töne auf vier Zeilen, oben der höchste.
    #[test]
    fn four_notes_reach_four_staves() {
        let mut e = create(&["bb-clarinet", "violin", "viola", "violoncello", "piano"]);
        for pitch in [-3, 0, 2, 4] {
            note(&mut e, 4, 0, pitch, -1, false);
        }
        let before = sounds(&e);
        let state = ok(
            &mut e,
            json!({"op":"arrange","action":"distribute","staff":4,"lines":[0,1,2,3],"first":0,"last":0,"chords":true,"clear":true}),
        );
        assert_eq!(
            heard(&state),
            [
                (0, 0, 0, vec![4]),
                (1, 0, 0, vec![2]),
                (2, 0, 0, vec![0]),
                (3, 0, 0, vec![-3])
            ]
        );
        // Auch die transponierende Klarinette klingt wie die Quelle.
        assert_eq!(sounds(&e), before);
        let back = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(heard(&back), [(4, 0, 0, vec![-3, 0, 2, 4])]);
    }
    #[test]
    fn surplus_doubling_and_held_heads_follow_the_plan() {
        let mut e = create(&["violin", "violin", "viola", "piano"]);
        // Zwei Töne auf drei Zeilen: der obere wird zuerst verdoppelt.
        note(&mut e, 3, 0, 4, -2, false);
        note(&mut e, 3, 0, 0, -2, false);
        // Im nächsten Akkord liegt das gehaltene g1 unter einem neuen c2.
        note(&mut e, 3, 2 * E, 4, -2, false);
        note(&mut e, 3, 2 * E, 7, -2, false);
        ok(
            &mut e,
            json!({"op":"tie","staff":3,"slot":0,"length":-2,"dotted":false}),
        );
        let plan = |double: bool, lines: &[usize]| {
            json!({"op":"arrange","action":"distribute","staff":3,"lines":lines,"first":0,"last":0,
                "chords":true,"double":double})
        };
        let doubled = heard(&ok(&mut e, plan(true, &[0, 1, 2])));
        assert_eq!(doubled[0], (0, 0, 0, vec![4]));
        assert!(doubled.contains(&(1, 0, 0, vec![4])));
        assert!(doubled.contains(&(2, 0, 0, vec![0])));
        // Das g1 bleibt in seinen Zeilen, das c2 nimmt die freie dritte.
        assert!(doubled.contains(&(0, 0, 2, vec![4])));
        assert!(doubled.contains(&(1, 0, 2, vec![4])));
        assert!(doubled.contains(&(2, 0, 2, vec![7])));
        ok(&mut e, json!({"op":"undo"}));
        // Überschüssige Töne bleiben als Akkord im letzten Ziel.
        note(&mut e, 3, 4 * E, 7, -2, false);
        for pitch in [4, 2] {
            note(&mut e, 3, 4 * E, pitch, -2, false);
        }
        let state = heard(&ok(&mut e, plan(false, &[0, 1])));
        assert!(state.contains(&(0, 0, 4, vec![7])));
        assert!(state.contains(&(1, 0, 4, vec![2, 4])));
        // Belegte Ziele brauchen eine ausdrückliche Wahl.
        let busy = ask(&mut e, plan(false, &[0, 1]));
        assert!(busy["error"].as_str().unwrap().contains("Ersetzen"));
    }
    /// MS-074: Gleicher Rhythmus wird zu Zweiklängen.
    #[test]
    fn equal_rhythms_merge_into_chords() {
        let mut e = create(&["violin", "violin"]);
        for (slot, high, low) in [(0, 4, 2), (2, 5, 3), (4, 6, 4)] {
            note(&mut e, 0, slot * E, high, -2, false);
            note(&mut e, 1, slot * E, low, -2, false);
        }
        let state = ok(
            &mut e,
            json!({"op":"arrange","action":"merge","staff":0,"lines":[0,1],"first":0,"last":0,"chords":true,"clear":true}),
        );
        assert_eq!(
            heard(&state),
            [
                (0, 0, 0, vec![2, 4]),
                (0, 0, 2, vec![3, 5]),
                (0, 0, 4, vec![4, 6])
            ]
        );
    }
    /// MS-075: Verschiedene Rhythmen bleiben als Stimmen erhalten.
    #[test]
    fn different_rhythms_stay_as_voices_with_ties_and_triplets() {
        let mut e = create(&["bb-clarinet", "violin", "piano"]);
        for i in 0..3 {
            note(&mut e, 0, i * 2 * E / 3, 7, -3, true);
        }
        note(&mut e, 1, 0, 2, -2, false);
        note(&mut e, 1, 2 * E, 2, -2, false);
        ok(
            &mut e,
            json!({"op":"tie","staff":1,"slot":0,"length":-2,"dotted":false}),
        );
        let before = sounds(&e);
        let state = ok(
            &mut e,
            json!({"op":"arrange","action":"merge","staff":2,"lines":[0,1],"first":0,"last":1,"chords":true,"clear":true}),
        );
        assert_eq!(sounds(&e), before);
        let events = state["events"].as_array().unwrap();
        let triplets = events
            .iter()
            .filter(|x| x["triplet"] == true && x["voice"] == 0);
        assert_eq!(triplets.count(), 3);
        let of = |voice: u64, key: &str| {
            let list = events.iter().filter(|x| x["voice"] == voice);
            list.filter(|x| x[key] == true).count()
        };
        assert_eq!((of(1, "tied"), of(1, "held")), (1, 1));
        let left = |x: &&Value| x["staff"].as_u64() < Some(2) && x["pitches"] != json!([]);
        assert_eq!(events.iter().filter(left).count(), 0);
        e.session.document().validate().unwrap();
        ok(&mut e, json!({"op":"undo"}));
    }
}
