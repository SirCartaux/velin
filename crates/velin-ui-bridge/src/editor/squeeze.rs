//! Seiten sparen: rückt Noten und Systeme schrittweise zusammen, bis eine
//! Ansicht auf die gewünschte Seitenzahl passt. Der erste passende Schritt
//! gilt, enger als nötig wird es nie.
use super::lens::Lens;
use super::place::{self, BALANCE, DENSITY, HAND_GAP, ROW_GAP, SIZE, STAFF_GAP, TOP_GAP};
use super::*;

#[derive(Deserialize)]
pub(super) struct Wish {
    /// Höchstens so viele Seiten, ohne Angabe eine weniger.
    pages: Option<usize>,
    /// Jeder Auszug für sich statt der gezeigten Ansicht.
    #[serde(default)]
    all: bool,
}
type Values = Vec<(&'static str, f64)>;
const STEPS: i64 = 16;
/// Kleinste Notengröße, zu der das Sparen von sich aus greift.
const SMALL: f64 = 60.;

/// Ein Schritt vom jetzigen Aussehen zum engsten. Erst schwindet Luft, ab der
/// Hälfte werden auch die Noten kleiner.
fn step(page: &Value, at: i64) -> Values {
    let now = |key: &str| page[key].as_f64().unwrap_or(100.);
    #[allow(clippy::cast_precision_loss)]
    let toward = |from: f64, to: f64, part: i64, whole: i64| {
        let to = to.min(from);
        from - ((from - to) * part.clamp(0, whole) as f64 / whole as f64).floor()
    };
    let air = |key, to| toward(now(key), to, at, STEPS * 3 / 4);
    let size = now("wish");
    let small = (size * 0.7).max(SMALL);
    vec![
        (BALANCE, 1.),
        (DENSITY, air("density", 60.)),
        (ROW_GAP, air("rowGap", 65.)),
        (STAFF_GAP, air("staffGap", 75.)),
        (HAND_GAP, air("handGap", 80.)),
        (TOP_GAP, air("topGap", 75.)),
        (SIZE, toward(size, small, at - STEPS / 2, STEPS / 2)),
    ]
}
impl Editor {
    /// Der Auszug eines Instruments, so gesetzt wie im Fenster.
    fn printed(&self, lens: Lens) -> Lens {
        Lens {
            written: true,
            single: self.lens.single,
            ..lens
        }
    }
    /// Seiten der Partitur und jedes Auszugs.
    pub(super) fn sheets(&mut self) -> Result<Value> {
        let score = Lens {
            written: self.lens.written,
            ..Lens::default()
        };
        let score = self.measure(score)?.0;
        let parts = place::every_part(&self.session.document().scores[0])?;
        let mut pages = Vec::with_capacity(parts.len());
        for lens in parts {
            pages.push(self.measure(self.printed(lens))?.0);
        }
        Ok(json!({"score": score, "parts": pages}))
    }
    /// Die lockersten Werte, mit denen eine Ansicht so wenige Seiten hat.
    fn pressed(&mut self, lens: &Lens, pages: Option<usize>) -> Result<Option<Values>> {
        let (now, page) = self.measure(lens.clone())?;
        let wanted = pages.unwrap_or(now.saturating_sub(1));
        if wanted == 0 || now <= wanted {
            return Ok(None);
        }
        let mut fits = |at: i64| -> Result<bool> {
            let own = Lens {
                trial: step(&page, at),
                ..lens.clone()
            };
            Ok(self.measure(own)?.0 <= wanted)
        };
        if !fits(STEPS)? {
            return Ok(None);
        }
        // Halbieren statt probieren: Der Schritt vor dem gewählten passt nicht.
        let (mut wide, mut tight) = (0, STEPS);
        while tight - wide > 1 {
            let middle = i64::midpoint(wide, tight);
            if fits(middle)? {
                tight = middle;
            } else {
                wide = middle;
            }
        }
        Ok(Some(step(&page, tight)))
    }
    pub(super) fn squeeze(&mut self, wish: &Wish) -> Result<()> {
        if wish.pages.is_some_and(|p| !(1..=500).contains(&p)) {
            return Err("Wähle 1 bis 500 Seiten.".into());
        }
        let lenses = if wish.all {
            let parts = place::every_part(&self.session.document().scores[0])?;
            parts.into_iter().map(|lens| self.printed(lens)).collect()
        } else {
            vec![Lens {
                endless: false,
                flow: None,
                fit: None,
                ..self.lens.clone()
            }]
        };
        let mut list = Vec::new();
        for lens in lenses {
            if let Some(values) = self.pressed(&lens, wish.pages)? {
                list.push((lens, values));
            }
        }
        if list.is_empty() {
            return Err(if wish.all {
                "Keine Stimme passt noch auf eine Seite weniger, ohne schwer lesbar zu werden."
            } else {
                "Auf weniger Seiten passt das nicht, ohne schwer lesbar zu werden."
            }
            .into());
        }
        place::store(&mut self.session, "Seiten sparen", &list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn rows(state: &Value) -> Vec<usize> {
        let mut count = Vec::new();
        for bar in state["bars"].as_array().unwrap() {
            let row = bar["row"].as_u64().unwrap() as usize;
            count.resize(count.len().max(row + 1), 0);
            count[row] += 1;
        }
        count
    }
    fn pages(state: &Value) -> u64 {
        let systems = state["systems"].as_array().unwrap();
        systems[systems.len() - 1][0].as_u64().unwrap() + 1
    }
    /// Flöte in Achteln, Cello in Ganzen.
    fn duo(count: usize) -> Editor {
        let mut e = Editor::new().unwrap();
        let ensemble = ["flute", "violoncello"];
        ok(
            &mut e,
            json!({"op":"create","count":count,"meter":"4/4","title":"Duo","ensemble":ensemble}),
        );
        let eighth = TickGrid::EIGHTH;
        let mut list = Vec::new();
        for k in 0..8 * count {
            list.push(json!({"op":"insert","staff":0,"slot":k * eighth,"pitch":k % 7,"length":-3}));
        }
        for k in 0..count {
            list.push(json!({"op":"insert","staff":1,"slot":8 * k * eighth,"pitch":-7,"length":0}));
        }
        ok(&mut e, json!({"op":"each","list":list}));
        e
    }
    const PART: &str = r#"{"op":"lens","part":0,"written":true}"#;
    fn part(e: &mut Editor) -> Value {
        ok(e, serde_json::from_str(PART).unwrap())
    }
    #[test]
    fn a_lonely_bar_is_shared_out() {
        let mut e = duo(16);
        let state = part(&mut e);
        assert_eq!(rows(&state), [5, 5, 5, 1]);
        let state = ok(&mut e, json!({"op":"paging","balance":1}));
        assert_eq!(rows(&state), [4, 4, 4, 4]);
        // Ein gewünschter Umbruch bleibt, dahinter wird neu verteilt.
        let wish = json!({"op":"breaks","list":[{"bar":2,"kind":"line"}]});
        let mut after = rows(&ok(&mut e, wish));
        assert_eq!(after.remove(0), 2);
        after.sort_unstable();
        assert_eq!(after, [4, 5, 5]);
        // Nur dieser Auszug hat sich geändert.
        let whole = ok(&mut e, json!({"op":"lens","part":null}));
        assert_eq!(rows(&whole), [5, 5, 5, 1]);
    }
    #[test]
    fn rows_hold_as_many_bars_as_wanted() {
        let mut e = duo(12);
        part(&mut e);
        let state = ok(&mut e, json!({"op":"paging","bars":3}));
        assert_eq!(rows(&state), [3, 3, 3, 3]);
        let tight = ok(&mut e, json!({"op":"paging","bars":6,"exact":1}));
        assert_eq!(rows(&tight), [6, 6]);
        // Enger als erlaubt stehen zwei Köpfe trotzdem nicht.
        let columns = tight["bars"][1]["columns"].as_array().unwrap();
        let x = |i: usize| columns[i][1].as_f64().unwrap();
        assert!((1..columns.len()).all(|i| x(i) - x(i - 1) > 11.));
        let state = ok(
            &mut e,
            json!({"op":"paging","bars":0,"exact":0,"density":50}),
        );
        assert!(rows(&state)[0] > 5);
        // Mehr Luft zwischen den engsten Noten braucht wieder mehr Platz.
        let wide = ok(&mut e, json!({"op":"paging","air":400}));
        assert!(rows(&wide)[0] < rows(&state)[0]);
        let state = ok(&mut e, json!({"op":"paging","reset":true}));
        assert_eq!(rows(&state), [5, 5, 2]);
        // Eine kurze letzte Zeile endet auf Wunsch mit ihrer Musik.
        let state = ok(
            &mut e,
            json!({"op":"paging","bars":11,"last":1,"exact":0,"density":90}),
        );
        let last = state["bars"][11]["right"].as_f64().unwrap();
        assert!(rows(&state).len() < 5 && last <= 1040.5, "{last}");
    }
    #[test]
    fn distances_and_margins_move_the_systems() {
        let mut e = duo(24);
        let usual = ok(&mut e, json!({"op":"state"}));
        let line =
            |s: &Value, row: usize, staff: usize| s["systems"][row][1][staff].as_f64().unwrap();
        let state = ok(&mut e, json!({"op":"paging","staffGap":150}));
        assert!(line(&state, 0, 1) - line(&state, 0, 0) > 160.);
        let state = ok(&mut e, json!({"op":"paging","staffGap":100,"rowGap":60}));
        let gap = |s: &Value| line(s, 1, 0) - line(s, 0, 1);
        assert!(gap(&state) < gap(&usual));
        let state = ok(&mut e, json!({"op":"paging","rows":2}));
        assert_eq!(pages(&state), 3);
        let state = ok(&mut e, json!({"op":"paging","topGap":70,"firstGap":120}));
        assert_eq!((line(&state, 0, 0), line(&state, 2, 0)), (246., 143.5));
        let state = ok(&mut e, json!({"op":"paging","indent":20}));
        let left = |s: &Value, bar: usize| s["bars"][bar]["left"].as_f64().unwrap();
        assert!(left(&state, 0) - left(&usual, 0) > 100.);
        let next = |s: &Value| left(s, rows(s)[0]);
        assert!((next(&state) - next(&usual)).abs() < 1.);
        assert!(e.request(br#"{"op":"paging","density":10}"#)["error"].is_string());
    }
    #[test]
    fn a_page_is_saved_as_gently_as_possible() {
        let mut e = duo(70);
        let state = part(&mut e);
        let before = pages(&state);
        assert!(before > 1);
        let known = ok(&mut e, json!({"op":"sheets"}));
        assert_eq!(known["parts"][0], before);
        // Die gezeigte Ansicht bleibt beim Zählen stehen.
        assert_eq!(pages(&ok(&mut e, json!({"op":"state"}))), before);
        let state = ok(&mut e, json!({"op":"squeeze"}));
        assert_eq!(pages(&state), before - 1);
        let page = &state["frame"]["page"];
        assert!(page["density"].as_i64() > Some(60) && page["balance"] == 1);
        let least = rows(&state).into_iter().min();
        assert!(least > Some(1), "{:?}", rows(&state));
        // Ein Schritt nimmt alles zurück.
        assert_eq!(pages(&ok(&mut e, json!({"op":"undo"}))), before);
        // Alle Stimmen auf einmal, die Partitur bleibt unberührt.
        let whole = ok(&mut e, json!({"op":"lens","part":null}));
        ok(&mut e, json!({"op":"squeeze","all":true}));
        let now = ok(&mut e, json!({"op":"sheets"}));
        assert_eq!(now["score"], pages(&whole));
        assert_eq!(now["parts"][0], before - 1);
        assert!(e.request(br#"{"op":"squeeze","pages":0}"#)["error"].is_string());
    }
    #[test]
    fn one_layout_dresses_every_part() {
        let mut e = duo(16);
        ok(&mut e, json!({"op":"lens","part":1,"written":true}));
        ok(&mut e, json!({"op":"paging","odd":["","Mein Cello",""]}));
        part(&mut e);
        ok(
            &mut e,
            json!({"op":"paging","size":85,"density":70,"paper":"A5"}),
        );
        ok(&mut e, json!({"op":"outfit"}));
        let page = |e: &mut Editor, part: Value| {
            ok(e, json!({"op":"lens","part":part,"written":true}))["frame"]["page"].clone()
        };
        let cello = page(&mut e, json!(1));
        assert_eq!(
            (&cello["wish"], &cello["density"]),
            (&json!(85), &json!(70))
        );
        assert_eq!(cello["paper"], "A5");
        assert_eq!(cello["odd"][1], "Mein Cello");
        assert_eq!(page(&mut e, Value::Null)["density"], 100);
        // Dieselben Werte lassen sich auch gleich allen geben.
        ok(
            &mut e,
            json!({"op":"paging","all":true,"reset":true,"density":120}),
        );
        for part in [0, 1] {
            let own = page(&mut e, json!(part));
            assert_eq!((&own["wish"], &own["density"]), (&json!(100), &json!(120)));
        }
        assert_eq!(page(&mut e, Value::Null)["density"], 100);
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(page(&mut e, json!(1))["density"], 70);
    }
    /// Tiefste Mittellinie der ersten Seite.
    fn bottom(state: &Value) -> f64 {
        let systems = state["systems"].as_array().unwrap();
        let first = systems.iter().filter(|s| s[0] == 0);
        let lines = first.map(|s| s[1].as_array().unwrap().last().unwrap().as_f64().unwrap());
        lines.fold(0., f64::max)
    }
    #[test]
    fn typed_values_keep_their_decimals() {
        let mut e = duo(24);
        part(&mut e);
        let wish = json!({"op":"paging","size":87.5,"margin":7.25,"density":92.4,"rowGap":81.3});
        let page = ok(&mut e, wish)["frame"]["page"].clone();
        let read = |page: &Value| ["wish", "margin", "density", "rowGap"].map(|k| page[k].clone());
        let wanted = [json!(87.5), json!(7.25), json!(92.4), json!(81.3)];
        assert_eq!(read(&page), wanted);
        assert_eq!(page["size"], 87.5);
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(read(&part(&mut e)["frame"]["page"]), wanted);
        // Auch das Sparen geht von krummen Werten aus und macht nichts größer.
        let state = ok(&mut e, json!({"op":"paging","size":130.5,"rows":4}));
        assert!(pages(&state) > 1);
        let page =
            ok(&mut e, json!({"op":"paging","size":130.5,"rows":0}))["frame"]["page"].clone();
        for at in 0..=STEPS {
            for (key, value) in step(&page, at) {
                assert!(key == BALANCE || value <= 130.5, "{key} {value}");
            }
        }
    }
    #[test]
    fn the_whole_sheet_can_be_used() {
        let mut e = duo(90);
        let usual = part(&mut e);
        let tight = json!({"op":"paging","margin":0,"outer":0,"foot":0,"tailGap":25,"firstGap":80,"topGap":0,"rowGap":60});
        let state = ok(&mut e, tight);
        let page = &state["frame"]["page"];
        let high = page["height"].as_f64().unwrap();
        assert!((page["right"].as_f64().unwrap() - page["width"].as_f64().unwrap()).abs() < 0.01);
        assert!(bottom(&state) > bottom(&usual) + 60. && bottom(&state) + 18. <= high);
        assert!(pages(&state) < pages(&usual));
        // Auf Folgeseiten bleibt die oberste Zeile ganz auf dem Blatt.
        let systems = state["systems"].as_array().unwrap();
        assert!(systems.iter().all(|s| s[1][0].as_f64().unwrap() > 18.));
        // Auch die äußersten Werte ergeben ein lesbares Bild.
        for wish in [
            json!({"size":20,"density":20,"air":0,"rowGap":5,"staffGap":10}),
            json!({"size":400,"density":1000,"air":1000,"rowGap":1000,"staffGap":1000}),
            json!({"size":100,"margin":80,"outer":80,"foot":100,"indent":150,"topGap":1000,"firstGap":1000,"tailGap":1000}),
            json!({"mm":[90,90],"size":400,"bars":100,"exact":1,"rows":100}),
        ] {
            for part in [json!(0), Value::Null] {
                ok(&mut e, json!({"op":"lens","part":part,"written":true}));
                let mut own = wish.clone();
                own["op"] = "paging".into();
                own["reset"] = true.into();
                let state = ok(&mut e, own);
                let all = state["systems"].as_array().unwrap();
                let lines = all.iter().flat_map(|s| s[1].as_array().unwrap());
                assert!(
                    lines
                        .clone()
                        .all(|y| y.as_f64().is_some_and(f64::is_finite))
                );
                for bar in state["bars"].as_array().unwrap() {
                    let at = |key: &str| bar[key].as_f64().unwrap();
                    assert!(at("right") > at("left"), "{wish}: {bar}");
                }
                // Zeilen eines Systems liegen nie übereinander.
                for system in all {
                    let lines: Vec<_> = system[1].as_array().unwrap().iter().collect();
                    for pair in lines.windows(2) {
                        assert!(pair[1].as_f64() > pair[0].as_f64(), "{wish}");
                    }
                }
            }
        }
    }
}
