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

use std::sync::Arc;

pub use buffer::*;
pub use command::*;
pub use constants::*;
pub use framebuffer::*;
use glow::HasContext;
pub use local_array::*;
use parking_lot::Mutex;
pub use rendering_loop::*;
pub use sampler::*;
pub use shader::*;
pub use texture::*;
pub use transform_feedback::*;
pub use utils::*;
pub use vertex_array::*;

#[cfg(feature = "example")]
pub use example::*;

// a list of the resources that need cleaning up
/*
pub enum Resource<'a, GLContext: HasContext> {
    Buffer(Buffer<'a, GLContext>),
    RenderingLoop(RenderingLoop<'a, GLContext>),
    Framebuffer(Framebuffer<'a, GLContext>),
    Shader(Shader<GLContext>),
    Sampler(Sampler<GLContext>),
    Texture(Texture<'a, GLContext>),
    TransformFeedback(TransformFeedback<GLContext>),
    VertexArray(VertexArray<GLContext>),
}

impl<'a, GLContext: HasContext> Resource<'a, GLContext> {
    pub fn delete(&self, gl: &GLContext) {
        match self {
            Resource::Buffer(buffer) => buffer.delete(gl),
            Resource::RenderingLoop(rendering_loop) => rendering_loop.delete(gl),
            Resource::Framebuffer(framebuffer) => framebuffer.delete(gl),
            Resource::Shader(shader) => shader.delete(gl),
            Resource::Sampler(sampler) => sampler.delete(gl),
            Resource::Texture(texture) => texture.delete(gl),
            Resource::TransformFeedback(transform_feedback) => transform_feedback.delete(gl),
            Resource::VertexArray(vertex_array) => vertex_array.delete(gl),
        }
    }
}
*/

pub trait Resource<GLContext: HasContext> {
    fn delete(&self, gl: &GLContext);
}

impl<T, GLContext: HasContext> Resource<GLContext> for Arc<T>
where
    T: Resource<GLContext>,
{
    fn delete(&self, gl: &GLContext) {
        T::delete(self, gl)
    }
}
impl<T, GLContext: HasContext> Resource<GLContext> for Mutex<T>
where
    T: Resource<GLContext>,
{
    fn delete(&self, gl: &GLContext) {
        T::delete(&self.lock(), gl)
    }
}

// convenient structure for cleaning up all resources
pub struct Resources<'a, GLContext: HasContext>(pub Vec<Box<dyn Resource<GLContext> + 'a>>);

impl<'a, GLContext: HasContext + 'a> Default for Resources<'a, GLContext> {
    fn default() -> Self {
        Self(Default::default())
    }
}

// convenient functions for keeping track of resources upon creation so manual tracking is not needed
impl<'a, GLContext: HasContext + 'a> Resources<'a, GLContext> {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn new_buffer(
        &mut self,
        gl: &GLContext,
        create: CreateBuffer<'a>,
    ) -> Result<Arc<Buffer<'a, GLContext>>, BoxedError> {
        let resource = Arc::new(Buffer::new(gl, create)?);
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_rendering_loop(
        &mut self,
        commands: Vec<Command<'a, GLContext>>,
    ) -> Result<Arc<RenderingLoop<'a, GLContext>>, BoxedError> {
        let resource = Arc::new(RenderingLoop::new(commands));
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_framebuffer(
        &mut self,
        gl: &GLContext,
        create: CreateFramebuffer<'a, GLContext>,
    ) -> Result<Arc<Framebuffer<'a, GLContext>>, BoxedError> {
        let resource = Arc::new(Framebuffer::new(gl, create)?);
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_shader(
        &mut self,
        gl: &GLContext,
        create: CreateShader,
    ) -> Result<Arc<Shader<GLContext>>, BoxedError> {
        let resource = Arc::new(Shader::new(gl, create)?);
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_texture(
        &mut self,
        gl: &GLContext,
        create: CreateTexture<'a>,
    ) -> Result<Arc<Texture<'a, GLContext>>, BoxedError> {
        let resource = Arc::new(Texture::new(gl, create)?);
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    // shared mutable versions
    pub fn new_mut_buffer(
        &mut self,
        gl: &GLContext,
        create: CreateBuffer<'a>,
    ) -> Result<Arc<Mutex<Buffer<'a, GLContext>>>, BoxedError> {
        let resource = Arc::new(Mutex::new(Buffer::new(gl, create)?));
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_mut_rendering_loop(
        &mut self,
        commands: Vec<Command<'a, GLContext>>,
    ) -> Result<Arc<Mutex<RenderingLoop<'a, GLContext>>>, BoxedError> {
        let resource = Arc::new(Mutex::new(RenderingLoop::new(commands)));
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_mut_framebuffer(
        &mut self,
        gl: &GLContext,
        create: CreateFramebuffer<'a, GLContext>,
    ) -> Result<Arc<Mutex<Framebuffer<'a, GLContext>>>, BoxedError> {
        let resource = Arc::new(Mutex::new(Framebuffer::new(gl, create)?));
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_mut_shader(
        &mut self,
        gl: &GLContext,
        create: CreateShader,
    ) -> Result<Arc<Mutex<Shader<GLContext>>>, BoxedError> {
        let resource = Arc::new(Mutex::new(Shader::new(gl, create)?));
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    pub fn new_mut_texture(
        &mut self,
        gl: &GLContext,
        create: CreateTexture<'a>,
    ) -> Result<Arc<Mutex<Texture<'a, GLContext>>>, BoxedError> {
        let resource = Arc::new(Mutex::new(Texture::new(gl, create)?));
        self.0.push(Box::new(Arc::clone(&resource)));
        Ok(resource)
    }

    // should not need to create Sampler, TransformFeedback or VertexArray directly - they are managed within other resources

    pub fn delete(&self, gl: &GLContext) {
        for resource in &self.0 {
            resource.delete(gl);
        }
    }
}
