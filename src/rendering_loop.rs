use glow::HasContext;
use crate::{command::Command, utils::BoxedError};

pub struct RenderingLoop<'a, GLContext: HasContext> {
    pub frameLimit: Option<i32>, // TOOD: use it for something
    pub commands: Vec<Command<'a, GLContext>>,
}

impl<'a, GLContext: HasContext> RenderingLoop<'a, GLContext> {
    pub fn run(&mut self) -> Result<(), BoxedError> {
        for command in &mut self.commands {
            command.run()?;
        }

        Ok(())
    }
}
