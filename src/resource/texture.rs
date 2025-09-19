use crate::{
    LocalArray,
    constants::{
        MipmapHint, TEXTURE_FORMAT_MAPPING, TextureCubeMapFace, TextureDataType, TextureFormat,
        TextureInternalFormat,
    },
    resource::Resource,
    utils::{
        BoxedError, CloneField, DisposableStack, DynamicField, Unpack, clone_value, read_value,
        set_unpack,
    },
};
use glow::{self as GL, HasContext, PixelUnpackData};

pub enum TextureSource<'a> {
    LocalArray(DynamicField<'a, LocalArray>),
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

#[derive(Debug, Default)]
pub struct TextureLevelBaseDetails {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Default)]
pub struct Texture2DLevelDetails {
    pub base: TextureLevelBaseDetails,
}

#[derive(Debug, Default)]
pub struct Texture2DBaseDetails {
    pub levels: Vec<Texture2DLevelDetails>,
}

#[derive(Debug, Default)]
pub struct Texture3DLevelDetails {
    pub base: TextureLevelBaseDetails,
}

#[derive(Debug, Default)]
pub struct Texture3DBaseDetails {
    pub levels: Vec<Texture3DLevelDetails>,
}

#[derive(Debug, Default)]
pub struct Texture2DDetails {
    pub base: Texture2DBaseDetails,
}

#[derive(Debug, Default)]
pub struct TextureCubeMapDetails {
    pub positive_x: Texture2DBaseDetails,
    pub negative_x: Texture2DBaseDetails,
    pub positive_y: Texture2DBaseDetails,
    pub negative_y: Texture2DBaseDetails,
    pub positive_z: Texture2DBaseDetails,
    pub negative_z: Texture2DBaseDetails,
}

#[derive(Debug, Default)]
pub struct Texture3DDetails {
    pub base: Texture3DBaseDetails,
}

#[derive(Debug, Default)]
pub struct Texture2DArrayDetails {
    pub base: Texture3DBaseDetails,
}

#[derive(Debug)]
pub enum TextureDetails {
    Texture2D(Texture2DDetails),
    TextureCubeMap(TextureCubeMapDetails),
    Texture3D(Texture3DDetails),
    Texture2DArray(Texture2DArrayDetails),
}

#[derive(Default)]
pub struct CreateTexture<'a> {
    pub ty: TextureType<'a>,
    pub generate_mipmap: Option<MipmapHint>,
}

pub struct Texture<'a, GLContext: HasContext> {
    pub texture: GLContext::Texture,
    pub resource: CreateTexture<'a>,
    details: TextureDetails,
    deleted: bool,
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
    pub fn new(gl: &GLContext, resource: CreateTexture<'a>) -> Result<Self, BoxedError> {
        let texture = unsafe { gl.create_texture()? };

        let details = Self::load_texture(gl, texture, &resource)?;

        Ok(Self {
            texture,
            resource,
            details,
            deleted: false,
        })
    }

    pub fn load_texture(
        gl: &GLContext,
        texture: GLContext::Texture,
        resource: &CreateTexture<'a>,
    ) -> Result<TextureDetails, BoxedError> {
        let target = resource.ty.target();

        let mut cleanup = DisposableStack::new();

        unsafe { gl.bind_texture(target, Some(texture)) };

        cleanup.defer(move || {
            unsafe { gl.bind_texture(target, None) };
        });

        let details;

        match &resource.ty {
            TextureType::Texture2D(tex) => {
                let mut level_details = vec![];

                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl, level.base.unpack.as_ref());

                    let width = level
                        .base
                        .width
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    let height = level
                        .base
                        .height
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    level.base.texture_data(1, |format, data| unsafe {
                        gl.tex_image_2d(
                            GL::TEXTURE_2D,
                            index as i32,
                            u32::from(level.base.internalformat) as i32,
                            width as i32,
                            height as i32,
                            0,
                            format.into(),
                            level.base.datatype.into(),
                            data,
                        );
                    })?;

                    level_details.push(Texture2DLevelDetails {
                        base: TextureLevelBaseDetails { width, height },
                    });
                }

                details = TextureDetails::Texture2D(Texture2DDetails {
                    base: Texture2DBaseDetails {
                        levels: level_details,
                    },
                });
            }
            TextureType::TextureCubeMap(tex) => {
                let positive_x_details: Texture2DBaseDetails;
                let negative_x_details: Texture2DBaseDetails;
                let positive_y_details: Texture2DBaseDetails;
                let negative_y_details: Texture2DBaseDetails;
                let positive_z_details: Texture2DBaseDetails;
                let negative_z_details: Texture2DBaseDetails;

                macro_rules! bind_faces {
                    ($(($target:expr, $base:expr, $face_details:ident),)*) => {
                        $(
                            {
                                let mut level_details = vec![];

                                for (index, level) in $base.levels.iter().enumerate() {
                                    set_unpack(gl, level.base.unpack.as_ref());

                                    let width = level
                                        .base
                                        .width
                                        .as_ref()
                                        .map(clone_value)
                                        .unwrap_or_default();

                                    let height = level
                                        .base
                                        .height
                                        .as_ref()
                                        .map(clone_value)
                                        .unwrap_or_default();

                                    level.base.texture_data(1, |format, data| {
                                        unsafe {
                                            gl.tex_image_2d(
                                                $target,
                                                index as i32,
                                                u32::from(level.base.internalformat) as i32,
                                                width as i32,
                                                height as i32,
                                                0,
                                                format.into(),
                                                level.base.datatype.into(),
                                                data,
                                            )
                                        };
                                    })?;

                                    level_details.push(Texture2DLevelDetails {
                                        base: TextureLevelBaseDetails {
                                            width,
                                            height
                                        }
                                    });
                                }

                                $face_details = Texture2DBaseDetails {
                                    levels: level_details
                                };
                            }
                        )*
                    }
                }

                bind_faces![
                    (
                        GL::TEXTURE_CUBE_MAP_NEGATIVE_X,
                        &tex.negative_x,
                        positive_x_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_POSITIVE_X,
                        &tex.positive_x,
                        negative_x_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_NEGATIVE_Y,
                        &tex.negative_y,
                        positive_y_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_POSITIVE_Y,
                        &tex.positive_y,
                        negative_y_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_NEGATIVE_Z,
                        &tex.negative_z,
                        positive_z_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_POSITIVE_Z,
                        &tex.positive_z,
                        negative_z_details
                    ),
                ];

                details = TextureDetails::TextureCubeMap(TextureCubeMapDetails {
                    positive_x: positive_x_details,
                    negative_x: negative_x_details,
                    positive_y: positive_y_details,
                    negative_y: negative_y_details,
                    positive_z: positive_z_details,
                    negative_z: negative_z_details,
                });
            }
            TextureType::Texture3D(tex) => {
                let mut level_details = vec![];

                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl, level.base.unpack.as_ref());

                    let depth = level.depth.as_ref().map(clone_value).unwrap_or_default();

                    let width = level
                        .base
                        .width
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    let height = level
                        .base
                        .height
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    level.base.texture_data(depth as u32, |format, data| {
                        unsafe {
                            gl.tex_image_3d(
                                GL::TEXTURE_3D,
                                index as i32,
                                u32::from(level.base.internalformat) as i32,
                                width as i32,
                                height as i32,
                                depth,
                                0,
                                format.into(),
                                level.base.datatype.into(),
                                data,
                            )
                        };
                    })?;

                    level_details.push(Texture3DLevelDetails {
                        base: TextureLevelBaseDetails { width, height },
                    });
                }

                details = TextureDetails::Texture3D(Texture3DDetails {
                    base: Texture3DBaseDetails {
                        levels: level_details,
                    },
                });
            }
            TextureType::Texture2DArray(tex) => {
                let mut level_details = vec![];

                for (index, level) in tex.base.levels.iter().enumerate() {
                    set_unpack(gl, level.base.unpack.as_ref());

                    let depth = level.depth.as_ref().map(clone_value).unwrap_or_default();

                    let width = level
                        .base
                        .width
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    let height = level
                        .base
                        .height
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    level.base.texture_data(depth as u32, |format, data| {
                        unsafe {
                            gl.tex_image_3d(
                                GL::TEXTURE_2D_ARRAY,
                                index as i32,
                                u32::from(level.base.internalformat) as i32,
                                width as i32,
                                height as i32,
                                depth,
                                0,
                                format.into(),
                                level.base.datatype.into(),
                                data,
                            )
                        };
                    })?;

                    level_details.push(Texture3DLevelDetails {
                        base: TextureLevelBaseDetails { width, height },
                    });
                }

                details = TextureDetails::Texture2DArray(Texture2DArrayDetails {
                    base: Texture3DBaseDetails {
                        levels: level_details,
                    },
                });
            }
        }

        if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
            unsafe { gl.generate_mipmap(target) };
        }

        Ok(details)
    }

    pub fn update(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        // if the dimensions of any of the texture levels has changed then resize the texture
        // only do this where the source is empty for now otherwise the source will also need updating
        let size_changed = match (&self.resource.ty, &self.details) {
            (TextureType::Texture2D(tex), TextureDetails::Texture2D(tex_details)) => tex
                .base
                .levels
                .iter()
                .map(|level| {
                    (
                        level
                            .base
                            .width
                            .as_ref()
                            .map(clone_value)
                            .unwrap_or_default(),
                        level
                            .base
                            .height
                            .as_ref()
                            .map(clone_value)
                            .unwrap_or_default(),
                    )
                })
                .ne(tex_details
                    .base
                    .levels
                    .iter()
                    .map(|level| (level.base.width, level.base.height))),
            (TextureType::TextureCubeMap(tex), TextureDetails::TextureCubeMap(tex_details)) => [
                (&tex.positive_x, &tex_details.positive_x),
                (&tex.negative_x, &tex_details.negative_x),
                (&tex.positive_y, &tex_details.positive_y),
                (&tex.negative_y, &tex_details.negative_y),
                (&tex.positive_z, &tex_details.positive_z),
                (&tex.negative_z, &tex_details.negative_z),
            ]
            .iter()
            .any(|(face, face_details)| {
                face.levels
                    .iter()
                    .map(|level| {
                        (
                            level
                                .base
                                .width
                                .as_ref()
                                .map(clone_value)
                                .unwrap_or_default(),
                            level
                                .base
                                .height
                                .as_ref()
                                .map(clone_value)
                                .unwrap_or_default(),
                        )
                    })
                    .ne(face_details
                        .levels
                        .iter()
                        .map(|level| (level.base.width, level.base.height)))
            }),
            (TextureType::Texture3D(tex), TextureDetails::Texture3D(tex_details)) => tex
                .base
                .levels
                .iter()
                .map(|level| {
                    (
                        level
                            .base
                            .width
                            .as_ref()
                            .map(clone_value)
                            .unwrap_or_default(),
                        level
                            .base
                            .height
                            .as_ref()
                            .map(clone_value)
                            .unwrap_or_default(),
                    )
                })
                .ne(tex_details
                    .base
                    .levels
                    .iter()
                    .map(|level| (level.base.width, level.base.height))),
            (TextureType::Texture2DArray(tex), TextureDetails::Texture2DArray(tex_details)) => tex
                .base
                .levels
                .iter()
                .map(|level| {
                    (
                        level
                            .base
                            .width
                            .as_ref()
                            .map(clone_value)
                            .unwrap_or_default(),
                        level
                            .base
                            .height
                            .as_ref()
                            .map(clone_value)
                            .unwrap_or_default(),
                    )
                })
                .ne(tex_details
                    .base
                    .levels
                    .iter()
                    .map(|level| (level.base.width, level.base.height))),
            _ => false,
        };

        // no changes
        if !size_changed {
            return Ok(());
        }

        let new_details = Self::load_texture(gl, self.texture, &self.resource)?;
        self.details = new_details;

        Ok(())
    }

    pub fn info(&self, gl: &GLContext) -> TextureInfo {
        let Self {
            texture, resource, ..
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
    pub fn generate_mipmap(
        &self,
        gl: &GLContext,
        mipmap_hint: MipmapHint,
    ) -> Result<(), BoxedError> {
        let Self {
            texture, resource, ..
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

impl<'a, GLContext: HasContext> Resource<GLContext> for Texture<'a, GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        unsafe { gl.delete_texture(self.texture) };
        self.deleted = true;
    }
}

impl<'a, GLContext: HasContext> Drop for Texture<'a, GLContext> {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Texture dropped without being deleted");
        }
    }
}
