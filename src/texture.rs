use std::{collections::HashMap, sync::LazyLock};
use glow::{self as GL, HasContext, PixelUnpackData};
use crate::{constants::texture::{MipmapHint, TextureCubeMapFace, TextureDataType, TextureFormat, TextureInternalFormat, BYTE_SIZE_MAPPING, TEXTURE_FORMAT_MAPPING}, localarray::LocalArray, utils::{read_value, set_unpack, BoxedError, DisposableStack, ReadValue, Unpack}};

pub struct ByteSizeMapKey {
    pub format: TextureFormat,
    pub ty: TextureDataType,
}

pub enum TextureSource<'a> {
    LocalArray(Box<dyn ReadValue<LocalArray, Error = BoxedError> + 'a>),
    //Image(TexImageSource),
    TypedArray(Vec<u8>),
}

pub struct TextureLevelBase<'a> {
    pub internalformat: TextureInternalFormat,
    //pub format: TextureFormat, // infer the format from the internal format
    pub datatype: TextureDataType,
    pub width: isize,
    pub height: isize,
    pub source: Option<TextureSource<'a>>,
    pub unpack: Option<Unpack>,
}

impl<'a> TextureLevelBase<'a> {
    fn texture_data(&self, depth: u32, func: impl Fn(TextureFormat, PixelUnpackData<'_>)) -> Result<(), BoxedError> {
        let mapping = &TEXTURE_FORMAT_MAPPING;
        let textureFormatInfo = mapping.get(&self.internalformat).ok_or_else(|| format!("Missing mapping for internal format: {:?}", self.internalformat))?;

        if !textureFormatInfo.types.contains(&self.datatype) {
            Err("Datatype is not compatible with the format specified")?;
        }

        let byte_mapping = &BYTE_SIZE_MAPPING;
        let Some(item_size) = byte_mapping.get(&(textureFormatInfo.format, self.datatype)) else {
            Err(format!("Could not determine byte size requirements from internal format: {:?} {:?}", textureFormatInfo.format, self.datatype))?
        };
    
        let size = *item_size as usize * self.width as usize * self.height as usize * depth as usize;

        if let Some(source) = &self.source {
            match source {
                TextureSource::LocalArray(local_array) => {
                    read_value(local_array, |data| {
                        func(textureFormatInfo.format, PixelUnpackData::Slice(Some(data.as_u8_slice())));

                        Ok(())
                    })?;
                },
                TextureSource::TypedArray(items) => {
                    func(textureFormatInfo.format, PixelUnpackData::Slice(Some(items.as_slice())));
                },
            }
        } else {
            // intensive creating many large vectors so just lazy init them instead and take the warning
            /*
            match self.datatype {
                TextureDataType::UNSIGNED_BYTE | 
                TextureDataType::BYTE => Some(Vec::with_capacity(size)),
                TextureDataType::UNSIGNED_SHORT_5_6_5 |
                TextureDataType::UNSIGNED_SHORT_4_4_4_4 |
                TextureDataType::UNSIGNED_SHORT_5_5_5_1 |
                TextureDataType::UNSIGNED_SHORT |
                TextureDataType::HALF_FLOAT |
                TextureDataType::SHORT => Some(Vec::with_capacity(size * 2)),
                TextureDataType::FLOAT | 
                TextureDataType::INT |
                TextureDataType::UNSIGNED_INT |
                TextureDataType::UNSIGNED_INT_2_10_10_10_REV |
                TextureDataType::UNSIGNED_INT_10F_11F_11F_REV |
                TextureDataType::UNSIGNED_INT_5_9_9_9_REV |
                TextureDataType::UNSIGNED_INT_24_8 => Some(Vec::with_capacity(size * 4)),
                TextureDataType::FLOAT_32_UNSIGNED_INT_24_8_REV => None,
            }*/
            func(textureFormatInfo.format, PixelUnpackData::Slice(None));
        }

        Ok(())
    }
}


pub struct Texture2DLevel<'a> {
    pub base: TextureLevelBase<'a>,
}


pub struct Texture2DBase<'a> {
    pub levels: Vec<Texture2DLevel<'a>>,
}


pub struct Texture3DLevel<'a> {
    pub base: TextureLevelBase<'a>,
    pub depth: isize,
}


pub struct Texture3DBase<'a> {
    pub levels: Vec<Texture3DLevel<'a>>,
}


pub struct Texture2D<'a> {
    pub base: Texture2DBase<'a>,
}


pub struct TextureCubeMap<'a> {
    pub positiveX: Texture2DBase<'a>,
    pub negativeX: Texture2DBase<'a>,
    pub positiveY: Texture2DBase<'a>,
    pub negativeY: Texture2DBase<'a>,
    pub positiveZ: Texture2DBase<'a>,
    pub negativeZ: Texture2DBase<'a>,
}

impl<'a> TextureCubeMap<'a> {
    pub fn face(&self, face: &TextureCubeMapFace) -> &Texture2DBase<'a> {
        match face {
            TextureCubeMapFace::PositiveX => &self.positiveX,
            TextureCubeMapFace::NegativeX => &self.negativeX,
            TextureCubeMapFace::PositiveY => &self.positiveY,
            TextureCubeMapFace::NegativeY => &self.negativeY,
            TextureCubeMapFace::PositiveZ => &self.positiveZ,
            TextureCubeMapFace::NegativeZ => &self.negativeZ,
        }
    }
}


pub struct Texture3D<'a> {
    pub base: Texture3DBase<'a>,
}

pub struct Texture2DArray<'a> {
    pub base: Texture3DBase<'a>,
}

pub enum TextureType<'a> {
    Texture2D(Texture2D<'a>),
    TextureCubeMap(TextureCubeMap<'a>),
    Texture3D(Texture3D<'a>),
    Texture2DArray(Texture2DArray<'a>),
}

impl<'a> TextureType<'a> {
    pub fn target(&self) -> u32 {
        match self {
            TextureType::Texture2D(_) => GL::TEXTURE_2D,
            TextureType::TextureCubeMap(_) => GL::TEXTURE_2D_ARRAY,
            TextureType::Texture3D(_) => GL::TEXTURE_3D,
            TextureType::Texture2DArray(_) => GL::TEXTURE_CUBE_MAP,
        }
    }
}

pub struct CreateTexture<'a> {
    pub ty: TextureType<'a>,
    pub generate_mipmap: Option<MipmapHint>,
}

pub struct Texture<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub texture: GLContext::Texture,
    pub resource: CreateTexture<'a>,
}


pub enum TextureDataFormat {
    ArrayBuffer(Vec<u8>),
    //ImageSource(TexImageSource),
    None,
}

pub struct TextureInfo {
    pub active: bool,
    pub baseLevel: i32,
    pub immutableFormat: bool,
    pub immutableLevels: u32,
    pub maxLevels: i32,
}

impl<'a, GLContext: HasContext> Texture<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateTexture<'a>) -> Result<Self, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let texture = unsafe { gl.create_texture()? };

        let target = resource.ty.target();

        unsafe { gl.bind_texture(target, Some(texture)) };

        cleanup.defer(move || {
            unsafe { gl.bind_texture(target, None) };
        });

        match &resource.ty {
            TextureType::Texture2D(tex) => {
                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl, level.base.unpack.as_ref());

                    level.base.texture_data(1, |format, data| {
                        unsafe { gl.tex_image_2d(GL::TEXTURE_2D, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, 0, format.into(), level.base.datatype.into(), data); }
                    })?;
                }
            }
            TextureType::TextureCubeMap(tex) => {
                // same as texture 2d but for each cube face
                let faces = [
                    (GL::TEXTURE_CUBE_MAP_NEGATIVE_X, &tex.negativeX),
                    (GL::TEXTURE_CUBE_MAP_POSITIVE_X, &tex.positiveX),
                    (GL::TEXTURE_CUBE_MAP_NEGATIVE_Y, &tex.negativeY),
                    (GL::TEXTURE_CUBE_MAP_POSITIVE_Y, &tex.positiveY),
                    (GL::TEXTURE_CUBE_MAP_NEGATIVE_Z, &tex.negativeZ),
                    (GL::TEXTURE_CUBE_MAP_POSITIVE_Z, &tex.positiveZ),
                ];
        
                for (target, base) in faces {
                    for (index, level) in base.levels.iter().enumerate() {
                        set_unpack(gl, level.base.unpack.as_ref());

                        level.base.texture_data(1, |format, data| {
                            unsafe { gl.tex_image_2d(target, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, 0, format.into(), level.base.datatype.into(), data) };
                        })?;
                    }
                }
            }
            TextureType::Texture3D(tex) => {
                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl, level.base.unpack.as_ref());

                    level.base.texture_data(level.depth as u32, |format, data| {
                        unsafe { gl.tex_image_3d(GL::TEXTURE_3D, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, level.depth as i32, 0, format.into(), level.base.datatype.into(), data) };
                    })?;
                }
            }
            TextureType::Texture2DArray(tex) => {
                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl, level.base.unpack.as_ref());
                    
                    level.base.texture_data(level.depth as u32, |format, data| {
                        unsafe { gl.tex_image_3d(GL::TEXTURE_2D_ARRAY, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, level.depth as i32, 0, format.into(), level.base.datatype.into(), data) };
                    })?;
                }
            }
        }

        if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
            unsafe { gl.generate_mipmap(target) };
        }

        Ok(Self { gl, texture, resource })
    }

    pub fn info(&self) -> TextureInfo {
        let Self { gl, texture, resource, .. } = self;
        let mut cleanup = DisposableStack::new();

        // sampler info is stored outside of textures so only access texture info
        let active = unsafe { gl.is_texture(*texture) };

        let target = resource.ty.target();

        unsafe { gl.bind_texture(target, Some(*texture)) };
        cleanup.defer(move || {
            unsafe { gl.bind_texture(target, None) };
        });

        let baseLevel = unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_BASE_LEVEL) };
        let immutableFormat = unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_IMMUTABLE_FORMAT) };
        let immutableLevels = unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_IMMUTABLE_LEVELS) };
        let maxLevels = unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_MAX_LEVEL) };

        return TextureInfo {
            active,
            baseLevel,
            immutableFormat: immutableFormat == 1,
            immutableLevels: immutableLevels as u32,
            maxLevels,
        };
    }

    // warning: this changes and then unsets the bound texture when called
    pub fn generate_mipmap(&self, mipmap_hint: MipmapHint) -> Result<(), BoxedError> {
        let Self { gl, texture, resource, .. } = self;

        let target = resource.ty.target();

        unsafe { gl.bind_texture(target, Some(*texture)); }
        unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, mipmap_hint.into()) };
        unsafe { gl.generate_mipmap(target); }
        unsafe { gl.bind_texture(target, None); }

        Ok(())
    }
}

impl<'a, GLContext: HasContext> Drop for Texture<'a, GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_texture(self.texture) };
    }
}

