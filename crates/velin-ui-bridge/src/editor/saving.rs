//! Speichern nebenher. Geschrieben wird der Stand vom Beginn, das Fenster
//! bleibt solange frei. Was inzwischen dazukommt, gilt weiter als ungesichert.
use super::*;
use std::thread::JoinHandle;
use velin_document::DocumentSnapshot;

/// Wird es fallen gelassen, wartet es: Kein Fenster schließt mitten im Schreiben.
pub(super) struct Saving {
    path: PathBuf,
    state: DocumentSnapshot,
    work: Option<JoinHandle<std::result::Result<String, String>>>,
}
impl Drop for Saving {
    fn drop(&mut self) {
        if let Some(work) = self.work.take() {
            let _ = work.join();
        }
    }
}
/// Schreibt über die eigene Datei nur, solange sie noch die bekannte ist.
fn write(
    state: &DocumentSnapshot,
    path: &std::path::Path,
    known: Option<&str>,
) -> std::result::Result<String, String> {
    let (doc, rev) = (state.document(), state.revision());
    let saved = match known {
        Some(hash) => velin_format::save_velin(doc, rev, path, Some(hash)),
        None => velin_format::create_velin(doc, rev, path),
    };
    saved.map(|s| s.sha256).map_err(|e| e.to_string())
}
impl Editor {
    /// Prüfsumme der eigenen Datei, sofern sie dort liegt.
    fn known(&self, path: &std::path::Path) -> Option<String> {
        let own = self.file.as_ref().filter(|f| f.0 == path);
        own.map(|f| f.1.clone())
    }
    /// Speichert und wartet darauf.
    pub(super) fn save(&mut self, path: PathBuf) -> Result<()> {
        self.settle()?;
        let state = self.session.snapshot();
        let hash = write(&state, &path, self.known(&path).as_deref())?;
        self.keep(path, hash, &state);
        Ok(())
    }
    /// Beginnt zu speichern, `written` fragt danach.
    pub(super) fn begin_saving(&mut self, path: PathBuf) -> Result<()> {
        if self.saving.is_some() {
            return Err("Es wird noch gespeichert.".into());
        }
        let known = self.known(&path);
        let state = self.session.snapshot();
        let (own, to) = (state.clone(), path.clone());
        let work = std::thread::Builder::new()
            .name("Speichern".into())
            .spawn(move || write(&own, &to, known.as_deref()))?;
        self.saving = Some(Saving {
            path,
            state,
            work: Some(work),
        });
        Ok(())
    }
    /// Ob noch geschrieben wird. Ein Fehler kommt genau einmal.
    pub(super) fn written(&mut self) -> Result<Value> {
        let work = self.saving.as_ref().and_then(|s| s.work.as_ref());
        if work.is_some_and(|w| !w.is_finished()) {
            return Ok(json!({"busy": true}));
        }
        self.settle()?;
        Ok(json!({"busy": false}))
    }
    /// Wartet ein laufendes Speichern ab und übernimmt sein Ergebnis.
    pub(super) fn settle(&mut self) -> Result<()> {
        let Some(mut own) = self.saving.take() else {
            return Ok(());
        };
        let Some(work) = own.work.take() else {
            return Ok(());
        };
        let done = work
            .join()
            .map_err(|_| "Das Speichern wurde unerwartet beendet.")?;
        self.keep(std::mem::take(&mut own.path), done?, &own.state);
        Ok(())
    }
    fn keep(&mut self, path: PathBuf, hash: String, state: &DocumentSnapshot) {
        self.file = Some((path, hash));
        self.session.mark_stored(state);
        self.track_saved(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(e: &mut Editor, command: Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn wait(e: &mut Editor) -> Value {
        loop {
            let reply = ask(e, json!({"op":"written"}));
            if reply["busy"] != true {
                return reply;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    /// Was während des Speicherns dazukommt, bleibt ungesichert und steht
    /// nicht in der Datei.
    #[test]
    fn edits_during_saving_stay_unsaved() {
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        let mut e = Editor::new().unwrap();
        let note = |beat: usize| json!({"op":"insert","staff":0,"slot":beat * 5040,"pitch":beat,"length":-2});
        ask(&mut e, note(0));
        let begun = ask(&mut e, json!({"op":"writing","path":path}));
        assert!(begun.get("error").is_none(), "{begun}");
        // Der Stand vom Beginn zählt, auch wenn das Schreiben schon fertig ist.
        ask(&mut e, note(1));
        assert_eq!(wait(&mut e)["busy"], false);
        assert_eq!(ask(&mut e, json!({"op":"state"}))["dirty"], true);
        let sounding = |e: &Editor| {
            let score = &e.session.document().scores[0];
            velin_playback::Timeline::play(score, 0, 1., Default::default())
                .unwrap()
                .notes
                .len()
        };
        let mut copy = Editor::new().unwrap();
        ask(&mut copy, json!({"op":"open","path":path}));
        assert_eq!((sounding(&copy), sounding(&e)), (1, 2));
        ask(&mut e, json!({"op":"undo"}));
        assert_eq!(ask(&mut e, json!({"op":"state"}))["dirty"], false);
        // Danach ist es die eigene Datei und darf überschrieben werden.
        ask(&mut e, note(2));
        ask(&mut e, json!({"op":"writing","path":path}));
        assert_eq!(wait(&mut e)["busy"], false);
        assert_eq!(ask(&mut e, json!({"op":"state"}))["dirty"], false);
        std::fs::remove_file(path).unwrap();
    }
    /// Ein Fehler wird gemeldet, nichts gilt als gespeichert.
    #[test]
    fn a_failed_save_says_so_once() {
        // In einer Datei liegt kein Ordner.
        let nowhere = std::env::temp_dir().join(id().unwrap().to_string());
        std::fs::write(&nowhere, "").unwrap();
        let mut e = Editor::new().unwrap();
        ask(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":0,"length":-2}),
        );
        ask(
            &mut e,
            json!({"op":"writing","path":nowhere.join("Stück.velin")}),
        );
        assert!(wait(&mut e)["error"].is_string());
        assert_eq!(wait(&mut e)["busy"], false);
        let state = ask(&mut e, json!({"op":"state"}));
        assert_eq!(
            (&state["dirty"], &state["path"]),
            (&json!(true), &Value::Null)
        );
        std::fs::remove_file(nowhere).unwrap();
    }
}
