use std::{collections::{HashMap, HashSet}, sync::LazyLock};
use glow::{self as GL, HasContext};
use crate::{buffer::Buffer, framebuffer::{ColorAttachmentName, DrawBuffer, Framebuffer, DRAW_BUFFERS}, localarray::LocalArray, shader::{ActiveUniformType, Shader, TransformFeedbackBufferMode}, texture::{Texture, TextureType, TEXTURE_UNITS}, utils::{read_value, BoxedError, DisposableStack, ReadValue}};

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
    pub width: i32,
    pub height: i32,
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
    pub width: i32,
    pub height: i32,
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


pub struct UniformLocalArray {
    pub value: Option<Box<dyn ReadValue<LocalArray, Error = BoxedError>>>,
    //pub srcOffset: Option<u32>,
    //pub srcLength: Option<u32>,
}


pub struct UniformMatrix {
    pub value: Option<Box<dyn ReadValue<LocalArray, Error = BoxedError>>>,
    pub transpose: bool,
    //pub srcOffset: Option<u32>,
    //pub srcLength: Option<u32>,
}


pub struct UniformSampler<'a, GLContext: HasContext> {
    pub sampler: Sampler,
    pub value: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError>>>,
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
    pub default: Option<Vec<f32>>,
    pub normalized: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBindingDataInt {
    pub datatype: AttributeBindingIntType,
    pub default: Option<[i32; 4]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBindingDataUint {
    pub datatype: AttributeBindingUintType,
    pub default: Option<[u32; 4]>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeBindingData {
    Float(AttributeBindingDataFloat),
    Int(AttributeBindingDataInt),
    Uint(AttributeBindingDataUint),
}


pub struct AttributeBinding<'a, GLContext: HasContext> {
    pub buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    pub size: u32,
    pub data: AttributeBindingData,
    pub stride: isize,
    pub offset: i32,
    pub divisor: u32,
    pub enabled: bool,
}


pub struct UniformBlockBinding<'a, GLContext: HasContext> {
    pub buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    pub offset: i32,
    pub size: i32,
}


pub struct TransformFeedbackVaryingsBinding<'a, GLContext: HasContext> {
    pub buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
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


pub struct Element<'a, GLContext: HasContext> {
    pub buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    pub ty: ElementType,
    //pub start: Option<u32>,
    //pub end: Option<u32>,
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


pub enum DrawTransformFeedbackVaryings<'a, GLContext: HasContext> {
    Separate(HashMap<String, TransformFeedbackVaryingsBinding<'a, GLContext>>),
    Interleaved(TransformFeedbackVaryingsBinding<'a, GLContext>),
}


pub struct DrawTransformFeedback<'a, GLContext: HasContext> {
    pub mode: DrawTransformFeedbackMode,
    pub varyings: DrawTransformFeedbackVaryings<'a, GLContext>,
}


pub struct DrawRasterize<'a, GLContext: HasContext> {
    pub framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    pub drawBuffers: Option<Vec<FramebufferDrawBuffer>>,

    pub cullFace: Option<CullFaceMode>,
    pub dither: Option<bool>,
    pub polygonOffsetFill: Option<PolygonOffsetFill>,
    pub sampleCoverage: Option<SampleCoverage>,
    pub scissorTest: Option<ScissorTest>,
    pub stencilTest: Option<StencilTest>,
    pub depthTest: Option<DepthTest>,
    pub sampleAlphaToCoverage: Option<bool>,
    pub viewport: Viewport,
    pub frontFace: Option<FrontFace>,
}


pub struct CreateDraw<'a, GLContext: HasContext> {
    pub mode: DrawMode,
    pub element: Option<Element<'a, GLContext>>,
    pub count: i32,
    pub offset: Option<i32>,
    pub instanceCount: Option<i32>, // only applicable where a range is not specified

    pub program: Option<Box<dyn ReadValue<Shader<'a, GLContext>, Error = BoxedError>>>,
    pub uniforms: HashMap<String, UniformBinding<'a, GLContext>>,
    pub uniformBlocks: HashMap<String, UniformBlockBinding<'a, GLContext>>,
    pub transformFeedback: Option<DrawTransformFeedback<'a, GLContext>>,
    pub attributes: HashMap<String, AttributeBinding<'a, GLContext>>,

    pub rasterize: Option<DrawRasterize<'a, GLContext>>,
}


pub struct Draw<'a, GLContext: HasContext> {
    gl: &'a GLContext,

    // these depends heavily on the program so we will rebuild them whenever the program is changed
    pub samplers: HashMap<String, GLContext::Sampler>,
    pub vertexArrayObject: GLContext::VertexArray, // groups all of the attributes so we can just do one call at runtime
    pub transformFeedback: Option<GLContext::TransformFeedback>,

    pub resource: CreateDraw<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Draw<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateDraw<'a, GLContext>) -> Result<Self, BoxedError> {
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
            read_value(program, |program| {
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
                                read_value(texture, |texture| {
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

                                    Ok(())
                                })?;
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

                            if let Some(buffer) = varyingResource.buffer.as_ref() {
                                read_value(buffer, |buffer| {
                                    unsafe { gl.bind_buffer_range(GL::TRANSFORM_FEEDBACK_BUFFER, varying.index, Some(buffer.buffer), varyingResource.offset.unwrap_or_default(), varyingResource.size as i32); }

                                    Ok(())
                                })?;
                            } else {
                                unsafe { gl.bind_buffer_range(GL::TRANSFORM_FEEDBACK_BUFFER, varying.index, None, varyingResource.offset.unwrap_or_default(), varyingResource.size as i32); }                                
                            }
                        }
                    } else {
                        let DrawTransformFeedbackVaryings::Interleaved(varyings_bindings) = &transform_feedback_resource.varyings else {
                            Err("Expected interleaved attributes but they were seperate in the bindings")?
                        };
                        
                        if let Some(buffer) = varyings_bindings.buffer.as_ref() {
                            read_value(buffer, |buffer| {
                                unsafe { gl.bind_buffer_range(GL::TRANSFORM_FEEDBACK_BUFFER, 0, Some(buffer.buffer), varyings_bindings.offset.unwrap_or_default(), varyings_bindings.size as i32); }
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.bind_buffer_range(GL::TRANSFORM_FEEDBACK_BUFFER, 0, None, varyings_bindings.offset.unwrap_or_default(), varyings_bindings.size as i32); }
                        }
                    }
                }

                for (name, activeAttribute) in &program.activeAttributes {
                    let attribResource = resource.attributes.get(name).ok_or_else(|| format!("Could not obtain attrib resource for '{name}'"))?;

                    if let Some(buffer) = attribResource.buffer.as_ref() {
                        read_value(buffer, |buffer| {
                            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer)); }
                            Ok(())
                        })?;
                    } else {
                        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None); }
                    }
                    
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

                Ok(())
            })?;
        }

        // associate the element buffer to the VAO
        if let Some(element_buffer) = resource.element.as_ref().and_then(|element| element.buffer.as_ref()) {
            read_value(element_buffer, |element_buffer| {
                unsafe { gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(element_buffer.buffer)); }
                Ok(())
            })?;
        } else {
            unsafe { gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, None); }
        }

        Ok(Self { gl, vertexArrayObject, samplers, transformFeedback, resource })
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
        let resource = &mut self.resource;
        let mut cleanup = DisposableStack::new();

        if let Some(rasterize) = &resource.rasterize {
            // only pay a price when using something - once the state is changed it is changed back after the function is complete to revert the state
            if rasterize.dither == Some(false) {
                // dithering is true by default
                unsafe { gl.disable(GL::DITHER); }

                cleanup.defer(|| {
                    unsafe { gl.enable(GL::DITHER); }
                });
            }

            if let Some(cullFace) = rasterize.cullFace {
                unsafe { gl.enable(GL::CULL_FACE); }
                unsafe { gl.cull_face(cullFace.into()); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::CULL_FACE); }
                });
            }

            if let Some(polygonOffsetFill) = &rasterize.polygonOffsetFill {
                unsafe { gl.enable(GL::POLYGON_OFFSET_FILL); }
                unsafe { gl.polygon_offset(polygonOffsetFill.factor, polygonOffsetFill.units); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::POLYGON_OFFSET_FILL); }
                });
            }

            if let Some(sampleCoverage) = &rasterize.sampleCoverage {
                unsafe { gl.enable(GL::SAMPLE_COVERAGE); }
                unsafe { gl.sample_coverage(sampleCoverage.value, sampleCoverage.invert); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::SAMPLE_COVERAGE); }
                });
            }

            if let Some(scissor) = &rasterize.scissorTest {
                unsafe { gl.enable(GL::SCISSOR_TEST); }
                unsafe { gl.scissor(scissor.x, scissor.y, scissor.width, scissor.height); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::SCISSOR_TEST); }
                });
            }

            if let Some(StencilTest { front, back }) = &rasterize.stencilTest {
                unsafe { gl.enable(GL::STENCIL_TEST); }
                unsafe { gl.stencil_func_separate(GL::FRONT, front.func.into(), front.r#ref, front.mask); }
                unsafe { gl.stencil_op_separate(GL::FRONT, front.fail.into(), front.zfail.into(), front.zpass.into()); }
                unsafe { gl.stencil_func_separate(GL::BACK, back.func.into(), back.r#ref, back.mask); }
                unsafe { gl.stencil_op_separate(GL::BACK, back.fail.into(), back.zfail.into(), back.zpass.into()); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::STENCIL_TEST); }
                });
            }

            if rasterize.sampleAlphaToCoverage == Some(true) {
                unsafe { gl.enable(GL::SAMPLE_ALPHA_TO_COVERAGE); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::SAMPLE_ALPHA_TO_COVERAGE); }
                });
            }

            if let Some(depth) = &rasterize.depthTest {        
                unsafe { gl.enable(GL::DEPTH_TEST); }
                unsafe { gl.depth_func(depth.func.into()); }
                unsafe { gl.depth_mask(depth.mask); }
                unsafe { gl.depth_range_f32(depth.zNear, depth.zFar); }

                cleanup.defer(|| {
                    unsafe { gl.disable(GL::DEPTH_TEST); }
                });
            }
            
            //gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
            unsafe { gl.viewport(rasterize.viewport.x, rasterize.viewport.y, rasterize.viewport.width, rasterize.viewport.height); }

            if let Some(frontFace) = rasterize.frontFace && frontFace != FrontFace::CCW {
                unsafe { gl.front_face(frontFace.into()); }
                
                cleanup.defer(|| {
                    unsafe { gl.front_face(GL::CCW); }
                });
            }

            let mut drawBuffers = Vec::<DrawBuffer>::new();
            
            // for the default framebuffer only consider the first
            if let Some(framebuffer) = &rasterize.framebuffer {
                if let Some(framebuffer) = rasterize.framebuffer.as_ref() {
                    read_value(framebuffer, |framebuffer| {
                        unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(framebuffer.framebuffer)); }
                        Ok(())
                    })?;

                    cleanup.defer(|| {
                        unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None); }
                    });
                } else {
                    unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None); }
                }

                if rasterize.drawBuffers.is_none() || rasterize.drawBuffers.as_ref().and_then(|drawBuffers| drawBuffers.first()).is_some_and(|drawBuffer| drawBuffer.draw) {
                    drawBuffers.push(DrawBuffer::BACK);
                } else {
                    drawBuffers.push(DrawBuffer::NONE);
                }
            } else {
                unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None); }

                if let Some(framebuffer_drawBuffers) = &rasterize.drawBuffers {
                    // otherwise go through each color draw buffer and enable / setup the blending
                    for (index, drawBuffer) in framebuffer_drawBuffers.iter().enumerate() {
                        if (drawBuffer.draw) {
                            drawBuffers.push(DrawBuffer::Color(DRAW_BUFFERS[index]));
                        } else {
                            drawBuffers.push(DrawBuffer::NONE);
                        }
                        
                        if let Some(blend) = &drawBuffer.blend {
                            let drawBufferIndex = index as u32;

                            unsafe { gl.enable_draw_buffer(GL::BLEND, drawBufferIndex); }
                            unsafe { gl.blend_equation_separate_draw_buffer(drawBufferIndex, blend.equation.into(), blend.equationAlpha.into()); }
                            unsafe { gl.blend_func_separate_draw_buffer(drawBufferIndex, blend.func.src.into(), blend.func.dst.into(), blend.funcAlpha.src.into(), blend.funcAlpha.dst.into()); }
                            unsafe { gl.color_mask_draw_buffer(drawBufferIndex, blend.mask.r, blend.mask.g, blend.mask.b, blend.mask.a); }

                            cleanup.defer(move || {
                                unsafe { gl.disable_draw_buffer(GL::BLEND, drawBufferIndex); }
                            });
                        }
                    }
                } else {
                    drawBuffers.push(DrawBuffer::Color(ColorAttachmentName::COLOR_ATTACHMENT0));
                }
            }

            unsafe { gl.draw_buffers(&drawBuffers.into_iter().map(Into::into).collect::<Vec<_>>()); }
        } else {
            unsafe { gl.enable(GL::RASTERIZER_DISCARD); }

            cleanup.defer(|| {
                unsafe { gl.disable(GL::RASTERIZER_DISCARD); }
            });
        }

        let Some(shader) = &resource.program else {
            return Ok(());
        };

        read_value(shader, |shader| {
            // need a program set to render anything so skip if there is not one selected
            unsafe { gl.use_program(Some(shader.program)); }

            // need to specify vertex defaults at render time since they are not stored in the VAO
            for (name, activeAttribute) in &shader.activeAttributes {
                let attribResource = resource.attributes.get(name).ok_or_else(|| format!("Could not find attribute resource for '{name}'"))?;

                match &attribResource.data {
                    AttributeBindingData::Float(val) => {
                        if let Some(default_val) = &val.default {
                            match attribResource.size {
                                1 => {
                                    unsafe { gl.vertex_attrib_1_f32_slice(activeAttribute.location, default_val.as_slice()); }
                                }
                                2 => {
                                    unsafe { gl.vertex_attrib_2_f32_slice(activeAttribute.location, default_val); }
                                }
                                3 => {
                                    unsafe { gl.vertex_attrib_3_f32_slice(activeAttribute.location, default_val); }
                                }
                                4 => {
                                    unsafe { gl.vertex_attrib_4_f32_slice(activeAttribute.location, default_val); }
                                }
                                other => {
                                    Err(format!("Attribute resource size must be 1-4 only, received '{other}'"))?
                                }
                            }
                        }
                    }
                    AttributeBindingData::Int(val) => {
                        if let Some([x, y, z, w]) = val.default {
                            unsafe { gl.vertex_attrib_4_i32(activeAttribute.location, x, y, z, w); }
                        }
                    }
                    AttributeBindingData::Uint(val) => {
                        if let Some([x, y, z, w]) = val.default {
                            unsafe { gl.vertex_attrib_4_u32(activeAttribute.location, x, y, z, w); }
                        }
                    }
                }
            }

            unsafe { gl.bind_vertex_array(Some(self.vertexArrayObject)); }

            cleanup.defer(|| {
                unsafe { gl.bind_vertex_array(None); }
            });

            // update uniforms at runtime
            let mut texture_number = 0; // increment as we associate textures for a shader
        
            for (name, activeUniform) in &shader.activeUniforms {
                let uniformLocation = &activeUniform.location;
                let uniform = resource.uniforms.get(name).ok_or_else(|| format!("Could not find uniform for '{name}'"))?;

                match (activeUniform.ty, uniform) {
                    (ActiveUniformType::FLOAT, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Float32(value) = &localArray else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 1 {
                                    Err(format!("Float array should be of size 1 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_1_f32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_1_f32_slice(Some(uniformLocation), &[0.0]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_VEC2, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Float32(value) = &localArray else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 2 {
                                    Err(format!("Float array should be of size 2 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_2_f32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_2_f32_slice(Some(uniformLocation), &[0.0; 2]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_VEC3, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Float32(value) = &localArray else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 3 {
                                    Err(format!("Float array should be of size 3 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_3_f32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_3_f32_slice(Some(uniformLocation), &[0.0; 3]); }
                        }
                    } 
                    (ActiveUniformType::FLOAT_VEC4, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Float32(value) = &localArray else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 4 {
                                    Err(format!("Float array should be of size 4 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_4_f32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_4_f32_slice(Some(uniformLocation), &[0.0; 4]); }
                        }
                    }
                    (ActiveUniformType::INT, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Int32(value) = &localArray else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() != 1 {
                                    Err(format!("Int array should be of size 1 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_1_i32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_1_i32_slice(Some(uniformLocation), &[0]); }
                        }
                    }
                    (ActiveUniformType::INT_VEC2, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Int32(value) = &localArray else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() != 2 {
                                    Err(format!("Int array should be of size 2 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_2_i32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_2_i32_slice(Some(uniformLocation), &[0; 2]); }
                        }
                    }
                    (ActiveUniformType::INT_VEC3, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Int32(value) = &localArray else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() != 3 {
                                    Err(format!("Int array should be of size 3 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_3_i32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_3_i32_slice(Some(uniformLocation), &[0; 3]); }
                        }
                    }
                    (ActiveUniformType::INT_VEC4, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Int32(value) = &localArray else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() != 4 {
                                    Err(format!("Int array should be of size 4 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_4_i32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_4_i32_slice(Some(uniformLocation), &[0; 4]); }
                        }
                    }
                    (ActiveUniformType::BOOL | ActiveUniformType::UNSIGNED_INT, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Uint32(value) = &localArray else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() != 1 {
                                    Err(format!("Uint array should be of size 1 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_1_u32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_1_u32_slice(Some(uniformLocation), &[0]); }
                        }
                    }
                    (ActiveUniformType::BOOL_VEC2 | ActiveUniformType::UNSIGNED_INT_VEC2, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Uint32(value) = &localArray else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() != 2 {
                                    Err(format!("Uint array should be of size 2 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_2_u32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_2_u32_slice(Some(uniformLocation), &[0; 2]); }
                        }
                    }
                    (ActiveUniformType::BOOL_VEC3 | ActiveUniformType::UNSIGNED_INT_VEC3, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Uint32(value) = &localArray else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() != 3 {
                                    Err(format!("Uint array should be of size 1 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_3_u32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_3_u32_slice(Some(uniformLocation), &[0; 3]); }
                        }
                    }
                    (ActiveUniformType::BOOL_VEC4 | ActiveUniformType::UNSIGNED_INT_VEC4, UniformBinding::LocalArray(localArray)) => {
                        if let Some(localArray) = localArray.value.as_ref() {
                            read_value(localArray, |localArray| {
                                let LocalArray::Uint32(value) = &localArray else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() != 4 {
                                    Err(format!("Uint array should be of size 4 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_4_u32_slice(Some(uniformLocation), &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_4_u32_slice(Some(uniformLocation), &[0; 4]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT2, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 4 {
                                    Err(format!("Float array should be of size 4 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_2_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_2_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 4]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT3, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 9 {
                                    Err(format!("Float array should be of size 9 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_3_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_3_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 9]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT4, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 16 {
                                    Err(format!("Float array should be of size 16 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_4_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_4_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 16]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT2x3, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 6 {
                                    Err(format!("Float array should be of size 6 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_2x3_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_2x3_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 6]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT2x4, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 8 {
                                    Err(format!("Float array should be of size 8 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_2x4_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_2x4_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 8]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT3x2, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 6 {
                                    Err(format!("Float array should be of size 6 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_3x2_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_3x2_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 6]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT3x4, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 12 {
                                    Err(format!("Float array should be of size 12 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_3x4_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_3x4_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 12]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT4x2, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 8 {
                                    Err(format!("Float array should be of size 8 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_4x2_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_4x2_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 8]); }
                        }
                    }
                    (ActiveUniformType::FLOAT_MAT4x3, UniformBinding::Matrix(matrix)) => {
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() != 12 {
                                    Err(format!("Float array should be of size 12 for uniform {name}"))?
                                }

                                unsafe { gl.uniform_matrix_4x3_f32_slice(Some(uniformLocation), matrix.transpose, &value); }
                                
                                Ok(())
                            })?;
                        } else {
                            unsafe { gl.uniform_matrix_4x3_f32_slice(Some(uniformLocation), matrix.transpose, &[0.0; 12]); }
                        }
                    }
                    (ActiveUniformType::SAMPLER_2D |
                    ActiveUniformType::SAMPLER_2D_SHADOW |
                    ActiveUniformType::SAMPLER_2D_ARRAY |
                    ActiveUniformType::SAMPLER_2D_ARRAY_SHADOW |
                    ActiveUniformType::SAMPLER_3D |
                    ActiveUniformType::SAMPLER_CUBE |
                    ActiveUniformType::SAMPLER_CUBE_SHADOW |
                    ActiveUniformType::INT_SAMPLER_2D |
                    ActiveUniformType::INT_SAMPLER_2D_ARRAY |
                    ActiveUniformType::INT_SAMPLER_3D |
                    ActiveUniformType::INT_SAMPLER_CUBE |
                    ActiveUniformType::UNSIGNED_INT_SAMPLER_2D |
                    ActiveUniformType::UNSIGNED_INT_SAMPLER_2D_ARRAY |
                    ActiveUniformType::UNSIGNED_INT_SAMPLER_3D |
                    ActiveUniformType::UNSIGNED_INT_SAMPLER_CUBE, UniformBinding::Sampler(sampler)) => {
                        let texture_unit = *TEXTURE_UNITS.get(texture_number as usize).ok_or_else(|| format!("Invalid texture unit: {texture_number}"))?;
                        
                        // if there is no associated texture then we don't need to do anything with the sampler
                        let Some(texture) = &sampler.value else {
                            break;
                        };

                        unsafe { gl.active_texture(texture_unit); }

                        read_value(texture, |texture| {
                            let target = texture.resource.ty.target();

                            unsafe { gl.bind_texture(target, Some(texture.texture)); }

                            cleanup.defer(move || {
                                unsafe { gl.bind_texture(target, None); }
                            });

                            Ok(())
                        })?;

                        let Some(sampler) = self.samplers.get(name) else {
                            Err(format!("Missing sampler for uniform '{name}'"))?
                        };

                        unsafe { gl.bind_sampler(texture_number, Some(*sampler)); }

                        cleanup.defer(move || {
                            unsafe { gl.bind_sampler(texture_number, None); }
                        });

                        unsafe { gl.uniform_1_i32(Some(uniformLocation), texture_number as i32); }

                        texture_number += 1;
                    }
                    _ => {
                        Err(format!("Incorrect value type provided for uniform {name}"))?
                    }
                }
            }

            for (name, uniformBlock) in &resource.uniformBlocks {
                let activeUniformBlock = shader.activeUniformBlocks.get(name).ok_or_else(|| format!("Could not find uniform buffer for '{name}'"))?;

                if let Some(buffer) = uniformBlock.buffer.as_ref() {
                    read_value(buffer, |buffer| {        
                        // TODO: should update the buffer too with local array data if it is the source
                        unsafe { gl.bind_buffer_range(GL::UNIFORM_BUFFER, activeUniformBlock.index, Some(buffer.buffer), uniformBlock.offset, uniformBlock.size); }
                        Ok(())
                    })?;
                } else {
                    unsafe { gl.bind_buffer_range(GL::UNIFORM_BUFFER, activeUniformBlock.index, None, uniformBlock.offset, uniformBlock.size); }
                }
            }

            Ok(())
        })?;

        if let (Some(transform_feedback), Some(tf_resource)) = (self.transformFeedback, &resource.transformFeedback) {
            unsafe { gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, Some(transform_feedback)); }
            unsafe { gl.begin_transform_feedback(tf_resource.mode.into()); }
            
            cleanup.defer(|| {
                unsafe { gl.end_transform_feedback(); }
                unsafe { gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, None); }
            });
        }

        if let Some(element) = &resource.element {
            // draw elements since there is an element array buffer specified (assigned in the vertex array objects)
            /*if (resource.element.start !== undefined && resource.element.end !== undefined) {
                gl.drawRangeElements(resource.mode, resource.element.start, resource.element.end, resource.count, resource.element.type, resource.offset ?? 0);
            } else {*/
                unsafe { gl.draw_elements_instanced(resource.mode.into(), resource.count, element.ty.into(), resource.offset.unwrap_or_default(), resource.instanceCount.unwrap_or(1)); }
            //}
        } else {
            unsafe { gl.draw_arrays_instanced(resource.mode.into(), resource.offset.unwrap_or_default(), resource.count, resource.instanceCount.unwrap_or(1)); }
        }

        Ok(())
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
