use crate::{
    constants::{
        ActiveUniformType, AttributeBindingFloatType, AttributeBindingIntType,
        AttributeBindingUintType, BlendEquation, BlendFactor, ColorAttachmentName, CullFaceMode,
        DRAW_BUFFERS, DepthFunc, DrawBuffer, DrawMode, DrawTransformFeedbackMode, ElementType,
        FrontFace, ShaderTransformFeedbackBufferMode, StencilFunc, StencilOp, TEXTURE_UNITS,
        UNIFORM_SAMPLER_TYPES,
    },
    local_array::LocalArray,
    resource::{
        Buffer, CreateSampler, Framebuffer, Resource, Sampler, Shader, Texture, TransformFeedback,
        VertexArray,
    },
    utils::{BoxedError, DisposableStack},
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
pub struct ScissorTest {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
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
pub struct Viewport {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlendFunction {
    pub src: BlendFactor,
    pub dst: BlendFactor,
}

impl Default for BlendFunction {
    fn default() -> Self {
        Self {
            src: BlendFactor::One,
            dst: BlendFactor::Zero,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColorMask {
    pub red: bool,
    pub green: bool,
    pub blue: bool,
    pub alpha: bool,
}

impl Default for ColorMask {
    fn default() -> Self {
        Self {
            red: true,
            green: true,
            blue: true,
            alpha: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Blend {
    pub equation: BlendEquation,
    pub equation_alpha: BlendEquation,
    pub func: BlendFunction,
    pub func_alpha: BlendFunction,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FramebufferDrawBuffer {
    pub draw: bool,
    pub blend: Option<Blend>,
    pub mask: Option<ColorMask>,
    //pub invalidate: Option<bool>, // attachment will be invalidated after rendering
}

pub struct UniformLocalArray<'a> {
    pub value: &'a LocalArray,
    //pub srcOffset: Option<u32>,
    //pub srcLength: Option<u32>,
}

pub struct UniformMatrix<'a> {
    pub value: &'a LocalArray,
    pub transpose: bool,
    //pub srcOffset: Option<u32>,
    //pub srcLength: Option<u32>,
}

pub struct UniformSampler<'a> {
    pub value: &'a Texture,
}

pub enum UniformBinding<'a> {
    LocalArray(UniformLocalArray<'a>),
    Matrix(UniformMatrix<'a>),
    Sampler(UniformSampler<'a>),
}

#[derive(Default)]
pub struct UniformBlockBinding<'a> {
    pub buffer: Option<&'a Buffer>,
    pub offset: i32,
    pub size: i32,
}

#[derive(Default)]
pub struct DrawRasterize<'a> {
    pub framebuffer: Option<&'a Framebuffer>,
    pub draw_buffers: Option<Vec<FramebufferDrawBuffer>>,

    pub cull_face: Option<CullFaceMode>,
    pub dither: Option<bool>,
    pub polygon_offset_fill: Option<PolygonOffsetFill>,
    pub sample_coverage: Option<SampleCoverage>,
    pub scissor_test: Option<ScissorTest>,
    pub stencil_test: Option<StencilTest>,
    pub depth_test: Option<DepthTest>,
    pub sample_alpha_to_coverage: Option<bool>,
    pub viewport: Viewport,
    pub front_face: Option<FrontFace>,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeDefaultFloat {
    pub value: Option<Vec<f32>>,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeDefaultInt {
    pub value: Option<[i32; 4]>,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeDefaultUint {
    pub value: Option<[u32; 4]>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeDefault {
    Float(AttributeDefaultFloat),
    Int(AttributeDefaultInt),
    Uint(AttributeDefaultUint),
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeBindingDataFloat {
    pub datatype: AttributeBindingFloatType,
    pub normalized: Option<bool>,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeBindingDataInt {
    pub datatype: AttributeBindingIntType,
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct AttributeBindingDataUint {
    pub datatype: AttributeBindingUintType,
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

#[derive(Default)]
pub struct AttributeBinding<'a> {
    pub buffer: Option<&'a Buffer>,
    pub size: u32,
    pub data: AttributeBindingData,
    pub stride: isize,
    pub offset: i32,
    pub divisor: u32,
    pub enabled: bool,
}

#[derive(Default)]
pub struct TransformFeedbackVaryingsBinding<'a> {
    pub buffer: Option<&'a Buffer>,
    pub offset: Option<i32>,
    pub size: isize,
}

pub enum TransformFeedbackVaryings<'a> {
    Separate(HashMap<String, TransformFeedbackVaryingsBinding<'a>>),
    Interleaved(TransformFeedbackVaryingsBinding<'a>),
}

impl<'a> Default for TransformFeedbackVaryings<'a> {
    fn default() -> Self {
        Self::Separate(Default::default())
    }
}

#[derive(Default)]
pub struct CreateBindings<'a> {
    pub shader: Option<&'a Shader>,
    pub transform_feedback_varyings: Option<TransformFeedbackVaryings<'a>>,
    pub uniform_samplers: HashMap<String, CreateSampler>,
    pub attributes: HashMap<String, AttributeBinding<'a>>,
    pub element: Option<&'a Buffer>,
}

pub struct Bindings {
    pub samplers: HashMap<String, Sampler>,
    pub vertex_array: VertexArray, // groups all of the attributes so we can just do one call at runtime
    pub transform_feedback: Option<TransformFeedback>,
}

#[derive(Default)]
pub struct Draw<'a> {
    pub mode: DrawMode,
    pub count: u32,
    pub offset: Option<u32>,
    pub instance_count: Option<u32>, // only applicable where a range is not specified
    pub shader: Option<&'a Shader>,

    pub attribute_defaults: HashMap<String, AttributeDefault>,
    pub uniforms: HashMap<String, UniformBinding<'a>>,
    pub uniform_blocks: HashMap<String, UniformBlockBinding<'a>>,
    pub transform_feedback_mode: Option<DrawTransformFeedbackMode>,
    pub element_type: Option<ElementType>,

    pub rasterize: Option<DrawRasterize<'a>>,
}

impl Bindings {
    pub fn new(gl: &glow::Context, mut params: CreateBindings<'_>) -> Result<Self, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let mut samplers = HashMap::<String, Sampler>::new();

        let mut transform_feedback: Option<TransformFeedback> = None;

        let vertex_array = VertexArray::new(gl)?;

        unsafe {
            gl.bind_vertex_array(Some(vertex_array.vertex_array));
        }

        cleanup.defer(|| unsafe {
            gl.bind_vertex_array(None);
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
            gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, None);
        });

        let uniform_sampler_types = &UNIFORM_SAMPLER_TYPES;

        if let Some(program) = &params.shader {
            for (name, active_uniform) in &program.active_uniforms {
                if uniform_sampler_types.contains(&active_uniform.ty) {
                    let create_sampler = params.uniform_samplers.remove(name).unwrap_or_default();

                    let sampler = Sampler::new(gl, create_sampler)?;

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

                let Some(transform_feedback_varyings) = &params.transform_feedback_varyings else {
                    Err("No transform feedbacks varyings defined")?
                };

                let Some(program_transform_feedback) = &program.transform_feedback else {
                    Err("Transform feedback config not present in shader program")?
                };

                // the buffers we bind for the varyings differ based on if the mode is interleaved or separate
                // since there are small limits on separate using interleaved is probably more useful
                // for interleaved we just allocate one buffer
                if program_transform_feedback.buffer_mode
                    == ShaderTransformFeedbackBufferMode::SeparateAttribs
                {
                    let TransformFeedbackVaryings::Separate(varyings_bindings) =
                        &transform_feedback_varyings
                    else {
                        Err(
                            "Expected separate attributes but they were interleaved in the bindings",
                        )?
                    };

                    for (name, varying) in &program.active_transform_feedback {
                        let varying_resource = varyings_bindings.get(name).ok_or_else(|| {
                            format!(
                                "Could not obtain transform feedback varying resource for '{name}'"
                            )
                        })?;

                        if let Some(buffer) = varying_resource.buffer.as_ref() {
                            unsafe {
                                gl.bind_buffer_range(
                                    GL::TRANSFORM_FEEDBACK_BUFFER,
                                    varying.index,
                                    Some(buffer.buffer),
                                    varying_resource.offset.unwrap_or_default(),
                                    varying_resource.size as i32,
                                );
                            }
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
                    let TransformFeedbackVaryings::Interleaved(varyings_bindings) =
                        &transform_feedback_varyings
                    else {
                        Err(
                            "Expected interleaved attributes but they were seperate in the bindings",
                        )?
                    };

                    if let Some(buffer) = varyings_bindings.buffer.as_ref() {
                        unsafe {
                            gl.bind_buffer_range(
                                GL::TRANSFORM_FEEDBACK_BUFFER,
                                0,
                                Some(buffer.buffer),
                                varyings_bindings.offset.unwrap_or_default(),
                                varyings_bindings.size as i32,
                            );
                        }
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
                let attrib_resource = params
                    .attributes
                    .get(name)
                    .ok_or_else(|| format!("Could not obtain attrib resource for '{name}'"))?;

                if let Some(buffer) = attrib_resource.buffer.as_ref() {
                    unsafe {
                        gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer));
                    }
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
                    gl.vertex_attrib_divisor(active_attribute.location, attrib_resource.divisor);
                }
            }
        }

        // associate the element buffer to the VAO
        if let Some(element_buffer) = params.element.as_ref() {
            unsafe {
                gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(element_buffer.buffer));
            }
        } else {
            unsafe {
                gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, None);
            }
        }

        Ok(Self {
            vertex_array,
            samplers,
            transform_feedback,
        })
    }

    pub fn draw(&self, gl: &glow::Context, params: Draw<'_>) -> Result<(), BoxedError> {
        let Some(shader) = &params.shader else {
            Err("Draw command is missing a shader program")?
        };

        let mut cleanup = DisposableStack::new();

        if let Some(rasterize) = params.rasterize.as_ref() {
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
                    gl.cull_face(cull_face.into());
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::CULL_FACE);
                });
            }

            if let Some(polygon_offset_fill) = &rasterize.polygon_offset_fill {
                unsafe {
                    gl.enable(GL::POLYGON_OFFSET_FILL);
                    gl.polygon_offset(polygon_offset_fill.factor, polygon_offset_fill.units);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::POLYGON_OFFSET_FILL);
                });
            }

            if let Some(sample_coverage) = &rasterize.sample_coverage {
                unsafe {
                    gl.enable(GL::SAMPLE_COVERAGE);
                    gl.sample_coverage(sample_coverage.value, sample_coverage.invert);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::SAMPLE_COVERAGE);
                });
            }

            if let Some(scissor) = &rasterize.scissor_test {
                unsafe {
                    gl.enable(GL::SCISSOR_TEST);
                    gl.scissor(
                        scissor.x.unwrap_or_default(),
                        scissor.y.unwrap_or_default(),
                        scissor.width.unwrap_or_default() as i32,
                        scissor.height.unwrap_or_default() as i32,
                    );
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::SCISSOR_TEST);
                });
            }

            if let Some(StencilTest { front, back }) = &rasterize.stencil_test {
                unsafe {
                    gl.enable(GL::STENCIL_TEST);
                    gl.stencil_func_separate(GL::FRONT, front.func.into(), front.r#ref, front.mask);
                    gl.stencil_op_separate(
                        GL::FRONT,
                        front.fail.into(),
                        front.zfail.into(),
                        front.zpass.into(),
                    );
                    gl.stencil_func_separate(GL::BACK, back.func.into(), back.r#ref, back.mask);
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
                    gl.depth_func(depth.func.into());
                    gl.depth_mask(depth.mask);
                    gl.depth_range_f32(depth.z_near, depth.z_far);
                }

                cleanup.defer(|| unsafe {
                    gl.disable(GL::DEPTH_TEST);
                });
            }

            //gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
            unsafe {
                gl.viewport(
                    rasterize.viewport.x.unwrap_or_default(),
                    rasterize.viewport.y.unwrap_or_default(),
                    rasterize.viewport.width.unwrap_or_default() as i32,
                    rasterize.viewport.height.unwrap_or_default() as i32,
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

            if let Some(framebuffer) = rasterize.framebuffer {
                unsafe {
                    gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, framebuffer.framebuffer);
                }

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

                    let draw_buffer_index = index as u32;

                    if let Some(blend) = &draw_buffer.blend {
                        unsafe {
                            gl.enable_draw_buffer(GL::BLEND, draw_buffer_index);
                            gl.blend_equation_separate_draw_buffer(
                                draw_buffer_index,
                                blend.equation.into(),
                                blend.equation_alpha.into(),
                            );
                            gl.blend_func_separate_draw_buffer(
                                draw_buffer_index,
                                blend.func.src.into(),
                                blend.func.dst.into(),
                                blend.func_alpha.src.into(),
                                blend.func_alpha.dst.into(),
                            );
                        }

                        cleanup.defer(move || unsafe {
                            gl.disable_draw_buffer(GL::BLEND, draw_buffer_index);
                        });
                    }

                    if let Some(mask) = &draw_buffer.mask {
                        unsafe {
                            gl.color_mask_draw_buffer(
                                draw_buffer_index,
                                mask.red,
                                mask.green,
                                mask.blue,
                                mask.alpha,
                            );
                        }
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

        // need a program set to render anything so skip if there is not one selected
        unsafe {
            gl.use_program(Some(shader.program));
        }

        cleanup.defer(|| unsafe {
            gl.use_program(None);
        });

        // need to specify vertex defaults at render time since they are not stored in the VAO
        // they are optional so skip over ones that are not specified
        for (name, active_attribute) in &shader.active_attributes {
            let Some(attrib) = params.attribute_defaults.get(name) else {
                continue;
            };

            match attrib {
                AttributeDefault::Float(val) => {
                    if let Some(default_val) = &val.value {
                        if active_attribute.size != default_val.len() as u32 {
                            Err(format!(
                                "Default value provided for attribute {name} must be of size {} but data with size {} was given",
                                active_attribute.size,
                                default_val.len()
                            ))?
                        }

                        match active_attribute.size {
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
                AttributeDefault::Int(val) => {
                    if let Some([x, y, z, w]) = val.value {
                        unsafe {
                            gl.vertex_attrib_4_i32(active_attribute.location, x, y, z, w);
                        }
                    }
                }
                AttributeDefault::Uint(val) => {
                    if let Some([x, y, z, w]) = val.value {
                        unsafe {
                            gl.vertex_attrib_4_u32(active_attribute.location, x, y, z, w);
                        }
                    }
                }
            }
        }

        unsafe {
            gl.bind_vertex_array(Some(self.vertex_array.vertex_array));
        }

        cleanup.defer(|| unsafe {
            gl.bind_vertex_array(None);
        });

        // update uniforms at runtime
        let mut texture_number = 0; // increment as we associate textures for a shader

        for (name, active_uniform) in &shader.active_uniforms {
            //let uniform_location = &active_uniform.location;

            let shader_uniform_location = unsafe { gl.get_uniform_location(shader.program, name) };

            let Some(uniform_location) = shader_uniform_location.as_ref() else {
                Err(format!(
                    "Could not get the program uniform location for '{name}'"
                ))?
            };

            let uniform = params
                .uniforms
                .get(name)
                .ok_or_else(|| format!("Could not find uniform for '{name}'"))?;

            match (active_uniform.ty, uniform) {
                (ActiveUniformType::Float, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size;

                    let LocalArray::Float32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::FloatVec2, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size * 2;

                    let LocalArray::Float32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::FloatVec3, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size * 3;

                    let LocalArray::Float32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::FloatVec4, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size * 4;

                    let LocalArray::Float32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::Int, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size;

                    let LocalArray::Int32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::IntVec2, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size * 2;

                    let LocalArray::Int32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::IntVec3, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size * 3;

                    let LocalArray::Int32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::IntVec4, UniformBinding::LocalArray(local_array)) => {
                    let expected_size = active_uniform.size * 4;
                    let LocalArray::Int32(value) = &local_array.value else {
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
                }
                (
                    ActiveUniformType::Bool | ActiveUniformType::UnsignedInt,
                    UniformBinding::LocalArray(local_array),
                ) => {
                    let expected_size = active_uniform.size;
                    let LocalArray::Uint32(value) = &local_array.value else {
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
                }
                (
                    ActiveUniformType::BoolVec2 | ActiveUniformType::UnsignedIntVec2,
                    UniformBinding::LocalArray(local_array),
                ) => {
                    let expected_size = active_uniform.size * 2;
                    let LocalArray::Uint32(value) = &local_array.value else {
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
                }
                (
                    ActiveUniformType::BoolVec3 | ActiveUniformType::UnsignedIntVec3,
                    UniformBinding::LocalArray(local_array),
                ) => {
                    let expected_size = active_uniform.size * 3;
                    let LocalArray::Uint32(value) = &local_array.value else {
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
                }
                (
                    ActiveUniformType::BoolVec4 | ActiveUniformType::UnsignedIntVec4,
                    UniformBinding::LocalArray(local_array),
                ) => {
                    let expected_size = active_uniform.size * 4;
                    let LocalArray::Uint32(value) = &local_array.value else {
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
                }
                (ActiveUniformType::FloatMat2, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 4;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat3, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 9;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat4, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 16;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat2x3, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 6;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat2x4, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 8;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat3x2, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 6;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat3x4, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 12;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat4x2, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 8;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                }
                (ActiveUniformType::FloatMat4x3, UniformBinding::Matrix(matrix)) => {
                    let expected_size = active_uniform.size * 12;
                    let LocalArray::Float32(value) = &matrix.value else {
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
                    let texture = sampler.value;

                    unsafe {
                        gl.active_texture(texture_unit);
                    }

                    //texture.update(gl)?;

                    let target = texture.details.target();

                    unsafe {
                        gl.bind_texture(target, Some(texture.texture));
                    }

                    cleanup.defer(move || unsafe {
                        gl.bind_texture(target, None);
                    });

                    let Some(sampler) = self.samplers.get(name) else {
                        Err(format!("Missing sampler for uniform '{name}'"))?
                    };

                    /*
                    // we could validate the sampler against the provided texture here but is it sensible to do this at render time?
                    if SAMPLER_MIPMAP_MIN_FILTERS.contains(&.sampler.min_filter)
                        && let Some(texture) = &mut sampler_resource.value
                    {
                        let num_levels = match &texture.details {
                            TextureDetails::Texture2D(tex) => tex.base.levels.len(),
                            TextureDetails::TextureCubeMap(tex) => [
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
                            TextureDetails::Texture3D(tex) => tex.base.levels.len(),
                            TextureDetails::Texture2DArray(tex) => tex.base.levels.len(),
                        };

                        if texture.resource.generate_mipmap.is_none() && num_levels < 2 {
                            Err(
                                "Trying to use sampler with minification filter for a mipmap but the texture does not have a mipmap",
                            )?;
                        }
                    }
                    */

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

        for (name, uniform_block) in &params.uniform_blocks {
            let active_uniform_block = shader
                .active_uniform_blocks
                .get(name)
                .ok_or_else(|| format!("Could not find uniform buffer for '{name}'"))?;

            if let Some(buffer) = uniform_block.buffer.as_ref() {
                unsafe {
                    gl.bind_buffer_range(
                        GL::UNIFORM_BUFFER,
                        active_uniform_block.index,
                        Some(buffer.buffer),
                        uniform_block.offset,
                        uniform_block.size,
                    );
                }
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

        if let (Some(transform_feedback), Some(transform_feedback_mode)) = (
            self.transform_feedback.as_ref(),
            params.transform_feedback_mode,
        ) {
            unsafe {
                gl.bind_transform_feedback(
                    GL::TRANSFORM_FEEDBACK,
                    Some(transform_feedback.transform_feedback),
                );
                gl.begin_transform_feedback(transform_feedback_mode.into());
            }

            cleanup.defer(|| unsafe {
                gl.end_transform_feedback();
                gl.bind_transform_feedback(GL::TRANSFORM_FEEDBACK, None);
            });
        }

        if let Some(element_type) = params.element_type {
            // draw elements since there is an element array buffer specified (assigned in the vertex array objects)
            /*if (self.element.start !== undefined && self.element.end !== undefined) {
                gl.drawRangeElements(self.mode, self.element.start, self.element.end, self.count, self.element.type, self.offset ?? 0);
            } else {*/
            unsafe {
                gl.draw_elements_instanced(
                    params.mode.into(),
                    params.count as i32,
                    element_type.into(),
                    params.offset.unwrap_or_default() as i32,
                    params.instance_count.unwrap_or(1) as i32,
                );
            }
            //}
        } else {
            unsafe {
                gl.draw_arrays_instanced(
                    params.mode.into(),
                    params.offset.unwrap_or_default() as i32,
                    params.count as i32,
                    params.instance_count.unwrap_or(1) as i32,
                );
            }
        }

        Ok(())
    }
}

impl Resource for Bindings {
    fn delete(&mut self, gl: &glow::Context) {
        for sampler in self.samplers.values_mut() {
            sampler.delete(gl);
        }

        if let Some(transform_feedback) = &mut self.transform_feedback {
            transform_feedback.delete(gl);
        }

        self.vertex_array.delete(gl);
    }
}
