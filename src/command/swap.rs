use crate::{
    buffer::Buffer,
    framebuffer::Framebuffer,
    local_array::LocalArray,
    shader::Shader,
    texture::Texture,
    utils::{BoxedError, WriteValue, write_value},
};
use glow::HasContext;

pub struct SwapResource<'a, T> {
    first: Option<Box<dyn WriteValue<T, Error = BoxedError> + 'a>>,
    second: Option<Box<dyn WriteValue<T, Error = BoxedError> + 'a>>,
}

impl<'a, T> Default for SwapResource<'a, T> {
    fn default() -> Self {
        Self {
            first: Default::default(),
            second: Default::default(),
        }
    }
}

impl<'a, T> SwapResource<'a, T> {
    pub fn run(&mut self) -> Result<(), BoxedError> {
        // both need to be defined or there is nothing to do
        let (Some(first), Some(second)) = (self.first.as_mut(), self.second.as_mut()) else {
            return Ok(());
        };

        write_value(first, |first| {
            write_value(second, |second| {
                std::mem::swap(first, second);

                Ok(())
            })?;

            Ok(())
        })?;

        Ok(())
    }
}

pub enum Swap<'a, GLContext: HasContext> {
    Framebuffer(SwapResource<'a, Framebuffer<GLContext>>),
    Buffer(SwapResource<'a, Buffer<'a, GLContext>>),
    Texture(SwapResource<'a, Texture<'a, GLContext>>),
    Shader(SwapResource<'a, Shader<GLContext>>),
    LocalArray(SwapResource<'a, LocalArray>),
}

impl<'a, GLContext: HasContext> Swap<'a, GLContext> {
    pub fn run(&mut self) -> Result<(), BoxedError> {
        match self {
            Swap::Framebuffer(resource) => resource.run()?,
            Swap::Buffer(resource) => resource.run()?,
            Swap::Texture(resource) => resource.run()?,
            Swap::Shader(resource) => resource.run()?,
            Swap::LocalArray(resource) => resource.run()?,
        }

        Ok(())
    }
}
