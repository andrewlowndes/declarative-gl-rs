use crate::{Resource, command::Command, utils::BoxedError};
use glow::HasContext;

pub enum RenderingLoopCommands<'a, GLContext: HasContext> {
    Single {
        commands: Vec<Command<'a, GLContext>>,
    },
    Double {
        first: Vec<Command<'a, GLContext>>,
        second: Vec<Command<'a, GLContext>>,
    },
}

pub struct RenderingLoop<'a, GLContext: HasContext> {
    pub commands: RenderingLoopCommands<'a, GLContext>,
    frame_number: u32,
    //pub frame_limit: Option<i32>, // TOOD: use it for something
}

impl<'a, GLContext: HasContext> RenderingLoop<'a, GLContext> {
    pub fn new(commands: Vec<Command<'a, GLContext>>) -> Self {
        Self {
            commands: RenderingLoopCommands::Single { commands },
            frame_number: 0,
        }
    }

    /**
     * Creates a rendering loop with two buffers with one set of command ran on even frames
     * and a second set of commands ran on the odd frames
     */
    pub fn new_double(
        first: Vec<Command<'a, GLContext>>,
        second: Vec<Command<'a, GLContext>>,
    ) -> Self {
        Self {
            commands: RenderingLoopCommands::Double { first, second },
            frame_number: 0,
        }
    }

    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        let commands = match &mut self.commands {
            RenderingLoopCommands::Single { commands } => commands,
            RenderingLoopCommands::Double { first, second } => {
                if self.frame_number.is_multiple_of(2) {
                    first
                } else {
                    second
                }
            }
        };

        self.frame_number += 1;
        for command in commands {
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
    fn delete(&mut self, gl: &GLContext) {
        match &mut self.commands {
            RenderingLoopCommands::Single { commands } => {
                for command in commands {
                    command.delete(gl);
                }
            }
            RenderingLoopCommands::Double { first, second } => {
                for command in first {
                    command.delete(gl);
                }
                for command in second {
                    command.delete(gl);
                }
            }
        }
    }
}
