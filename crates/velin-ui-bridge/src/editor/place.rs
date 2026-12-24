//! Frei verschobene und gelöschte Teile der Seite.
use super::Result;
use super::lens::Lens;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use velin_command::{DocumentSession, SetFormCommand, SetMarksCommand, SetPlacementsCommand};
use velin_model::{Document, FormLinkKind, Placement, ScoreView};

#[derive(Deserialize)]
pub(super) struct Place {
    part: String,
    /// Versatz in Hundertsteln eines Linienabstands, null setzt zurück.
    x: i32,
    y: i32,
}

fn view(doc: &Document) -> Option<&ScoreView> {
    let master = doc.views.iter().find(|v| Some(v.id()) == doc.master_view);
    master.or(doc.views.first())
}
/// Auszüge haben eigene Lagen, damit sie die Partitur nicht verändern.
fn prefix(doc: &Document, lens: &Lens) -> String {
    let score = &doc.scores[0];
    let part = lens.part(score).map(|i| score.instruments[i].id());
    part.map_or(String::new(), |id| format!("{id}:"))
}
/// Alle Lagen der gezeigten Ansicht nach Namen.
pub(super) fn read(doc: &Document, lens: &Lens) -> Value {
    let prefix = prefix(doc, lens);
    let all = view(doc).into_iter().flat_map(|v| &v.placements);
    let own = all.filter_map(|p| {
        let part = p.part.strip_prefix(&prefix)?;
        (!part.contains(':')).then(|| (part.to_owned(), json!([p.x, p.y])))
    });
    own.collect::<Map<_, _>>().into()
}
pub(super) fn set(session: &mut DocumentSession, lens: &Lens, place: &Place) -> Result<()> {
    let doc = session.document();
    let far = |v: i32| v.unsigned_abs() > 100_000;
    let part = format!("{}{}", prefix(doc, lens), place.part);
    if place.part.is_empty() || place.part.contains(':') || part.len() > 200 {
        return Err("Dieses Element lässt sich nicht verschieben.".into());
    }
    if far(place.x) || far(place.y) {
        return Err("Diese Lage ist zu weit entfernt.".into());
    }
    let view = view(doc).ok_or("Diese Partitur hat keine Ansicht.")?;
    let mut all = view.placements.clone();
    let old = all.iter().position(|p| p.part == part);
    let (x, y) = (place.x, place.y);
    match old {
        Some(i) if (x, y) == (0, 0) => {
            all.remove(i);
        }
        Some(i) => (all[i].x, all[i].y) = (x, y),
        None if (x, y) != (0, 0) => all.push(Placement { part, x, y }),
        None => {}
    }
    if all != view.placements {
        let id = view.id();
        session.execute(Box::new(SetPlacementsCommand::new(id, all)))?;
    }
    Ok(())
}
/// Entfernt ein Zeichen, einen Text, eine Klammer oder einen Sprung.
pub(super) fn discard(session: &mut DocumentSession, id: &str) -> Result<()> {
    let score = &session.document().scores[0];
    let mut marks = score.marks.clone();
    marks.retain(|m| m.id().to_string() != id);
    if marks.len() < score.marks.len() {
        let command = SetMarksCommand::new(score.id(), marks);
        session.execute(Box::new(command))?;
        return Ok(());
    }
    let mut links = score.form_links.clone();
    links.retain(|l| l.kind == FormLinkKind::Repeat || l.id().to_string() != id);
    if links.len() == score.form_links.len() {
        return Err("Dieses Element lässt sich verschieben, aber nicht löschen.".into());
    }
    let command = SetFormCommand::new(score.id(), links);
    session.execute(Box::new(command))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::editor::Editor;
    use serde_json::{Value, json};

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    #[test]
    fn parts_move_return_and_survive_saving() {
        let mut e = Editor::new().unwrap();
        let ensemble = ["flute", "violoncello"];
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Lage","ensemble":ensemble}),
        );
        let place = |part: &str, x: i32, y: i32| json!({"op":"place","part":part,"x":x,"y":y});
        assert_eq!(ok(&mut e, json!({"op":"state"}))["placements"], json!({}));
        let state = ok(&mut e, place("title", -250, 40));
        assert_eq!(state["placements"], json!({"title":[-250,40]}));
        // Ein Auszug beginnt mit eigenen Lagen.
        let own = ok(&mut e, json!({"op":"lens","part":1}));
        assert_eq!(own["placements"], json!({}));
        ok(&mut e, place("title", 7, 0));
        let whole = ok(&mut e, json!({"op":"lens","part":null}));
        assert_eq!(whole["placements"], json!({"title":[-250,40]}));
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, place("clef/a/b", 3, 3));

        let name = format!("velin-lage-{}.velin", std::process::id());
        let path = std::env::temp_dir().join(name);
        ok(&mut e, json!({"op":"save","path":path}));
        let mut other = Editor::new().unwrap();
        let opened = ok(&mut other, json!({"op":"open","path":path}));
        std::fs::remove_file(&path).unwrap();
        let expected = json!({"title":[-250,40],"clef/a/b":[3,3]});
        assert_eq!(opened["placements"], expected);

        // Null führt zurück und hinterlässt keinen Eintrag.
        let home = ok(&mut e, place("title", 0, 0));
        assert_eq!(home["placements"], json!({"clef/a/b":[3,3]}));
        let revision = home["undo"].clone();
        assert_eq!(ok(&mut e, place("title", 0, 0))["undo"], revision);
        for bad in [
            place("", 1, 1),
            place("a:b", 1, 1),
            place("title", 200_000, 0),
        ] {
            assert!(e.request(bad.to_string().as_bytes())["error"].is_string());
        }
    }
    #[test]
    fn marks_disappear_by_their_id() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"mf"}),
        );
        let state = ok(
            &mut e,
            json!({"op":"text","kind":"text","staff":0,"slot":0,"text":"dolce"}),
        );
        let marks = state["marks"].as_array().unwrap();
        assert_eq!(marks.len(), 2);
        let id = |m: &Value| m["id"].as_str().unwrap().to_owned();
        assert_ne!(id(&marks[0]), id(&marks[1]));
        let gone = marks.iter().find(|m| m["value"] == "mf").unwrap();
        let left = ok(&mut e, json!({"op":"remove","id":id(gone)}));
        assert_eq!(left["marks"].as_array().unwrap().len(), 1);
        assert_eq!(left["marks"][0]["value"], "dolce");
        assert!(e.request(br#"{"op":"remove","id":"x"}"#)["error"].is_string());
        let back = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(back["marks"].as_array().unwrap().len(), 2);
    }
}
