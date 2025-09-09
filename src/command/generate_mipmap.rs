use glow::{self as GL, HasContext};
use crate::texture::{MipmapHint, Texture, TextureType};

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

    pub fn run(&self) {
        let Self { gl, resource, .. } = self;

        let Some(texture) = &resource.texture else {
            // nothing to do if there is no texture bound
            return;
        };

        if let Some(hint) = resource.hint {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, hint.into()); }
        }

        let target = match &texture.resource.ty {
            TextureType::Texture2D(_) => GL::TEXTURE_2D,
            TextureType::TextureCubeMap(_) => GL::TEXTURE_CUBE_MAP,
            TextureType::Texture3D(_) => GL::TEXTURE_3D,
            TextureType::Texture2DArray(_) => GL::TEXTURE_2D_ARRAY,
        };

        unsafe { gl.bind_texture(target, Some(texture.texture)); }
        unsafe { gl.generate_mipmap(target); }
        unsafe { gl.bind_texture(target, None); }
    }
}
