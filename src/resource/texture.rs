use crate::{
    constants::{
        MipmapHint, TEXTURE_FORMAT_MAPPING, TextureCubeMapFace, TextureDataType, TextureFormat,
        TextureInternalFormat,
    },
    resource::{Buffer, Resource},
    utils::{BoxedError, DisposableStack},
};
use glow::{self as GL, HasContext, PixelUnpackData};

#[derive(Debug, Clone, Copy, Default)]
pub enum UnpackAlignment {
    One,
    Two,
    #[default]
    Four,
    Eight,
}

impl From<UnpackAlignment> for u32 {
    fn from(value: UnpackAlignment) -> Self {
        match value {
            UnpackAlignment::One => 1,
            UnpackAlignment::Two => 2,
            UnpackAlignment::Four => 4,
            UnpackAlignment::Eight => 8,
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct Unpack {
    pub alignment: Option<UnpackAlignment>,
    pub row_length: Option<u32>,
    pub image_height: Option<u32>,
    pub skip_pixels: Option<u32>,
    pub skip_rows: Option<u32>,
    pub skip_images: Option<u32>,
}

pub fn set_unpack(gl: &glow::Context, unpack: &Unpack) {
    unsafe {
        gl.pixel_store_i32(
            GL::UNPACK_ALIGNMENT,
            unpack.alignment.map(u32::from).unwrap_or(4) as i32,
        );
        gl.pixel_store_i32(
            GL::UNPACK_ROW_LENGTH,
            unpack.row_length.unwrap_or_default() as i32,
        );
        gl.pixel_store_i32(
            GL::UNPACK_IMAGE_HEIGHT,
            unpack.image_height.unwrap_or_default() as i32,
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_PIXELS,
            unpack.skip_pixels.unwrap_or_default() as i32,
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_ROWS,
            unpack.skip_rows.unwrap_or_default() as i32,
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_IMAGES,
            unpack.skip_images.unwrap_or_default() as i32,
        );
    }
}

#[derive(Default)]
pub struct TextureLevelBase<'a> {
    pub internalformat: TextureInternalFormat,
    //pub format: TextureFormat, // infer the format from the internal format
    pub datatype: TextureDataType,
    pub width: u32,
    pub height: u32,
    pub source: Option<&'a [u8]>,
    pub unpack: Option<Unpack>,
}

impl<'a> TextureLevelBase<'a> {
    fn texture_data(
        &self,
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
            func(
                texture_format_info.format,
                PixelUnpackData::Slice(Some(source)),
            );
        } else {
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
    pub depth: u32,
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
    pub internalformat: TextureInternalFormat,
    pub datatype: TextureDataType,
    pub unpack: Option<Unpack>,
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
    pub depth: u32,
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

impl TextureCubeMapDetails {
    pub fn face(&self, face: &TextureCubeMapFace) -> &Texture2DBaseDetails {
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

impl TextureDetails {
    pub fn target(&self) -> u32 {
        match self {
            TextureDetails::Texture2D(_) => GL::TEXTURE_2D,
            TextureDetails::TextureCubeMap(_) => GL::TEXTURE_CUBE_MAP,
            TextureDetails::Texture3D(_) => GL::TEXTURE_3D,
            TextureDetails::Texture2DArray(_) => GL::TEXTURE_2D_ARRAY,
        }
    }
}

#[derive(Default)]
pub struct CreateTexture<'a> {
    pub ty: TextureType<'a>,
    pub generate_mipmap: Option<MipmapHint>,
}

pub struct Texture {
    pub texture: glow::Texture,
    pub details: TextureDetails,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TextureInfo {
    pub active: bool,
    pub base_level: i32,
    pub immutable_format: bool,
    pub immutable_levels: u32,
    pub max_levels: i32,
}

#[derive(Default)]
pub struct CopyFromBuffer {
    pub offset: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: u32,
    pub height: u32,

    // 3D/2DArray textures only
    pub zoffset: i32,
    pub depth: u32,

    // Cubemap texture only
    pub face: Option<TextureCubeMapFace>,
}

#[derive(Default)]
pub struct CopyFromArray {
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: u32,
    pub height: u32,

    // 3D/2DArray textures only
    pub zoffset: i32,
    pub depth: u32,

    // Cubemap texture only
    pub face: Option<TextureCubeMapFace>,
}

impl Texture {
    pub fn new(gl: &glow::Context, params: CreateTexture<'_>) -> Result<Self, BoxedError> {
        let texture = unsafe { gl.create_texture()? };

        let details = Self::load_texture(gl, texture, params)?;

        Ok(Self {
            texture,
            details,
            deleted: false,
        })
    }

    // extracts the top-level texture resolution for a texture
    pub fn resolution(&self) -> (u32, u32, u32) {
        match &self.details {
            TextureDetails::Texture2D(tex) => tex
                .base
                .levels
                .first()
                .map(|level| (level.base.width, level.base.height, 1))
                .unwrap_or_default(),
            TextureDetails::TextureCubeMap(tex) => tex
                .positive_x
                .levels
                .first()
                .map(|level| (level.base.width, level.base.height, 1))
                .unwrap_or_default(),
            TextureDetails::Texture3D(tex) => tex
                .base
                .levels
                .first()
                .map(|level| (level.base.width, level.base.height, level.depth))
                .unwrap_or_default(),
            TextureDetails::Texture2DArray(tex) => tex
                .base
                .levels
                .first()
                .map(|level| (level.base.width, level.base.height, level.depth))
                .unwrap_or_default(),
        }
    }

    fn load_texture(
        gl: &glow::Context,
        texture: glow::Texture,
        params: CreateTexture<'_>,
    ) -> Result<TextureDetails, BoxedError> {
        let target = params.ty.target();

        let mut cleanup = DisposableStack::new();

        unsafe { gl.bind_texture(target, Some(texture)) };

        cleanup.defer(move || {
            unsafe { gl.bind_texture(target, None) };
            set_unpack(gl, &Unpack::default());
        });

        let details;

        match params.ty {
            TextureType::Texture2D(tex) => {
                let mut level_details = Vec::new();

                for (index, level) in tex.base.levels.into_iter().enumerate() {
                    if let Some(unpack) = level.base.unpack.as_ref() {
                        set_unpack(gl, unpack);
                    }

                    let width = level.base.width;
                    let height = level.base.height;

                    level.base.texture_data(|format, data| unsafe {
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
                        base: TextureLevelBaseDetails {
                            internalformat: level.base.internalformat,
                            datatype: level.base.datatype,
                            unpack: level.base.unpack,
                            width,
                            height,
                        },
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
                                let mut level_details = Vec::new();

                                for (index, level) in $base.levels.into_iter().enumerate() {
                                    if let Some(unpack) = level.base.unpack.as_ref() {
                                        set_unpack(gl, unpack);
                                    }

                                    let width = level
                                        .base
                                        .width;
                                    let height = level
                                        .base
                                        .height;

                                    level.base.texture_data(|format, data| {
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
                                           internalformat: level.base.internalformat,
                                           datatype: level.base.datatype,
                                           unpack: level.base.unpack,
                                           width,
                                           height,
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
                        tex.negative_x,
                        positive_x_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_POSITIVE_X,
                        tex.positive_x,
                        negative_x_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_NEGATIVE_Y,
                        tex.negative_y,
                        positive_y_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_POSITIVE_Y,
                        tex.positive_y,
                        negative_y_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_NEGATIVE_Z,
                        tex.negative_z,
                        positive_z_details
                    ),
                    (
                        GL::TEXTURE_CUBE_MAP_POSITIVE_Z,
                        tex.positive_z,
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
                let mut level_details = Vec::new();

                for (index, level) in tex.base.levels.into_iter().enumerate() {
                    if let Some(unpack) = level.base.unpack.as_ref() {
                        set_unpack(gl, unpack);
                    }

                    let depth = level.depth;
                    let width = level.base.width;
                    let height = level.base.height;

                    level.base.texture_data(|format, data| {
                        unsafe {
                            gl.tex_image_3d(
                                GL::TEXTURE_3D,
                                index as i32,
                                u32::from(level.base.internalformat) as i32,
                                width as i32,
                                height as i32,
                                depth as i32,
                                0,
                                format.into(),
                                level.base.datatype.into(),
                                data,
                            )
                        };
                    })?;

                    level_details.push(Texture3DLevelDetails {
                        base: TextureLevelBaseDetails {
                            internalformat: level.base.internalformat,
                            datatype: level.base.datatype,
                            unpack: level.base.unpack,
                            width,
                            height,
                        },
                        depth,
                    });
                }

                details = TextureDetails::Texture3D(Texture3DDetails {
                    base: Texture3DBaseDetails {
                        levels: level_details,
                    },
                });
            }
            TextureType::Texture2DArray(tex) => {
                let mut level_details = Vec::new();

                for (index, level) in tex.base.levels.into_iter().enumerate() {
                    if let Some(unpack) = level.base.unpack.as_ref() {
                        set_unpack(gl, unpack);
                    }

                    let depth = level.depth;
                    let width = level.base.width;
                    let height = level.base.height;

                    level.base.texture_data(|format, data| {
                        unsafe {
                            gl.tex_image_3d(
                                GL::TEXTURE_2D_ARRAY,
                                index as i32,
                                u32::from(level.base.internalformat) as i32,
                                width as i32,
                                height as i32,
                                depth as i32,
                                0,
                                format.into(),
                                level.base.datatype.into(),
                                data,
                            )
                        };
                    })?;

                    level_details.push(Texture3DLevelDetails {
                        base: TextureLevelBaseDetails {
                            internalformat: level.base.internalformat,
                            datatype: level.base.datatype,
                            unpack: level.base.unpack,
                            width,
                            height,
                        },
                        depth,
                    });
                }

                details = TextureDetails::Texture2DArray(Texture2DArrayDetails {
                    base: Texture3DBaseDetails {
                        levels: level_details,
                    },
                });
            }
        }

        if let Some(mipmap_hint) = params.generate_mipmap.as_ref() {
            unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
            unsafe { gl.generate_mipmap(target) };
        }

        Ok(details)
    }

    // making this mutable for flexibility - the 'details' should already be set on construction (exclude the dimensions)
    pub fn update(
        &mut self,
        gl: &glow::Context,
        params: CreateTexture<'_>,
    ) -> Result<(), BoxedError> {
        // if the dimensions of any of the texture levels has changed then resize the texture
        // only do this where the source is empty for now otherwise the source will also need updating
        /*
        let size_changed = match (&resource.ty, &self.details) {
            (TextureType::Texture2D(tex), TextureDetails::Texture2D(tex_details)) => tex
                .base
                .levels
                .iter()
                .map(|level| {
                    (
                        level
                            .base
                            .width
                            .unwrap_or_default(),
                        level
                            .base
                            .height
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
                                .unwrap_or_default(),
                            level
                                .base
                                .height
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
                            .unwrap_or_default(),
                        level
                            .base
                            .height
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
                            .unwrap_or_default(),
                        level
                            .base
                            .height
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
        }*/

        self.details = Self::load_texture(gl, self.texture, params)?;

        Ok(())
    }

    pub fn copy_from_buffer(
        &self,
        gl: &glow::Context,
        buffer: &Buffer,
        params: CopyFromBuffer,
    ) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        let target = self.details.target();

        unsafe {
            gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, Some(buffer.buffer));
            gl.bind_texture(target, Some(self.texture));
        }

        cleanup.defer(move || unsafe {
            gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, None);
            gl.bind_texture(target, None);
            set_unpack(gl, &Unpack::default());
        });

        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

        match &self.details {
            TextureDetails::Texture2D(tex) => {
                let level =
                    tex.base.levels.get(params.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", params.level)
                    })?;

                // read the format and datatype associated to the texture level for now
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_2d(
                        GL::TEXTURE_2D,
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.width as i32,
                        params.height as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(params.offset),
                    );
                }
            }
            TextureDetails::TextureCubeMap(tex) => {
                let face = params
                    .face
                    .ok_or("A face must be provided for a cubemap texture")?;
                let level = tex
                    .face(&face)
                    .levels
                    .get(params.level as usize)
                    .ok_or("Could not find level for the cubemap face")?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_2d(
                        face.into(),
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.width as i32,
                        params.height as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(params.offset),
                    );
                }
            }
            TextureDetails::Texture3D(tex) => {
                let level =
                    tex.base.levels.get(params.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", params.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_3D,
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.zoffset,
                        params.width as i32,
                        params.height as i32,
                        params.depth as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(params.offset),
                    );
                }
            }
            TextureDetails::Texture2DArray(tex) => {
                let level =
                    tex.base.levels.get(params.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", params.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_2D_ARRAY,
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.zoffset,
                        params.width as i32,
                        params.height as i32,
                        params.depth as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(params.offset),
                    );
                }
            }
        }

        Ok(())
    }

    pub fn copy_from_array(
        &self,
        gl: &glow::Context,
        src_data: &[u8],
        params: CopyFromArray,
    ) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        unsafe {
            gl.flush();
            gl.finish();
        }

        let target = self.details.target();

        unsafe {
            gl.bind_texture(target, Some(self.texture));
        }

        cleanup.defer(move || unsafe {
            gl.bind_texture(target, None);
            set_unpack(gl, &Unpack::default());
        });

        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

        let pixels = PixelUnpackData::Slice(Some(src_data));

        match &self.details {
            TextureDetails::Texture2D(tex) => {
                let level =
                    tex.base.levels.get(params.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", params.level)
                    })?;

                // read the format and datatype associated to the texture level for now
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_2d(
                        GL::TEXTURE_2D,
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.width as i32,
                        params.height as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
            TextureDetails::TextureCubeMap(tex) => {
                let face = params
                    .face
                    .ok_or("A face must be provided for a cubemap texture")?;
                let level = tex
                    .face(&face)
                    .levels
                    .get(params.level as usize)
                    .ok_or("Could not find level for the cubemap face")?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_2d(
                        face.into(),
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.width as i32,
                        params.height as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
            TextureDetails::Texture3D(tex) => {
                let level =
                    tex.base.levels.get(params.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", params.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_3D,
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.zoffset,
                        params.width as i32,
                        params.height as i32,
                        params.depth as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
            TextureDetails::Texture2DArray(tex) => {
                let level =
                    tex.base.levels.get(params.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", params.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                if let Some(unpack) = level.base.unpack.as_ref() {
                    set_unpack(gl, unpack);
                }

                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_2D_ARRAY,
                        params.level,
                        params.xoffset,
                        params.yoffset,
                        params.zoffset,
                        params.width as i32,
                        params.height as i32,
                        params.depth as i32,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
        }

        Ok(())
    }

    pub fn info(&self, gl: &glow::Context) -> TextureInfo {
        let mut cleanup = DisposableStack::new();

        // sampler info is stored outside of textures so only access texture info
        let active = unsafe { gl.is_texture(self.texture) };

        let target = self.details.target();

        unsafe { gl.bind_texture(target, Some(self.texture)) };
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
        gl: &glow::Context,
        mipmap_hint: MipmapHint,
    ) -> Result<(), BoxedError> {
        let target = self.details.target();

        unsafe {
            gl.bind_texture(target, Some(self.texture));
            gl.hint(GL::GENERATE_MIPMAP_HINT, mipmap_hint.into());
            gl.generate_mipmap(target);
            gl.bind_texture(target, None);
        }

        Ok(())
    }
}

impl Resource for Texture {
    fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_texture(self.texture) };
        self.deleted = true;
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Texture dropped without being deleted");
        }
    }
}
