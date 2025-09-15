use crate::{
    Resource,
    buffer::Buffer,
    constants::{
        ActiveUniformType, AttributeBindingFloatType, AttributeBindingIntType,
        AttributeBindingUintType, BlendEquation, BlendFactor, ColorAttachmentName, CullFaceMode,
        DRAW_BUFFERS, DepthFunc, DrawBuffer, DrawMode, DrawTransformFeedbackMode, ElementType,
        FrontFace, SAMPLER_MIPMAP_MIN_FILTERS, ShaderTransformFeedbackBufferMode, StencilFunc,
        StencilOp, TEXTURE_UNITS, UNIFORM_SAMPLER_TYPES,
    },
    framebuffer::Framebuffer,
    local_array::LocalArray,
    sampler::{CreateSampler, Sampler},
    shader::Shader,
    texture::{Texture, TextureType},
    transform_feedback::TransformFeedback,
    utils::{
        BoxedError, CloneField, DisposableStack, ReadField, WriteField, clone_value, read_value,
        write_value, zeros,
    },
    vertex_array::VertexArray,
};
use glow::{self as GL, HasContext};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PolygonOffsetFill {
    pub factor: f32,
    pub units: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SampleCoverage {
    pub value: f32,
    pub invert: bool,
}

#[derive(Default)]
pub struct ScissorTest<'a> {
    pub x: CloneField<'a, i32>,
    pub y: CloneField<'a, i32>,
    pub width: CloneField<'a, u32>,
    pub height: CloneField<'a, u32>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StencilFace {
    pub func: StencilFunc,
    pub r#ref: i32,
    pub mask: u32,
    pub fail: StencilOp,
    pub zfail: StencilOp,
    pub zpass: StencilOp,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StencilTest {
    pub front: StencilFace,
    pub back: StencilFace,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DepthTest {
    pub func: DepthFunc,
    pub z_near: f32,
    pub z_far: f32,
    pub mask: bool,
}

#[derive(Default)]
pub struct Viewport<'a> {
    pub x: CloneField<'a, i32>,
    pub y: CloneField<'a, i32>,
    pub width: CloneField<'a, u32>,
    pub height: CloneField<'a, u32>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlendFunction {
    pub src: BlendFactor,
    pub dst: BlendFactor,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlendMask {
    pub r: bool,
    pub g: bool,
    pub b: bool,
    pub a: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Blend {
    pub mask: BlendMask,
    pub equation: BlendEquation,
    pub equation_alpha: BlendEquation,
    pub func: BlendFunction,
    pub func_alpha: BlendFunction,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FramebufferDrawBuffer {
    pub draw: bool,
    pub blend: Option<Blend>,
    pub invalidate: Option<bool>, // attachment will be invalidated after rendering
}

#[derive(Default)]
pub struct UniformLocalArray<'a> {
    pub value: ReadField<'a, LocalArray>,
    //pub srcOffset: Option<u32>,
    //pub srcLength: Option<u32>,
}

#[derive(Default)]
pub struct UniformMatrix<'a> {
    pub value: ReadField<'a, LocalArray>,
    pub transpose: bool,
    //pub srcOffset: Option<u32>,
    //pub srcLength: Option<u32>,
}

pub struct UniformSampler<'a, GLContext: HasContext> {
    pub sampler: CreateSampler,
    pub value: WriteField<'a, Texture<'a, GLContext>>,
}

impl<'a, GLContext: HasContext> Default for UniformSampler<'a, GLContext> {
    fn default() -> Self {
        Self {
            sampler: Default::default(),
            value: Default::default(),
        }
    }
}

pub enum UniformBinding<'a, GLContext: HasContext> {
    LocalArray(UniformLocalArray<'a>),
    Matrix(UniformMatrix<'a>),
    Sampler(UniformSampler<'a, GLContext>),
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeBindingDataFloat {
    pub datatype: AttributeBindingFloatType,
    pub default: Option<Vec<f32>>,
    pub normalized: Option<bool>,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeBindingDataInt {
    pub datatype: AttributeBindingIntType,
    pub default: Option<[i32; 4]>,
}
#[derive(Default, Debug, Clone, PartialEq)]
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

impl Default for AttributeBindingData {
    fn default() -> Self {
        Self::Float(Default::default())
    }
}

pub struct AttributeBinding<'a, GLContext: HasContext> {
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub size: u32,
    pub data: AttributeBindingData,
    pub stride: isize,
    pub offset: i32,
    pub divisor: u32,
    pub enabled: bool,
}

impl<'a, GLContext: HasContext> Default for AttributeBinding<'a, GLContext> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            size: Default::default(),
            data: Default::default(),
            stride: Default::default(),
            offset: Default::default(),
            divisor: Default::default(),
            enabled: Default::default(),
        }
    }
}

pub struct UniformBlockBinding<'a, GLContext: HasContext> {
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub offset: i32,
    pub size: i32,
}

impl<'a, GLContext: HasContext> Default for UniformBlockBinding<'a, GLContext> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            offset: Default::default(),
            size: Default::default(),
        }
    }
}

pub struct TransformFeedbackVaryingsBinding<'a, GLContext: HasContext> {
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub offset: Option<i32>,
    pub size: isize,
}

impl<'a, GLContext: HasContext> Default for TransformFeedbackVaryingsBinding<'a, GLContext> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            offset: Default::default(),
            size: Default::default(),
        }
    }
}

pub struct Element<'a, GLContext: HasContext> {
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub ty: ElementType,
    //pub start: Option<u32>,
    //pub end: Option<u32>,
}

impl<'a, GLContext: HasContext> Default for Element<'a, GLContext> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            ty: Default::default(),
        }
    }
}

pub enum DrawTransformFeedbackVaryings<'a, GLContext: HasContext> {
    Separate(HashMap<String, TransformFeedbackVaryingsBinding<'a, GLContext>>),
    Interleaved(TransformFeedbackVaryingsBinding<'a, GLContext>),
}

impl<'a, GLContent: HasContext> Default for DrawTransformFeedbackVaryings<'a, GLContent> {
    fn default() -> Self {
        Self::Separate(Default::default())
    }
}

pub struct DrawTransformFeedback<'a, GLContext: HasContext> {
    pub mode: DrawTransformFeedbackMode,
    pub varyings: DrawTransformFeedbackVaryings<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Default for DrawTransformFeedback<'a, GLContext> {
    fn default() -> Self {
        Self {
            mode: Default::default(),
            varyings: Default::default(),
        }
    }
}

pub struct DrawRasterize<'a, GLContext: HasContext> {
    pub framebuffer: WriteField<'a, Framebuffer<'a, GLContext>>,
    pub draw_buffers: Option<Vec<FramebufferDrawBuffer>>,

    pub cull_face: Option<CullFaceMode>,
    pub dither: Option<bool>,
    pub polygon_offset_fill: Option<PolygonOffsetFill>,
    pub sample_coverage: Option<SampleCoverage>,
    pub scissor_test: Option<ScissorTest<'a>>,
    pub stencil_test: Option<StencilTest>,
    pub depth_test: Option<DepthTest>,
    pub sample_alpha_to_coverage: Option<bool>,
    pub viewport: Viewport<'a>,
    pub front_face: Option<FrontFace>,
}

impl<'a, GLContext: HasContext> Default for DrawRasterize<'a, GLContext> {
    fn default() -> Self {
        Self {
            framebuffer: Default::default(),
            draw_buffers: Default::default(),
            cull_face: Default::default(),
            dither: Default::default(),
            polygon_offset_fill: Default::default(),
            sample_coverage: Default::default(),
            scissor_test: Default::default(),
            stencil_test: Default::default(),
            depth_test: Default::default(),
            sample_alpha_to_coverage: Default::default(),
            viewport: Default::default(),
            front_face: Default::default(),
        }
    }
}

pub struct CreateDraw<'a, GLContext: HasContext> {
    pub mode: DrawMode,
    pub element: Option<Element<'a, GLContext>>,
    pub count: u32,
    pub offset: Option<u32>,
    pub instance_count: Option<u32>, // only applicable where a range is not specified

    pub program: ReadField<'a, Shader<GLContext>>,
    pub uniforms: HashMap<String, UniformBinding<'a, GLContext>>,
    pub uniform_blocks: HashMap<String, UniformBlockBinding<'a, GLContext>>,
    pub transform_feedback: Option<DrawTransformFeedback<'a, GLContext>>,
    pub attributes: HashMap<String, AttributeBinding<'a, GLContext>>,

    pub rasterize: Option<DrawRasterize<'a, GLContext>>,
}

impl<'a, GLContext: HasContext> Default for CreateDraw<'a, GLContext> {
    fn default() -> Self {
        Self {
            mode: Default::default(),
            element: Default::default(),
            count: Default::default(),
            offset: Default::default(),
            instance_count: Default::default(),
            program: Default::default(),
            uniforms: Default::default(),
            uniform_blocks: Default::default(),
            transform_feedback: Default::default(),
            attributes: Default::default(),
            rasterize: Default::default(),
        }
    }
}

pub struct Draw<'a, GLContext: HasContext> {
    // these depend heavily on the program so we will rebuild them whenever the program is changed
    samplers: HashMap<String, Sampler<GLContext>>,
    vertex_array_object: VertexArray<GLContext>, // groups all of the attributes so we can just do one call at runtime
    transform_feedback: Option<TransformFeedback<GLContext>>,

    pub resource: CreateDraw<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Draw<'a, GLContext> {
    pub fn new(
        gl: &GLContext,
        mut resource: CreateDraw<'a, GLContext>,
    ) -> Result<Self, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let mut samplers = HashMap::<String, Sampler<GLContext>>::new();

        let mut transform_feedback: Option<TransformFeedback<GLContext>> = None;

        let vertex_array_object = VertexArray::new(gl)?;

        unsafe {
            gl.bind_vertex_array(Some(vertex_array_object.vertex_array));
        }

        cleanup.defer(|| {
            unsafe {
                gl.bind_vertex_array(None);
            }
            unsafe {
                gl.bind_buffer(GL::ARRAY_BUFFER, None);
            }
            unsafe {
                gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, None);
            }
        });

        let uniform_sampler_types = &UNIFORM_SAMPLER_TYPES;

        if let Some(program) = &resource.program {
            read_value(program, |program| {
                for (name, active_uniform) in &program.active_uniforms {
                    // create a sampler for the uniform if it is a texture
                    let uniform_resource = resource
                        .uniforms
                        .get_mut(name)
                        .ok_or_else(|| format!("Could not obtain uniform resource for '{name}'"))?;

                    if uniform_sampler_types.contains(&active_uniform.ty) {
                        // check that the resource provided matches the expected type
                        let UniformBinding::Sampler(sampler_resource) = uniform_resource else {
                            Err(format!(
                                "Need a sampler to be provided for the uniform '{name}'"
                            ))?
                        };

                        // if the minFilter requires a mipmap and one is not specified then error
                        if SAMPLER_MIPMAP_MIN_FILTERS.contains(&sampler_resource.sampler.min_filter)
                            && let Some(texture) = &mut sampler_resource.value
                        {
                            write_value(texture, |texture| {
                                let num_levels = match &texture.resource.ty {
                                    TextureType::Texture2D(tex) => tex.base.levels.len(),
                                    TextureType::TextureCubeMap(tex) => [
                                        tex.negative_x.levels.len(),
                                        tex.negative_y.levels.len(),
                                        tex.negative_z.levels.len(),
                                        tex.positive_x.levels.len(),
                                        tex.positive_y.levels.len(),
                                        tex.positive_z.levels.len(),
                                    ]
                                    .into_iter()
                                    .min()
                                    .unwrap_or_default(),
                                    TextureType::Texture3D(tex) => tex.base.levels.len(),
                                    TextureType::Texture2DArray(tex) => tex.base.levels.len(),
                                };

                                if texture.resource.generate_mipmap.is_none() && num_levels < 2 {
                                    Err(
                                        "Trying to use sampler with minification filter for a mipmap but the texture does not have a mipmap",
                                    )?;
                                }

                                Ok(())
                            })?;
                        }

                        let sampler = Sampler::new(gl, sampler_resource.sampler.clone())?;

                        samplers.insert(name.to_string(), sampler);
                    }
                }

                if !program.active_transform_feedback.is_empty() {
                    let transform_feedback_obj = TransformFeedback::new(gl)?;

                    unsafe {
                        gl.bind_transform_feedback(
                            GL::TRANSFORM_FEEDBACK,
                            Some(transform_feedback_obj.transform_feedback),
                        );
                    };

                    transform_feedback = Some(transform_feedback_obj);

                    cleanup.defer(|| unsafe {
                        gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, None);
                    });

                    let Some(transform_feedback_resource) = &resource.transform_feedback else {
                        Err("No transform feedbacks varyings defined")?
                    };

                    let Some(program_transform_feedback) = &program.resource.transform_feedback
                    else {
                        Err("Transform feedback config not present in shader program")?
                    };

                    // the buffers we bind for the varyings differ based on if the mode is interleaved or separate
                    // since there are small limits on separate using interleaved is probably more useful
                    // for interleaved we just allocate one buffer
                    if program_transform_feedback.buffer_mode
                        == ShaderTransformFeedbackBufferMode::SeparateAttribs
                    {
                        let DrawTransformFeedbackVaryings::Separate(varyings_bindings) =
                            &transform_feedback_resource.varyings
                        else {
                            Err(
                                "Expected separate attributes but they were interleaved in the bindings",
                            )?
                        };

                        for (name, varying) in &program.active_transform_feedback {
                            let varying_resource = varyings_bindings.get(name).ok_or_else(|| format!("Could not obtain transform feedback varying resource for '{name}'"))?;

                            if let Some(buffer) = varying_resource.buffer.as_ref() {
                                read_value(buffer, |buffer| {
                                    unsafe {
                                        gl.bind_buffer_range(
                                            GL::TRANSFORM_FEEDBACK_BUFFER,
                                            varying.index,
                                            Some(buffer.buffer),
                                            varying_resource.offset.unwrap_or_default(),
                                            varying_resource.size as i32,
                                        );
                                    }

                                    Ok(())
                                })?;
                            } else {
                                unsafe {
                                    gl.bind_buffer_range(
                                        GL::TRANSFORM_FEEDBACK_BUFFER,
                                        varying.index,
                                        None,
                                        varying_resource.offset.unwrap_or_default(),
                                        varying_resource.size as i32,
                                    );
                                }
                            }
                        }
                    } else {
                        let DrawTransformFeedbackVaryings::Interleaved(varyings_bindings) =
                            &transform_feedback_resource.varyings
                        else {
                            Err(
                                "Expected interleaved attributes but they were seperate in the bindings",
                            )?
                        };

                        if let Some(buffer) = varyings_bindings.buffer.as_ref() {
                            read_value(buffer, |buffer| {
                                unsafe {
                                    gl.bind_buffer_range(
                                        GL::TRANSFORM_FEEDBACK_BUFFER,
                                        0,
                                        Some(buffer.buffer),
                                        varyings_bindings.offset.unwrap_or_default(),
                                        varyings_bindings.size as i32,
                                    );
                                }
                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.bind_buffer_range(
                                    GL::TRANSFORM_FEEDBACK_BUFFER,
                                    0,
                                    None,
                                    varyings_bindings.offset.unwrap_or_default(),
                                    varyings_bindings.size as i32,
                                );
                            }
                        }
                    }
                }

                for (name, active_attribute) in &program.active_attributes {
                    let attrib_resource = resource
                        .attributes
                        .get(name)
                        .ok_or_else(|| format!("Could not obtain attrib resource for '{name}'"))?;

                    if let Some(buffer) = attrib_resource.buffer.as_ref() {
                        read_value(buffer, |buffer| {
                            unsafe {
                                gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer));
                            }
                            Ok(())
                        })?;
                    } else {
                        unsafe {
                            gl.bind_buffer(GL::ARRAY_BUFFER, None);
                        }
                    }

                    if attrib_resource.enabled {
                        unsafe {
                            gl.enable_vertex_attrib_array(active_attribute.location);
                        }
                    } else {
                        unsafe {
                            gl.disable_vertex_attrib_array(active_attribute.location);
                        }
                    }

                    // use integer variant if specified
                    match &attrib_resource.data {
                        AttributeBindingData::Float(data) => unsafe {
                            gl.vertex_attrib_pointer_f32(
                                active_attribute.location,
                                attrib_resource.size as i32,
                                u32::from(data.datatype),
                                data.normalized.unwrap_or_default(),
                                attrib_resource.stride as i32,
                                attrib_resource.offset,
                            );
                        },
                        AttributeBindingData::Int(data) => unsafe {
                            gl.vertex_attrib_pointer_i32(
                                active_attribute.location,
                                attrib_resource.size as i32,
                                u32::from(data.datatype),
                                attrib_resource.stride as i32,
                                attrib_resource.offset,
                            );
                        },
                        AttributeBindingData::Uint(data) => unsafe {
                            gl.vertex_attrib_pointer_i32(
                                active_attribute.location,
                                attrib_resource.size as i32,
                                u32::from(data.datatype),
                                attrib_resource.stride as i32,
                                attrib_resource.offset,
                            );
                        },
                    }

                    unsafe {
                        gl.vertex_attrib_divisor(
                            active_attribute.location,
                            attrib_resource.divisor,
                        );
                    }
                }

                Ok(())
            })?;
        }

        // associate the element buffer to the VAO
        if let Some(element_buffer) = resource
            .element
            .as_ref()
            .and_then(|element| element.buffer.as_ref())
        {
            read_value(element_buffer, |element_buffer| {
                unsafe {
                    gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(element_buffer.buffer));
                }
                Ok(())
            })?;
        } else {
            unsafe {
                gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, None);
            }
        }

        Ok(Self {
            vertex_array_object,
            samplers,
            transform_feedback,
            resource,
        })
    }

    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        let resource = &mut self.resource;
        let mut cleanup = DisposableStack::new();

        if let Some(rasterize) = &mut resource.rasterize {
            // only pay a price when using something - once the state is changed it is changed back after the function is complete to revert the state
            if rasterize.dither == Some(false) {
                // dithering is true by default
                unsafe {
                    gl.disable(GL::DITHER);
                }

                cleanup.defer(|| unsafe {
                    gl.enable(GL::DITHER);
                });
            }

            if let Some(cull_face) = rasterize.cull_face {
                unsafe {
                    gl.enable(GL::CULL_FACE);
                }
                unsafe {
                    gl.cull_face(cull_face.into());
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::CULL_FACE);
                });
            }

            if let Some(polygon_offset_fill) = &rasterize.polygon_offset_fill {
                unsafe {
                    gl.enable(GL::POLYGON_OFFSET_FILL);
                }
                unsafe {
                    gl.polygon_offset(polygon_offset_fill.factor, polygon_offset_fill.units);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::POLYGON_OFFSET_FILL);
                });
            }

            if let Some(sample_coverage) = &rasterize.sample_coverage {
                unsafe {
                    gl.enable(GL::SAMPLE_COVERAGE);
                }
                unsafe {
                    gl.sample_coverage(sample_coverage.value, sample_coverage.invert);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::SAMPLE_COVERAGE);
                });
            }

            if let Some(scissor) = &rasterize.scissor_test {
                unsafe {
                    gl.enable(GL::SCISSOR_TEST);
                }
                unsafe {
                    gl.scissor(
                        scissor.x.as_ref().map(clone_value).unwrap_or_default(),
                        scissor.y.as_ref().map(clone_value).unwrap_or_default(),
                        scissor.width.as_ref().map(clone_value).unwrap_or_default() as i32,
                        scissor.height.as_ref().map(clone_value).unwrap_or_default() as i32,
                    );
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::SCISSOR_TEST);
                });
            }

            if let Some(StencilTest { front, back }) = &rasterize.stencil_test {
                unsafe {
                    gl.enable(GL::STENCIL_TEST);
                }
                unsafe {
                    gl.stencil_func_separate(GL::FRONT, front.func.into(), front.r#ref, front.mask);
                }
                unsafe {
                    gl.stencil_op_separate(
                        GL::FRONT,
                        front.fail.into(),
                        front.zfail.into(),
                        front.zpass.into(),
                    );
                }
                unsafe {
                    gl.stencil_func_separate(GL::BACK, back.func.into(), back.r#ref, back.mask);
                }
                unsafe {
                    gl.stencil_op_separate(
                        GL::BACK,
                        back.fail.into(),
                        back.zfail.into(),
                        back.zpass.into(),
                    );
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::STENCIL_TEST);
                });
            }

            if rasterize.sample_alpha_to_coverage == Some(true) {
                unsafe {
                    gl.enable(GL::SAMPLE_ALPHA_TO_COVERAGE);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::SAMPLE_ALPHA_TO_COVERAGE);
                });
            }

            if let Some(depth) = &rasterize.depth_test {
                unsafe {
                    gl.enable(GL::DEPTH_TEST);
                }
                unsafe {
                    gl.depth_func(depth.func.into());
                }
                unsafe {
                    gl.depth_mask(depth.mask);
                }
                unsafe {
                    gl.depth_range_f32(depth.z_near, depth.z_far);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::DEPTH_TEST);
                });
            }

            //gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
            unsafe {
                gl.viewport(
                    rasterize
                        .viewport
                        .x
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default(),
                    rasterize
                        .viewport
                        .y
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default(),
                    rasterize
                        .viewport
                        .width
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default() as i32,
                    rasterize
                        .viewport
                        .height
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default() as i32,
                );
            }

            if let Some(front_face) = rasterize.front_face
                && front_face != FrontFace::default()
            {
                unsafe {
                    gl.front_face(front_face.into());
                }

                cleanup.defer(|| unsafe {
                    gl.front_face(GL::CCW);
                });
            }

            if let Some(framebuffer) = &mut rasterize.framebuffer {
                write_value(framebuffer, |framebuffer| {
                    framebuffer.update(gl)?;

                    unsafe {
                        gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(framebuffer.framebuffer));
                    }
                    Ok(())
                })?;

                cleanup.defer(|| unsafe {
                    gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None);
                });
            }

            let mut draw_buffers = Vec::<DrawBuffer>::new();

            if rasterize.framebuffer.is_none() {
                // for the default framebuffer only consider the first
                if rasterize.draw_buffers.is_none()
                    || rasterize
                        .draw_buffers
                        .as_ref()
                        .and_then(|draw_buffers| draw_buffers.first())
                        .is_some_and(|draw_buffer| draw_buffer.draw)
                {
                    draw_buffers.push(DrawBuffer::Back);
                } else {
                    draw_buffers.push(DrawBuffer::None);
                }
            } else if let Some(framebuffer_draw_buffers) = &rasterize.draw_buffers {
                // otherwise go through each color draw buffer and enable / setup the blending
                for (index, draw_buffer) in framebuffer_draw_buffers.iter().enumerate() {
                    if draw_buffer.draw {
                        draw_buffers.push(DrawBuffer::Color(DRAW_BUFFERS[index]));
                    } else {
                        draw_buffers.push(DrawBuffer::None);
                    }

                    if let Some(blend) = &draw_buffer.blend {
                        let draw_buffer_index = index as u32;

                        unsafe {
                            gl.enable_draw_buffer(GL::BLEND, draw_buffer_index);
                        }
                        unsafe {
                            gl.blend_equation_separate_draw_buffer(
                                draw_buffer_index,
                                blend.equation.into(),
                                blend.equation_alpha.into(),
                            );
                        }
                        unsafe {
                            gl.blend_func_separate_draw_buffer(
                                draw_buffer_index,
                                blend.func.src.into(),
                                blend.func.dst.into(),
                                blend.func_alpha.src.into(),
                                blend.func_alpha.dst.into(),
                            );
                        }
                        unsafe {
                            gl.color_mask_draw_buffer(
                                draw_buffer_index,
                                blend.mask.r,
                                blend.mask.g,
                                blend.mask.b,
                                blend.mask.a,
                            );
                        }

                        cleanup.defer(move || unsafe {
                            gl.disable_draw_buffer(GL::BLEND, draw_buffer_index);
                        });
                    }
                }
            } else {
                draw_buffers.push(DrawBuffer::Color(ColorAttachmentName::ColorAttachment0));
            }

            unsafe {
                gl.draw_buffers(&draw_buffers.into_iter().map(Into::into).collect::<Vec<_>>());
            }
        } else {
            unsafe {
                gl.enable(GL::RASTERIZER_DISCARD);
            }

            cleanup.defer(|| unsafe {
                gl.disable(GL::RASTERIZER_DISCARD);
            });
        }

        let Some(shader) = &resource.program else {
            return Ok(());
        };

        read_value(shader, |shader| {
            // need a program set to render anything so skip if there is not one selected
            unsafe {
                gl.use_program(Some(shader.program));
            }

            // need to specify vertex defaults at render time since they are not stored in the VAO
            for (name, active_attribute) in &shader.active_attributes {
                let attrib_resource = resource
                    .attributes
                    .get(name)
                    .ok_or_else(|| format!("Could not find attribute resource for '{name}'"))?;

                match &attrib_resource.data {
                    AttributeBindingData::Float(val) => {
                        if let Some(default_val) = &val.default {
                            match attrib_resource.size {
                                1 => unsafe {
                                    gl.vertex_attrib_1_f32_slice(
                                        active_attribute.location,
                                        default_val.as_slice(),
                                    );
                                },
                                2 => unsafe {
                                    gl.vertex_attrib_2_f32_slice(
                                        active_attribute.location,
                                        default_val,
                                    );
                                },
                                3 => unsafe {
                                    gl.vertex_attrib_3_f32_slice(
                                        active_attribute.location,
                                        default_val,
                                    );
                                },
                                4 => unsafe {
                                    gl.vertex_attrib_4_f32_slice(
                                        active_attribute.location,
                                        default_val,
                                    );
                                },
                                other => Err(format!(
                                    "Attribute resource size must be 1-4 only, received '{other}'"
                                ))?,
                            }
                        }
                    }
                    AttributeBindingData::Int(val) => {
                        if let Some([x, y, z, w]) = val.default {
                            unsafe {
                                gl.vertex_attrib_4_i32(active_attribute.location, x, y, z, w);
                            }
                        }
                    }
                    AttributeBindingData::Uint(val) => {
                        if let Some([x, y, z, w]) = val.default {
                            unsafe {
                                gl.vertex_attrib_4_u32(active_attribute.location, x, y, z, w);
                            }
                        }
                    }
                }
            }

            unsafe {
                gl.bind_vertex_array(Some(self.vertex_array_object.vertex_array));
            }

            cleanup.defer(|| unsafe {
                gl.bind_vertex_array(None);
            });

            // update uniforms at runtime
            let mut texture_number = 0; // increment as we associate textures for a shader

            for (name, active_uniform) in &shader.active_uniforms {
                //let uniform_location = &active_uniform.location;

                let shader_uniform_location =
                    unsafe { gl.get_uniform_location(shader.program, name) };

                let Some(uniform_location) = shader_uniform_location.as_ref() else {
                    Err(format!(
                        "Could not get the program uniform location for '{name}'"
                    ))?
                };

                let uniform = resource
                    .uniforms
                    .get_mut(name)
                    .ok_or_else(|| format!("Could not find uniform for '{name}'"))?;

                match (active_uniform.ty, uniform) {
                    (ActiveUniformType::Float, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size;

                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Float32(value) = &local_array else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_1_f32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_1_f32_slice(
                                    Some(uniform_location),
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatVec2, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size * 2;

                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Float32(value) = &local_array else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_2_f32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_2_f32_slice(
                                    Some(uniform_location),
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatVec3, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size * 3;

                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Float32(value) = &local_array else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_3_f32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_3_f32_slice(
                                    Some(uniform_location),
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatVec4, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size * 4;

                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Float32(value) = &local_array else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_4_f32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_4_f32_slice(
                                    Some(uniform_location),
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::Int, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size;

                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Int32(value) = &local_array else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_1_i32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_1_i32_slice(
                                    Some(uniform_location),
                                    &zeros::<i32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::IntVec2, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size * 2;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Int32(value) = &local_array else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Int array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_2_i32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_2_i32_slice(
                                    Some(uniform_location),
                                    &zeros::<i32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::IntVec3, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size * 3;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Int32(value) = &local_array else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Int array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_3_i32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_3_i32_slice(
                                    Some(uniform_location),
                                    &zeros::<i32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::IntVec4, UniformBinding::LocalArray(local_array)) => {
                        let expected_size = active_uniform.size * 4;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Int32(value) = &local_array else {
                                    Err(format!("Expected a int array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Int array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_4_i32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_4_i32_slice(
                                    Some(uniform_location),
                                    &zeros::<i32>(expected_size),
                                );
                            }
                        }
                    }
                    (
                        ActiveUniformType::Bool | ActiveUniformType::UnsignedInt,
                        UniformBinding::LocalArray(local_array),
                    ) => {
                        let expected_size = active_uniform.size;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Uint32(value) = &local_array else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Uint array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_1_u32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_1_u32_slice(
                                    Some(uniform_location),
                                    &zeros::<u32>(expected_size),
                                );
                            }
                        }
                    }
                    (
                        ActiveUniformType::BoolVec2 | ActiveUniformType::UnsignedIntVec2,
                        UniformBinding::LocalArray(local_array),
                    ) => {
                        let expected_size = active_uniform.size * 2;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Uint32(value) = &local_array else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Uint array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_2_u32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_2_u32_slice(
                                    Some(uniform_location),
                                    &zeros::<u32>(expected_size),
                                );
                            }
                        }
                    }
                    (
                        ActiveUniformType::BoolVec3 | ActiveUniformType::UnsignedIntVec3,
                        UniformBinding::LocalArray(local_array),
                    ) => {
                        let expected_size = active_uniform.size * 3;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Uint32(value) = &local_array else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Uint array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_3_u32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_3_u32_slice(
                                    Some(uniform_location),
                                    &zeros::<u32>(expected_size),
                                );
                            }
                        }
                    }
                    (
                        ActiveUniformType::BoolVec4 | ActiveUniformType::UnsignedIntVec4,
                        UniformBinding::LocalArray(local_array),
                    ) => {
                        let expected_size = active_uniform.size * 4;
                        if let Some(local_array) = local_array.value.as_ref() {
                            read_value(local_array, |local_array| {
                                let LocalArray::Uint32(value) = &local_array else {
                                    Err(format!("Expected a uint array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Uint array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_4_u32_slice(Some(uniform_location), value);
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_4_u32_slice(
                                    Some(uniform_location),
                                    &zeros::<u32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat2, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 4;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_2_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_2_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat3, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 9;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_3_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_3_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat4, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 16;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_4_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_4_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat2x3, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 6;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_2x3_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_2x3_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat2x4, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 8;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_2x4_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_2x4_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat3x2, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 6;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_3x2_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_3x2_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat3x4, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 12;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_3x4_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_3x4_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat4x2, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 8;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_4x2_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_4x2_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (ActiveUniformType::FloatMat4x3, UniformBinding::Matrix(matrix)) => {
                        let expected_size = active_uniform.size * 12;
                        if let Some(value) = matrix.value.as_ref() {
                            read_value(value, |value| {
                                let LocalArray::Float32(value) = &value else {
                                    Err(format!("Expected a float array for uniform {name}"))?
                                };

                                if value.len() as u32 != expected_size {
                                    Err(format!(
                                        "Float array should be of size {expected_size} for uniform {name}"
                                    ))?
                                }

                                unsafe {
                                    gl.uniform_matrix_4x3_f32_slice(
                                        Some(uniform_location),
                                        matrix.transpose,
                                        value,
                                    );
                                }

                                Ok(())
                            })?;
                        } else {
                            unsafe {
                                gl.uniform_matrix_4x3_f32_slice(
                                    Some(uniform_location),
                                    matrix.transpose,
                                    &zeros::<f32>(expected_size),
                                );
                            }
                        }
                    }
                    (
                        ActiveUniformType::Sampler2d
                        | ActiveUniformType::Sampler2dShadow
                        | ActiveUniformType::Sampler2dArray
                        | ActiveUniformType::Sampler2dArrayShadow
                        | ActiveUniformType::Sampler3d
                        | ActiveUniformType::SamplerCube
                        | ActiveUniformType::SamplerCubeShadow
                        | ActiveUniformType::IntSampler2d
                        | ActiveUniformType::IntSampler2dArray
                        | ActiveUniformType::IntSampler3d
                        | ActiveUniformType::IntSamplerCube
                        | ActiveUniformType::UnsignedIntSampler2d
                        | ActiveUniformType::UnsignedIntSampler2dArray
                        | ActiveUniformType::UnsignedIntSampler3d
                        | ActiveUniformType::UnsignedIntSamplerCube,
                        UniformBinding::Sampler(sampler),
                    ) => {
                        let texture_unit = *TEXTURE_UNITS
                            .get(texture_number as usize)
                            .ok_or_else(|| format!("Invalid texture unit: {texture_number}"))?;

                        // if there is no associated texture then we don't need to do anything with the sampler
                        let Some(texture) = &mut sampler.value else {
                            break;
                        };

                        unsafe {
                            gl.active_texture(texture_unit);
                        }

                        write_value(texture, |texture| {
                            texture.update(gl)?;

                            let target = texture.resource.ty.target();

                            unsafe {
                                gl.bind_texture(target, Some(texture.texture));
                            }

                            cleanup.defer(move || unsafe {
                                gl.bind_texture(target, None);
                            });

                            Ok(())
                        })?;

                        let Some(sampler) = self.samplers.get(name) else {
                            Err(format!("Missing sampler for uniform '{name}'"))?
                        };

                        unsafe {
                            gl.bind_sampler(texture_number, Some(sampler.sampler));
                        }

                        cleanup.defer(move || unsafe {
                            gl.bind_sampler(texture_number, None);
                        });

                        unsafe {
                            gl.uniform_1_i32(Some(uniform_location), texture_number as i32);
                        }

                        texture_number += 1;
                    }
                    _ => Err(format!("Incorrect value type provided for uniform {name}"))?,
                }
            }

            for (name, uniform_block) in &resource.uniform_blocks {
                let active_uniform_block = shader
                    .active_uniform_blocks
                    .get(name)
                    .ok_or_else(|| format!("Could not find uniform buffer for '{name}'"))?;

                if let Some(buffer) = uniform_block.buffer.as_ref() {
                    read_value(buffer, |buffer| {
                        // TODO: should update the buffer too with local array data if it is the source
                        unsafe {
                            gl.bind_buffer_range(
                                GL::UNIFORM_BUFFER,
                                active_uniform_block.index,
                                Some(buffer.buffer),
                                uniform_block.offset,
                                uniform_block.size,
                            );
                        }
                        Ok(())
                    })?;
                } else {
                    unsafe {
                        gl.bind_buffer_range(
                            GL::UNIFORM_BUFFER,
                            active_uniform_block.index,
                            None,
                            uniform_block.offset,
                            uniform_block.size,
                        );
                    }
                }
            }

            Ok(())
        })?;

        if let (Some(transform_feedback), Some(tf_resource)) = (
            &self.transform_feedback,
            resource.transform_feedback.as_ref(),
        ) {
            unsafe {
                gl.bind_transform_feedback(
                    GL::TRANSFORM_FEEDBACK,
                    Some(transform_feedback.transform_feedback),
                );
            }
            unsafe {
                gl.begin_transform_feedback(tf_resource.mode.into());
            }

            cleanup.defer(|| {
                unsafe {
                    gl.end_transform_feedback();
                }
                unsafe {
                    gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, None);
                }
            });
        }

        if let Some(element) = &resource.element {
            // draw elements since there is an element array buffer specified (assigned in the vertex array objects)
            /*if (resource.element.start !== undefined && resource.element.end !== undefined) {
                gl.drawRangeElements(resource.mode, resource.element.start, resource.element.end, resource.count, resource.element.type, resource.offset ?? 0);
            } else {*/
            unsafe {
                gl.draw_elements_instanced(
                    resource.mode.into(),
                    resource.count as i32,
                    element.ty.into(),
                    resource.offset.unwrap_or_default() as i32,
                    resource.instance_count.unwrap_or(1) as i32,
                );
            }
            //}
        } else {
            unsafe {
                gl.draw_arrays_instanced(
                    resource.mode.into(),
                    resource.offset.unwrap_or_default() as i32,
                    resource.count as i32,
                    resource.instance_count.unwrap_or(1) as i32,
                );
            }
        }

        Ok(())
    }

    pub fn delete(&self, gl: &GLContext) {
        for sampler in self.samplers.values() {
            sampler.delete(gl);
        }

        if let Some(transform_feedback) = &self.transform_feedback {
            transform_feedback.delete(gl);
        }

        self.vertex_array_object.delete(gl);
    }
}
