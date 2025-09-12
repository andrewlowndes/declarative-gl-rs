use std::collections::{HashMap, HashSet};
use glow::{self as GL, HasContext};
use crate::{constants::shader::{ActiveUniformType, DerivativeHint, TransformFeedbackBufferMode}, utils::BoxedError};

pub struct ShaderStage {
    pub source: String,
}

pub struct TransformFeedback {
    pub buffer_mode: TransformFeedbackBufferMode,
    pub varyings: Vec<String>,
}

pub struct CreateShader {
    pub vertex_shader: ShaderStage,
    pub fragment_shader: ShaderStage,
    pub transform_feedback: Option<TransformFeedback>,
    pub derivative_hint: Option<DerivativeHint>,
}

pub struct ActiveUniformBlock {
    pub index: u32,
}

pub struct ActiveAttribute {
    pub location: u32,
}

pub struct ActiveUniform<GLContext: HasContext> {
    pub ty: ActiveUniformType,
    pub size: u32,
    pub location: GLContext::UniformLocation,
}

pub struct ActiveTransformFeedbackVarying {
    pub index: u32,
}

pub struct Shader<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub program: GLContext::Program,
    pub resource: CreateShader,
    
    pub activeUniformBlocks: HashMap<String, ActiveUniformBlock>,
    pub activeAttributes: HashMap<String, ActiveAttribute>,
    pub activeUniforms: HashMap<String, ActiveUniform<GLContext>>,
    pub activeTransformFeedback: HashMap<String, ActiveTransformFeedbackVarying>,
}

pub struct ShaderInfo {
    pub active: bool,
    pub infoLog: String,
    pub deleteStatus: bool,
    pub linkStatus: bool,
    pub validateStatus: bool,
    pub attachedShaders: i32,
    pub activeAttributes: i32,
    pub activeUniforms: i32,
    pub transformFeedbackBufferMode: TransformFeedbackBufferMode,
    pub transformFeedbackVaryings: i32,
    pub activeUniformBlocks: i32,
}

impl<'a, GLContext: HasContext> Shader<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateShader) -> Result<Self, BoxedError> {
        if let Some(derivative_hint) = resource.derivative_hint {
            unsafe { gl.hint(GL::FRAGMENT_SHADER_DERIVATIVE_HINT, derivative_hint.into()) };
        }

        let vertexShader = unsafe { gl.create_shader(GL::VERTEX_SHADER)? };

        unsafe { gl.shader_source(vertexShader, &resource.vertex_shader.source) };
        unsafe { gl.compile_shader(vertexShader); }

        if !unsafe { gl.get_shader_compile_status(vertexShader)} {
            let info = unsafe { gl.get_shader_info_log(vertexShader) };
            Err(format!("Could not compile vertex shader. {info}"))?;
        }

        let fragmentShader = unsafe { gl.create_shader(GL::FRAGMENT_SHADER)? };

        unsafe { gl.shader_source(fragmentShader, &resource.fragment_shader.source); }
        unsafe { gl.compile_shader(fragmentShader); }

        if !unsafe { gl.get_shader_compile_status(fragmentShader) } {
            let info = unsafe { gl.get_shader_info_log(fragmentShader) };
            Err(format!("Could not compile fragment shader. {info}"))?;
        }

        let program = unsafe { gl.create_program()? };

        unsafe { gl.attach_shader(program, vertexShader); }
        unsafe { gl.attach_shader(program, fragmentShader); }

        if let Some(transform_feedback) = &resource.transform_feedback {
            unsafe { gl.transform_feedback_varyings(program, &transform_feedback.varyings.iter().map(AsRef::as_ref).collect::<Vec<_>>(), transform_feedback.buffer_mode.into()); }
        }

        unsafe { gl.link_program(program); }
        //gl.validate_program(program); // noop on some platforms

        if unsafe { !gl.get_program_link_status(program) } {
            let info = unsafe { gl.get_program_info_log(program) };
            Err(format!("Could not link shader program. {info}"))?;
        }

        unsafe { gl.detach_shader(program, vertexShader); }
        unsafe { gl.detach_shader(program, fragmentShader); }
        unsafe { gl.delete_shader(vertexShader); }
        unsafe { gl.delete_shader(fragmentShader); }

        // some info about the program so references can be associated more quickly at runtime
        let numActiveAttributes = unsafe { gl.get_program_parameter_i32(program, GL::ACTIVE_ATTRIBUTES) as u32 };
        let mut activeAttributes = HashMap::<String, ActiveAttribute>::new();

        for i in 0..numActiveAttributes {
            let attribInfo = unsafe { gl.get_active_attribute(program, i) }.ok_or_else(|| format!("Failed to get active attribute at index {i}"))?;

            // ignore any built-in attributes
            if attribInfo.name.starts_with("gl_") {
                continue;
            }

            let location = unsafe { gl.get_attrib_location(program, &attribInfo.name) }.ok_or_else(|| format!("Failed to get active attribute location for {}", attribInfo.name))?;

            activeAttributes.insert(attribInfo.name, ActiveAttribute {
                location
            });
        }

        let numActiveUniformBlocks = unsafe { gl.get_program_parameter_i32(program, GL::ACTIVE_UNIFORM_BLOCKS) as u32 };
        let mut activeUniformBlocks = HashMap::<String, ActiveUniformBlock>::new();
        let mut allUniformBlockParamIndices = HashSet::<u32>::new();

        for i in 0..numActiveUniformBlocks {
            let uniformBlockName = unsafe { gl.get_active_uniform_block_name(program, i) };

            let num_uniforms = unsafe { gl.get_active_uniform_block_parameter_i32(program, i, GL::UNIFORM_BLOCK_ACTIVE_UNIFORMS) };

            let mut uniformBlockParamIndices = Vec::with_capacity(num_uniforms as usize);
            unsafe { gl.get_active_uniform_block_parameter_i32_slice(program, i, GL::UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES, &mut uniformBlockParamIndices); }

            for item in uniformBlockParamIndices {
                allUniformBlockParamIndices.insert(item as u32);
            }

            unsafe { gl.uniform_block_binding(program, i, i); }

            activeUniformBlocks.insert(uniformBlockName, ActiveUniformBlock {
                index: i,
            });
        }

        let numActiveUniforms = unsafe { gl.get_program_parameter_i32(program, GL::ACTIVE_UNIFORMS) as u32 };
        
        let mut activeUniforms = HashMap::<String, ActiveUniform<GLContext>>::new();
        for i in 0..numActiveUniforms {
            let uniformInfo = unsafe { gl.get_active_uniform(program, i) }.ok_or_else(|| format!("Could not obtain uniform info for uniform at index {i}"))?;

            // remove the array suffix off the name for array types
            let mut name = uniformInfo.name.trim();

            if name.ends_with(']') {
                if let Some(start_index) = name.rfind('[') {
                    let (before, after) = name.split_at(start_index);
                    name = before;
                } else {
                    name = name.trim_matches(']');
                }
            }

            // exclude uniform block parameters here since they are uploaded seprately
            if allUniformBlockParamIndices.contains(&i) {
                continue;
            }

            // for sampler uniform types we need to store sampler objects
            let uniformLocation = unsafe { gl.get_uniform_location(program, name) }.ok_or_else(|| format!("Could not find uniform location for '{name}'"))?;

            activeUniforms.insert(name.to_string(), ActiveUniform {
                ty: ActiveUniformType::from(uniformInfo.utype),
                size: uniformInfo.size as u32,
                location: uniformLocation
            });
        }

        let numActiveTransformFeedbackVaryings = unsafe { gl.get_program_parameter_i32(program, GL::TRANSFORM_FEEDBACK_VARYINGS) as u32 };

        let mut activeTransformFeedback = HashMap::<String, ActiveTransformFeedbackVarying>::new();
        for i in 0..numActiveTransformFeedbackVaryings {
            let transformFeedbackInfo = unsafe { gl.get_transform_feedback_varying(program, i) }.ok_or_else(|| format!("Could not obtain transform feedback varying info at index {i}"))?;

            activeTransformFeedback.insert(transformFeedbackInfo.name, ActiveTransformFeedbackVarying {
                index: i
            });
        }

        Ok(Shader { gl, program, activeAttributes, activeUniformBlocks, activeUniforms, activeTransformFeedback, resource })
    }
    
    pub fn info(&self) -> ShaderInfo {
        let Self { gl, program, .. } = self;
    
        let active = unsafe { gl.is_program(*program) };
        let infoLog = unsafe { gl.get_program_info_log(*program) };

        let deleteStatus = unsafe { gl.get_program_parameter_i32(*program, GL::DELETE_STATUS) };
        let linkStatus = unsafe { gl.get_program_parameter_i32(*program, GL::LINK_STATUS) };
        let validateStatus = unsafe { gl.get_program_parameter_i32(*program, GL::VALIDATE_STATUS) };
        let attachedShaders = unsafe { gl.get_program_parameter_i32(*program, GL::ATTACHED_SHADERS) };
        let activeAttributes = unsafe { gl.get_program_parameter_i32(*program, GL::ACTIVE_ATTRIBUTES) };
        let activeUniforms = unsafe { gl.get_program_parameter_i32(*program, GL::ACTIVE_UNIFORMS) };
        let transformFeedbackBufferMode = unsafe { gl.get_program_parameter_i32(*program, GL::TRANSFORM_FEEDBACK_BUFFER_MODE) };
        let transformFeedbackVaryings = unsafe { gl.get_program_parameter_i32(*program, GL::TRANSFORM_FEEDBACK_VARYINGS) };
        let activeUniformBlocks = unsafe { gl.get_program_parameter_i32(*program, GL::ACTIVE_UNIFORM_BLOCKS) };

        return ShaderInfo {
            active,
            infoLog,
            deleteStatus: deleteStatus == 1,
            linkStatus: linkStatus == 1,
            validateStatus: validateStatus == 1,
            attachedShaders,
            activeAttributes,
            activeUniforms,
            transformFeedbackBufferMode: TransformFeedbackBufferMode::from(transformFeedbackBufferMode as u32),
            transformFeedbackVaryings,
            activeUniformBlocks,
        };
    }

}

impl<'a, GLContext: HasContext> Drop for Shader<'a, GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_program(self.program); }
    }
}
