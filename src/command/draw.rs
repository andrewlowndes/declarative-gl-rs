use std::{collections::{HashMap, HashSet}, sync::LazyLock};
use glow::{self as GL, HasContext};
use crate::{buffer::Buffer, framebuffer::Framebuffer, localarray::LocalArray, shader::{ActiveUniformType, Shader, TransformFeedbackBufferMode}, texture::{Texture, TextureType}, utils::DisposableStack};

type Error = Box<dyn std::error::Error>;

#[derive(Debug, Clone, PartialEq)]
pub struct PolygonOffsetFill {
    pub factor: f32,
    pub units: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SampleCoverage {
    pub value: f32,
    pub invert: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScissorTest {
    pub x: i32,
    pub y: i32,
    pub width: isize,
    pub height: isize,
}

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

#[derive(Debug, Clone, PartialEq)]
pub struct StencilFace {
    pub func: StencilFunc,
    pub r#ref: i32,
    pub mask: u32,
    pub fail: StencilOp,
    pub zfail: StencilOp,
    pub zpass: StencilOp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StencilTest {
    pub front: StencilFace,
    pub back: StencilFace,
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

#[derive(Debug, Clone, PartialEq)]
pub struct DepthTest {
    pub func: DepthFunc,
    pub zNear: f32,
    pub zFar: f32,
    pub mask: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: isize,
    pub height: isize,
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

#[derive(Debug, Clone, PartialEq)]
pub struct BlendFunction {
    pub src: BlendFactor,
    pub dst: BlendFactor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlendMask {
    pub r: bool,
    pub g: bool,
    pub b: bool,
    pub a: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Blend {
    pub mask: BlendMask,
    pub equation: BlendEquation,
    pub equationAlpha: BlendEquation,
    pub func: BlendFunction,
    pub funcAlpha: BlendFunction,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramebufferDrawBuffer {
    pub draw: bool,
    pub blend: Option<Blend>,
    pub invalidate: Option<bool>, // attachment will be invalidated after rendering
}

#[derive(Debug, Clone, PartialEq)]
pub struct UniformLocalArray {
    pub value: Option<LocalArray>,
    pub srcOffset: Option<u32>,
    pub srcLength: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UniformMatrix {
    pub value: Option<LocalArray>,
    pub transpose: bool,
    pub srcOffset: Option<u32>,
    pub srcLength: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct UniformSampler<'a, GLContext: HasContext> {
    pub sampler: Sampler,
    pub value: Option<Texture<'a, GLContext>>,
}

pub const UNIFORM_SAMPLER_TYPES: LazyLock<HashSet<ActiveUniformType>> = LazyLock::new(|| {
    HashSet::from([
        ActiveUniformType::SAMPLER_2D,
        ActiveUniformType::SAMPLER_2D_SHADOW,
        ActiveUniformType::SAMPLER_2D_ARRAY,
        ActiveUniformType::SAMPLER_2D_ARRAY_SHADOW,
        ActiveUniformType::SAMPLER_3D,
        ActiveUniformType::SAMPLER_CUBE,
        ActiveUniformType::SAMPLER_CUBE_SHADOW,
        ActiveUniformType::INT_SAMPLER_2D,
        ActiveUniformType::INT_SAMPLER_2D_ARRAY,
        ActiveUniformType::INT_SAMPLER_3D,
        ActiveUniformType::INT_SAMPLER_CUBE,
        ActiveUniformType::UNSIGNED_INT_SAMPLER_2D,
        ActiveUniformType::UNSIGNED_INT_SAMPLER_2D_ARRAY,
        ActiveUniformType::UNSIGNED_INT_SAMPLER_3D,
        ActiveUniformType::UNSIGNED_INT_SAMPLER_CUBE,
    ])
});

#[derive(Debug, Clone)]
pub enum UniformBinding<'a, GLContext: HasContext> {
    LocalArray(UniformLocalArray),
    Matrix(UniformMatrix),
    Sampler(UniformSampler<'a, GLContext>),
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

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBindingDataFloat {
    pub datatype: AttributeBindingFloatType,
    pub default: Option<Vec<u8>>,
    pub normalized: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBindingDataInt {
    pub datatype: AttributeBindingIntType,
    pub default: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBindingDataUint {
    pub datatype: AttributeBindingUintType,
    pub default: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeBindingData {
    Float(AttributeBindingDataFloat),
    Int(AttributeBindingDataInt),
    Uint(AttributeBindingDataUint),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBinding<'a, GLContext: HasContext> {
    pub buffer: Option<Buffer<'a, GLContext>>,
    pub size: u32,
    pub data: AttributeBindingData,
    pub stride: isize,
    pub offset: i32,
    pub divisor: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UniformBlockBinding<'a, GLContext: HasContext> {
    pub buffer: Option<Buffer<'a, GLContext>>,
    pub offset: i32,
    pub size: isize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransformFeedbackVaryingsBinding<'a, GLContext: HasContext> {
    pub buffer: Option<Buffer<'a, GLContext>>,
    pub offset: Option<i32>,
    pub size: isize,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Sampler {
    pub compareFunc: Option<TextureCompareFunc>,
    pub compareMode: Option<TextureCompareMode>,
    pub magFilter: SamplerMagFilter,
    pub minFilter: SamplerMinFilter,
    pub maxLod: Option<f32>,
    pub minLod: Option<f32>,
    pub wrapR: TextureWrap,
    pub wrapS: TextureWrap,
    pub wrapT: TextureWrap,
    pub maxAnisotropy: Option<f32>,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Element<'a, GLContext: HasContext> {
    pub buffer: Option<Buffer<'a, GLContext>>,
    pub ty: ElementType,
    pub start: Option<u32>,
    pub end: Option<u32>,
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

#[derive(Debug, Clone, PartialEq)]
pub enum DrawTransformFeedbackVaryings<'a, GLContext: HasContext> {
    Separate(HashMap<String, TransformFeedbackVaryingsBinding<'a, GLContext>>),
    Interleaved(TransformFeedbackVaryingsBinding<'a, GLContext>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DrawTransformFeedback<'a, GLContext: HasContext> {
    pub mode: DrawTransformFeedbackMode,
    pub varyings: DrawTransformFeedbackVaryings<'a, GLContext>,
}

#[derive(Debug, Clone)]
pub struct DrawRasterize<'a, GLContext: HasContext> {
    pub framebuffer: Option<Framebuffer<'a, GLContext>>,
    pub drawBuffers: Option<Vec<FramebufferDrawBuffer>>,

    pub cullFace: Option<CullFaceMode>,
    pub dither: Option<bool>,
    pub polygonOffsetFill: Option<PolygonOffsetFill>,
    pub sampleCoverage: Option<SampleCoverage>,
    pub scissorTest: Option<ScissorTest>,
    pub stencilTest: Option<StencilTest>,
    pub depthTest: Option<DepthTest>,
    pub sampleAlphaToCoverage: Option<bool>,
    pub viewport: Option<Viewport>,
    pub frontFace: Option<FrontFace>,
}

#[derive(Debug, Clone)]
pub struct CreateDraw<'a, GLContext: HasContext> {
    pub mode: DrawMode,
    pub element: Option<Element<'a, GLContext>>,
    pub count: isize,
    pub offset: Option<u32>,
    pub instanceCount: Option<isize>, // only applicable where a range is not specified

    pub program: Option<Shader<'a, GLContext>>,
    pub uniforms: HashMap<String, UniformBinding<'a, GLContext>>,
    pub uniformBlocks: HashMap<String, UniformBlockBinding<'a, GLContext>>,
    pub transformFeedback: Option<DrawTransformFeedback<'a, GLContext>>,
    pub attributes: HashMap<String, AttributeBinding<'a, GLContext>>,

    pub rasterize: Option<DrawRasterize<'a, GLContext>>,
}

#[derive(Debug, Clone)]
pub struct Draw<'a, GLContext: HasContext> {
    gl: &'a GLContext,

    // these depends heavily on the program so we will rebuild them whenever the program is changed
    pub samplers: HashMap<String, GLContext::Sampler>,
    pub vertexArrayObject: GLContext::VertexArray, // groups all of the attributes so we can just do one call at runtime
    pub transformFeedback: Option<GLContext::TransformFeedback>,

    pub resource: CreateDraw<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Draw<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateDraw<'a, GLContext>) -> Result<Self, Error> {
        let mut cleanup = DisposableStack::new();

        let mut samplers = HashMap::<String, GLContext::Sampler>::new();

        let mut transformFeedback: Option<GLContext::TransformFeedback> = None;

        let vertexArrayObject = unsafe { gl.create_vertex_array()? };

        unsafe { gl.bind_vertex_array(Some(vertexArrayObject)); }

        cleanup.defer(|| {
            unsafe { gl.bind_vertex_array(None); }
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None); }
            unsafe { gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, None); }
        });

        if let Some(program) = &resource.program {
            for (name, activeUniform) in &program.activeUniforms {
                // create a sampler for the uniform if it is a texture
                let uniformResource = resource.uniforms.get(name).ok_or_else(|| format!("Could not obtain uniform resource for '{name}'"))?;

                if UNIFORM_SAMPLER_TYPES.contains(&activeUniform.ty) {
                    // check that the resource provided matches the expected type
                    let UniformBinding::Sampler(samplerResource) = uniformResource else {
                        Err(format!("Need a sampler to be provided for the uniform '{name}'"))?
                    };

                    let sampler = unsafe { gl.create_sampler()? };

                    // TODO: only effective with multiple levels (mipmaps)
                    if let Some(maxLod) = &samplerResource.sampler.maxLod {
                        unsafe { gl.sampler_parameter_f32(sampler, GL::TEXTURE_MAX_LOD, *maxLod); }
                    }

                    if let Some(minLod) = &samplerResource.sampler.minLod {
                        unsafe { gl.sampler_parameter_f32(sampler, GL::TEXTURE_MIN_LOD, *minLod); }
                    }

                    // TODO: compare functions only have effect with depth textures
                    if let Some(compareFunc) = samplerResource.sampler.compareFunc {
                        unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_COMPARE_FUNC, u32::from(compareFunc) as i32); }
                    }

                    if let Some(compareMode) = samplerResource.sampler.compareMode {
                        unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_COMPARE_MODE, u32::from(compareMode) as i32); }
                    }
                    
                    // if the minFilter requires a mipmap and one is not specified then error
                    if (SAMPLER_MIPMAP_MIN_FILTERS.contains(&samplerResource.sampler.minFilter)) {
                        if let Some(texture) = &samplerResource.value {
                            let num_levels = match &texture.resource.ty {
                                TextureType::Texture2D(tex) => tex.base.levels.len(),
                                TextureType::TextureCubeMap(tex) => {
                                    [
                                        tex.negativeX.levels.len(),
                                        tex.negativeY.levels.len(),
                                        tex.negativeZ.levels.len(),
                                        tex.positiveX.levels.len(),
                                        tex.positiveY.levels.len(),
                                        tex.positiveZ.levels.len(),
                                    ].into_iter().min().unwrap_or_default()
                                },
                                TextureType::Texture3D(tex) => tex.base.levels.len(),
                                TextureType::Texture2DArray(tex) => tex.base.levels.len(),
                            };

                            if (texture.resource.generate_mipmap.is_none() && num_levels < 2) {
                                Err("Trying to use sampler with minification filter for a mipmap but the texture does not have a mipmap")?;
                            }
                        }
                    }

                    unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_MAG_FILTER, u32::from(samplerResource.sampler.magFilter) as i32); }
                    unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_MIN_FILTER, u32::from(samplerResource.sampler.minFilter) as i32); }
                    unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_WRAP_R, u32::from(samplerResource.sampler.wrapR) as i32); }
                    unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_WRAP_S, u32::from(samplerResource.sampler.wrapS) as i32); }
                    unsafe { gl.sampler_parameter_i32(sampler, GL::TEXTURE_WRAP_T, u32::from(samplerResource.sampler.wrapT) as i32); }

                    if let Some(maxAnisotropy) = samplerResource.sampler.maxAnisotropy {
                        unsafe { gl.sampler_parameter_f32(sampler, GL::TEXTURE_MAX_ANISOTROPY_EXT, maxAnisotropy); }
                    }

                    samplers.insert(name.to_string(), sampler);
                }
            }

            if program.activeTransformFeedback.len() > 0 {
                transformFeedback = unsafe { Some(gl.create_transform_feedback()?) };

                unsafe { gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, transformFeedback) };

                cleanup.defer(|| {
                    unsafe { gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, None); }
                });

                let Some(transform_feedback_resource) = &resource.transformFeedback else {
                    Err("No transform feedbacks varyings defined")?
                };

                let Some(program_transform_feedback) = &program.resource.transform_feedback else {
                    Err("Transform feedback config not present in shader program")?
                };

                // the buffers we bind for the varyings differ based on if the mode is interleaved or separate
                // since there are small limits on separate using interleaved is probably more useful
                // for interleaved we just allocate one buffer
                if program_transform_feedback.buffer_mode == TransformFeedbackBufferMode::SeparateAttribs {
                    let DrawTransformFeedbackVaryings::Separate(varyings_bindings) = &transform_feedback_resource.varyings else {
                        Err("Expected separate attributes but they were interleaved in the bindings")?
                    };

                    for (name, varying) in &program.activeTransformFeedback {
                        let varyingResource = varyings_bindings.get(name).ok_or_else(|| format!("Could not obtain transform feedback varying resource for '{name}'"))?;

                        let buffer = varyingResource.buffer.as_ref().map(|buffer| buffer.buffer);
                        unsafe { gl.bind_buffer_range(GL::TRANSFORM_FEEDBACK_BUFFER, varying.index, buffer, varyingResource.offset.unwrap_or_default(), varyingResource.size as i32); }
                    }
                } else {
                    let DrawTransformFeedbackVaryings::Interleaved(varyings_bindings) = &transform_feedback_resource.varyings else {
                        Err("Expected interleaved attributes but they were seperate in the bindings")?
                    };
                    
                    let buffer = varyings_bindings.buffer.as_ref().map(|buffer| buffer.buffer);
                    unsafe { gl.bind_buffer_range(GL::TRANSFORM_FEEDBACK_BUFFER, 0, buffer, varyings_bindings.offset.unwrap_or_default(), varyings_bindings.size as i32); }
                }
            }

            for (name, activeAttribute) in &program.activeAttributes {
                let attribResource = resource.attributes.get(name).ok_or_else(|| format!("Could not obtain attrib resource for '{name}'"))?;

                let runtimeBuffer = attribResource.buffer.as_ref().map(|buffer| buffer.buffer);
                unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, runtimeBuffer); }

                if (attribResource.enabled) {
                    unsafe { gl.enable_vertex_attrib_array(activeAttribute.location); }
                } else {
                    unsafe { gl.disable_vertex_attrib_array(activeAttribute.location); }
                }

                // use integer variant if specified
                match &attribResource.data {
                    AttributeBindingData::Float(data) => {
                        unsafe { gl.vertex_attrib_pointer_f32(activeAttribute.location, attribResource.size as i32, u32::from(data.datatype), data.normalized.unwrap_or_default(), attribResource.stride as i32, attribResource.offset); }
                    },
                    AttributeBindingData::Int(data) => {
                        unsafe { gl.vertex_attrib_pointer_i32(activeAttribute.location, attribResource.size as i32, u32::from(data.datatype), attribResource.stride as i32, attribResource.offset); }
                    },
                    AttributeBindingData::Uint(data) => {
                        unsafe { gl.vertex_attrib_pointer_i32(activeAttribute.location, attribResource.size as i32, u32::from(data.datatype), attribResource.stride as i32, attribResource.offset); }
                    },
                }
    
                unsafe { gl.vertex_attrib_divisor(activeAttribute.location, attribResource.divisor); }
            }
        }

        // associate the element buffer to the VAO
        let element_buffer = resource.element.as_ref().and_then(|element| element.buffer.as_ref()).map(|buffer| buffer.buffer);
        unsafe { gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, element_buffer); }

        Ok(Self { gl, vertexArrayObject, samplers, transformFeedback, resource })
    }

    pub fn run(&self) {
        /*
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        if (command.rasterize !== undefined) {
            gl.disable(GL::RASTERIZER_DISCARD);

            let rasterize = command.rasterize;

            if (rasterize.dither) {
                gl.enable(GL::DITHER);
            } else {
                gl.disable(GL::DITHER);
            }

            if (rasterize.cullFace !== undefined) {
                gl.enable(GL::CULL_FACE);
                gl.cullFace(rasterize.cullFace);
            } else {
                gl.disable(GL::CULL_FACE);
            }

            if (rasterize.polygonOffsetFill !== undefined) {
                gl.enable(GL::POLYGON_OFFSET_FILL);
                gl.polygonOffset(rasterize.polygonOffsetFill.factor, rasterize.polygonOffsetFill.units);
            } else {
                gl.disable(GL::POLYGON_OFFSET_FILL);
            }

            if (rasterize.sampleCoverage !== undefined) {
                gl.enable(GL::SAMPLE_COVERAGE);
                gl.sampleCoverage(rasterize.sampleCoverage.value, rasterize.sampleCoverage.invert);
            } else {
                gl.disable(GL::SAMPLE_COVERAGE);
            }

            if (rasterize.scissorTest !== undefined) {
                let scissor = rasterize.scissorTest;

                gl.enable(GL::SCISSOR_TEST);
                gl.scissor(scissor.x, scissor.y, scissor.width, scissor.height);
            } else {
                gl.disable(GL::SCISSOR_TEST);
            }

            if (rasterize.stencilTest !== undefined) {
                let { front, back } = rasterize.stencilTest;

                gl.enable(GL::STENCIL_TEST);
                gl.stencilFuncSeparate(GL::FRONT, front.func, front.ref, front.mask);
                gl.stencilOpSeparate(GL::FRONT, front.fail, front.zfail, front.zpass);
                gl.stencilFuncSeparate(GL::BACK, back.func, back.ref, back.mask);
                gl.stencilOpSeparate(GL::BACK, back.fail, back.zfail, back.zpass);
            } else {
                gl.disable(GL::STENCIL_TEST);
            }

            if (rasterize.sampleAlphaToCoverage) {
                gl.enable(GL::SAMPLE_ALPHA_TO_COVERAGE);
            } else {
                gl.disable(GL::SAMPLE_ALPHA_TO_COVERAGE);
            }

            if (rasterize.depthTest) {
                let depth = rasterize.depthTest;
        
                gl.enable(GL::DEPTH_TEST);
                gl.depthFunc(depth.func);
                gl.depthMask(depth.mask);
                gl.depthRange(depth.zNear, depth.zFar);
            } else {
                gl.disable(GL::DEPTH_TEST);
            }
            
            //gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
            let viewport = rasterize.viewport ?? { x: 0, y: 0, width: gl.drawingBufferWidth, height: gl.drawingBufferHeight };
            gl.viewport(viewport.x, viewport.y, viewport.width, viewport.height);

            gl.frontFace(rasterize.frontFace ?? GL::CCW);

            let framebuffer = rasterize.framebuffer !== undefined ? runtime.getFramebuffer(rasterize.framebuffer).framebuffer : None;
            gl.bindFramebuffer(GL::DRAW_FRAMEBUFFER, framebuffer);

            cleanup.defer(|| {
                gl.bindFramebuffer(GL::DRAW_FRAMEBUFFER, None);
            });

            let drawBuffers: Vec<DrawBuffer> = [];
            
            // for the default framebuffer only consider the first
            if (rasterize.framebuffer === undefined) {
                if (rasterize.drawBuffers === undefined || rasterize.drawBuffers[0].draw) {
                    drawBuffers.push(GL::BACK);
                } else {
                    drawBuffers.push(GL::NONE);
                }

            } else if (rasterize.drawBuffers !== undefined) {
                // otherwise go through each color draw buffer and enable / setup the blending
                for (const [drawBufferIndex, drawBuffer] of rasterize.drawBuffers.entries()) {
                    if (drawBuffer.draw) {
                        drawBuffers.push(DRAW_BUFFERS[drawBufferIndex]);
                    } else {
                        drawBuffers.push(GL::NONE);
                    }
                    
                    if (drawBuffer.blend !== undefined) {
                        oesDrawBuffersIndexed.enableiOES(gl.BLEND, drawBufferIndex);
                        oesDrawBuffersIndexed.blendEquationSeparateiOES(drawBufferIndex, drawBuffer.blend.equation, drawBuffer.blend.equationAlpha);
                        oesDrawBuffersIndexed.blendFuncSeparateiOES(drawBufferIndex, drawBuffer.blend.func.src, drawBuffer.blend.func.dst, drawBuffer.blend.funcAlpha.src, drawBuffer.blend.funcAlpha.dst);
                        oesDrawBuffersIndexed.colorMaskiOES(drawBufferIndex, drawBuffer.blend.mask.r, drawBuffer.blend.mask.g, drawBuffer.blend.mask.b, drawBuffer.blend.mask.a);
                    } else {
                        oesDrawBuffersIndexed.disableiOES(gl.BLEND, drawBufferIndex);
                    }
                }
            } else {
                drawBuffers.push(GL::COLOR_ATTACHMENT0);
            }

            gl.drawBuffers(drawBuffers);
        } else {
            gl.enable(GL::RASTERIZER_DISCARD);
        }

        let runtimeProgram = runtime.getProgram(command.program);
        gl.useProgram(runtimeProgram.program);

        // need to specify vertex defaults at render time since they are not stored in the VAO
        for (let [name, activeAttribute] of runtimeProgram.activeAttributes.entries()) {
            let attribResource = command.attributes?.[name];

            if (attribResource === undefined) {
                throw new Error(`Could not find attribute resource for '${name}'`);
            }

            match attribResource.data.type {
                'float' => {
                    if (attribResource.data.default !== undefined) {
                        match attribResource.size {
                            1 => {
                                gl.vertexAttrib1fv(activeAttribute.location, attribResource.data.default);
                                
                            }
                            2 => {
                                gl.vertexAttrib2fv(activeAttribute.location, attribResource.data.default);
                                
                            }
                            3 => {
                                gl.vertexAttrib3fv(activeAttribute.location, attribResource.data.default);
                                
                            }
                            4 => {
                                gl.vertexAttrib4fv(activeAttribute.location, attribResource.data.default);
                                
                            }
                            
                        }
                    }

                    
                }
                'int' => {
                    if (attribResource.data.default !== undefined) {
                        gl.vertexAttribI4iv(activeAttribute.location, attribResource.data.default);
                    }

                    
                }
                'uint' => {
                    if (attribResource.data.default !== undefined) {
                        gl.vertexAttribI4uiv(activeAttribute.location, attribResource.data.default);
                    }

                    
                }
                
            }
        }

        gl.bindVertexArray(runtimeCommand.vertexArrayObject);

        cleanup.defer(|| {
            gl.bindVertexArray(None);
        });

        // update uniforms at runtime
        let texture_number = 0; // increment as we associate textures for a shader

        for (const [name, activeUniform] of runtimeProgram.activeUniforms) {
            let uniformLocation = activeUniform.location;
            let uniform = command.uniforms?.[name];

            if (uniform === undefined) {
                throw new Error(`Could not find uniform for '${name}'`);
            }

            match activeUniform.type {
                GL::FLOAT => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform1fv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_VEC2 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform2fv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_VEC3 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform3fv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                } 
                GL::FLOAT_VEC4 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform4fv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::INT => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform1iv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::INT_VEC2 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform2iv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::INT_VEC3 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform3iv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::INT_VEC4 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform4iv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::UNSIGNED_INT => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform1uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::UNSIGNED_INT_VEC2 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform2uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::UNSIGNED_INT_VEC3 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform3uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::UNSIGNED_INT_VEC4 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform4uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::BOOL => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform1uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::BOOL_VEC2 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform2uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::BOOL_VEC3 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform3uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::BOOL_VEC4 => {
                    if (uniform.type !== 'local_array') throw new Error(`Expected local array for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniform4uiv(uniformLocation, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT2 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix2fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT3 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix3fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT4 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix4fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT2x3 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix2x3fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT2x4 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix2x4fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT3x2 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix3x2fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT3x4 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix3x4fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT4x2 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix4x2fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::FLOAT_MAT4x3 => {
                    if (uniform.type !== 'matrix') throw new Error(`Expected matrix for uniform ${name}`);
                    let localArray = resources.getLocalArray(uniform.value);

                    gl.uniformMatrix4x3fv(uniformLocation, uniform.transpose, localArray.data, uniform.srcOffset, uniform.srcLength);
                    
                }
                GL::SAMPLER_2D =>
                GL::SAMPLER_2D_SHADOW =>
                GL::SAMPLER_2D_ARRAY =>
                GL::SAMPLER_2D_ARRAY_SHADOW =>
                GL::SAMPLER_3D =>
                GL::SAMPLER_CUBE =>
                GL::SAMPLER_CUBE_SHADOW =>
                GL::INT_SAMPLER_2D =>
                GL::INT_SAMPLER_2D_ARRAY =>
                GL::INT_SAMPLER_3D =>
                GL::INT_SAMPLER_CUBE =>
                GL::UNSIGNED_INT_SAMPLER_2D =>
                GL::UNSIGNED_INT_SAMPLER_2D_ARRAY =>
                GL::UNSIGNED_INT_SAMPLER_3D =>
                GL::UNSIGNED_INT_SAMPLER_CUBE => {
                    if (uniform.type !== 'sampler') throw new Error(`Expected sampler for uniform ${name}`);

                    let textureResource = resources.getTexture(uniform.value);
                    let runtimeTexture = runtime.getTexture(uniform.value);
                    let runtimeSampler = runtimeCommand.samplers.get(name);

                    /*
                    if (runtimeSampler === undefined) {
                        throw new Error(`No sampler found for uniform '${name}'`);
                    }
                    */

                    gl.activeTexture(TEXTURE_UNITS[texture_number]);

                    match textureResource.type {
                        "texture2D" => {
                            gl.bindTexture(GL::TEXTURE_2D, runtimeTexture.texture);
                            cleanup.defer(|| {
                                gl.bindTexture(GL::TEXTURE_2D, None);
                            });
                            
                        }
                        "textureCubemap" =>{
                            gl.bindTexture(GL::TEXTURE_CUBE_MAP, runtimeTexture.texture);
                            cleanup.defer(|| {
                            gl.bindTexture(GL::TEXTURE_CUBE_MAP, None);
                            });
                            
                        }
                        "texture3D" =>{
                            gl.bindTexture(GL::TEXTURE_3D, runtimeTexture.texture);
                            cleanup.defer(|| {
                                gl.bindTexture(GL::TEXTURE_3D, None);
                            });
                            
                        }
                        "texture2DArray" =>{
                            gl.bindTexture(GL::TEXTURE_2D_ARRAY, runtimeTexture.texture);
                            cleanup.defer(|| {
                                gl.bindTexture(GL::TEXTURE_2D_ARRAY, None);
                            });
                            
                        }
                        
                    }

                    if (runtimeSampler !== undefined) {
                        gl.bindSampler(texture_number, runtimeSampler);
                        cleanup.defer(|| {
                            gl.bindSampler(texture_number, None);
                        });
                    }

                    gl.uniform1i(uniformLocation, texture_number);

                    texture_number += 1;

                    
                }
                
            }
        }

        if (command.uniformBlocks !== undefined) {
            for (const [name, uniformBlock] of Object.entries(command.uniformBlocks)) {
                let activeUniformBlock = runtimeProgram.activeUniformBlocks.get(name);

                if (activeUniformBlock === undefined) {
                    throw new Error(`Could not find uniform buffer for '${name}'`);
                }

                // TODO: should update the buffer too with local array data if it is the source

                let runtimeBuffer = runtime.getBuffer(uniformBlock.buffer);
                gl.bindBufferRange(GL::UNIFORM_BUFFER, activeUniformBlock.index, runtimeBuffer.buffer, uniformBlock.offset, uniformBlock.size);
            }
        }

        if (runtimeCommand.transformFeedback !== undefined && command.transformFeedback !== undefined) {
            gl.bindTransformFeedback(GL::TRANSFORM_FEEDBACK, runtimeCommand.transformFeedback);
            gl.beginTransformFeedback(command.transformFeedback.mode);
            
            cleanup.defer(|| {
                gl.endTransformFeedback();
                gl.bindTransformFeedback(GL::TRANSFORM_FEEDBACK, None);
            });
        }

        if (command.element !== undefined) {
            // draw elements since there is an element array buffer specified (assigned in the vertex array objects)
            if (command.element.start !== undefined && command.element.end !== undefined) {
                gl.drawRangeElements(command.mode, command.element.start, command.element.end, command.count, command.element.type, command.offset ?? 0);
            } else {
                gl.drawElementsInstanced(command.mode, command.count, command.element.type, command.offset ?? 0, command.instanceCount ?? 1);
            }
        } else {
            gl.drawArraysInstanced(command.mode, command.offset ?? 0, command.count, command.instanceCount ?? 1);
        }
        */
    }
}

impl<'a, GLContext: HasContext> Drop for Draw<'a, GLContext> {
    fn drop(&mut self) {
        let Self { gl, samplers, vertexArrayObject, transformFeedback, .. } = self;

        for (_, sampler) in samplers.drain() {
            unsafe { gl.delete_sampler(sampler) };
        }
        
        unsafe { gl.delete_vertex_array(*vertexArrayObject) };

        if let Some(transformFeedback) = transformFeedback {
            unsafe { gl.delete_transform_feedback(*transformFeedback) };
        }
    }
}
