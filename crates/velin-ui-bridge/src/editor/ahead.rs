//! Fertige Ansichten für den nächsten Wechsel. Schon Gezeigtes bleibt liegen,
//! und was als Nächstes kommen dürfte, setzt ein eigener Thread im Voraus. Es
//! zählt nur, solange sich das Stück nicht ändert.
use super::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};

/// So viele Ansichten bleiben liegen, die älteste geht zuerst.
const KEPT: usize = 16;
/// Vorausgesetztes trägt Nummern, die kein gezeigter Stand erreicht.
static NEXT: AtomicU64 = AtomicU64::new(1_000_000_000);

/// Eine gesetzte Ansicht, bereit zur Übertragung.
pub(super) struct Ready {
    pub(super) lens: lens::Lens,
    pub(super) revision: u64,
    /// Unter dieser Nummer kennt sie das Fenster schon.
    pub(super) seq: Option<u64>,
    /// Vorausgesetzt und noch nicht abgeholt: alles, was das Fenster braucht.
    parcel: Option<String>,
    pub(super) frame: Value,
    pub(super) view: view::View,
    pub(super) texts: Vec<String>,
    /// Zeichnung aller Takte als Text, sofern vollständig.
    pub(super) drawn: Option<String>,
    pub(super) layout: Vec<velin_layout::MeasureCache>,
    pub(super) gaps: view::Gaps,
    pub(super) demands: velin_layout::Demands,
}
/// Der Thread, der gerade voraussetzt.
struct Job {
    stop: Arc<AtomicBool>,
    over: Arc<AtomicBool>,
    busy: Arc<Mutex<Option<lens::Lens>>>,
    done: mpsc::Receiver<Ready>,
}
impl Job {
    fn over(&self) -> bool {
        self.over.load(Ordering::Acquire)
    }
}
/// Meldet das Ende auch dann, wenn der Thread vorzeitig abbricht.
struct Finish(Arc<AtomicBool>);
impl Drop for Finish {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
#[derive(Default)]
pub(super) struct Ahead {
    kept: VecDeque<Ready>,
    job: Option<Job>,
}
impl Ahead {
    pub(super) fn keep(&mut self, own: Ready) {
        self.kept.retain(|r| !r.lens.shows(&own.lens));
        self.kept.push_back(own);
        while self.kept.len() > KEPT {
            self.kept.pop_front();
        }
    }
    fn collect(&mut self) {
        let done: Vec<_> = self
            .job
            .iter()
            .flat_map(|job| job.done.try_iter())
            .collect();
        for own in done {
            self.keep(own);
        }
    }
    /// Was fertig ist, geht schon vor dem Wechsel ans Fenster. Die erste Zeile
    /// nennt, ob noch etwas kommt, danach folgen Zustand, Takte, Ereignisse und
    /// der Teil der Seite.
    pub(super) fn hand_over(&mut self, revision: u64) -> String {
        let running = self.job.as_ref().is_some_and(|job| !job.over());
        self.only(revision);
        let mut parcels = self.kept.iter_mut().filter_map(|r| r.parcel.take());
        let parcel = parcels.next();
        let pending = running || parcel.is_some();
        parcel.map_or_else(
            || json!({"pending": pending}).to_string(),
            |own| format!("{}\n{own}", json!({"pending": pending})),
        )
    }
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
    /// Verwirft, was zu einem anderen Stand gehört.
    pub(super) fn only(&mut self, revision: u64) {
        self.collect();
        let before = self.kept.len();
        self.kept.retain(|r| r.revision == revision);
        if self.kept.len() < before {
            self.job = None;
        }
    }
    /// Die Ansicht, sofern sie schon steht oder gerade entsteht.
    pub(super) fn take(&mut self, lens: &lens::Lens, revision: u64) -> Option<Ready> {
        let busy = self.job.as_ref().is_some_and(|job| {
            let now = job.busy.lock();
            now.is_ok_and(|now| now.as_ref().is_some_and(|l| l.shows(lens)))
        });
        self.collect();
        let find = |kept: &VecDeque<Ready>| {
            kept.iter()
                .position(|r| r.revision == revision && r.lens.shows(lens))
        };
        // Darauf zu warten geht schneller, als noch einmal zu beginnen.
        while busy && find(&self.kept).is_none() {
            let Some(own) = self.job.as_ref().and_then(|job| job.done.recv().ok()) else {
                break;
            };
            self.keep(own);
        }
        self.kept.remove(find(&self.kept)?)
    }
    fn knows(&self, lens: &lens::Lens, revision: u64) -> bool {
        let own = |r: &Ready| r.revision == revision && r.lens.shows(lens);
        self.kept.iter().any(own)
    }
}
impl Editor {
    /// Legt die gezeigte Ansicht zurück, bevor eine andere kommt.
    pub(super) fn put_by(&mut self) {
        let revision = self.session.revision().get();
        self.ahead.only(revision);
        if self.unfold != rests::Unfold::Nothing {
            return;
        }
        if let Some((frame, view, texts, drawn)) = self.link.release(revision) {
            self.ahead.keep(Ready {
                lens: self.lens.clone(),
                revision,
                seq: Some(self.link.seq()),
                parcel: None,
                frame,
                view,
                texts,
                drawn,
                layout: std::mem::take(&mut self.layout),
                gaps: self.gaps.clone(),
                demands: std::mem::take(&mut self.demands),
            });
        }
    }
    /// Setzt diese Ansichten im Hintergrund.
    pub(super) fn foresee(&mut self, looks: &[lens::Look]) -> Result<()> {
        let revision = self.session.revision().get();
        self.ahead.only(revision);
        let score = &self.session.document().scores[0];
        let mut list = Vec::new();
        for look in looks.iter().take(KEPT / 3) {
            let own = lens::Lens::new(score, look)?;
            if !own.shows(&self.lens) && !self.ahead.knows(&own, revision) {
                list.push(own);
            }
        }
        self.ahead.job = None;
        if list.is_empty() {
            return Ok(());
        }
        let shared = self.session.snapshot().shared_document();
        let stop = Arc::new(AtomicBool::new(false));
        let busy = Arc::new(Mutex::new(None));
        let (send, done) = mpsc::channel();
        let (halt, now) = (Arc::clone(&stop), Arc::clone(&busy));
        let over = Arc::new(AtomicBool::new(false));
        let finish = Finish(Arc::clone(&over));
        let english = velin_notation::english_names();
        let page = self.link.page();
        std::thread::spawn(move || {
            let _finish = finish;
            // Die Schreibweise der Tonnamen gilt je Thread.
            velin_notation::use_english_names(english);
            // Eine eigene Kopie, damit eine Eingabe nicht auf ihre wartet.
            let document = (*shared).clone();
            drop(shared);
            let Ok(session) = DocumentSession::new(document) else {
                return;
            };
            let mut own = Self::around(session, None);
            for lens in list {
                if halt.load(Ordering::Relaxed) {
                    return;
                }
                if let Ok(mut now) = now.lock() {
                    *now = Some(lens.clone());
                }
                let Ok(ready) = own.prepare(lens, revision, page) else {
                    return;
                };
                if send.send(ready).is_err() {
                    return;
                }
                if let Ok(mut now) = now.lock() {
                    *now = None;
                }
            }
        });
        self.ahead.job = Some(Job {
            stop,
            over,
            busy,
            done,
        });
        Ok(())
    }
    fn prepare(&mut self, lens: lens::Lens, revision: u64, page: bool) -> Result<Ready> {
        self.lens = lens;
        self.gaps.clear();
        self.layout.clear();
        let (frame, view) = self.fitted(|e, _| e.layout.clear())?;
        let texts = view.texts()?;
        let drawn = view::plans(&mut self.layout)?;
        let seq = NEXT.fetch_add(1, Ordering::Relaxed);
        let parcel = if page {
            let places = place::read(self.session.document(), &self.lens);
            Some(view.parcel(seq, &frame, &texts, &places, &drawn)?)
        } else {
            None
        };
        Ok(Ready {
            lens: self.lens.clone(),
            revision,
            seq: Some(seq),
            parcel,
            frame,
            view,
            texts,
            drawn: Some(drawn),
            layout: std::mem::take(&mut self.layout),
            gaps: self.gaps.clone(),
            demands: std::mem::take(&mut self.demands),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(e: &mut Editor, command: &Value) -> String {
        let text = e.respond(command.to_string().as_bytes());
        assert!(!text.starts_with(r#"{"error""#), "{command}: {text}");
        text
    }
    /// Antwort ohne ihre laufende Nummer und den Stand der Sitzung.
    fn plain(text: &str) -> Vec<Value> {
        let parts = text.split('\n').map(|part| {
            let mut own: Value = serde_json::from_str(part).unwrap();
            for key in ["seq", "stand"] {
                own.as_object_mut().unwrap().remove(key);
            }
            // Der erste Teil nennt, was gegenüber vorher neu ist.
            if let Some(bars) = own.get_mut("bars").filter(|b| b[2].is_array()) {
                *bars = bars[2].clone();
            }
            own
        });
        parts.collect()
    }
    /// Vorausgesetzt, zurückgelegt und frisch gesetzt ergibt dasselbe Bild,
    /// auch nach einer Änderung.
    #[test]
    fn views_kept_or_foreseen_equal_fresh_ones() {
        let mut own = Editor::new().unwrap();
        ask(
            &mut own,
            &json!({"op":"create","count":40,"meter":"4/4","title":"Wechsel",
                "ensemble":["flute","piano","violin"]}),
        );
        own.attach_page();
        let e = TickGrid::WHOLE / 8;
        for i in 0..90 {
            ask(
                &mut own,
                &json!({"op":"insert","staff":i % 4,"slot":3 * i * e,"pitch":i % 9,"length":-3}),
            );
        }
        ask(
            &mut own,
            &json!({"op":"expression","staff":0,"slot":0,"end":4 * e,"text":"<"}),
        );
        let look = |part: Value, endless: bool| json!({"op":"lens","part":part,"written":true,"endless":endless});
        let views = [
            look(json!(0), false),
            look(json!(1), false),
            look(json!(1), true),
            look(Value::Null, false),
            look(json!(2), false),
        ];
        let fresh = |e: &Editor, command: &Value| {
            let session = DocumentSession::new(e.session.document().clone()).unwrap();
            let mut new = Editor::around(session, None);
            new.attach_page();
            plain(&ask(&mut new, command))
        };
        let same = |own: &mut Editor, command: &Value| {
            let mut wanted = fresh(own, command);
            let mut got = plain(&ask(own, command));
            // Verlauf und Datei gehören nicht zum Bild.
            for list in [&mut wanted, &mut got] {
                for key in ["undo", "redo", "dirty", "path", "taken", "clip"] {
                    list[0].as_object_mut().unwrap().remove(key);
                }
            }
            assert!(wanted == got, "{command}");
        };
        for round in 0..3 {
            let mut list = views.to_vec();
            if round == 1 {
                // Was der Thread voraussetzt, trifft beim Abholen ein.
                ask(&mut own, &json!({"op":"foresee","views":views[1..4]}));
            }
            for command in &list {
                same(&mut own, command);
            }
            list.reverse();
            for command in &list {
                same(&mut own, command);
            }
            assert!(own.ahead.kept.len() > 2);
            // Eine Änderung macht alles Alte ungültig.
            ask(
                &mut own,
                &json!({"op":"insert","staff":0,"slot":(round * 8 + 1) * e,"pitch":3,"length":-3}),
            );
        }
        // Eine Bearbeitung nach dem Wechsel trifft das zurückgeholte Bild.
        ask(&mut own, &views[0]);
        ask(&mut own, &views[1]);
        ask(&mut own, &views[0]);
        ask(
            &mut own,
            &json!({"op":"insert","staff":0,"slot":200 * e,"pitch":5,"length":-3}),
        );
        ask(&mut own, &views[1]);
        same(&mut own, &views[0]);
    }
    /// Was das Fenster noch hat, kommt nur mit seiner Nummer.
    #[test]
    fn a_view_the_window_still_holds_is_only_named() {
        let mut own = Editor::new().unwrap();
        ask(
            &mut own,
            &json!({"op":"create","count":8,"meter":"4/4","title":"Wechsel",
                "ensemble":["flute","violin"]}),
        );
        own.attach_page();
        let look =
            |part: Value, held: Value| json!({"op":"lens","part":part,"written":true,"held":held});
        let parts = |text: &str| -> Vec<Value> {
            let parts = text.split('\n');
            parts.map(|p| serde_json::from_str(p).unwrap()).collect()
        };
        let first = parts(&ask(&mut own, &look(json!(0), json!([]))));
        let seq = first[0]["seq"].clone();
        assert_eq!(first[1]["seq"], seq);
        ask(&mut own, &look(json!(1), json!([])));
        let again = parts(&ask(&mut own, &look(json!(0), json!([seq]))));
        assert_eq!([&again[0]["again"], &again[1]["again"]], [&seq, &seq]);
        assert!(again[0].get("bars").is_none() && again[0]["marks"].is_null());
        // Ohne die Nummer kommt alles, ebenso nach einer Änderung.
        ask(&mut own, &look(json!(1), json!([])));
        let whole = parts(&ask(&mut own, &look(json!(0), json!([]))));
        assert_eq!(whole[0]["bars"], first[0]["bars"]);
        assert_eq!(whole[1]["plans"], first[1]["plans"]);
        let seq = whole[0]["seq"].clone();
        ask(&mut own, &look(json!(1), json!([])));
        ask(
            &mut own,
            &json!({"op":"insert","staff":0,"slot":0,"pitch":3,"length":-3}),
        );
        let new = parts(&ask(&mut own, &look(json!(0), json!([seq]))));
        assert!(new[0].get("again").is_none() && new[0]["bars"].is_array());
    }
}
