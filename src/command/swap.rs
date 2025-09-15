use crate::{
    WriteField,
    buffer::Buffer,
    framebuffer::Framebuffer,
    local_array::LocalArray,
    shader::Shader,
    texture::Texture,
    utils::{BoxedError, write_value},
};
use glow::HasContext;

pub struct SwapResource<'a, T> {
    pub first: WriteField<'a, T>,
    pub second: WriteField<'a, T>,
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
    Framebuffer(SwapResource<'a, Framebuffer<'a, GLContext>>),
    Buffer(SwapResource<'a, Buffer<'a, GLContext>>),
    Texture(SwapResource<'a, Texture<'a, GLContext>>),
    Shader(SwapResource<'a, Shader<GLContext>>),
    LocalArray(SwapResource<'a, LocalArray>),
}

// update assets before using them
impl<'a, GLContext: HasContext> Swap<'a, GLContext> {
    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        match self {
            Swap::Framebuffer(resource) => {
                if let Some(first) = resource.first.as_mut() {
                    write_value(first, |first| {
                        first.update(gl)?;
                        Ok(())
                    })?;
                };
                if let Some(second) = resource.second.as_mut() {
                    write_value(second, |second| {
                        second.update(gl)?;
                        Ok(())
                    })?;
                };

                resource.run()?;
            }
            Swap::Buffer(resource) => {
                resource.run()?;
            }
            Swap::Texture(resource) => {
                if let Some(first) = resource.first.as_mut() {
                    write_value(first, |first| {
                        first.update(gl)?;
                        Ok(())
                    })?;
                };
                if let Some(second) = resource.second.as_mut() {
                    write_value(second, |second| {
                        second.update(gl)?;
                        Ok(())
                    })?;
                };

                resource.run()?;
            }
            Swap::Shader(resource) => {
                resource.run()?;
            }
            Swap::LocalArray(resource) => {
                resource.run()?;
            }
        }

        Ok(())
    }
}
