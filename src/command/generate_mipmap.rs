use glow::{self as GL, HasContext};
use crate::texture::{MipmapHint, Texture};

type Error = Box<dyn std::error::Error>;

#[derive(Debug, Clone)]
pub struct CreateGenerateMipmap<'a, GLContext: HasContext> {
    pub texture: Option<Texture<'a, GLContext>>,
    pub hint: Option<MipmapHint>,
}

#[derive(Debug, Clone)]
pub struct GenerateMipmap<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateGenerateMipmap<'a, GLContext>,
}

impl <'a, GLContext: HasContext> GenerateMipmap<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateGenerateMipmap<'a, GLContext>) -> Self {
         Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), Error> {
        let Self { gl, resource, .. } = self;

        let Some(texture) = &resource.texture else {
            // nothing to do if there is no texture bound
            return Ok(());
        };

        if let Some(hint) = resource.hint {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, hint.into()); }
        }

        let target = texture.resource.ty.target();

        unsafe { gl.bind_texture(target, Some(texture.texture)); }
        unsafe { gl.generate_mipmap(target); }
        unsafe { gl.bind_texture(target, None); }

        Ok(())
    }
}
