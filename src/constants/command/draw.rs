use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StencilFunc {
    Never,
    Less,
    Equal,
    Lequal,
    Greater,
    Notequal,
    Gequal,
    #[default]
    Always,
}

impl From<StencilFunc> for u32 {
    fn from(value: StencilFunc) -> Self {
        match value {
            StencilFunc::Never => GL::NEVER,
            StencilFunc::Less => GL::LESS,
            StencilFunc::Equal => GL::EQUAL,
            StencilFunc::Lequal => GL::LEQUAL,
            StencilFunc::Greater => GL::GREATER,
            StencilFunc::Notequal => GL::NOTEQUAL,
            StencilFunc::Gequal => GL::GEQUAL,
            StencilFunc::Always => GL::ALWAYS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StencilOp {
    #[default]
    Keep,
    Zero,
    Replace,
    Increment,
    IncrementWrap,
    Decrement,
    DecrementWrap,
    Invert,
}

impl From<StencilOp> for u32 {
    fn from(value: StencilOp) -> Self {
        match value {
            StencilOp::Keep => GL::KEEP,
            StencilOp::Zero => GL::ZERO,
            StencilOp::Replace => GL::REPLACE,
            StencilOp::Increment => GL::INCR,
            StencilOp::IncrementWrap => GL::INCR_WRAP,
            StencilOp::Decrement => GL::DECR,
            StencilOp::DecrementWrap => GL::DECR_WRAP,
            StencilOp::Invert => GL::INVERT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DepthFunc {
    Never,
    #[default]
    Less,
    Equal,
    Lequal,
    Greater,
    Notequal,
    Gequal,
    Always,
}

impl From<DepthFunc> for u32 {
    fn from(value: DepthFunc) -> Self {
        match value {
            DepthFunc::Never => GL::NEVER,
            DepthFunc::Less => GL::LESS,
            DepthFunc::Equal => GL::EQUAL,
            DepthFunc::Lequal => GL::LEQUAL,
            DepthFunc::Greater => GL::GREATER,
            DepthFunc::Notequal => GL::NOTEQUAL,
            DepthFunc::Gequal => GL::GEQUAL,
            DepthFunc::Always => GL::ALWAYS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FrontFace {
    Clockwise,
    #[default]
    CounterClockwise,
}

impl From<FrontFace> for u32 {
    fn from(value: FrontFace) -> Self {
        match value {
            FrontFace::Clockwise => GL::CW,
            FrontFace::CounterClockwise => GL::CCW,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CullFaceMode {
    Front,
    #[default]
    Back,
    FrontAndBack,
}

impl From<CullFaceMode> for u32 {
    fn from(value: CullFaceMode) -> Self {
        match value {
            CullFaceMode::Front => GL::FRONT,
            CullFaceMode::Back => GL::BACK,
            CullFaceMode::FrontAndBack => GL::FRONT_AND_BACK,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DrawMode {
    Points,
    LineStrip,
    LineLoop,
    Lines,
    TriangleStrip,
    TriangleFan,
    #[default]
    Triangles,
}

impl From<DrawMode> for u32 {
    fn from(value: DrawMode) -> Self {
        match value {
            DrawMode::Points => GL::POINTS,
            DrawMode::LineStrip => GL::LINE_STRIP,
            DrawMode::LineLoop => GL::LINE_LOOP,
            DrawMode::Lines => GL::LINES,
            DrawMode::TriangleStrip => GL::TRIANGLE_STRIP,
            DrawMode::TriangleFan => GL::TRIANGLE_FAN,
            DrawMode::Triangles => GL::TRIANGLES,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendEquation {
    #[default]
    FuncAdd,
    FuncSubtract,
    FuncReverseSubtract,
    Min,
    Max,
}

impl From<BlendEquation> for u32 {
    fn from(value: BlendEquation) -> Self {
        match value {
            BlendEquation::FuncAdd => GL::FUNC_ADD,
            BlendEquation::FuncSubtract => GL::FUNC_SUBTRACT,
            BlendEquation::FuncReverseSubtract => GL::FUNC_REVERSE_SUBTRACT,
            BlendEquation::Min => GL::MIN,
            BlendEquation::Max => GL::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendFactor {
    Zero,
    #[default]
    One,
    SrcColor,
    OneMinusSrcColor,
    DstColor,
    OneMinusDstColor,
    SrcAlpha,
    OneMinusSrcAlpha,
    DstAlpha,
    OneMinusDstAlpha,
    ConstantColor,
    OneMinusConstantColor,
    ConstantAlpha,
    OneMinusConstantAlpha,
    SrcAlphaSaturate,
}

impl From<BlendFactor> for u32 {
    fn from(value: BlendFactor) -> Self {
        match value {
            BlendFactor::Zero => GL::ZERO,
            BlendFactor::One => GL::ONE,
            BlendFactor::SrcColor => GL::SRC_COLOR,
            BlendFactor::OneMinusSrcColor => GL::ONE_MINUS_SRC_COLOR,
            BlendFactor::DstColor => GL::DST_COLOR,
            BlendFactor::OneMinusDstColor => GL::ONE_MINUS_DST_COLOR,
            BlendFactor::SrcAlpha => GL::SRC_ALPHA,
            BlendFactor::OneMinusSrcAlpha => GL::ONE_MINUS_SRC_ALPHA,
            BlendFactor::DstAlpha => GL::DST_ALPHA,
            BlendFactor::OneMinusDstAlpha => GL::ONE_MINUS_DST_ALPHA,
            BlendFactor::ConstantColor => GL::CONSTANT_COLOR,
            BlendFactor::OneMinusConstantColor => GL::ONE_MINUS_CONSTANT_COLOR,
            BlendFactor::ConstantAlpha => GL::CONSTANT_ALPHA,
            BlendFactor::OneMinusConstantAlpha => GL::ONE_MINUS_CONSTANT_ALPHA,
            BlendFactor::SrcAlphaSaturate => GL::SRC_ALPHA_SATURATE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttributeBindingFloatType {
    Byte,
    Short,
    UnsignedByte,
    UnsignedShort,
    #[default]
    Float,
    HalfFloat,
    Int,
    UnsignedInt,
    Int2101010Rev,
    UnsignedInt2101010Rev,
}

impl From<AttributeBindingFloatType> for u32 {
    fn from(value: AttributeBindingFloatType) -> Self {
        match value {
            AttributeBindingFloatType::Byte => GL::BYTE,
            AttributeBindingFloatType::Short => GL::SHORT,
            AttributeBindingFloatType::UnsignedByte => GL::UNSIGNED_BYTE,
            AttributeBindingFloatType::UnsignedShort => GL::UNSIGNED_SHORT,
            AttributeBindingFloatType::Float => GL::FLOAT,
            AttributeBindingFloatType::HalfFloat => GL::HALF_FLOAT,
            AttributeBindingFloatType::Int => GL::INT,
            AttributeBindingFloatType::UnsignedInt => GL::UNSIGNED_INT,
            AttributeBindingFloatType::Int2101010Rev => GL::INT_2_10_10_10_REV,
            AttributeBindingFloatType::UnsignedInt2101010Rev => GL::UNSIGNED_INT_2_10_10_10_REV,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttributeBindingIntType {
    Byte,
    Short,
    #[default]
    Int,
}

impl From<AttributeBindingIntType> for u32 {
    fn from(value: AttributeBindingIntType) -> Self {
        match value {
            AttributeBindingIntType::Byte => GL::BYTE,
            AttributeBindingIntType::Short => GL::SHORT,
            AttributeBindingIntType::Int => GL::INT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttributeBindingUintType {
    Byte,
    Short,
    #[default]
    Int,
}

impl From<AttributeBindingUintType> for u32 {
    fn from(value: AttributeBindingUintType) -> Self {
        match value {
            AttributeBindingUintType::Byte => GL::UNSIGNED_BYTE,
            AttributeBindingUintType::Short => GL::UNSIGNED_SHORT,
            AttributeBindingUintType::Int => GL::UNSIGNED_INT,
        }
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ElementType {
    Byte,
    #[default]
    Short,
    Int,
}

impl From<ElementType> for u32 {
    fn from(value: ElementType) -> Self {
        match value {
            ElementType::Byte => GL::UNSIGNED_BYTE,
            ElementType::Short => GL::UNSIGNED_SHORT,
            ElementType::Int => GL::UNSIGNED_INT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DrawTransformFeedbackMode {
    Points,
    Lines,
    #[default]
    Triangles,
}

impl From<DrawTransformFeedbackMode> for u32 {
    fn from(value: DrawTransformFeedbackMode) -> Self {
        match value {
            DrawTransformFeedbackMode::Points => GL::POINTS,
            DrawTransformFeedbackMode::Lines => GL::LINES,
            DrawTransformFeedbackMode::Triangles => GL::TRIANGLES,
        }
    }
}
