use std::sync::Arc;

use crate::{
    CloneField, ReadField, clone_value,
    constants::{
        MipmapHint, TEXTURE_FORMAT_MAPPING, TextureCubeMapFace, TextureDataType, TextureFormat,
        TextureInternalFormat,
    },
    local_array::LocalArray,
    utils::{BoxedError, DisposableStack, Unpack, read_value, set_unpack},
};
use glow::{self as GL, HasContext, PixelUnpackData};

pub enum TextureSource<'a> {
    LocalArray(ReadField<'a, LocalArray>),
    //Image(TexImageSource),
    TypedArray(Vec<u8>),
}

#[derive(Default)]
pub struct TextureLevelBase<'a> {
    pub internalformat: TextureInternalFormat,
    //pub format: TextureFormat, // infer the format from the internal format
    pub datatype: TextureDataType,
    pub width: CloneField<'a, u32>,
    pub height: CloneField<'a, u32>,
    pub source: Option<TextureSource<'a>>,
    pub unpack: Option<Unpack>,
}

impl<'a> TextureLevelBase<'a> {
    fn texture_data(
        &self,
        _depth: u32,
        func: impl Fn(TextureFormat, PixelUnpackData<'_>),
    ) -> Result<(), BoxedError> {
        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;
        let texture_format_info = texture_format_mapping
            .get(&self.internalformat)
            .ok_or_else(|| {
                format!(
                    "Missing mapping for internal format: {:?}",
                    self.internalformat
                )
            })?;

        if !texture_format_info.types.contains(&self.datatype) {
            Err("Datatype is not compatible with the format specified")?;
        }
        if let Some(source) = &self.source {
            match source {
                TextureSource::LocalArray(local_array) => {
                    if let Some(local_array) = local_array {
                        read_value(local_array, |data| {
                            func(
                                texture_format_info.format,
                                PixelUnpackData::Slice(Some(data.as_u8_slice())),
                            );

                            Ok(())
                        })?;
                    } else {
                        func(texture_format_info.format, PixelUnpackData::Slice(None));
                    }
                }
                TextureSource::TypedArray(items) => {
                    func(
                        texture_format_info.format,
                        PixelUnpackData::Slice(Some(items.as_slice())),
                    );
                }
            }
        } else {
            // intensive creating many large vectors so just lazy init them instead and take the warning
            /*

            let byte_mapping = &BYTE_SIZE_MAPPING;
            let Some(item_size) = byte_mapping.get(&(texture_format_info.format, self.datatype)) else {
                Err(format!("Could not determine byte size requirements from internal format: {:?} {:?}", texture_format_info.format, self.datatype))?
            };

            let size = *item_size as usize * self.width.as_ref().map(clone_value).unwrap_or_default() as usize * self.height.as_ref().map(clone_value).unwrap_or_default() as usize * depth as usize;

            let data = match self.datatype {
                TextureDataType::UnsignedByte |
                TextureDataType::Byte => Some(zeros::<u8>(size as u32)),
                TextureDataType::UnsignedShort565 |
                TextureDataType::UnsignedShort4444 |
                TextureDataType::UnsignedShort5551 |
                TextureDataType::UnsignedShort |
                TextureDataType::HalfFloat |
                TextureDataType::Short => Some(zeros::<u8>((size * 2) as u32)),
                TextureDataType::Float |
                TextureDataType::Int |
                TextureDataType::UnsignedInt |
                TextureDataType::UnsignedInt2101010Rev |
                TextureDataType::UnsignedInt10f11f11fRev |
                TextureDataType::UnsignedInt5999Rev |
                TextureDataType::UnsignedInt248 => Some(zeros::<u8>((size * 4) as u32)),
                TextureDataType::Float32UnsignedInt248Rev => None,
            };

            func(texture_format_info.format, PixelUnpackData::Slice(data.as_ref().map(|data| data.as_slice())));
            */
            func(texture_format_info.format, PixelUnpackData::Slice(None));
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct Texture2DLevel<'a> {
    pub base: TextureLevelBase<'a>,
}

#[derive(Default)]
pub struct Texture2DBase<'a> {
    pub levels: Vec<Texture2DLevel<'a>>,
}

#[derive(Default)]
pub struct Texture3DLevel<'a> {
    pub base: TextureLevelBase<'a>,
    pub depth: CloneField<'a, i32>,
}

#[derive(Default)]
pub struct Texture3DBase<'a> {
    pub levels: Vec<Texture3DLevel<'a>>,
}

#[derive(Default)]
pub struct Texture2D<'a> {
    pub base: Texture2DBase<'a>,
}

#[derive(Default)]
pub struct TextureCubeMap<'a> {
    pub positive_x: Texture2DBase<'a>,
    pub negative_x: Texture2DBase<'a>,
    pub positive_y: Texture2DBase<'a>,
    pub negative_y: Texture2DBase<'a>,
    pub positive_z: Texture2DBase<'a>,
    pub negative_z: Texture2DBase<'a>,
}

impl<'a> TextureCubeMap<'a> {
    pub fn face(&self, face: &TextureCubeMapFace) -> &Texture2DBase<'a> {
        match face {
            TextureCubeMapFace::PositiveX => &self.positive_x,
            TextureCubeMapFace::NegativeX => &self.negative_x,
            TextureCubeMapFace::PositiveY => &self.positive_y,
            TextureCubeMapFace::NegativeY => &self.negative_y,
            TextureCubeMapFace::PositiveZ => &self.positive_z,
            TextureCubeMapFace::NegativeZ => &self.negative_z,
        }
    }
}

#[derive(Default)]
pub struct Texture3D<'a> {
    pub base: Texture3DBase<'a>,
}

#[derive(Default)]
pub struct Texture2DArray<'a> {
    pub base: Texture3DBase<'a>,
}

pub enum TextureType<'a> {
    Texture2D(Texture2D<'a>),
    TextureCubeMap(TextureCubeMap<'a>),
    Texture3D(Texture3D<'a>),
    Texture2DArray(Texture2DArray<'a>),
}

impl<'a> Default for TextureType<'a> {
    fn default() -> Self {
        Self::Texture2D(Default::default())
    }
}

impl<'a> TextureType<'a> {
    pub fn target(&self) -> u32 {
        match self {
            TextureType::Texture2D(_) => GL::TEXTURE_2D,
            TextureType::TextureCubeMap(_) => GL::TEXTURE_CUBE_MAP,
            TextureType::Texture3D(_) => GL::TEXTURE_3D,
            TextureType::Texture2DArray(_) => GL::TEXTURE_2D_ARRAY,
        }
    }
}

#[derive(Default)]
pub struct CreateTexture<'a> {
    pub ty: TextureType<'a>,
    pub generate_mipmap: Option<MipmapHint>,
}

pub struct Texture<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub texture: GLContext::Texture,
    pub resource: CreateTexture<'a>,
}

#[derive(Debug, Clone, Default)]
pub struct TextureInfo {
    pub active: bool,
    pub base_level: i32,
    pub immutable_format: bool,
    pub immutable_levels: u32,
    pub max_levels: i32,
}

impl<'a, GLContext: HasContext> Texture<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateTexture<'a>) -> Result<Self, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let texture = unsafe { gl.create_texture()? };

        let target = resource.ty.target();

        unsafe { gl.bind_texture(target, Some(texture)) };

        let cleanup_gl = Arc::clone(&gl);

        cleanup.defer(move || {
            unsafe { cleanup_gl.bind_texture(target, None) };
        });

        match &resource.ty {
            TextureType::Texture2D(tex) => {
                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());

                    level.base.texture_data(1, |format, data| unsafe {
                        gl.tex_image_2d(
                            GL::TEXTURE_2D,
                            index as i32,
                            u32::from(level.base.internalformat) as i32,
                            level
                                .base
                                .width
                                .as_ref()
                                .map(clone_value)
                                .unwrap_or_default() as i32,
                            level
                                .base
                                .height
                                .as_ref()
                                .map(clone_value)
                                .unwrap_or_default() as i32,
                            0,
                            format.into(),
                            level.base.datatype.into(),
                            data,
                        );
                    })?;
                }
            }
            TextureType::TextureCubeMap(tex) => {
                // same as texture 2d but for each cube face
                let faces = [
                    (GL::TEXTURE_CUBE_MAP_NEGATIVE_X, &tex.negative_x),
                    (GL::TEXTURE_CUBE_MAP_POSITIVE_X, &tex.positive_x),
                    (GL::TEXTURE_CUBE_MAP_NEGATIVE_Y, &tex.negative_y),
                    (GL::TEXTURE_CUBE_MAP_POSITIVE_Y, &tex.positive_y),
                    (GL::TEXTURE_CUBE_MAP_NEGATIVE_Z, &tex.negative_z),
                    (GL::TEXTURE_CUBE_MAP_POSITIVE_Z, &tex.positive_z),
                ];

                for (target, base) in faces {
                    for (index, level) in base.levels.iter().enumerate() {
                        set_unpack(gl.as_ref(), level.base.unpack.as_ref());

                        level.base.texture_data(1, |format, data| {
                            unsafe {
                                gl.tex_image_2d(
                                    target,
                                    index as i32,
                                    u32::from(level.base.internalformat) as i32,
                                    level
                                        .base
                                        .width
                                        .as_ref()
                                        .map(clone_value)
                                        .unwrap_or_default()
                                        as i32,
                                    level
                                        .base
                                        .height
                                        .as_ref()
                                        .map(clone_value)
                                        .unwrap_or_default()
                                        as i32,
                                    0,
                                    format.into(),
                                    level.base.datatype.into(),
                                    data,
                                )
                            };
                        })?;
                    }
                }
            }
            TextureType::Texture3D(tex) => {
                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());

                    let depth = level.depth.as_ref().map(clone_value).unwrap_or_default();

                    level.base.texture_data(depth as u32, |format, data| {
                        unsafe {
                            gl.tex_image_3d(
                                GL::TEXTURE_3D,
                                index as i32,
                                u32::from(level.base.internalformat) as i32,
                                level
                                    .base
                                    .width
                                    .as_ref()
                                    .map(clone_value)
                                    .unwrap_or_default() as i32,
                                level
                                    .base
                                    .height
                                    .as_ref()
                                    .map(clone_value)
                                    .unwrap_or_default() as i32,
                                depth,
                                0,
                                format.into(),
                                level.base.datatype.into(),
                                data,
                            )
                        };
                    })?;
                }
            }
            TextureType::Texture2DArray(tex) => {
                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());

                    let depth = level.depth.as_ref().map(clone_value).unwrap_or_default();

                    level.base.texture_data(depth as u32, |format, data| {
                        unsafe {
                            gl.tex_image_3d(
                                GL::TEXTURE_2D_ARRAY,
                                index as i32,
                                u32::from(level.base.internalformat) as i32,
                                level
                                    .base
                                    .width
                                    .as_ref()
                                    .map(clone_value)
                                    .unwrap_or_default() as i32,
                                level
                                    .base
                                    .height
                                    .as_ref()
                                    .map(clone_value)
                                    .unwrap_or_default() as i32,
                                depth,
                                0,
                                format.into(),
                                level.base.datatype.into(),
                                data,
                            )
                        };
                    })?;
                }
            }
        }

        if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
            unsafe { gl.generate_mipmap(target) };
        }

        Ok(Self {
            gl,
            texture,
            resource,
        })
    }

    pub fn info(&self) -> TextureInfo {
        let Self {
            gl,
            texture,
            resource,
            ..
        } = self;
        let mut cleanup = DisposableStack::new();

        // sampler info is stored outside of textures so only access texture info
        let active = unsafe { gl.is_texture(*texture) };

        let target = resource.ty.target();

        unsafe { gl.bind_texture(target, Some(*texture)) };
        cleanup.defer(move || {
            unsafe { gl.bind_texture(target, None) };
        });

        let base_level = unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_BASE_LEVEL) };
        let immutable_format =
            unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_IMMUTABLE_FORMAT) };
        let immutable_levels =
            unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_IMMUTABLE_LEVELS) };
        let max_levels = unsafe { gl.get_tex_parameter_i32(target, GL::TEXTURE_MAX_LEVEL) };

        TextureInfo {
            active,
            base_level,
            immutable_format: immutable_format == 1,
            immutable_levels: immutable_levels as u32,
            max_levels,
        }
    }

    // warning: this changes and then unsets the bound texture when called
    pub fn generate_mipmap(&self, mipmap_hint: MipmapHint) -> Result<(), BoxedError> {
        let Self {
            gl,
            texture,
            resource,
            ..
        } = self;

        let target = resource.ty.target();

        unsafe {
            gl.bind_texture(target, Some(*texture));
        }
        unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, mipmap_hint.into()) };
        unsafe {
            gl.generate_mipmap(target);
        }
        unsafe {
            gl.bind_texture(target, None);
        }

        Ok(())
    }
}

impl<'a, GLContext: HasContext> Drop for Texture<'a, GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_texture(self.texture) };
    }
}
