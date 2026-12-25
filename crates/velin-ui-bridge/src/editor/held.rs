//! Die Zwischenablage. Sie gehört keinem Dokument und lässt sich als Text an
//! andere Fenster und an andere laufende Programme weitergeben.
use super::{Editor, Result, block, id, loan};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use velin_command::{PianoClip, SetFramesCommand};
use velin_model::{ObjectId, Resource};

/// Erste Zeile des Texts vor der Kennung. Ändert sich der Aufbau, steigt die
/// Zahl, damit ältere Fassungen ihn nicht missverstehen.
const FORM: &str = "velin-noten 1 ";
/// Kein Ausschnitt reicht weiter, weder in Zeit noch in Zeilen.
const LIMIT: usize = 1 << 32;

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Held {
    /// Bei jedem Kopieren neu, daran erkennen sich gleiche Inhalte.
    tag: Option<ObjectId>,
    pub(super) phrase: Option<PianoClip>,
    /// Kopierter Bereich über mehrere Zeilen, er löst die Phrase ab.
    pub(super) block: Option<block::Clip>,
    /// Kopierte Zeichen ohne Noten.
    pub(super) loan: loan::Loan,
    /// Bilder, auf die kopierte Zeichen verweisen.
    pictures: Vec<Resource>,
}
impl Held {
    /// Was die Oberfläche davon wissen muss.
    pub(super) fn summary(&self) -> Value {
        let mut own = if let Some(c) = &self.block {
            json!({"staff": c.staff, "count": c.count, "ticks": c.ticks,
                "staves": c.staves, "voices": c.voices(), "lanes": c.lanes})
        } else if let Some(c) = &self.phrase {
            json!({"staff": c.source_staff(), "count": c.count(), "ticks": c.duration()})
        } else if self.loan.count() > 0 {
            json!({"signs": self.loan.count(), "graces": self.loan.small(),
                "count": self.loan.count(), "ticks": 0})
        } else {
            return Value::Null;
        };
        own["version"] = 1.into();
        own["id"] = json!(self.tag);
        own
    }
    /// Die Kennung steht in der ersten Zeile, so genügt zum Vergleich ein Blick.
    pub(super) fn write(&self) -> Result<String> {
        let tag = self.tag.ok_or("Kopiere zuerst Noten oder Pausen.")?;
        Ok(format!("{FORM}{tag}\n{}", serde_json::to_string(self)?))
    }
    /// Liest den Text eines anderen Fensters. Ihm ist nicht zu trauen, deshalb
    /// gilt er nur, wenn alles darin zusammenpasst.
    pub(super) fn read(text: &str) -> Result<Self> {
        const WRONG: &str = "Diese Noten stammen aus einer anderen Fassung von Vélin.";
        let own = text.strip_prefix(FORM).and_then(|t| t.split_once('\n'));
        let (tag, own) = own.ok_or(WRONG)?;
        let mut held: Self = serde_json::from_str(own).map_err(|_| WRONG)?;
        let sound = held.tag.is_some_and(|t| t.to_string() == tag)
            && !held.summary().is_null()
            && held.phrase.as_ref().is_none_or(|p| p.is_sound(LIMIT))
            && held.block.as_ref().is_none_or(|b| b.is_sound(LIMIT))
            && held.loan.is_sound(LIMIT);
        if !sound {
            return Err(WRONG.into());
        }
        // Stile bleiben in ihrem Dokument, hier gäbe es sie nicht.
        let marks = held.block.iter_mut().flat_map(block::Clip::marks_mut);
        for mark in marks.chain(held.loan.marks_mut()) {
            mark.style_ref = None;
        }
        Ok(held)
    }
}
impl Editor {
    /// Neuer Inhalt für die Zwischenablage samt den Bildern, die er braucht.
    pub(super) fn hold(
        &self,
        phrase: Option<PianoClip>,
        block: Option<block::Clip>,
        loan: loan::Loan,
    ) -> Result<Held> {
        let bound = phrase.iter().flat_map(PianoClip::signs);
        let marks = bound.chain(block.iter().flat_map(block::Clip::marks));
        let used: Vec<_> = marks
            .chain(loan.marks())
            .filter_map(super::frames::pinned)
            .map(|p| p.resource)
            .collect();
        let all = self.session.document().resources.iter();
        let pictures = all.filter(|r| used.contains(&r.id())).cloned().collect();
        Ok(Held {
            tag: Some(id()?),
            phrase,
            block,
            loan,
            pictures,
        })
    }
    /// Legt Bilder der Zwischenablage ins Stück, die ihm noch fehlen.
    pub(super) fn supply(&mut self) -> Result<()> {
        let doc = self.session.document();
        let missing = |r: &&Resource| doc.resources.iter().all(|own| own.id() != r.id());
        let fresh: Vec<_> = self.held.pictures.iter().filter(missing).cloned().collect();
        if fresh.is_empty() {
            return Ok(());
        }
        let score = &doc.scores[0];
        let all = doc.resources.iter().cloned().chain(fresh).collect();
        let (frames, sections) = (score.frames.clone(), score.sections.clone());
        let command = SetFramesCommand::new(score.id(), frames, sections, all);
        self.session.execute(Box::new(command))?;
        Ok(())
    }
    pub(super) fn stick(&mut self, wish: &loan::Stick) -> Result<()> {
        let loan = std::mem::take(&mut self.held.loan);
        let done = match loan.count() {
            0 => Err("Kopiere zuerst ein Zeichen.".into()),
            _ => self.at_once("Zeichen einsetzen", |editor| {
                editor.supply()?;
                loan.stick(&mut editor.session, wish)
            }),
        };
        self.held.loan = loan;
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use velin_model::TickGrid;
    const Q: usize = 2 * TickGrid::EIGHTH;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Reicht die Zwischenablage weiter wie das System zwischen zwei Programmen.
    fn pass(from: &mut Editor, to: &mut Editor) -> Value {
        let text = ok(from, json!({"op":"lend"}))["text"].clone();
        ok(to, json!({"op":"adopt","text":text}))["clip"].clone()
    }
    fn piano(parts: &[&str]) -> Editor {
        let mut e = Editor::new().unwrap();
        let wish = json!({"op":"create","count":4,"meter":"4/4","title":"","ensemble":parts});
        ok(&mut e, wish);
        e
    }
    fn notes(e: &mut Editor, staff: u64) -> Vec<(u64, u64, Value)> {
        let state = ok(e, json!({"op":"state"}));
        let all = state["events"].as_array().unwrap().iter();
        let own = all.filter(|e| e["staff"] == staff && e["pitches"] != json!([]));
        let at = |e: &Value, key: &str| e[key].as_u64().unwrap() / (Q as u64 / 2);
        own.map(|e| (at(e, "slot"), at(e, "ticks"), e["pitches"].clone()))
            .collect()
    }
    fn write(e: &mut Editor, staff: usize, slots: &[(usize, i8)]) {
        for (at, pitch) in slots {
            ok(
                e,
                json!({"op":"insert","staff":staff,"slot":at * Q,"pitch":pitch,"length":-2}),
            );
        }
    }

    #[test]
    fn notes_and_ranges_reach_another_program() {
        let mut a = piano(&["piano"]);
        write(&mut a, 0, &[(0, 0), (1, 2), (2, 4)]);
        write(&mut a, 1, &[(0, -7), (3, -5)]);
        ok(
            &mut a,
            json!({"op":"expression","staff":0,"slot":0,"last":2 * Q,"text":"bogen"}),
        );
        let mut b = piano(&["piano"]);
        // Eine Phrase bringt ihre Bögen mit und lässt sich auch dehnen.
        ok(&mut a, json!({"op":"copy","staff":0,"slot":0,"last":2 * Q}));
        let clip = pass(&mut a, &mut b);
        assert_eq!((&clip["count"], &clip["ticks"]), (&json!(3), &json!(3 * Q)));
        assert_eq!(clip["id"], ok(&mut a, json!({"op":"state"}))["clip"]["id"]);
        ok(&mut b, json!({"op":"paste","staff":0,"slot":4 * Q}));
        let own = [(8, 2, json!([0])), (10, 2, json!([2])), (12, 2, json!([4]))];
        assert_eq!(notes(&mut b, 0), own);
        let marks = &b.session.document().scores[0].marks;
        assert!(marks.iter().any(|m| m.kind == velin_model::MarkKind::Slur));
        ok(&mut b, json!({"op":"undo"}));
        assert_eq!(notes(&mut b, 0), []);
        // Ein ganzer Takt über beide Zeilen.
        ok(
            &mut a,
            json!({"op":"block","action":"copy","staff":0,"to":1,"slot":0,"end":4 * Q}),
        );
        assert_eq!(pass(&mut a, &mut b)["staves"], 2);
        ok(
            &mut b,
            json!({"op":"block","action":"paste","staff":0,"slot":8 * Q}),
        );
        assert_eq!(notes(&mut b, 0).len(), 3);
        assert_eq!(
            notes(&mut b, 1),
            [(16, 2, json!([-7])), (22, 2, json!([-5]))]
        );
        // Das Ziel bleibt nach dem Speichern lesbar, die Quelle unberührt.
        b.session.document().validate().unwrap();
        assert_eq!(notes(&mut a, 0).len(), 3);
    }

    #[test]
    fn another_instrument_keeps_the_sounding_pitch() {
        let mut a = piano(&["piano"]);
        write(&mut a, 0, &[(0, 0)]);
        ok(&mut a, json!({"op":"copy","staff":0,"slot":0,"last":0}));
        let mut b = piano(&["bb-clarinet"]);
        pass(&mut a, &mut b);
        ok(&mut b, json!({"op":"paste","staff":0,"slot":0}));
        let sound = |e: &Editor| {
            let score = &e.session.document().scores[0];
            let events = &score.staff_at(0).unwrap().measures[0].voices.voices[0];
            match &events[0].kind {
                velin_model::EventKind::Chord { heads } => heads[0].sounding.semitones(),
                velin_model::EventKind::Rest(_) => panic!("Pause"),
            }
        };
        assert_eq!(sound(&a), sound(&b));
    }

    #[test]
    fn a_picture_travels_with_its_note() {
        let folder = std::env::temp_dir().join(format!("velin-held-{}", id().unwrap()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("punkt.svg");
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"/>"#;
        std::fs::write(&path, svg).unwrap();
        let mut a = piano(&["piano"]);
        write(&mut a, 0, &[(0, 0)]);
        ok(
            &mut a,
            json!({"op":"pin","staff":0,"voice":0,"slot":0,"path":path,"width":600}),
        );
        std::fs::remove_dir_all(&folder).unwrap();
        ok(&mut a, json!({"op":"copy","staff":0,"slot":0,"last":0}));
        let mut b = piano(&["piano"]);
        pass(&mut a, &mut b);
        for slot in [0, Q] {
            ok(&mut b, json!({"op":"paste","staff":0,"slot":slot}));
        }
        let doc = b.session.document();
        assert_eq!(doc.resources.len(), 1);
        assert_eq!(doc.resources, a.session.document().resources);
        // Noten und Bild kamen in einem Schritt.
        ok(&mut b, json!({"op":"undo"}));
        ok(&mut b, json!({"op":"undo"}));
        assert!(b.session.document().resources.is_empty());
        assert!(!b.session.can_undo());
    }

    #[test]
    fn single_signs_travel_too() {
        let mut a = piano(&["piano"]);
        write(&mut a, 0, &[(0, 0)]);
        let state = ok(
            &mut a,
            json!({"op":"expression","staff":0,"slot":0,"last":0,"text":"mf"}),
        );
        ok(
            &mut a,
            json!({"op":"lift","ids":[state["marks"][0]["id"]],"graces":[]}),
        );
        let mut b = piano(&["piano"]);
        write(&mut b, 0, &[(1, 3)]);
        assert_eq!(pass(&mut a, &mut b)["signs"], 1);
        ok(&mut b, json!({"op":"stick","staff":0,"slot":Q,"last":Q}));
        assert_eq!(b.session.document().scores[0].marks.len(), 1);
    }

    #[test]
    fn foreign_text_changes_nothing() {
        let mut a = piano(&["piano"]);
        write(&mut a, 0, &[(0, 0), (1, 2)]);
        // Ohne Kopiertes gibt es nichts zu teilen.
        assert!(a.request(br#"{"op":"lend"}"#).get("error").is_some());
        ok(&mut a, json!({"op":"copy","staff":0,"slot":0,"last":Q}));
        let text = ok(&mut a, json!({"op":"lend"}))["text"].clone();
        let text = text.as_str().unwrap();
        let mut b = piano(&["piano"]);
        write(&mut b, 0, &[(0, 5)]);
        ok(&mut b, json!({"op":"copy","staff":0,"slot":0,"last":0}));
        let before = b.held.summary();
        let late = format!("\"start\":{Q}");
        assert!(text.contains(&late));
        for wrong in [
            String::new(),
            "velin-noten 1 \n{}".into(),
            text[..text.len() / 2].to_owned(),
            text.replacen("velin-noten 1", "velin-noten 2", 1),
            text.replacen(&late, &format!("\"start\":{}", usize::MAX), 1),
            text.replacen(&late, "\"start\":-1", 1),
        ] {
            let reply = b.request(json!({"op":"adopt","text":wrong}).to_string().as_bytes());
            assert!(reply.get("error").is_some(), "{wrong}");
            assert_eq!(b.held.summary(), before);
        }
    }
}
