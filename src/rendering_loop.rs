use glow::HasContext;

use crate::command::Command;

#[derive(Debug, Clone)]
pub struct RenderingLoop<'a, GLContext: HasContext> {
    pub frameLimit: Option<i32>, // TOOD: use it for something
    pub commands: Vec<Command<'a, GLContext>>,
}
