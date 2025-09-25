mod bindings;
mod buffer;
mod framebuffer;
mod sampler;
mod shader;
mod texture;
mod transform_feedback;
mod vertex_array;

pub use bindings::*;
pub use buffer::*;
pub use framebuffer::*;
pub use sampler::*;
pub use shader::*;
pub use texture::*;
pub use transform_feedback::*;
pub use vertex_array::*;

pub trait Resource {
    fn delete(&mut self, gl: &glow::Context);
}
