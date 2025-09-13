use std::sync::Arc;

use crate::{
    ReadField,
    constants::MipmapHint,
    texture::Texture,
    utils::{BoxedError, read_value},
};
use glow::HasContext;

pub struct CreateGenerateMipmap<'a, GLContext: HasContext> {
    pub texture: ReadField<'a, Texture<'a, GLContext>>,
    pub hint: MipmapHint,
}

impl<'a, GLContext: HasContext> Default for CreateGenerateMipmap<'a, GLContext> {
    fn default() -> Self {
        Self {
            texture: Default::default(),
            hint: Default::default(),
        }
    }
}

pub struct GenerateMipmap<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateGenerateMipmap<'a, GLContext>,
}

impl<'a, GLContext: HasContext> GenerateMipmap<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateGenerateMipmap<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let Self { resource, .. } = self;

        let Some(texture) = &resource.texture else {
            // nothing to do if there is no texture bound
            return Ok(());
        };

        read_value(texture, |texture| {
            texture.generate_mipmap(resource.hint)?;

            Ok(())
        })?;

        Ok(())
    }
}
