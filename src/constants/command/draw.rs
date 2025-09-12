use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StencilFunc {
    NEVER,
    LESS,
    EQUAL,
    LEQUAL,
    GREATER,
    NOTEQUAL,
    GEQUAL,
    ALWAYS,
}

impl From<StencilFunc> for u32 {
    fn from(value: StencilFunc) -> Self {
        match value {
            StencilFunc::NEVER => GL::NEVER,
            StencilFunc::LESS => GL::LESS,
            StencilFunc::EQUAL => GL::EQUAL,
            StencilFunc::LEQUAL => GL::LEQUAL,
            StencilFunc::GREATER => GL::GREATER,
            StencilFunc::NOTEQUAL => GL::NOTEQUAL,
            StencilFunc::GEQUAL => GL::GEQUAL,
            StencilFunc::ALWAYS => GL::ALWAYS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StencilOp {
    KEEP,
    ZERO,
    REPLACE,
    INCR,
    INCR_WRAP,
    DECR,
    DECR_WRAP,
    INVERT,
}

impl From<StencilOp> for u32 {
    fn from(value: StencilOp) -> Self {
        match value {
            StencilOp::KEEP => GL::KEEP,
            StencilOp::ZERO => GL::ZERO,
            StencilOp::REPLACE => GL::REPLACE,
            StencilOp::INCR => GL::INCR,
            StencilOp::INCR_WRAP => GL::INCR_WRAP,
            StencilOp::DECR => GL::DECR,
            StencilOp::DECR_WRAP => GL::DECR_WRAP,
            StencilOp::INVERT => GL::INVERT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DepthFunc {
    NEVER,
    LESS,
    EQUAL,
    LEQUAL,
    GREATER,
    NOTEQUAL,
    GEQUAL,
    ALWAYS,
}

impl From<DepthFunc> for u32 {
    fn from(value: DepthFunc) -> Self {
        match value {
            DepthFunc::NEVER => GL::NEVER,
            DepthFunc::LESS => GL::LESS,
            DepthFunc::EQUAL => GL::EQUAL,
            DepthFunc::LEQUAL => GL::LEQUAL,
            DepthFunc::GREATER => GL::GREATER,
            DepthFunc::NOTEQUAL => GL::NOTEQUAL,
            DepthFunc::GEQUAL => GL::GEQUAL,
            DepthFunc::ALWAYS => GL::ALWAYS,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrontFace {
    CW,
    CCW,
}

impl From<FrontFace> for u32 {
    fn from(value: FrontFace) -> Self {
        match value {
            FrontFace::CW => GL::CW,
            FrontFace::CCW => GL::CCW,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CullFaceMode {
    FRONT,
    BACK,
    FRONT_AND_BACK,
}

impl From<CullFaceMode> for u32 {
    fn from(value: CullFaceMode) -> Self {
        match value {
            CullFaceMode::FRONT => GL::FRONT,
            CullFaceMode::BACK => GL::BACK,
            CullFaceMode::FRONT_AND_BACK => GL::FRONT_AND_BACK,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawMode {
    POINTS,
    LINE_STRIP,
    LINE_LOOP,
    LINES,
    TRIANGLE_STRIP,
    TRIANGLE_FAN,
    TRIANGLES,
}

impl From<DrawMode> for u32 {
    fn from(value: DrawMode) -> Self {
        match value {
            DrawMode::POINTS => GL::POINTS,
            DrawMode::LINE_STRIP => GL::LINE_STRIP,
            DrawMode::LINE_LOOP => GL::LINE_LOOP,
            DrawMode::LINES => GL::LINES,
            DrawMode::TRIANGLE_STRIP => GL::TRIANGLE_STRIP,
            DrawMode::TRIANGLE_FAN => GL::TRIANGLE_FAN,
            DrawMode::TRIANGLES => GL::TRIANGLES,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlendEquation {
    FUNC_ADD,
    FUNC_SUBTRACT,
    FUNC_REVERSE_SUBTRACT,
    MIN,
    MAX,
}

impl From<BlendEquation> for u32 {
    fn from(value: BlendEquation) -> Self {
        match value {
            BlendEquation::FUNC_ADD => GL::FUNC_ADD,
            BlendEquation::FUNC_SUBTRACT => GL::FUNC_SUBTRACT,
            BlendEquation::FUNC_REVERSE_SUBTRACT => GL::FUNC_REVERSE_SUBTRACT,
            BlendEquation::MIN => GL::MIN,
            BlendEquation::MAX => GL::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlendFactor {
    ZERO,
    ONE,
    SRC_COLOR,
    ONE_MINUS_SRC_COLOR,
    DST_COLOR,
    ONE_MINUS_DST_COLOR,
    SRC_ALPHA,
    ONE_MINUS_SRC_ALPHA,
    DST_ALPHA,
    ONE_MINUS_DST_ALPHA,
    CONSTANT_COLOR,
    ONE_MINUS_CONSTANT_COLOR,
    CONSTANT_ALPHA,
    ONE_MINUS_CONSTANT_ALPHA,
    SRC_ALPHA_SATURATE,
}

impl From<BlendFactor> for u32 {
    fn from(value: BlendFactor) -> Self {
        match value {
            BlendFactor::ZERO => GL::ZERO,
            BlendFactor::ONE => GL::ONE,
            BlendFactor::SRC_COLOR => GL::SRC_COLOR,
            BlendFactor::ONE_MINUS_SRC_COLOR => GL::ONE_MINUS_SRC_COLOR,
            BlendFactor::DST_COLOR => GL::DST_COLOR,
            BlendFactor::ONE_MINUS_DST_COLOR => GL::ONE_MINUS_DST_COLOR,
            BlendFactor::SRC_ALPHA => GL::SRC_ALPHA,
            BlendFactor::ONE_MINUS_SRC_ALPHA => GL::ONE_MINUS_SRC_ALPHA,
            BlendFactor::DST_ALPHA => GL::DST_ALPHA,
            BlendFactor::ONE_MINUS_DST_ALPHA => GL::ONE_MINUS_DST_ALPHA,
            BlendFactor::CONSTANT_COLOR => GL::CONSTANT_COLOR,
            BlendFactor::ONE_MINUS_CONSTANT_COLOR => GL::ONE_MINUS_CONSTANT_COLOR,
            BlendFactor::CONSTANT_ALPHA => GL::CONSTANT_ALPHA,
            BlendFactor::ONE_MINUS_CONSTANT_ALPHA => GL::ONE_MINUS_CONSTANT_ALPHA,
            BlendFactor::SRC_ALPHA_SATURATE => GL::SRC_ALPHA_SATURATE,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeBindingFloatType {
    BYTE,
    SHORT,
    UNSIGNED_BYTE,
    UNSIGNED_SHORT,
    FLOAT,
    HALF_FLOAT,
    INT,
    UNSIGNED_INT,
    INT_2_10_10_10_REV,
    UNSIGNED_INT_2_10_10_10_REV,
}

impl From<AttributeBindingFloatType> for u32 {
    fn from(value: AttributeBindingFloatType) -> Self {
        match value {
            AttributeBindingFloatType::BYTE => GL::BYTE,
            AttributeBindingFloatType::SHORT => GL::SHORT,
            AttributeBindingFloatType::UNSIGNED_BYTE => GL::UNSIGNED_BYTE,
            AttributeBindingFloatType::UNSIGNED_SHORT => GL::UNSIGNED_SHORT,
            AttributeBindingFloatType::FLOAT => GL::FLOAT,
            AttributeBindingFloatType::HALF_FLOAT => GL::HALF_FLOAT,
            AttributeBindingFloatType::INT => GL::INT,
            AttributeBindingFloatType::UNSIGNED_INT => GL::UNSIGNED_INT,
            AttributeBindingFloatType::INT_2_10_10_10_REV => GL::INT_2_10_10_10_REV,
            AttributeBindingFloatType::UNSIGNED_INT_2_10_10_10_REV => GL::UNSIGNED_INT_2_10_10_10_REV,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeBindingIntType {
    BYTE,
    SHORT,
    INT,
}

impl From<AttributeBindingIntType> for u32 {
    fn from(value: AttributeBindingIntType) -> Self {
        match value {
            AttributeBindingIntType::BYTE => GL::BYTE,
            AttributeBindingIntType::SHORT => GL::SHORT,
            AttributeBindingIntType::INT => GL::INT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeBindingUintType {
    UNSIGNED_BYTE,
    UNSIGNED_SHORT,
    UNSIGNED_INT,
}

impl From<AttributeBindingUintType> for u32 {
    fn from(value: AttributeBindingUintType) -> Self {
        match value {
            AttributeBindingUintType::UNSIGNED_BYTE => GL::UNSIGNED_BYTE,
            AttributeBindingUintType::UNSIGNED_SHORT => GL::UNSIGNED_SHORT,
            AttributeBindingUintType::UNSIGNED_INT => GL::UNSIGNED_INT,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SamplerMagFilter {
    LINEAR,
    NEAREST,
}

impl From<SamplerMagFilter> for u32 {
    fn from(value: SamplerMagFilter) -> Self {
        match value {
            SamplerMagFilter::LINEAR => GL::LINEAR,
            SamplerMagFilter::NEAREST => GL::NEAREST,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SamplerMinFilter {
    LINEAR,
    NEAREST,
    NEAREST_MIPMAP_NEAREST,
    LINEAR_MIPMAP_NEAREST,
    NEAREST_MIPMAP_LINEAR,
    LINEAR_MIPMAP_LINEAR,
}

impl From<SamplerMinFilter> for u32 {
    fn from(value: SamplerMinFilter) -> Self {
        match value {
            SamplerMinFilter::LINEAR => GL::LINEAR,
            SamplerMinFilter::NEAREST => GL::NEAREST,
            SamplerMinFilter::NEAREST_MIPMAP_NEAREST => GL::NEAREST_MIPMAP_NEAREST,
            SamplerMinFilter::LINEAR_MIPMAP_NEAREST => GL::LINEAR_MIPMAP_NEAREST,
            SamplerMinFilter::NEAREST_MIPMAP_LINEAR => GL::NEAREST_MIPMAP_LINEAR,
            SamplerMinFilter::LINEAR_MIPMAP_LINEAR => GL::LINEAR_MIPMAP_LINEAR,
        }
    }
}

pub const SAMPLER_MIPMAP_MIN_FILTERS: &[SamplerMinFilter] = &[
    SamplerMinFilter::NEAREST_MIPMAP_NEAREST,
    SamplerMinFilter::LINEAR_MIPMAP_NEAREST,
    SamplerMinFilter::NEAREST_MIPMAP_LINEAR,
    SamplerMinFilter::LINEAR_MIPMAP_LINEAR,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureWrap {
    REPEAT,
    CLAMP_TO_EDGE,
    MIRRORED_REPEAT,
}

impl From<TextureWrap> for u32 {
    fn from(value: TextureWrap) -> Self {
        match value {
            TextureWrap::REPEAT => GL::REPEAT,
            TextureWrap::CLAMP_TO_EDGE => GL::CLAMP_TO_EDGE,
            TextureWrap::MIRRORED_REPEAT => GL::MIRRORED_REPEAT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureCompareFunc {
    LEQUAL,
    GEQUAL,
    LESS,
    GREATER,
    EQUAL,
    NOTEQUAL,
    ALWAYS,
    NEVER,
}

impl From<TextureCompareFunc> for u32 {
    fn from(value: TextureCompareFunc) -> Self {
        match value {
            TextureCompareFunc::LEQUAL => GL::LEQUAL,
            TextureCompareFunc::GEQUAL => GL::GEQUAL,
            TextureCompareFunc::LESS => GL::LESS,
            TextureCompareFunc::GREATER => GL::GREATER,
            TextureCompareFunc::EQUAL => GL::EQUAL,
            TextureCompareFunc::NOTEQUAL => GL::NOTEQUAL,
            TextureCompareFunc::ALWAYS => GL::ALWAYS,
            TextureCompareFunc::NEVER => GL::NEVER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureCompareMode {
    NONE,
    COMPARE_REF_TO_TEXTURE,
}

impl From<TextureCompareMode> for u32 {
    fn from(value: TextureCompareMode) -> Self {
        match value {
            TextureCompareMode::NONE => GL::NONE,
            TextureCompareMode::COMPARE_REF_TO_TEXTURE => GL::COMPARE_REF_TO_TEXTURE}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementType {
    UNSIGNED_BYTE,
    UNSIGNED_SHORT,
    UNSIGNED_INT,
}

impl From<ElementType> for u32 {
    fn from(value: ElementType) -> Self {
        match value {
            ElementType::UNSIGNED_BYTE => GL::UNSIGNED_BYTE,
            ElementType::UNSIGNED_SHORT => GL::UNSIGNED_SHORT,
            ElementType::UNSIGNED_INT => GL::UNSIGNED_INT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawTransformFeedbackMode {
    POINTS,
    LINES,
    TRIANGLES,
}

impl From<DrawTransformFeedbackMode> for u32 {
    fn from(value: DrawTransformFeedbackMode) -> Self {
        match value {
            DrawTransformFeedbackMode::POINTS => GL::POINTS,
            DrawTransformFeedbackMode::LINES => GL::LINES,
            DrawTransformFeedbackMode::TRIANGLES => GL::TRIANGLES,
        }
    }
}
