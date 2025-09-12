mod clear;
mod copy;
mod draw;
mod generate_mipmap;
mod swap;

use crate::utils::BoxedError;
use glow::HasContext;

// run time operations
pub enum Command<'a, GLContext: HasContext> {
    Clear(clear::Clear<'a, GLContext>),
    Draw(Box<draw::Draw<'a, GLContext>>),
    Copy(copy::Copy<'a, GLContext>),
    GenerateMipmap(generate_mipmap::GenerateMipmap<'a, GLContext>),
    Swap(swap::Swap<'a, GLContext>),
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
