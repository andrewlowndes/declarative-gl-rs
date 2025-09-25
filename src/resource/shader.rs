use crate::{
    Resource,
    constants::{ActiveUniformType, DerivativeHint, ShaderTransformFeedbackBufferMode},
    utils::BoxedError,
};
use glow::{self as GL, HasContext};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct ShaderStage {
    pub source: String,
}

#[derive(Default)]
pub struct ShaderTransformFeedback {
    pub buffer_mode: ShaderTransformFeedbackBufferMode,
    pub varyings: Vec<String>,
}

#[derive(Default)]
pub struct CreateShader {
    pub vertex_shader: ShaderStage,
    pub fragment_shader: ShaderStage,
    pub transform_feedback: Option<ShaderTransformFeedback>,
    pub derivative_hint: Option<DerivativeHint>,
}

pub struct ActiveUniformBlock {
    pub index: u32,
}

pub struct ActiveAttribute {
    pub location: u32,
    pub size: u32,
}

pub struct ActiveUniform {
    // {
    pub ty: ActiveUniformType,
    pub size: u32,
    //pub location: glow::UniformLocation,
}

pub struct ActiveTransformFeedbackVarying {
    pub index: u32,
}

pub struct Shader {
    pub program: glow::Program,

    pub active_uniform_blocks: HashMap<String, ActiveUniformBlock>,
    pub active_attributes: HashMap<String, ActiveAttribute>,
    pub active_uniforms: HashMap<String, ActiveUniform>,
    pub active_transform_feedback: HashMap<String, ActiveTransformFeedbackVarying>,
    pub deleted: bool,
    pub transform_feedback: Option<ShaderTransformFeedback>,
}

#[derive(Debug, Clone, Default)]
pub struct ShaderInfo {
    pub active: bool,
    pub info_log: String,
    pub delete_status: bool,
    pub link_status: bool,
    pub validate_status: bool,
    pub attached_shaders: i32,
    pub active_attributes: i32,
    pub active_uniforms: i32,
    pub transform_feedback_buffer_mode: ShaderTransformFeedbackBufferMode,
    pub transform_feedback_varyings: i32,
    pub active_uniform_blocks: i32,
}

impl Shader {
    pub fn new(gl: &glow::Context, resource: CreateShader) -> Result<Self, BoxedError> {
        if let Some(derivative_hint) = resource.derivative_hint {
            unsafe { gl.hint(GL::FRAGMENT_SHADER_DERIVATIVE_HINT, derivative_hint.into()) };
        }

        let shader_version = if cfg!(target_arch = "wasm32") {
            "#version 300 es\n"
        } else {
            "#version 410\n"
        };

        // TODO: add polyfills for the packHalf2x16/packSnorm2x16/unpackHalf2x16/unpackSnorm2x16 functions added in 420 and available in webgl if present in the source code

        let vertex_shader = unsafe { gl.create_shader(GL::VERTEX_SHADER)? };

        unsafe {
            gl.shader_source(
                vertex_shader,
                &[shader_version, &resource.vertex_shader.source].concat(),
            );
            gl.compile_shader(vertex_shader);
        }

        if !unsafe { gl.get_shader_compile_status(vertex_shader) } {
            let info = unsafe { gl.get_shader_info_log(vertex_shader) };
            Err(format!("Could not compile vertex shader. {info}"))?;
        }

        let fragment_shader = unsafe { gl.create_shader(GL::FRAGMENT_SHADER)? };

        unsafe {
            gl.shader_source(
                fragment_shader,
                &[shader_version, &resource.fragment_shader.source].concat(),
            );
            gl.compile_shader(fragment_shader);
        }

        if !unsafe { gl.get_shader_compile_status(fragment_shader) } {
            let info = unsafe { gl.get_shader_info_log(fragment_shader) };
            Err(format!("Could not compile fragment shader. {info}"))?;
        }

        let program = unsafe { gl.create_program()? };

        unsafe {
            gl.attach_shader(program, vertex_shader);
            gl.attach_shader(program, fragment_shader);
        }

        if let Some(transform_feedback) = &resource.transform_feedback {
            unsafe {
                gl.transform_feedback_varyings(
                    program,
                    &transform_feedback
                        .varyings
                        .iter()
                        .map(AsRef::as_ref)
                        .collect::<Vec<_>>(),
                    transform_feedback.buffer_mode.into(),
                );
            }
        }

        unsafe {
            gl.link_program(program);
        }
        //gl.validate_program(program); // noop on some platforms

        if unsafe { !gl.get_program_link_status(program) } {
            let info = unsafe { gl.get_program_info_log(program) };
            Err(format!("Could not link shader program. {info}"))?;
        }

        unsafe {
            gl.detach_shader(program, vertex_shader);
            gl.detach_shader(program, fragment_shader);
            gl.delete_shader(vertex_shader);
            gl.delete_shader(fragment_shader);
        }

        // some info about the program so references can be associated more quickly at runtime
        let num_active_attributes =
            unsafe { gl.get_program_parameter_i32(program, GL::ACTIVE_ATTRIBUTES) as u32 };
        let mut active_attributes = HashMap::<String, ActiveAttribute>::new();

        for i in 0..num_active_attributes {
            let attrib_info = unsafe { gl.get_active_attribute(program, i) }
                .ok_or_else(|| format!("Failed to get active attribute at index {i}"))?;

            // ignore any built-in attributes
            if attrib_info.name.starts_with("gl_") {
                continue;
            }

            let location = unsafe { gl.get_attrib_location(program, &attrib_info.name) }
                .ok_or_else(|| {
                    format!(
                        "Failed to get active attribute location for {}",
                        attrib_info.name
                    )
                })?;

            active_attributes.insert(
                attrib_info.name,
                ActiveAttribute {
                    location,
                    size: attrib_info.size as u32,
                },
            );
        }

        let num_active_uniform_blocks =
            unsafe { gl.get_program_parameter_i32(program, GL::ACTIVE_UNIFORM_BLOCKS) as u32 };
        let mut active_uniform_blocks = HashMap::<String, ActiveUniformBlock>::new();
        let mut all_uniform_block_param_indices = HashSet::<u32>::new();

        for i in 0..num_active_uniform_blocks {
            let uniform_block_name = unsafe { gl.get_active_uniform_block_name(program, i) };

            let num_uniforms = unsafe {
                gl.get_active_uniform_block_parameter_i32(
                    program,
                    i,
                    GL::UNIFORM_BLOCK_ACTIVE_UNIFORMS,
                )
            };

            let mut uniform_block_param_indices = Vec::with_capacity(num_uniforms as usize);
            unsafe {
                gl.get_active_uniform_block_parameter_i32_slice(
                    program,
                    i,
                    GL::UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES,
                    &mut uniform_block_param_indices,
                );
            }

            for item in uniform_block_param_indices {
                all_uniform_block_param_indices.insert(item as u32);
            }

            unsafe {
                gl.uniform_block_binding(program, i, i);
            }

            active_uniform_blocks.insert(uniform_block_name, ActiveUniformBlock { index: i });
        }

        let num_active_uniforms =
            unsafe { gl.get_program_parameter_i32(program, GL::ACTIVE_UNIFORMS) as u32 };

        let mut active_uniforms = HashMap::<String, ActiveUniform>::new();
        for i in 0..num_active_uniforms {
            let uniform_info = unsafe { gl.get_active_uniform(program, i) }
                .ok_or_else(|| format!("Could not obtain uniform info for uniform at index {i}"))?;

            // remove the array suffix off the name for array types
            let mut name = uniform_info.name.trim();

            if name.ends_with(']') {
                if let Some(start_index) = name.rfind('[') {
                    let (before, _after) = name.split_at(start_index);
                    name = before;
                } else {
                    name = name.trim_matches(']');
                }
            }

            // exclude uniform block parameters here since they are uploaded seprately
            if all_uniform_block_param_indices.contains(&i) {
                continue;
            }

            // for sampler uniform types we need to store sampler objects
            // can't seem to do this for wasm so do it at runtime instead
            // let uniform_location = unsafe { gl.get_uniform_location(program, name) }
            //    .ok_or_else(|| format!("Could not find uniform location for '{name}'"))?;

            active_uniforms.insert(
                name.to_string(),
                ActiveUniform {
                    ty: ActiveUniformType::from(uniform_info.utype),
                    size: uniform_info.size as u32,
                    //location: uniform_location.clone(),
                },
            );
        }

        let num_active_transform_feedback_varyings = unsafe {
            gl.get_program_parameter_i32(program, GL::TRANSFORM_FEEDBACK_VARYINGS) as u32
        };

        let mut active_transform_feedback =
            HashMap::<String, ActiveTransformFeedbackVarying>::new();
        for i in 0..num_active_transform_feedback_varyings {
            let transform_feedback_info = unsafe { gl.get_transform_feedback_varying(program, i) }
                .ok_or_else(|| {
                    format!("Could not obtain transform feedback varying info at index {i}")
                })?;

            active_transform_feedback.insert(
                transform_feedback_info.name,
                ActiveTransformFeedbackVarying { index: i },
            );
        }

        Ok(Shader {
            program,
            active_attributes,
            active_uniform_blocks,
            active_uniforms,
            active_transform_feedback,
            transform_feedback: resource.transform_feedback,
            deleted: false,
        })
    }

    pub fn info(&self, gl: &glow::Context) -> ShaderInfo {
        let Self { program, .. } = self;

        let active = unsafe { gl.is_program(*program) };
        let info_log = unsafe { gl.get_program_info_log(*program) };

        let delete_status = unsafe { gl.get_program_parameter_i32(*program, GL::DELETE_STATUS) };
        let link_status = unsafe { gl.get_program_parameter_i32(*program, GL::LINK_STATUS) };
        let validate_status =
            unsafe { gl.get_program_parameter_i32(*program, GL::VALIDATE_STATUS) };
        let attached_shaders =
            unsafe { gl.get_program_parameter_i32(*program, GL::ATTACHED_SHADERS) };
        let active_attributes =
            unsafe { gl.get_program_parameter_i32(*program, GL::ACTIVE_ATTRIBUTES) };
        let active_uniforms =
            unsafe { gl.get_program_parameter_i32(*program, GL::ACTIVE_UNIFORMS) };
        let transform_feedback_buffer_mode =
            unsafe { gl.get_program_parameter_i32(*program, GL::TRANSFORM_FEEDBACK_BUFFER_MODE) };
        let transform_feedback_varyings =
            unsafe { gl.get_program_parameter_i32(*program, GL::TRANSFORM_FEEDBACK_VARYINGS) };
        let active_uniform_blocks =
            unsafe { gl.get_program_parameter_i32(*program, GL::ACTIVE_UNIFORM_BLOCKS) };

        ShaderInfo {
            active,
            info_log,
            delete_status: delete_status == 1,
            link_status: link_status == 1,
            validate_status: validate_status == 1,
            attached_shaders,
            active_attributes,
            active_uniforms,
            transform_feedback_buffer_mode: ShaderTransformFeedbackBufferMode::from(
                transform_feedback_buffer_mode as u32,
            ),
            transform_feedback_varyings,
            active_uniform_blocks,
        }
    }
}

impl Resource for Shader {
    fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_program(self.program) };
        self.deleted = true;
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Shader dropped without being deleted");
        }
    }
}
