#![allow(dead_code)] //temporary until complete

#[cfg(feature = "example")]
mod example;

mod buffer;
mod command;
mod constants;
mod framebuffer;
mod local_array;
mod rendering_loop;
mod sampler;
mod shader;
mod texture;
mod transform_feedback;
mod utils;
mod vertex_array;

pub use buffer::*;
pub use command::*;
pub use constants::*;
pub use framebuffer::*;
pub use local_array::*;
pub use rendering_loop::*;
pub use sampler::*;
pub use shader::*;
pub use texture::*;
pub use transform_feedback::*;
pub use utils::*;
pub use vertex_array::*;

#[cfg(feature = "example")]
pub use example::*;

use glow::HasContext;

// group all of the resources
pub enum Resource<'a, GLContext: HasContext> {
    Command(Command<'a, GLContext>),
    Buffer(Buffer<'a, GLContext>),
    Framebuffer(Framebuffer<'a, GLContext>),
    LocalArray(LocalArray),
    RenderingLoop(RenderingLoop<'a, GLContext>),
    Shader(Shader<GLContext>),
    Texture(Texture<'a, GLContext>),
}

impl<'a, GLContext: HasContext> Resource<'a, GLContext> {
    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        // the rendering loop controls the drawing commands
        if let Resource::RenderingLoop(rendering_loop) = self {
            rendering_loop.run(gl)?;
        }

        Ok(())
    }
}
