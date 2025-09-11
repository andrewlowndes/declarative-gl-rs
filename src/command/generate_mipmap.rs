use glow::{self as GL, HasContext};
use crate::{texture::{MipmapHint, Texture}, utils::{read_value, BoxedError, ReadValue}};

pub struct CreateGenerateMipmap<'a, GLContext: HasContext> {
    pub texture: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError>>>,
    pub hint: Option<MipmapHint>,
}

pub struct GenerateMipmap<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateGenerateMipmap<'a, GLContext>,
}

impl <'a, GLContext: HasContext> GenerateMipmap<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateGenerateMipmap<'a, GLContext>) -> Self {
         Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let Self { gl, resource, .. } = self;

        let Some(texture) = &resource.texture else {
            // nothing to do if there is no texture bound
            return Ok(());
        };

        if let Some(hint) = resource.hint {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, hint.into()); }
        }

        read_value(texture, |texture| {
            let target = texture.resource.ty.target();

            unsafe { gl.bind_texture(target, Some(texture.texture)); }
            unsafe { gl.generate_mipmap(target); }
            unsafe { gl.bind_texture(target, None); }

            Ok(())
        })?;

        Ok(())
    }
}
