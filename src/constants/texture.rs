use std::{collections::HashMap, sync::LazyLock};

use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextureInternalFormat {
    #[default]
    Rgba,
    Rgb,
    LuminanceAlpha,
    Luminance,
    Alpha,
    R8,
    R8Snorm,
    Rg8,
    Rg8Snorm,
    Rgb8,
    Rgb8Snorm,
    Rgb565,
    Rgba4,
    Rgb5A1,
    Rgba8,
    Rgba8Snorm,
    Rgb10A2,
    Rgb10A2ui,
    Srgb8,
    Srgb8Alpha8,
    R16f,
    Rg16f,
    Rgb16f,
    Rgba16f,
    R32f,
    Rg32f,
    Rgb32f,
    Rgba32f,
    R11fG11fB10f,
    Rgb9E5,
    R8i,
    R8ui,
    R16i,
    R16ui,
    R32i,
    R32ui,
    Rg8i,
    Rg8ui,
    Rg16i,
    Rg16ui,
    Rg32i,
    Rg32ui,
    Rgb8i,
    Rgb8ui,
    Rgb16i,
    Rgb16ui,
    Rgb32i,
    Rgb32ui,
    Rgba8i,
    Rgba8ui,
    Rgba16i,
    Rgba16ui,
    Rgba32i,
    Rgba32ui,
    DepthComponent16,
    DepthComponent24,
    DepthComponent32f,
    Depth24Stencil8,
    Depth32fStencil8,
}

impl From<TextureInternalFormat> for u32 {
    fn from(value: TextureInternalFormat) -> Self {
        match value {
            TextureInternalFormat::Rgba => GL::RGBA,
            TextureInternalFormat::Rgb => GL::RGB,
            TextureInternalFormat::LuminanceAlpha => GL::LUMINANCE_ALPHA,
            TextureInternalFormat::Luminance => GL::LUMINANCE,
            TextureInternalFormat::Alpha => GL::ALPHA,
            TextureInternalFormat::R8 => GL::R8,
            TextureInternalFormat::R8Snorm => GL::R8_SNORM,
            TextureInternalFormat::Rg8 => GL::RG8,
            TextureInternalFormat::Rg8Snorm => GL::RG8_SNORM,
            TextureInternalFormat::Rgb8 => GL::RGB8,
            TextureInternalFormat::Rgb8Snorm => GL::RGB8_SNORM,
            TextureInternalFormat::Rgb565 => GL::RGB565,
            TextureInternalFormat::Rgba4 => GL::RGBA4,
            TextureInternalFormat::Rgb5A1 => GL::RGB5_A1,
            TextureInternalFormat::Rgba8 => GL::RGBA8,
            TextureInternalFormat::Rgba8Snorm => GL::RGBA8_SNORM,
            TextureInternalFormat::Rgb10A2 => GL::RGB10_A2,
            TextureInternalFormat::Rgb10A2ui => GL::RGB10_A2UI,
            TextureInternalFormat::Srgb8 => GL::SRGB8,
            TextureInternalFormat::Srgb8Alpha8 => GL::SRGB8_ALPHA8,
            TextureInternalFormat::R16f => GL::R16F,
            TextureInternalFormat::Rg16f => GL::RG16F,
            TextureInternalFormat::Rgb16f => GL::RGB16F,
            TextureInternalFormat::Rgba16f => GL::RGBA16F,
            TextureInternalFormat::R32f => GL::R32F,
            TextureInternalFormat::Rg32f => GL::RG32F,
            TextureInternalFormat::Rgb32f => GL::RGB32F,
            TextureInternalFormat::Rgba32f => GL::RGBA32F,
            TextureInternalFormat::R11fG11fB10f => GL::R11F_G11F_B10F,
            TextureInternalFormat::Rgb9E5 => GL::RGB9_E5,
            TextureInternalFormat::R8i => GL::R8I,
            TextureInternalFormat::R8ui => GL::R8UI,
            TextureInternalFormat::R16i => GL::R16I,
            TextureInternalFormat::R16ui => GL::R16UI,
            TextureInternalFormat::R32i => GL::R32I,
            TextureInternalFormat::R32ui => GL::R32UI,
            TextureInternalFormat::Rg8i => GL::RG8I,
            TextureInternalFormat::Rg8ui => GL::RG8UI,
            TextureInternalFormat::Rg16i => GL::RG16I,
            TextureInternalFormat::Rg16ui => GL::RG16UI,
            TextureInternalFormat::Rg32i => GL::RG32I,
            TextureInternalFormat::Rg32ui => GL::RG32UI,
            TextureInternalFormat::Rgb8i => GL::RGB8I,
            TextureInternalFormat::Rgb8ui => GL::RGB8UI,
            TextureInternalFormat::Rgb16i => GL::RGB16I,
            TextureInternalFormat::Rgb16ui => GL::RGB16UI,
            TextureInternalFormat::Rgb32i => GL::RGB32I,
            TextureInternalFormat::Rgb32ui => GL::RGB32UI,
            TextureInternalFormat::Rgba8i => GL::RGBA8I,
            TextureInternalFormat::Rgba8ui => GL::RGBA8UI,
            TextureInternalFormat::Rgba16i => GL::RGBA16I,
            TextureInternalFormat::Rgba16ui => GL::RGBA16UI,
            TextureInternalFormat::Rgba32i => GL::RGBA32I,
            TextureInternalFormat::Rgba32ui => GL::RGBA32UI,
            TextureInternalFormat::DepthComponent16 => GL::DEPTH_COMPONENT16,
            TextureInternalFormat::DepthComponent24 => GL::DEPTH_COMPONENT24,
            TextureInternalFormat::DepthComponent32f => GL::DEPTH_COMPONENT32F,
            TextureInternalFormat::Depth24Stencil8 => GL::DEPTH24_STENCIL8,
            TextureInternalFormat::Depth32fStencil8 => GL::DEPTH32F_STENCIL8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextureFormat {
    Rgb,
    #[default]
    Rgba,
    LuminanceAlpha,
    Luminance,
    Alpha,
    Red,
    RedInteger,
    Rg,
    RgInteger,
    RgbInteger,
    RgbaInteger,
    DepthComponent,
    DepthStencil,
}

impl From<TextureFormat> for u32 {
    fn from(value: TextureFormat) -> Self {
        match value {
            TextureFormat::Rgb => GL::RGB,
            TextureFormat::Rgba => GL::RGBA,
            TextureFormat::LuminanceAlpha => GL::LUMINANCE_ALPHA,
            TextureFormat::Luminance => GL::LUMINANCE,
            TextureFormat::Alpha => GL::ALPHA,
            TextureFormat::Red => GL::RED,
            TextureFormat::RedInteger => GL::RED_INTEGER,
            TextureFormat::Rg => GL::RG,
            TextureFormat::RgInteger => GL::RG_INTEGER,
            TextureFormat::RgbInteger => GL::RGB_INTEGER,
            TextureFormat::RgbaInteger => GL::RGBA_INTEGER,
            TextureFormat::DepthComponent => GL::DEPTH_COMPONENT,
            TextureFormat::DepthStencil => GL::DEPTH_STENCIL,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextureDataType {
    #[default]
    UnsignedByte,
    UnsignedShort565,
    UnsignedShort4444,
    UnsignedShort5551,
    Byte,
    UnsignedShort,
    Short,
    UnsignedInt,
    Int,
    HalfFloat,
    Float,
    UnsignedInt2101010Rev,
    UnsignedInt10f11f11fRev,
    UnsignedInt5999Rev,
    UnsignedInt248,
    Float32UnsignedInt248Rev,
}

impl From<TextureDataType> for u32 {
    fn from(value: TextureDataType) -> Self {
        match value {
            TextureDataType::UnsignedByte => GL::UNSIGNED_BYTE,
            TextureDataType::UnsignedShort565 => GL::UNSIGNED_SHORT_5_6_5,
            TextureDataType::UnsignedShort4444 => GL::UNSIGNED_SHORT_4_4_4_4,
            TextureDataType::UnsignedShort5551 => GL::UNSIGNED_SHORT_5_5_5_1,
            TextureDataType::Byte => GL::BYTE,
            TextureDataType::UnsignedShort => GL::UNSIGNED_SHORT,
            TextureDataType::Short => GL::SHORT,
            TextureDataType::UnsignedInt => GL::UNSIGNED_INT,
            TextureDataType::Int => GL::INT,
            TextureDataType::HalfFloat => GL::HALF_FLOAT,
            TextureDataType::Float => GL::FLOAT,
            TextureDataType::UnsignedInt2101010Rev => GL::UNSIGNED_INT_2_10_10_10_REV,
            TextureDataType::UnsignedInt10f11f11fRev => GL::UNSIGNED_INT_10F_11F_11F_REV,
            TextureDataType::UnsignedInt5999Rev => GL::UNSIGNED_INT_5_9_9_9_REV,
            TextureDataType::UnsignedInt248 => GL::UNSIGNED_INT_24_8,
            TextureDataType::Float32UnsignedInt248Rev => GL::FLOAT_32_UNSIGNED_INT_24_8_REV,
        }
    }
}

// number of bytes needed per pixel based on the format and type
pub static BYTE_SIZE_MAPPING: LazyLock<HashMap<(TextureFormat, TextureDataType), i32>> =
    LazyLock::new(|| {
        HashMap::from([
            ((TextureFormat::Rgb, TextureDataType::UnsignedByte), 3),
            ((TextureFormat::Rgb, TextureDataType::UnsignedShort565), 2),
            ((TextureFormat::Rgb, TextureDataType::HalfFloat), 6),
            ((TextureFormat::Rgb, TextureDataType::Float), 12),
            ((TextureFormat::Rgb, TextureDataType::UnsignedInt5999Rev), 4),
            ((TextureFormat::Rgba, TextureDataType::UnsignedByte), 4),
            ((TextureFormat::Rgba, TextureDataType::UnsignedShort4444), 2),
            ((TextureFormat::Rgba, TextureDataType::UnsignedShort5551), 2),
            ((TextureFormat::Rgba, TextureDataType::Byte), 4),
            (
                (TextureFormat::Rgba, TextureDataType::UnsignedInt2101010Rev),
                4,
            ),
            ((TextureFormat::Rgba, TextureDataType::HalfFloat), 8),
            ((TextureFormat::Rgba, TextureDataType::Float), 16),
            (
                (TextureFormat::LuminanceAlpha, TextureDataType::UnsignedByte),
                2,
            ),
            ((TextureFormat::Luminance, TextureDataType::UnsignedByte), 1),
            ((TextureFormat::Alpha, TextureDataType::UnsignedByte), 1),
            ((TextureFormat::Red, TextureDataType::UnsignedByte), 1),
            ((TextureFormat::Red, TextureDataType::Byte), 1),
            ((TextureFormat::Red, TextureDataType::HalfFloat), 2),
            ((TextureFormat::Red, TextureDataType::Float), 4),
            (
                (TextureFormat::RedInteger, TextureDataType::UnsignedByte),
                1,
            ),
            ((TextureFormat::RedInteger, TextureDataType::Byte), 1),
            ((TextureFormat::RedInteger, TextureDataType::Short), 2),
            (
                (TextureFormat::RedInteger, TextureDataType::UnsignedShort),
                2,
            ),
            ((TextureFormat::RedInteger, TextureDataType::Int), 4),
            ((TextureFormat::RedInteger, TextureDataType::UnsignedInt), 4),
            ((TextureFormat::Rg, TextureDataType::UnsignedByte), 2),
            ((TextureFormat::Rg, TextureDataType::Byte), 2),
            ((TextureFormat::Rg, TextureDataType::HalfFloat), 4),
            ((TextureFormat::Rg, TextureDataType::Float), 8),
            ((TextureFormat::RgInteger, TextureDataType::UnsignedByte), 2),
            ((TextureFormat::RgInteger, TextureDataType::Byte), 2),
            ((TextureFormat::RgInteger, TextureDataType::Short), 4),
            (
                (TextureFormat::RgInteger, TextureDataType::UnsignedShort),
                4,
            ),
            ((TextureFormat::RgInteger, TextureDataType::Int), 8),
            ((TextureFormat::RgInteger, TextureDataType::UnsignedInt), 8),
            (
                (TextureFormat::RgbInteger, TextureDataType::UnsignedByte),
                3,
            ),
            ((TextureFormat::RgbInteger, TextureDataType::Byte), 3),
            ((TextureFormat::RgbInteger, TextureDataType::Short), 6),
            (
                (TextureFormat::RgbInteger, TextureDataType::UnsignedShort),
                6,
            ),
            ((TextureFormat::RgbInteger, TextureDataType::Int), 12),
            (
                (TextureFormat::RgbInteger, TextureDataType::UnsignedInt),
                12,
            ),
            (
                (TextureFormat::RgbaInteger, TextureDataType::UnsignedByte),
                4,
            ),
            ((TextureFormat::RgbaInteger, TextureDataType::Byte), 4),
            ((TextureFormat::RgbaInteger, TextureDataType::Short), 8),
            (
                (TextureFormat::RgbaInteger, TextureDataType::UnsignedShort),
                8,
            ),
            ((TextureFormat::RgbaInteger, TextureDataType::Int), 16),
            (
                (TextureFormat::RgbaInteger, TextureDataType::UnsignedInt),
                16,
            ),
            (
                (
                    TextureFormat::RgbaInteger,
                    TextureDataType::UnsignedInt2101010Rev,
                ),
                16,
            ),
            (
                (
                    TextureFormat::DepthComponent,
                    TextureDataType::UnsignedShort,
                ),
                2,
            ),
            (
                (TextureFormat::DepthComponent, TextureDataType::UnsignedInt),
                4,
            ),
            ((TextureFormat::DepthComponent, TextureDataType::Float), 4),
            (
                (TextureFormat::DepthStencil, TextureDataType::UnsignedInt248),
                4,
            ),
            (
                (
                    TextureFormat::DepthStencil,
                    TextureDataType::Float32UnsignedInt248Rev,
                ),
                8,
            ),
        ])
    });

#[derive(Default)]
pub struct ValidFormatMapping {
    pub format: TextureFormat,
    pub types: Vec<TextureDataType>,
    pub color_renderable: bool,
    pub texture_filterable: bool,
}

pub static TEXTURE_FORMAT_MAPPING: LazyLock<HashMap<TextureInternalFormat, ValidFormatMapping>> =
    LazyLock::new(|| {
        HashMap::from([
            (
                TextureInternalFormat::Rgba,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: vec![
                        TextureDataType::UnsignedByte,
                        TextureDataType::UnsignedShort4444,
                        TextureDataType::UnsignedShort5551,
                    ],
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: vec![
                        TextureDataType::UnsignedByte,
                        TextureDataType::UnsignedShort565,
                    ],
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::LuminanceAlpha,
                ValidFormatMapping {
                    format: TextureFormat::LuminanceAlpha,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Luminance,
                ValidFormatMapping {
                    format: TextureFormat::Luminance,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Alpha,
                ValidFormatMapping {
                    format: TextureFormat::Alpha,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::R8,
                ValidFormatMapping {
                    format: TextureFormat::Red,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::R8Snorm,
                ValidFormatMapping {
                    format: TextureFormat::Red,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rg8,
                ValidFormatMapping {
                    format: TextureFormat::Rg,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rg8Snorm,
                ValidFormatMapping {
                    format: TextureFormat::Rg,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb8,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb8Snorm,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb565,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: vec![
                        TextureDataType::UnsignedByte,
                        TextureDataType::UnsignedShort565,
                    ],
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgba4,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: vec![
                        TextureDataType::UnsignedByte,
                        TextureDataType::UnsignedShort4444,
                    ],
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb5A1,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: vec![
                        TextureDataType::UnsignedByte,
                        TextureDataType::UnsignedShort5551,
                        TextureDataType::UnsignedInt2101010Rev,
                    ],
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgba8,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgba8Snorm,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb10A2,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: Vec::from([TextureDataType::UnsignedInt2101010Rev]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb10A2ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::UnsignedInt2101010Rev]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Srgb8,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Srgb8Alpha8,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::R16f,
                ValidFormatMapping {
                    format: TextureFormat::Red,
                    types: Vec::from([TextureDataType::HalfFloat, TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rg16f,
                ValidFormatMapping {
                    format: TextureFormat::Rg,
                    types: Vec::from([TextureDataType::HalfFloat, TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb16f,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: Vec::from([TextureDataType::HalfFloat, TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgba16f,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: Vec::from([TextureDataType::HalfFloat, TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::R32f,
                ValidFormatMapping {
                    format: TextureFormat::Red,
                    types: Vec::from([TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rg32f,
                ValidFormatMapping {
                    format: TextureFormat::Rg,
                    types: Vec::from([TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb32f,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: Vec::from([TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgba32f,
                ValidFormatMapping {
                    format: TextureFormat::Rgba,
                    types: Vec::from([TextureDataType::Float]),
                    color_renderable: true,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::R11fG11fB10f,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: vec![
                        TextureDataType::UnsignedInt10f11f11fRev,
                        TextureDataType::HalfFloat,
                        TextureDataType::Float,
                    ],
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::Rgb9E5,
                ValidFormatMapping {
                    format: TextureFormat::Rgb,
                    types: vec![
                        TextureDataType::HalfFloat,
                        TextureDataType::Float,
                        TextureDataType::UnsignedInt5999Rev,
                    ],
                    color_renderable: false,
                    texture_filterable: true,
                },
            ),
            (
                TextureInternalFormat::R8i,
                ValidFormatMapping {
                    format: TextureFormat::RedInteger,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::R8ui,
                ValidFormatMapping {
                    format: TextureFormat::RedInteger,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::R16i,
                ValidFormatMapping {
                    format: TextureFormat::RedInteger,
                    types: Vec::from([TextureDataType::Short]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::R16ui,
                ValidFormatMapping {
                    format: TextureFormat::RedInteger,
                    types: Vec::from([TextureDataType::UnsignedShort]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::R32i,
                ValidFormatMapping {
                    format: TextureFormat::RedInteger,
                    types: Vec::from([TextureDataType::Int]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::R32ui,
                ValidFormatMapping {
                    format: TextureFormat::RedInteger,
                    types: Vec::from([TextureDataType::UnsignedInt]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rg8i,
                ValidFormatMapping {
                    format: TextureFormat::RgInteger,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rg8ui,
                ValidFormatMapping {
                    format: TextureFormat::RgInteger,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rg16i,
                ValidFormatMapping {
                    format: TextureFormat::RgInteger,
                    types: Vec::from([TextureDataType::Short]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rg16ui,
                ValidFormatMapping {
                    format: TextureFormat::RgInteger,
                    types: Vec::from([TextureDataType::UnsignedShort]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rg32i,
                ValidFormatMapping {
                    format: TextureFormat::RgInteger,
                    types: Vec::from([TextureDataType::Int]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rg32ui,
                ValidFormatMapping {
                    format: TextureFormat::RgInteger,
                    types: Vec::from([TextureDataType::UnsignedInt]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgb8i,
                ValidFormatMapping {
                    format: TextureFormat::RgbInteger,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgb8ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbInteger,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgb16i,
                ValidFormatMapping {
                    format: TextureFormat::RgbInteger,
                    types: Vec::from([TextureDataType::Short]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgb16ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbInteger,
                    types: Vec::from([TextureDataType::UnsignedShort]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgb32i,
                ValidFormatMapping {
                    format: TextureFormat::RgbInteger,
                    types: Vec::from([TextureDataType::Int]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgb32ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbInteger,
                    types: Vec::from([TextureDataType::UnsignedInt]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgba8i,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::Byte]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgba8ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::UnsignedByte]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgba16i,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::Short]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgba16ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::UnsignedShort]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgba32i,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::Int]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Rgba32ui,
                ValidFormatMapping {
                    format: TextureFormat::RgbaInteger,
                    types: Vec::from([TextureDataType::UnsignedInt]),
                    color_renderable: true,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::DepthComponent16,
                ValidFormatMapping {
                    format: TextureFormat::DepthComponent,
                    types: Vec::from([
                        TextureDataType::UnsignedShort,
                        TextureDataType::UnsignedInt,
                    ]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::DepthComponent24,
                ValidFormatMapping {
                    format: TextureFormat::DepthComponent,
                    types: Vec::from([TextureDataType::UnsignedInt]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::DepthComponent32f,
                ValidFormatMapping {
                    format: TextureFormat::DepthComponent,
                    types: Vec::from([TextureDataType::Float]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Depth24Stencil8,
                ValidFormatMapping {
                    format: TextureFormat::DepthStencil,
                    types: Vec::from([TextureDataType::UnsignedInt248]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
            (
                TextureInternalFormat::Depth32fStencil8,
                ValidFormatMapping {
                    format: TextureFormat::DepthStencil,
                    types: Vec::from([TextureDataType::Float32UnsignedInt248Rev]),
                    color_renderable: false,
                    texture_filterable: false,
                },
            ),
        ])
    });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextureCubeMapFace {
    #[default]
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
    PositiveZ,
    NegativeZ,
}

impl From<TextureCubeMapFace> for u32 {
    fn from(value: TextureCubeMapFace) -> Self {
        match value {
            TextureCubeMapFace::PositiveX => GL::TEXTURE_CUBE_MAP_POSITIVE_X,
            TextureCubeMapFace::NegativeX => GL::TEXTURE_CUBE_MAP_NEGATIVE_X,
            TextureCubeMapFace::PositiveY => GL::TEXTURE_CUBE_MAP_POSITIVE_Y,
            TextureCubeMapFace::NegativeY => GL::TEXTURE_CUBE_MAP_NEGATIVE_Y,
            TextureCubeMapFace::PositiveZ => GL::TEXTURE_CUBE_MAP_POSITIVE_Z,
            TextureCubeMapFace::NegativeZ => GL::TEXTURE_CUBE_MAP_NEGATIVE_Z,
        }
    }
}

impl From<u32> for TextureCubeMapFace {
    fn from(value: u32) -> Self {
        match value {
            GL::TEXTURE_CUBE_MAP_POSITIVE_X => TextureCubeMapFace::PositiveX,
            GL::TEXTURE_CUBE_MAP_NEGATIVE_X => TextureCubeMapFace::NegativeX,
            GL::TEXTURE_CUBE_MAP_POSITIVE_Y => TextureCubeMapFace::PositiveY,
            GL::TEXTURE_CUBE_MAP_NEGATIVE_Y => TextureCubeMapFace::NegativeY,
            GL::TEXTURE_CUBE_MAP_POSITIVE_Z => TextureCubeMapFace::PositiveZ,
            GL::TEXTURE_CUBE_MAP_NEGATIVE_Z => TextureCubeMapFace::NegativeZ,
            _ => TextureCubeMapFace::PositiveX,
        }
    }
}

pub const TEXTURE_UNITS: &[u32] = &[
    GL::TEXTURE0,
    GL::TEXTURE1,
    GL::TEXTURE2,
    GL::TEXTURE3,
    GL::TEXTURE4,
    GL::TEXTURE5,
    GL::TEXTURE6,
    GL::TEXTURE7,
    GL::TEXTURE8,
    GL::TEXTURE9,
    GL::TEXTURE10,
    GL::TEXTURE11,
    GL::TEXTURE12,
    GL::TEXTURE13,
    GL::TEXTURE14,
    GL::TEXTURE15,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MipmapHint {
    Fastest,
    Nicest,
    #[default]
    DontCare,
}

impl From<MipmapHint> for u32 {
    fn from(value: MipmapHint) -> Self {
        match value {
            MipmapHint::Fastest => GL::FASTEST,
            MipmapHint::Nicest => GL::NICEST,
            MipmapHint::DontCare => GL::DONT_CARE,
        }
    }
}
