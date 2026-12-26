//! Automatische Sicherung und Wiederherstellung für die Oberfläche.
use super::{Editor, Result};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use velin_command::DocumentSession;
use velin_format::Journal;
use velin_session::{AutoSave, AutoSaveTiming, find_recoveries};

pub(super) struct Recovery {
    directory: PathBuf,
    save: AutoSave,
}

/// Was eine Anfrage für die Sicherung bedeutet.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Effect {
    /// Musik kann sich geändert haben.
    Edit,
    /// Der Stand ist gespeichert, neu geöffnet oder verworfen.
    Settled,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Editor {
    pub(super) fn start_recovery(&mut self, directory: PathBuf) -> Result<Value> {
        if !directory.is_absolute() {
            return Err("Der Sicherungsordner ist ungültig.".into());
        }
        let save = AutoSave::start(directory.clone(), AutoSaveTiming::default())?;
        self.recovery = Some(Recovery { directory, save });
        self.track(Effect::Settled, 0);
        if self.session.is_dirty() {
            self.track(Effect::Edit, u64::MAX);
        }
        Ok(json!({}))
    }

    /// Übergibt den neuen Stand an den Hintergrundschreiber.
    pub(super) fn track(&self, effect: Effect, before: u64) {
        let Some(recovery) = &self.recovery else {
            return;
        };
        let snapshot = self.session.snapshot();
        if effect == Effect::Edit && snapshot.revision().get() == before {
            return;
        }
        if effect == Effect::Settled || !self.session.is_dirty() {
            let source = self.file.as_ref().map(|(path, _)| path.clone());
            recovery.save.reset(snapshot, source);
        } else {
            recovery.save.change(snapshot);
        }
    }

    /// Nach dem Speichern eines Stands beginnt die Sicherung bei ihm. Was
    /// seitdem dazukam, sichert sie weiter.
    pub(super) fn track_saved(&self, state: &velin_document::DocumentSnapshot) {
        let Some(recovery) = &self.recovery else {
            return;
        };
        let source = self.file.as_ref().map(|(path, _)| path.clone());
        recovery.save.reset(state.clone(), source);
        if self.session.is_dirty() {
            recovery.save.change(self.session.snapshot());
        }
    }

    pub(super) fn backup_state(&self) -> Value {
        json!({"backup": self.recovery.as_ref().and_then(|r| r.save.error())})
    }

    /// Zwischen einer halben Sekunde und fünf Minuten.
    pub(super) fn save_within(&self, millis: u64) {
        if let Some(recovery) = &self.recovery {
            let delay = std::time::Duration::from_millis(millis.clamp(500, 300_000));
            recovery.save.delay(delay);
        }
    }

    pub(super) fn recoveries(&self) -> Result<Value> {
        let Some(recovery) = &self.recovery else {
            return Ok(json!({"recoveries": []}));
        };
        let list: Vec<_> = find_recoveries(&recovery.directory)?
            .into_iter()
            .map(|found| {
                let time = found
                    .modified
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .and_then(|time| u64::try_from(time.as_millis()).ok());
                let mut entry = json!({"id": file_name(&found.path), "time": time});
                match found.content {
                    Ok(content) => {
                        let base = content.base_revision.get();
                        let source = content.source.as_deref();
                        entry["title"] =
                            content.document.as_ref().map(|d| &*d.metadata.title).into();
                        entry["changes"] = content.revision.map_or(0, |r| r.get() - base).into();
                        entry["damaged"] = content.first_invalid_entry.into();
                        entry["file"] = source.map(file_name).into();
                        entry["original"] = source
                            .filter(|path| path.is_file())
                            .map(|path| path.to_string_lossy())
                            .into();
                    }
                    Err(error) => entry["error"] = error.into(),
                }
                entry
            })
            .collect();
        Ok(json!({"recoveries": list}))
    }

    /// Findet eine angebotene Sicherung. Andere Pfade sind nicht erreichbar.
    fn recovery_path(&self, name: &str) -> Result<PathBuf> {
        let recovery = self.recovery.as_ref().ok_or("Die Sicherung ist aus.")?;
        find_recoveries(&recovery.directory)?
            .into_iter()
            .map(|found| found.path)
            .find(|path| file_name(path) == name)
            .ok_or_else(|| "Diese Sicherung ist nicht mehr vorhanden.".into())
    }

    /// Öffnet die Sicherung als ungespeicherte Kopie ohne Dateiziel.
    pub(super) fn recover(&mut self, name: &str) -> Result<Value> {
        let (journal, content) = Journal::resume(&self.recovery_path(name)?)?;
        let (Some(document), Some(revision)) = (content.document, content.revision) else {
            return Err("Diese Sicherung enthält keinen vollständigen Stand.".into());
        };
        let session = DocumentSession::from_recovered(document, revision)?;
        let mut candidate = Self::around(session, None);
        let view = candidate.snapshot()?;
        self.replace(candidate);
        if let Some(recovery) = &self.recovery {
            recovery.save.adopt(journal);
        }
        Ok(view)
    }

    pub(super) fn forget(&self, name: &str) -> Result<Value> {
        std::fs::remove_file(self.recovery_path(name)?)?;
        self.recoveries()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = velin_model::TickGrid::EIGHTH;
    use crate::editor::id;

    fn ask(editor: &mut Editor, request: Value) -> Value {
        let reply = editor.request(request.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{reply}");
        reply
    }
    fn note(editor: &mut Editor, slot: usize) -> Value {
        ask(
            editor,
            json!({"op":"insert","staff":0,"slot":slot * E,"pitch":1,"length":-2}),
        )
    }

    #[test]
    fn unsaved_music_returns_as_a_copy_and_the_original_stays() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("velin-{}", id()?));
        let folder = directory.join("Recovery");
        let file = directory.join("Lied.velin");
        let start = |editor: &mut Editor| ask(editor, json!({"op":"recovery","path":folder}));
        let list =
            |editor: &mut Editor| ask(editor, json!({"op":"recoveries"}))["recoveries"].clone();

        let mut editor = Editor::new()?;
        start(&mut editor);
        note(&mut editor, 0);
        std::fs::create_dir_all(&directory)?;
        ask(&mut editor, json!({"op":"save","path":file}));
        let original = std::fs::read(&file)?;
        note(&mut editor, 2);
        let lost = note(&mut editor, 4)["events"].clone();
        drop(editor);

        let mut editor = Editor::new()?;
        start(&mut editor);
        let found = list(&mut editor);
        assert_eq!(found[0]["file"], "Lied.velin");
        assert_eq!(found[0]["changes"], 2);
        assert_eq!(found[0]["damaged"], Value::Null);
        // Das Original lässt sich ansehen, ohne die Sicherung zu verlieren.
        ask(
            &mut editor,
            json!({"op":"open","path":found[0]["original"]}),
        );
        assert_eq!(list(&mut editor), found);
        let copy = ask(&mut editor, json!({"op":"recover","id":found[0]["id"]}));
        assert_eq!(copy["events"], lost);
        assert_eq!(copy["path"], Value::Null);
        assert_eq!(copy["dirty"], true);
        let more = note(&mut editor, 6)["events"].clone();
        drop(editor);

        // Auch die Kopie bleibt bis zum Speichern gesichert.
        let mut editor = Editor::new()?;
        start(&mut editor);
        let found = list(&mut editor);
        let copy = ask(&mut editor, json!({"op":"recover","id":found[0]["id"]}));
        assert_eq!(copy["events"], more);
        ask(
            &mut editor,
            json!({"op":"save","path":directory.join("Kopie.velin")}),
        );
        drop(editor);
        assert_eq!(std::fs::read(&file)?, original);

        let mut editor = Editor::new()?;
        start(&mut editor);
        assert_eq!(list(&mut editor), json!([]));
        note(&mut editor, 0);
        // Ausdrücklich verworfene Musik wird nicht erneut angeboten.
        ask(&mut editor, json!({"op":"discard"}));
        drop(editor);
        assert_eq!(std::fs::read_dir(&folder)?.count(), 0);
        std::fs::remove_dir_all(directory)?;
        Ok(())
    }

    #[test]
    fn undoing_everything_leaves_nothing_to_recover_and_names_are_checked() -> Result<()> {
        let folder = std::env::temp_dir().join(format!("velin-{}", id()?));
        let mut editor = Editor::new()?;
        ask(&mut editor, json!({"op":"recovery","path":folder}));
        note(&mut editor, 0);
        ask(&mut editor, json!({"op":"undo"}));
        for name in ["../fremd", "fehlt.velin-journal"] {
            for op in ["recover", "forget"] {
                let reply = editor.request(json!({"op":op,"id":name}).to_string().as_bytes());
                assert!(reply["error"].is_string());
            }
        }
        drop(editor);
        assert_eq!(std::fs::read_dir(&folder).map_or(0, Iterator::count), 0);
        let _ = std::fs::remove_dir_all(folder);
        Ok(())
    }
}
