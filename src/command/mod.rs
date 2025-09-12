mod clear;
mod copy;
mod draw;
mod generate_mipmap;
mod swap;

pub use clear::*;
pub use copy::*;
pub use draw::*;
pub use generate_mipmap::*;
pub use swap::*;

use crate::utils::BoxedError;
use glow::HasContext;

// run time operations
pub enum Command<'a, GLContext: HasContext> {
    Clear(Clear<'a, GLContext>),
    Draw(Box<Draw<'a, GLContext>>),
    Copy(Copy<'a, GLContext>),
    GenerateMipmap(GenerateMipmap<'a, GLContext>),
    Swap(Swap<'a, GLContext>),
}

impl<'a, GLContext: HasContext> Command<'a, GLContext> {
    pub fn run(&mut self) -> Result<(), BoxedError> {
        match self {
            Command::Clear(clear) => clear.run()?,
            Command::Draw(draw) => draw.run()?,
            Command::Copy(copy) => copy.run()?,
            Command::GenerateMipmap(generate_mipmap) => generate_mipmap.run()?,
            Command::Swap(swap) => swap.run()?,
        }

        Ok(())
    }
}
