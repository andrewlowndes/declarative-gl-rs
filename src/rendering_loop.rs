use crate::{command::Command, utils::BoxedError};
use glow::HasContext;
use std::sync::Arc;

pub struct RenderingLoop<'a, GLContext: HasContext> {
    //pub frame_limit: Option<i32>, // TOOD: use it for something
    gl: Arc<GLContext>,
    pub commands: Vec<Command<'a, GLContext>>,
}

impl<'a, GLContext: HasContext> RenderingLoop<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, commands: Vec<Command<'a, GLContext>>) -> Self {
        Self { gl, commands }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        for command in &mut self.commands {
            command.run()?;
        }

        // TODO: add a limit to defer running the commands based on the frame limit
        unsafe {
            self.gl.flush();
        }
        unsafe {
            self.gl.finish();
        }

        Ok(())
    }
}
