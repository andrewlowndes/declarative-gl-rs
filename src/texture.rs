use std::{collections::HashMap, sync::LazyLock};
use glow::{self as GL, HasContext, PixelUnpackData};
use crate::{localarray::LocalArray, utils::{set_unpack, DisposableStack, Unpack}};

type Error = Box<dyn std::error::Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureInternalFormat {
    RGBA,
    RGB,
    LUMINANCE_ALPHA,
    LUMINANCE,
    ALPHA,
    R8,
    R8_SNORM,
    RG8,
    RG8_SNORM,
    RGB8,
    RGB8_SNORM,
    RGB565,
    RGBA4,
    RGB5_A1,
    RGBA8,
    RGBA8_SNORM,
    RGB10_A2,
    RGB10_A2UI,
    SRGB8,
    SRGB8_ALPHA8,
    R16F,
    RG16F,
    RGB16F,
    RGBA16F,
    R32F,
    RG32F,
    RGB32F,
    RGBA32F,
    R11F_G11F_B10F,
    RGB9_E5,
    R8I,
    R8UI,
    R16I,
    R16UI,
    R32I,
    R32UI,
    RG8I,
    RG8UI,
    RG16I,
    RG16UI,
    RG32I,
    RG32UI,
    RGB8I,
    RGB8UI,
    RGB16I,
    RGB16UI,
    RGB32I,
    RGB32UI,
    RGBA8I,
    RGBA8UI,
    RGBA16I,
    RGBA16UI,
    RGBA32I,
    RGBA32UI,
    DEPTH_COMPONENT16,
    DEPTH_COMPONENT24,
    DEPTH_COMPONENT32F,
    DEPTH24_STENCIL8,
    DEPTH32F_STENCIL8,
}

impl From<TextureInternalFormat> for u32 {
    fn from(value: TextureInternalFormat) -> Self {
        match value {
            TextureInternalFormat::RGBA => GL::RGBA,
            TextureInternalFormat::RGB => GL::RGB,
            TextureInternalFormat::LUMINANCE_ALPHA => GL::LUMINANCE_ALPHA,
            TextureInternalFormat::LUMINANCE => GL::LUMINANCE,
            TextureInternalFormat::ALPHA => GL::ALPHA,
            TextureInternalFormat::R8 => GL::R8,
            TextureInternalFormat::R8_SNORM => GL::R8_SNORM,
            TextureInternalFormat::RG8 => GL::RG8,
            TextureInternalFormat::RG8_SNORM => GL::RG8_SNORM,
            TextureInternalFormat::RGB8 => GL::RGB8,
            TextureInternalFormat::RGB8_SNORM => GL::RGB8_SNORM,
            TextureInternalFormat::RGB565 => GL::RGB565,
            TextureInternalFormat::RGBA4 => GL::RGBA4,
            TextureInternalFormat::RGB5_A1 => GL::RGB5_A1,
            TextureInternalFormat::RGBA8 => GL::RGBA8,
            TextureInternalFormat::RGBA8_SNORM => GL::RGBA8_SNORM,
            TextureInternalFormat::RGB10_A2 => GL::RGB10_A2,
            TextureInternalFormat::RGB10_A2UI => GL::RGB10_A2UI,
            TextureInternalFormat::SRGB8 => GL::SRGB8,
            TextureInternalFormat::SRGB8_ALPHA8 => GL::SRGB8_ALPHA8,
            TextureInternalFormat::R16F => GL::R16F,
            TextureInternalFormat::RG16F => GL::RG16F,
            TextureInternalFormat::RGB16F => GL::RGB16F,
            TextureInternalFormat::RGBA16F => GL::RGBA16F,
            TextureInternalFormat::R32F => GL::R32F,
            TextureInternalFormat::RG32F => GL::RG32F,
            TextureInternalFormat::RGB32F => GL::RGB32F,
            TextureInternalFormat::RGBA32F => GL::RGBA32F,
            TextureInternalFormat::R11F_G11F_B10F => GL::R11F_G11F_B10F,
            TextureInternalFormat::RGB9_E5 => GL::RGB9_E5,
            TextureInternalFormat::R8I => GL::R8I,
            TextureInternalFormat::R8UI => GL::R8UI,
            TextureInternalFormat::R16I => GL::R16I,
            TextureInternalFormat::R16UI => GL::R16UI,
            TextureInternalFormat::R32I => GL::R32I,
            TextureInternalFormat::R32UI => GL::R32UI,
            TextureInternalFormat::RG8I => GL::RG8I,
            TextureInternalFormat::RG8UI => GL::RG8UI,
            TextureInternalFormat::RG16I => GL::RG16I,
            TextureInternalFormat::RG16UI => GL::RG16UI,
            TextureInternalFormat::RG32I => GL::RG32I,
            TextureInternalFormat::RG32UI => GL::RG32UI,
            TextureInternalFormat::RGB8I => GL::RGB8I,
            TextureInternalFormat::RGB8UI => GL::RGB8UI,
            TextureInternalFormat::RGB16I => GL::RGB16I,
            TextureInternalFormat::RGB16UI => GL::RGB16UI,
            TextureInternalFormat::RGB32I => GL::RGB32I,
            TextureInternalFormat::RGB32UI => GL::RGB32UI,
            TextureInternalFormat::RGBA8I => GL::RGBA8I,
            TextureInternalFormat::RGBA8UI => GL::RGBA8UI,
            TextureInternalFormat::RGBA16I => GL::RGBA16I,
            TextureInternalFormat::RGBA16UI => GL::RGBA16UI,
            TextureInternalFormat::RGBA32I => GL::RGBA32I,
            TextureInternalFormat::RGBA32UI => GL::RGBA32UI,
            TextureInternalFormat::DEPTH_COMPONENT16 => GL::DEPTH_COMPONENT16,
            TextureInternalFormat::DEPTH_COMPONENT24 => GL::DEPTH_COMPONENT24,
            TextureInternalFormat::DEPTH_COMPONENT32F => GL::DEPTH_COMPONENT32F,
            TextureInternalFormat::DEPTH24_STENCIL8 => GL::DEPTH24_STENCIL8,
            TextureInternalFormat::DEPTH32F_STENCIL8 => GL::DEPTH32F_STENCIL8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    RGB,
    RGBA,
    LUMINANCE_ALPHA,
    LUMINANCE,
    ALPHA,
    RED,
    RED_INTEGER,
    RG,
    RG_INTEGER,
    RGB_INTEGER,
    RGBA_INTEGER,
    DEPTH_COMPONENT,
    DEPTH_STENCIL,
}

impl From<TextureFormat> for u32 {
    fn from(value: TextureFormat) -> Self {
        match value {
            TextureFormat::RGB => GL::RGB,
            TextureFormat::RGBA => GL::RGBA,
            TextureFormat::LUMINANCE_ALPHA => GL::LUMINANCE_ALPHA,
            TextureFormat::LUMINANCE => GL::LUMINANCE,
            TextureFormat::ALPHA => GL::ALPHA,
            TextureFormat::RED => GL::RED,
            TextureFormat::RED_INTEGER => GL::RED_INTEGER,
            TextureFormat::RG => GL::RG,
            TextureFormat::RG_INTEGER => GL::RG_INTEGER,
            TextureFormat::RGB_INTEGER => GL::RGB_INTEGER,
            TextureFormat::RGBA_INTEGER => GL::RGBA_INTEGER,
            TextureFormat::DEPTH_COMPONENT => GL::DEPTH_COMPONENT,
            TextureFormat::DEPTH_STENCIL => GL::DEPTH_STENCIL,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureDataType {
    UNSIGNED_BYTE,
    UNSIGNED_SHORT_5_6_5,
    UNSIGNED_SHORT_4_4_4_4,
    UNSIGNED_SHORT_5_5_5_1,
    BYTE,
    UNSIGNED_SHORT,
    SHORT,
    UNSIGNED_INT,
    INT,
    HALF_FLOAT,
    FLOAT,
    UNSIGNED_INT_2_10_10_10_REV,
    UNSIGNED_INT_10F_11F_11F_REV,
    UNSIGNED_INT_5_9_9_9_REV,
    UNSIGNED_INT_24_8,
    FLOAT_32_UNSIGNED_INT_24_8_REV,
}

impl From<TextureDataType> for u32 {
    fn from(value: TextureDataType) -> Self {
        match value {
            TextureDataType::UNSIGNED_BYTE => GL::UNSIGNED_BYTE,
            TextureDataType::UNSIGNED_SHORT_5_6_5 => GL::UNSIGNED_SHORT_5_6_5,
            TextureDataType::UNSIGNED_SHORT_4_4_4_4 => GL::UNSIGNED_SHORT_4_4_4_4,
            TextureDataType::UNSIGNED_SHORT_5_5_5_1 => GL::UNSIGNED_SHORT_5_5_5_1,
            TextureDataType::BYTE => GL::BYTE,
            TextureDataType::UNSIGNED_SHORT => GL::UNSIGNED_SHORT,
            TextureDataType::SHORT => GL::SHORT,
            TextureDataType::UNSIGNED_INT => GL::UNSIGNED_INT,
            TextureDataType::INT => GL::INT,
            TextureDataType::HALF_FLOAT => GL::HALF_FLOAT,
            TextureDataType::FLOAT => GL::FLOAT,
            TextureDataType::UNSIGNED_INT_2_10_10_10_REV => GL::UNSIGNED_INT_2_10_10_10_REV,
            TextureDataType::UNSIGNED_INT_10F_11F_11F_REV => GL::UNSIGNED_INT_10F_11F_11F_REV,
            TextureDataType::UNSIGNED_INT_5_9_9_9_REV => GL::UNSIGNED_INT_5_9_9_9_REV,
            TextureDataType::UNSIGNED_INT_24_8 => GL::UNSIGNED_INT_24_8,
            TextureDataType::FLOAT_32_UNSIGNED_INT_24_8_REV => GL::FLOAT_32_UNSIGNED_INT_24_8_REV,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValidFormatMapping {
    pub format: TextureFormat,
    pub types: Vec<TextureDataType>,
    pub colorRenderable: bool,
    pub textureFilterable: bool,
}

#[derive(Debug, Clone)]
pub struct ByteSizeMapKey {
    pub format: TextureFormat,
    pub ty: TextureDataType,
}

// number of bytes needed per pixel based on the format and type
pub const BYTE_SIZE_MAPPING: LazyLock<HashMap<(TextureFormat, TextureDataType), i32>> = LazyLock::new(|| {
    HashMap::from([
        ((TextureFormat::RGB, TextureDataType::UNSIGNED_BYTE), 3),
        ((TextureFormat::RGB, TextureDataType::UNSIGNED_SHORT_5_6_5), 2),
        ((TextureFormat::RGB, TextureDataType::HALF_FLOAT), 6),
        ((TextureFormat::RGB, TextureDataType::FLOAT), 12),
        ((TextureFormat::RGB, TextureDataType::UNSIGNED_INT_5_9_9_9_REV), 4),
        ((TextureFormat::RGBA, TextureDataType::UNSIGNED_BYTE), 4),
        ((TextureFormat::RGBA, TextureDataType::UNSIGNED_SHORT_4_4_4_4), 2),
        ((TextureFormat::RGBA, TextureDataType::UNSIGNED_SHORT_5_5_5_1), 2),
        ((TextureFormat::RGBA, TextureDataType::BYTE), 4),
        ((TextureFormat::RGBA, TextureDataType::UNSIGNED_INT_2_10_10_10_REV), 4),
        ((TextureFormat::RGBA, TextureDataType::HALF_FLOAT), 8),
        ((TextureFormat::RGBA, TextureDataType::FLOAT), 16),
        ((TextureFormat::LUMINANCE_ALPHA, TextureDataType::UNSIGNED_BYTE), 2),
        ((TextureFormat::LUMINANCE, TextureDataType::UNSIGNED_BYTE), 1),
        ((TextureFormat::ALPHA, TextureDataType::UNSIGNED_BYTE), 1),
        ((TextureFormat::RED, TextureDataType::UNSIGNED_BYTE), 1),
        ((TextureFormat::RED, TextureDataType::BYTE), 1),
        ((TextureFormat::RED, TextureDataType::HALF_FLOAT), 2),
        ((TextureFormat::RED, TextureDataType::FLOAT), 4),
        ((TextureFormat::RED_INTEGER, TextureDataType::UNSIGNED_BYTE), 1),
        ((TextureFormat::RED_INTEGER, TextureDataType::BYTE), 1),
        ((TextureFormat::RED_INTEGER, TextureDataType::SHORT), 2),
        ((TextureFormat::RED_INTEGER, TextureDataType::UNSIGNED_SHORT), 2),
        ((TextureFormat::RED_INTEGER, TextureDataType::INT), 4),
        ((TextureFormat::RED_INTEGER, TextureDataType::UNSIGNED_INT), 4),
        ((TextureFormat::RG, TextureDataType::UNSIGNED_BYTE), 2),
        ((TextureFormat::RG, TextureDataType::BYTE), 2),
        ((TextureFormat::RG, TextureDataType::HALF_FLOAT), 4),
        ((TextureFormat::RG, TextureDataType::FLOAT), 8),
        ((TextureFormat::RG_INTEGER, TextureDataType::UNSIGNED_BYTE), 2),
        ((TextureFormat::RG_INTEGER, TextureDataType::BYTE), 2),
        ((TextureFormat::RG_INTEGER, TextureDataType::SHORT), 4),
        ((TextureFormat::RG_INTEGER, TextureDataType::UNSIGNED_SHORT), 4),
        ((TextureFormat::RG_INTEGER, TextureDataType::INT), 8),
        ((TextureFormat::RG_INTEGER, TextureDataType::UNSIGNED_INT), 8),
        ((TextureFormat::RGB_INTEGER, TextureDataType::UNSIGNED_BYTE), 3),
        ((TextureFormat::RGB_INTEGER, TextureDataType::BYTE), 3),
        ((TextureFormat::RGB_INTEGER, TextureDataType::SHORT), 6),
        ((TextureFormat::RGB_INTEGER, TextureDataType::UNSIGNED_SHORT), 6),
        ((TextureFormat::RGB_INTEGER, TextureDataType::INT), 12),
        ((TextureFormat::RGB_INTEGER, TextureDataType::UNSIGNED_INT), 12),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::UNSIGNED_BYTE), 4),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::BYTE), 4),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::SHORT), 8),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::UNSIGNED_SHORT), 8),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::INT), 16),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::UNSIGNED_INT), 16),
        ((TextureFormat::RGBA_INTEGER, TextureDataType::UNSIGNED_INT_2_10_10_10_REV), 16),
        ((TextureFormat::DEPTH_COMPONENT, TextureDataType::UNSIGNED_SHORT), 2),
        ((TextureFormat::DEPTH_COMPONENT, TextureDataType::UNSIGNED_INT), 4),
        ((TextureFormat::DEPTH_COMPONENT, TextureDataType::FLOAT), 4),
        ((TextureFormat::DEPTH_STENCIL, TextureDataType::UNSIGNED_INT_24_8), 4),
        ((TextureFormat::DEPTH_STENCIL, TextureDataType::FLOAT_32_UNSIGNED_INT_24_8_REV), 8),
    ])
});

pub const TEXTURE_FORMAT_MAPPING: LazyLock<HashMap<TextureInternalFormat, ValidFormatMapping>> = LazyLock::new(|| {
    HashMap::from([
        (TextureInternalFormat::RGBA, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::UNSIGNED_BYTE, TextureDataType::UNSIGNED_SHORT_4_4_4_4, TextureDataType::UNSIGNED_SHORT_5_5_5_1 ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGB, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::UNSIGNED_BYTE, TextureDataType::UNSIGNED_SHORT_5_6_5 ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::LUMINANCE_ALPHA, ValidFormatMapping { format: TextureFormat::LUMINANCE_ALPHA, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::LUMINANCE, ValidFormatMapping { format: TextureFormat::LUMINANCE, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::ALPHA, ValidFormatMapping { format: TextureFormat::ALPHA, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::R8, ValidFormatMapping { format: TextureFormat::RED, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::R8_SNORM, ValidFormatMapping { format: TextureFormat::RED, types: vec![ TextureDataType::BYTE ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RG8, ValidFormatMapping { format: TextureFormat::RG, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RG8_SNORM, ValidFormatMapping { format: TextureFormat::RG, types: vec![ TextureDataType::BYTE ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RGB8, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGB8_SNORM, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::BYTE ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RGB565, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::UNSIGNED_BYTE, TextureDataType::UNSIGNED_SHORT_5_6_5 ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGBA4, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::UNSIGNED_BYTE, TextureDataType::UNSIGNED_SHORT_4_4_4_4 ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGB5_A1, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::UNSIGNED_BYTE, TextureDataType::UNSIGNED_SHORT_5_5_5_1, TextureDataType::UNSIGNED_INT_2_10_10_10_REV ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGBA8, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGBA8_SNORM, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::BYTE ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RGB10_A2, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::UNSIGNED_INT_2_10_10_10_REV ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::RGB10_A2UI, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::UNSIGNED_INT_2_10_10_10_REV ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::SRGB8, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::SRGB8_ALPHA8, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: true }),
        (TextureInternalFormat::R16F, ValidFormatMapping { format: TextureFormat::RED, types: vec![ TextureDataType::HALF_FLOAT, TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RG16F, ValidFormatMapping { format: TextureFormat::RG, types: vec![ TextureDataType::HALF_FLOAT, TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RGB16F, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::HALF_FLOAT, TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RGBA16F, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::HALF_FLOAT, TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::R32F, ValidFormatMapping { format: TextureFormat::RED, types: vec![ TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RG32F, ValidFormatMapping { format: TextureFormat::RG, types: vec![ TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGB32F, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGBA32F, ValidFormatMapping { format: TextureFormat::RGBA, types: vec![ TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::R11F_G11F_B10F, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::UNSIGNED_INT_10F_11F_11F_REV, TextureDataType::HALF_FLOAT, TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::RGB9_E5, ValidFormatMapping { format: TextureFormat::RGB, types: vec![ TextureDataType::HALF_FLOAT, TextureDataType::FLOAT, TextureDataType::UNSIGNED_INT_5_9_9_9_REV ], colorRenderable: false, textureFilterable: true }),
        (TextureInternalFormat::R8I, ValidFormatMapping { format: TextureFormat::RED_INTEGER, types: vec![ TextureDataType::BYTE ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::R8UI, ValidFormatMapping { format: TextureFormat::RED_INTEGER, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::R16I, ValidFormatMapping { format: TextureFormat::RED_INTEGER, types: vec![ TextureDataType::SHORT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::R16UI, ValidFormatMapping { format: TextureFormat::RED_INTEGER, types: vec![ TextureDataType::UNSIGNED_SHORT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::R32I, ValidFormatMapping { format: TextureFormat::RED_INTEGER, types: vec![ TextureDataType::INT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::R32UI, ValidFormatMapping { format: TextureFormat::RED_INTEGER, types: vec![ TextureDataType::UNSIGNED_INT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RG8I, ValidFormatMapping { format: TextureFormat::RG_INTEGER, types: vec![ TextureDataType::BYTE ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RG8UI, ValidFormatMapping { format: TextureFormat::RG_INTEGER, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RG16I, ValidFormatMapping { format: TextureFormat::RG_INTEGER, types: vec![ TextureDataType::SHORT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RG16UI, ValidFormatMapping { format: TextureFormat::RG_INTEGER, types: vec![ TextureDataType::UNSIGNED_SHORT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RG32I, ValidFormatMapping { format: TextureFormat::RG_INTEGER, types: vec![ TextureDataType::INT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RG32UI, ValidFormatMapping { format: TextureFormat::RG_INTEGER, types: vec![ TextureDataType::UNSIGNED_INT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RGB8I, ValidFormatMapping { format: TextureFormat::RGB_INTEGER, types: vec![ TextureDataType::BYTE ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGB8UI, ValidFormatMapping { format: TextureFormat::RGB_INTEGER, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGB16I, ValidFormatMapping { format: TextureFormat::RGB_INTEGER, types: vec![ TextureDataType::SHORT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGB16UI, ValidFormatMapping { format: TextureFormat::RGB_INTEGER, types: vec![ TextureDataType::UNSIGNED_SHORT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGB32I, ValidFormatMapping { format: TextureFormat::RGB_INTEGER, types: vec![ TextureDataType::INT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGB32UI, ValidFormatMapping { format: TextureFormat::RGB_INTEGER, types: vec![ TextureDataType::UNSIGNED_INT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::RGBA8I, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::BYTE ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RGBA8UI, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::UNSIGNED_BYTE ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RGBA16I, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::SHORT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RGBA16UI, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::UNSIGNED_SHORT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RGBA32I, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::INT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::RGBA32UI, ValidFormatMapping { format: TextureFormat::RGBA_INTEGER, types: vec![ TextureDataType::UNSIGNED_INT ], colorRenderable: true, textureFilterable: false }),
        (TextureInternalFormat::DEPTH_COMPONENT16, ValidFormatMapping { format: TextureFormat::DEPTH_COMPONENT, types: vec![ TextureDataType::UNSIGNED_SHORT, TextureDataType::UNSIGNED_INT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::DEPTH_COMPONENT24, ValidFormatMapping { format: TextureFormat::DEPTH_COMPONENT, types: vec![ TextureDataType::UNSIGNED_INT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::DEPTH_COMPONENT32F, ValidFormatMapping { format: TextureFormat::DEPTH_COMPONENT, types: vec![ TextureDataType::FLOAT ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::DEPTH24_STENCIL8, ValidFormatMapping { format: TextureFormat::DEPTH_STENCIL, types: vec![ TextureDataType::UNSIGNED_INT_24_8 ], colorRenderable: false, textureFilterable: false }),
        (TextureInternalFormat::DEPTH32F_STENCIL8, ValidFormatMapping { format: TextureFormat::DEPTH_STENCIL , types: vec![ TextureDataType::FLOAT_32_UNSIGNED_INT_24_8_REV ], colorRenderable: false, textureFilterable: false }),
    ])
});


#[derive(Debug, Clone)]
pub enum TextureSource {
    LocalArray(LocalArray),
    //Image(TexImageSource),
    TypedArray(Vec<u8>),
}


#[derive(Debug, Clone)]
pub struct TextureLevelBase {
    pub internalformat: TextureInternalFormat,
    //pub format: TextureFormat, // infer the format from the internal format
    pub datatype: TextureDataType,
    pub width: isize,
    pub height: isize,
    pub source: Option<TextureSource>,
    pub unpack: Option<Unpack>,
}

impl TextureLevelBase {
    fn texture_data<'a>(&'a self, depth: u32) -> Result<(TextureFormat, PixelUnpackData<'a>), Error> {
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

        let data = if let Some(source) = &self.source {
            match source {
                TextureSource::LocalArray(local_array) => Some(local_array.data.as_slice()),
                TextureSource::TypedArray(items) => Some(items.as_slice()),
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
            None
        };

        Ok((textureFormatInfo.format, PixelUnpackData::Slice(data)))
    }
}


#[derive(Debug, Clone)]
pub struct Texture2DLevel {
    pub base: TextureLevelBase,
}


#[derive(Debug, Clone)]
pub struct Texture2DBase {
    pub levels: Vec<Texture2DLevel>,
}


#[derive(Debug, Clone)]
pub struct Texture3DLevel {
    pub base: TextureLevelBase,
    pub depth: isize,
}


#[derive(Debug, Clone)]
pub struct Texture3DBase {
    pub levels: Vec<Texture3DLevel>,
}


#[derive(Debug, Clone)]
pub struct Texture2D {
    pub base: Texture2DBase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureCubeMapFace {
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


#[derive(Debug, Clone)]
pub struct TextureCubeMap {
    pub positiveX: Texture2DBase,
    pub negativeX: Texture2DBase,
    pub positiveY: Texture2DBase,
    pub negativeY: Texture2DBase,
    pub positiveZ: Texture2DBase,
    pub negativeZ: Texture2DBase,
}


#[derive(Debug, Clone)]
pub struct Texture3D {
    pub base: Texture3DBase,
}

#[derive(Debug, Clone)]
pub struct Texture2DArray {
    pub base: Texture3DBase,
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
    GL::TEXTURE15
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MipmapHint {
    Fastest,
    Nicest,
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

#[derive(Debug, Clone)]
pub enum TextureType {
    Texture2D(Texture2D),
    TextureCubeMap(TextureCubeMap),
    Texture3D(Texture3D),
    Texture2DArray(Texture2DArray),
}

#[derive(Debug, Clone)]
pub struct CreateTexture {
    pub ty: TextureType,
    pub generate_mipmap: Option<MipmapHint>,
}

#[derive(Debug, Clone)]
pub struct Texture<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub texture: GLContext::Texture,
    pub resource: CreateTexture,
}

#[derive(Debug, Clone)]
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
    pub fn new(gl: &'a GLContext, resource: CreateTexture) -> Result<Self, Error> {
        let mut cleanup = DisposableStack::new();

        let texture = unsafe { gl.create_texture()? };

        match &resource.ty {
            TextureType::Texture2D(tex) => {
                unsafe { gl.bind_texture(GL::TEXTURE_2D, Some(texture)) };
                cleanup.defer(|| {
                    unsafe { gl.bind_texture(GL::TEXTURE_2D, None) };
                });

                for (index, level) in tex.base.levels.iter().enumerate() {
                    let (format, data) = level.base.texture_data(1)?;

                    set_unpack(gl, level.base.unpack.as_ref());
                    unsafe { gl.tex_image_2d(GL::TEXTURE_2D, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, 0, format.into(), level.base.datatype.into(), data); }
                }

                if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
                    unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
                    unsafe { gl.generate_mipmap(GL::TEXTURE_2D) };
                }
            }
            TextureType::TextureCubeMap(tex) => {
                // same as texture 2d but for each cube face
                unsafe { gl.bind_texture(GL::TEXTURE_CUBE_MAP, Some(texture)) };
                cleanup.defer(|| {
                    unsafe { gl.bind_texture(GL::TEXTURE_CUBE_MAP, None) };
                });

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
                        let (format, data) = level.base.texture_data(1)?;

                        set_unpack(gl, level.base.unpack.as_ref());
                        unsafe { gl.tex_image_2d(target, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, 0, format.into(), level.base.datatype.into(), data) };
                    }
                }

                if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
                    unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
                    unsafe { gl.generate_mipmap(GL::TEXTURE_CUBE_MAP) };
                }
            }
            TextureType::Texture3D(tex) => {
                unsafe { gl.bind_texture(GL::TEXTURE_3D, Some(texture)) };
                cleanup.defer(|| {
                    unsafe { gl.bind_texture(GL::TEXTURE_3D, None) };
                });

                for (index, level) in tex.base.levels.iter().enumerate() {
                    let (format, data) = level.base.texture_data(level.depth as u32)?;
            
                    set_unpack(gl, level.base.unpack.as_ref());
                    unsafe { gl.tex_image_3d(GL::TEXTURE_3D, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, level.depth as i32, 0, format.into(), level.base.datatype.into(), data) };
                }

                if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
                    unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
                    unsafe { gl.generate_mipmap(GL::TEXTURE_3D) };
                }
            }
            TextureType::Texture2DArray(tex) => {
                unsafe { gl.bind_texture(GL::TEXTURE_2D_ARRAY, Some(texture)) };
                cleanup.defer(|| {
                    unsafe { gl.bind_texture(GL::TEXTURE_2D_ARRAY, None) };
                });

                for (index, level) in tex.base.levels.iter().enumerate() {
                    let (format, data) = level.base.texture_data(level.depth as u32)?;
            
                    set_unpack(gl, level.base.unpack.as_ref());
                    unsafe { gl.tex_image_3d(GL::TEXTURE_2D_ARRAY, index as i32, u32::from(level.base.internalformat) as i32, level.base.width as i32, level.base.height as i32, level.depth as i32, 0, format.into(), level.base.datatype.into(), data) };
                }

                if let Some(mipmap_hint) = resource.generate_mipmap.as_ref() {
                    unsafe { gl.hint(GL::GENERATE_MIPMAP_HINT, (*mipmap_hint).into()) };
                    unsafe { gl.generate_mipmap(GL::TEXTURE_2D_ARRAY) };
                }
            }
        }

        Ok(Self { gl, texture, resource })
    }

    pub fn info(&self) -> TextureInfo {
        let Self { gl, texture, resource, .. } = self;
        let mut cleanup = DisposableStack::new();

        // sampler info is stored outside of textures so only access texture info
        let active = unsafe { gl.is_texture(*texture) };

        let target = match resource.ty {
            TextureType::Texture2D(_) => GL::TEXTURE_2D,
            TextureType::TextureCubeMap(_) => GL::TEXTURE_2D_ARRAY,
            TextureType::Texture3D(_) => GL::TEXTURE_3D,
            TextureType::Texture2DArray(_) => GL::TEXTURE_CUBE_MAP,
        };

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
}

impl<'a, GLContext: HasContext> Drop for Texture<'a, GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_texture(self.texture) };
    }
}

