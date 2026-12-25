//! # velin-command
//!
//! **Befehle, Vorschau und Undo/Redo**
//!
//! Verantwortung: einheitlicher Befehlskatalog mit Voraussetzungen,
//! Vorschau, Mutation, betroffenen Bereichen und Gegenänderung;
//! Transaktionen, Auswahl und Verlauf.
//!
//! Grenzen: keine zweite Musikspeicherung, keine Layoutentscheidung und
//! keine oberflächenspezifische Semantik. UI, Befehlssuche, Tastatur, CLI
//! und Erweiterungen nutzen denselben Kern.
//!
//! Die [`DocumentSession`] ist der einzige Schreiber eines Dokuments. Sie
//! validiert jeden veröffentlichten Stand und verbraucht für Fehlschläge
//! keine Revision. Ein Befehl bewahrt seinen Gegenänderungszustand und
//! erzeugt beim ersten Anwenden höchstens eine neue Revision.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod arrange;
mod clipboard;
mod command;
mod commands;
mod error;
mod group;
mod history;
mod joined;
mod metadata;
mod selection;
mod session;
mod voice;

pub use arrange::{ArrangeOptions, distribute, merge};
pub use clipboard::{MoveError, PianoClip, move_range, remove_range, split};
pub use command::{CommandPreview, EditCommand};
pub use commands::{
    AddChordHeadCommand, ChangeMeasureSignatureCommand, DeleteEventCommand, DeleteMeasureCommand,
    Ensemble, InsertEventCommand, InsertMeasureCommand, JoinMeasureCommand, LocalMeter,
    PitchChange, RedistributeMeasuresCommand, RemoveChordHeadCommand, ReplaceKindCommand,
    SetClefCommand, SetCreditsCommand, SetEnsembleCommand, SetEventValueCommand, SetFormCommand,
    SetFramesCommand, SetHeadPitchCommand, SetKeyCommand, SetLocalMeterCommand, SetMarksCommand,
    SetMeasuresCommand, SetMetadataCommand, SetMixerCommand, SetTimeSignatureKeepCountCommand,
    SetViewsCommand, SplitMeasureCommand, TransposeCommand, TransposeIssue, TransposeOperation,
};
pub use error::CommandError;
pub use group::CommandGroup;
pub use joined::Start;
pub use metadata::{CommandCategory, CommandMetadata, DirtyAreas};
pub use selection::{CommandContext, Cursor, Selection, SelectionRange};
pub use session::{CommandResult, DocumentSession};
pub use voice::{VoiceCommand, VoiceEdit, swap_voices};
