//! Compound edits appear as one undo step. Stage changes on a temporary
//! document so an invalid child cannot publish a partial operation.
use crate::{CommandContext, CommandError, CommandMetadata, EditCommand};
use velin_model::Document;

/// A nonempty ordered set of edits. History retains only child commands.
pub struct CommandGroup {
    metadata: CommandMetadata,
    commands: Vec<Box<dyn EditCommand>>,
}
impl CommandGroup {
    /// Build a compound edit with its own name and invalidation flags.
    pub fn new(
        metadata: CommandMetadata,
        commands: Vec<Box<dyn EditCommand>>,
    ) -> Result<Self, CommandError> {
        if commands.is_empty() {
            return Err(CommandError::InvalidArgument("Leere Befehlsgruppe".into()));
        }
        Ok(Self { metadata, commands })
    }
}
impl EditCommand for CommandGroup {
    fn metadata(&self) -> CommandMetadata {
        self.metadata
    }
    fn execute(
        &mut self,
        doc: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        let mut candidate = doc.clone();
        let mut state = context.clone();
        for command in &mut self.commands {
            command.execute(&mut candidate, &mut state)?;
        }
        *doc = candidate;
        *context = state;
        Ok(())
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        let mut candidate = doc.clone();
        for command in self.commands.iter_mut().rev() {
            command.undo(&mut candidate)?;
        }
        *doc = candidate;
        Ok(())
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        let mut candidate = doc.clone();
        for command in &mut self.commands {
            command.redo(&mut candidate)?;
        }
        *doc = candidate;
        Ok(())
    }
}
