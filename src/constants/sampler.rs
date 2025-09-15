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

impl From<u32> for SamplerMagFilter {
    fn from(value: u32) -> Self {
        match value {
            GL::LINEAR => SamplerMagFilter::Linear,
            GL::NEAREST => SamplerMagFilter::Nearest,
            _ => SamplerMagFilter::default(),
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

impl From<u32> for SamplerMinFilter {
    fn from(value: u32) -> Self {
        match value {
            GL::LINEAR => SamplerMinFilter::Linear,
            GL::NEAREST => SamplerMinFilter::Nearest,
            GL::NEAREST_MIPMAP_NEAREST => SamplerMinFilter::NearestMipmapNearest,
            GL::LINEAR_MIPMAP_NEAREST => SamplerMinFilter::LinearMipmapNearest,
            GL::NEAREST_MIPMAP_LINEAR => SamplerMinFilter::NearestMipmapLinear,
            GL::LINEAR_MIPMAP_LINEAR => SamplerMinFilter::LinearMipmapLinear,
            _ => SamplerMinFilter::default(),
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

impl From<u32> for SamplerWrap {
    fn from(value: u32) -> Self {
        match value {
            GL::REPEAT => SamplerWrap::Repeat,
            GL::CLAMP_TO_EDGE => SamplerWrap::ClampToEdge,
            GL::MIRRORED_REPEAT => SamplerWrap::MirroredRepeat,
            _ => SamplerWrap::default(),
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

impl From<u32> for SamplerCompareFunc {
    fn from(value: u32) -> Self {
        match value {
            GL::LEQUAL => SamplerCompareFunc::LessOrEqual,
            GL::GEQUAL => SamplerCompareFunc::GreaterOrEqual,
            GL::LESS => SamplerCompareFunc::Less,
            GL::GREATER => SamplerCompareFunc::Greater,
            GL::EQUAL => SamplerCompareFunc::Equal,
            GL::NOTEQUAL => SamplerCompareFunc::Notequal,
            GL::ALWAYS => SamplerCompareFunc::Always,
            GL::NEVER => SamplerCompareFunc::Never,
            _ => SamplerCompareFunc::default(),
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

impl From<u32> for SamplerCompareMode {
    fn from(value: u32) -> Self {
        match value {
            GL::NONE => SamplerCompareMode::None,
            GL::COMPARE_REF_TO_TEXTURE => SamplerCompareMode::CompareRefToTexture,
            _ => SamplerCompareMode::default(),
        }
    }
}
