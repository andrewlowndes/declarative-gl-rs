mod clear;
mod copy;
mod draw;
mod generate_mipmap;
//mod swap;

pub use clear::*;
pub use copy::*;
pub use draw::*;
pub use generate_mipmap::*;
//pub use swap::*;

use crate::{Resource, utils::BoxedError};
use glow::HasContext;

// run time operations
pub enum Command<'a, GLContext: HasContext> {
    Clear(Clear<'a, GLContext>),
    Draw(Box<Draw<'a, GLContext>>),
    Copy(Copy<'a, GLContext>),
    GenerateMipmap(GenerateMipmap<'a, GLContext>),
    //Swap(Swap<'a, GLContext>),
}

impl<'a, GLContext: HasContext> Command<'a, GLContext> {
    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        match self {
            Command::Clear(clear) => clear.run(gl)?,
            Command::Draw(draw) => draw.run(gl)?,
            Command::Copy(copy) => copy.run(gl)?,
            Command::GenerateMipmap(generate_mipmap) => generate_mipmap.run(gl)?,
            //Command::Swap(swap) => swap.run(gl)?,
        }

        Ok(())
    }
}

impl<'a, GLContext: HasContext> Resource<GLContext> for Command<'a, GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        match self {
            Command::Draw(draw) => draw.delete(gl),
            Command::Clear(_)
            | Command::Copy(_)
            //| Command::Swap(_)
            | Command::GenerateMipmap(_) => {}
        }
    }
}
