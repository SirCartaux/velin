//! Eine Änderung an vielen gewählten Stellen: Was passt, geschieht, der Rest
//! bleibt stehen und wird gemeldet.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use velin_model::{MarkAnchor, MarkKind, MarkScope};

use super::{Editor, Request, Result};

/// Was eine Stelle zur Änderung beiträgt.
enum Outcome {
    /// Neue Zeichen, das erste mit Geltung, sofern es einen Bereich spannt.
    Added(Option<(MarkScope, bool)>),
    /// Nur entfernt, das Zeichen stand schon da.
    Removed,
    /// Ohne Zeichen geändert oder schon durch eine andere Stelle erledigt.
    Done,
    /// Passt hier nicht.
    Failed(String),
}

impl Editor {
    /// Wendet jede Änderung für sich an, als ein Schritt. Erst wenn keine
    /// einzige passt, ist es ein Fehler.
    pub(super) fn spread(&mut self, list: Vec<Value>) -> Result<Value> {
        if list.is_empty() || list.len() > 4096 {
            return Err("Wähle zuerst etwas aus.".into());
        }
        let mut list = list
            .into_iter()
            .map(|own| self.translate_value(own))
            .collect::<Result<Vec<_>>>()?;
        let mut told = Value::Null;
        self.at_once("Auswahl ändern", |editor| {
            let start = editor.session.begin();
            let mut done = editor.try_all(&list)?;
            // Gabeln, Linien und Bögen spannen sich einmal über die Auswahl
            // statt von jeder Note zur nächsten.
            if let Some(joined) = editor.joined(&list, &done) {
                editor.session.cancel(start)?;
                list = joined;
                let start = editor.session.begin();
                done = editor.try_all(&list)?;
                editor.level(&list, &mut done, start)?;
            } else {
                editor.level(&list, &mut done, start)?;
            }
            let mut left = 0;
            let mut why = None;
            for own in &done {
                if let Outcome::Failed(reason) = own {
                    left += 1;
                    why.get_or_insert_with(|| reason.clone());
                }
            }
            if let (Some(why), true) = (&why, left == done.len()) {
                return Err(why.clone().into());
            }
            told = json!({"skipped": left, "of": done.len(), "why": why});
            Ok(())
        })?;
        Ok(told)
    }
    /// Fehlt das Zeichen irgendwo, kommt es nur dort hinzu, statt an den
    /// übrigen Stellen zu verschwinden.
    fn level(
        &mut self,
        list: &[Value],
        done: &mut Vec<Outcome>,
        start: velin_command::Start,
    ) -> Result<()> {
        let added = done.iter().any(|o| matches!(o, Outcome::Added(_)));
        let removed = |o: &Outcome| matches!(o, Outcome::Removed);
        if !added || !done.iter().any(removed) {
            return Ok(());
        }
        self.session.cancel(start)?;
        let rest = list.iter().zip(done.iter()).filter(|o| !removed(o.1));
        let rest: Vec<_> = rest.map(|o| o.0.clone()).collect();
        *done = self.try_all(&rest)?;
        Ok(())
    }
    fn try_all(&mut self, list: &[Value]) -> Result<Vec<Outcome>> {
        let mut fresh = BTreeSet::new();
        let mut tempo = false;
        let mut all = Vec::with_capacity(list.len());
        for own in list {
            let request: Request = serde_json::from_value(own.clone())?;
            if !request.joins() {
                return Err("Das lässt sich nicht zusammenfassen.".into());
            }
            let marks = &self.session.document().scores[0].marks;
            let before: BTreeSet<_> = marks.iter().map(|m| m.id()).collect();
            let start = self.session.begin();
            if let Err(error) = self.edit(request) {
                self.session.cancel(start)?;
                all.push(Outcome::Failed(error.to_string()));
                continue;
            }
            let marks = &self.session.document().scores[0].marks;
            let after: BTreeSet<_> = marks.iter().map(|m| m.id()).collect();
            let new: Vec<_> = marks.iter().filter(|m| !before.contains(&m.id())).collect();
            let again = before.difference(&after).any(|id| fresh.contains(id));
            // Ein Tempo gilt für alle, es steht nur an der ersten Stelle.
            let speed = new
                .iter()
                .any(|m| m.kind == MarkKind::Tempo && m.scope == MarkScope::Default);
            if again || speed && tempo {
                self.session.cancel(start)?;
                all.push(Outcome::Done);
                continue;
            }
            tempo |= speed;
            let wide = new.iter().find_map(|m| match m.anchor {
                MarkAnchor::TimeSpan { .. } => Some((m.scope, false)),
                MarkAnchor::EventRange { first, last }
                    if first != last && m.kind != MarkKind::Arpeggio =>
                {
                    Some((m.scope, true))
                }
                MarkAnchor::TwoHeads { .. } if m.kind != MarkKind::Tie => Some((m.scope, true)),
                _ => None,
            });
            fresh.extend(new.iter().map(|m| m.id()));
            all.push(if !new.is_empty() {
                Outcome::Added(wide)
            } else if after.len() < before.len() {
                Outcome::Removed
            } else {
                Outcome::Done
            });
        }
        Ok(all)
    }
    /// Dieselbe Angabe je Geltungsbereich einmal, von der ersten bis zur
    /// letzten Stelle. Nichts, wenn es dabei nichts zusammenzufassen gibt.
    fn joined(&self, list: &[Value], done: &[Outcome]) -> Option<Vec<Value>> {
        let (scope, notes) = done.iter().find_map(|o| match o {
            Outcome::Added(wide) => *wide,
            _ => None,
        })?;
        let score = &self.session.document().scores[0];
        let mut found: BTreeMap<(u64, u64), Value> = BTreeMap::new();
        for own in list {
            if own["op"] != "expression" || own["text"] != list[0]["text"] {
                return None;
            }
            let (staff, voice) = (own["staff"].as_u64()?, own["voice"].as_u64().unwrap_or(0));
            let key = match scope {
                _ if notes => (staff, voice),
                MarkScope::Default => (0, 0),
                MarkScope::Instrument { .. } => {
                    let line = score.staff_at(usize::try_from(staff).ok()?)?;
                    let part = line.owner_instrument;
                    let at = score.instruments.iter().position(|i| i.id() == part)?;
                    (at as u64, 0)
                }
                MarkScope::Staff { .. } => (staff, 0),
                MarkScope::Voice { .. } => (staff, voice),
            };
            let slot = own["slot"].as_u64()?;
            let end = own["end"].as_u64().unwrap_or(slot).max(slot);
            let Some(known) = found.get_mut(&key) else {
                found.insert(key, own.clone());
                continue;
            };
            let from = known["slot"].as_u64()?;
            let to = known["end"].as_u64().unwrap_or(from).max(end);
            known["slot"] = from.min(slot).into();
            known["end"] = to.into();
        }
        (found.len() < list.len()).then(|| found.into_values().collect())
    }
}
