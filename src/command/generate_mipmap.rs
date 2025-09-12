use crate::{
    constants::texture::MipmapHint,
    texture::Texture,
    utils::{BoxedError, ReadValue, read_value},
};
use glow::HasContext;

pub struct CreateGenerateMipmap<'a, GLContext: HasContext> {
    pub texture: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError>>>,
    pub hint: MipmapHint,
}

pub struct GenerateMipmap<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateGenerateMipmap<'a, GLContext>,
}

impl<'a, GLContext: HasContext> GenerateMipmap<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateGenerateMipmap<'a, GLContext>) -> Self {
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
