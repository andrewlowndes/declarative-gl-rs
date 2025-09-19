use crate::{
    DynamicField,
    constants::MipmapHint,
    resource::Texture,
    utils::{BoxedError, read_value},
};
use glow::HasContext;

pub struct CreateGenerateMipmap<'a, GLContext: HasContext> {
    pub texture: Option<DynamicField<'a, Texture<'a, GLContext>>>,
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
    pub resource: CreateGenerateMipmap<'a, GLContext>,
}

impl<'a, GLContext: HasContext> GenerateMipmap<'a, GLContext> {
    pub fn new(resource: CreateGenerateMipmap<'a, GLContext>) -> Self {
        Self { resource }
    }

    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        let Self { resource, .. } = self;

        let Some(texture) = &resource.texture else {
            // nothing to do if there is no texture bound
            return Ok(());
        };

        read_value(texture, |texture| {
            texture.generate_mipmap(gl, resource.hint)?;

            Ok(())
        })?;

        Ok(())
    }
}
