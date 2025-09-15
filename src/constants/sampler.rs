use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SamplerMagFilter {
    #[default]
    Linear,
    Nearest,
}

impl From<SamplerMagFilter> for u32 {
    fn from(value: SamplerMagFilter) -> Self {
        match value {
            SamplerMagFilter::Linear => GL::LINEAR,
            SamplerMagFilter::Nearest => GL::NEAREST,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SamplerMinFilter {
    Linear,
    Nearest,
    NearestMipmapNearest,
    LinearMipmapNearest,
    NearestMipmapLinear,
    #[default]
    LinearMipmapLinear,
}

impl From<SamplerMinFilter> for u32 {
    fn from(value: SamplerMinFilter) -> Self {
        match value {
            SamplerMinFilter::Linear => GL::LINEAR,
            SamplerMinFilter::Nearest => GL::NEAREST,
            SamplerMinFilter::NearestMipmapNearest => GL::NEAREST_MIPMAP_NEAREST,
            SamplerMinFilter::LinearMipmapNearest => GL::LINEAR_MIPMAP_NEAREST,
            SamplerMinFilter::NearestMipmapLinear => GL::NEAREST_MIPMAP_LINEAR,
            SamplerMinFilter::LinearMipmapLinear => GL::LINEAR_MIPMAP_LINEAR,
        }
    }
}

pub const SAMPLER_MIPMAP_MIN_FILTERS: &[SamplerMinFilter] = &[
    SamplerMinFilter::NearestMipmapNearest,
    SamplerMinFilter::LinearMipmapNearest,
    SamplerMinFilter::NearestMipmapLinear,
    SamplerMinFilter::LinearMipmapLinear,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SamplerWrap {
    #[default]
    Repeat,
    ClampToEdge,
    MirroredRepeat,
}

impl From<SamplerWrap> for u32 {
    fn from(value: SamplerWrap) -> Self {
        match value {
            SamplerWrap::Repeat => GL::REPEAT,
            SamplerWrap::ClampToEdge => GL::CLAMP_TO_EDGE,
            SamplerWrap::MirroredRepeat => GL::MIRRORED_REPEAT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SamplerCompareFunc {
    #[default]
    LessOrEqual,
    GreaterOrEqual,
    Less,
    Greater,
    Equal,
    Notequal,
    Always,
    Never,
}

impl From<SamplerCompareFunc> for u32 {
    fn from(value: SamplerCompareFunc) -> Self {
        match value {
            SamplerCompareFunc::LessOrEqual => GL::LEQUAL,
            SamplerCompareFunc::GreaterOrEqual => GL::GEQUAL,
            SamplerCompareFunc::Less => GL::LESS,
            SamplerCompareFunc::Greater => GL::GREATER,
            SamplerCompareFunc::Equal => GL::EQUAL,
            SamplerCompareFunc::Notequal => GL::NOTEQUAL,
            SamplerCompareFunc::Always => GL::ALWAYS,
            SamplerCompareFunc::Never => GL::NEVER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SamplerCompareMode {
    #[default]
    None,
    CompareRefToTexture,
}

impl From<SamplerCompareMode> for u32 {
    fn from(value: SamplerCompareMode) -> Self {
        match value {
            SamplerCompareMode::None => GL::NONE,
            SamplerCompareMode::CompareRefToTexture => GL::COMPARE_REF_TO_TEXTURE,
        }
    }
}
