use crate::{
    CreateSampler,
    constants::{
        AttributeBindingFloatType, AttributeBindingIntType, AttributeBindingUintType,
        ShaderTransformFeedbackBufferMode, UNIFORM_SAMPLER_TYPES,
    },
    resource::{Buffer, Resource, Sampler, Shader, TransformFeedback, VertexArray},
    utils::{BoxedError, DisposableStack},
};
use glow::{self as GL, HasContext};
use std::collections::HashMap;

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
    pub program: Option<&'a Shader>,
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

impl Bindings {
    pub fn new(gl: &glow::Context, mut resource: CreateBindings<'_>) -> Result<Self, BoxedError> {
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

        if let Some(program) = &resource.program {
            for (name, active_uniform) in &program.active_uniforms {
                if uniform_sampler_types.contains(&active_uniform.ty) {
                    let create_sampler = resource.uniform_samplers.remove(name).unwrap_or_default();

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

                let Some(transform_feedback_varyings) = &resource.transform_feedback_varyings
                else {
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
                let attrib_resource = resource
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
        if let Some(element_buffer) = resource.element.as_ref() {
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
