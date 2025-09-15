use crate::{Resource, command::Command, utils::BoxedError};
use glow::HasContext;

pub struct RenderingLoop<'a, GLContext: HasContext> {
    //pub frame_limit: Option<i32>, // TOOD: use it for something
    pub commands: Vec<Command<'a, GLContext>>,
}

impl<'a, GLContext: HasContext> RenderingLoop<'a, GLContext> {
    pub fn new(commands: Vec<Command<'a, GLContext>>) -> Self {
        Self { commands }
    }

    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        for command in &mut self.commands {
            command.run(gl)?;
        }

        // TODO: add a limit to defer running the commands based on the frame limit
        unsafe {
            gl.flush();
        }
        //unsafe {
        //    gl.finish();
        //}

        Ok(())
    }
}

impl<'a, GLContext: HasContext> Resource<GLContext> for RenderingLoop<'a, GLContext> {
    fn delete(&self, gl: &GLContext) {
        for command in &self.commands {
            command.delete(gl);
        }
    }
}
