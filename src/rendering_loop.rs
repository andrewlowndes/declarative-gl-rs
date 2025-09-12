use crate::{command::Command, utils::BoxedError};
use glow::HasContext;

pub struct RenderingLoop<'a, GLContext: HasContext> {
    pub frame_limit: Option<i32>, // TOOD: use it for something
    pub commands: Vec<Command<'a, GLContext>>,
}

impl<'a, GLContext: HasContext> RenderingLoop<'a, GLContext> {
    pub fn run(&mut self) -> Result<(), BoxedError> {
        for command in &mut self.commands {
            command.run()?;
        }

        // TODO: add a limit to defer running the commands based on the frame limit

        Ok(())
    }
}
