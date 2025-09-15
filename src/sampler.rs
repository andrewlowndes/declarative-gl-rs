use std::sync::Arc;

use glow::{self as GL, HasContext};

use crate::{
    BoxedError,
    constants::{
        SamplerCompareFunc, SamplerCompareMode, SamplerMagFilter, SamplerMinFilter, SamplerWrap,
    },
};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CreateSampler {
    pub compare_func: Option<SamplerCompareFunc>,
    pub compare_mode: Option<SamplerCompareMode>,
    pub mag_filter: SamplerMagFilter,
    pub min_filter: SamplerMinFilter,
    pub max_lod: Option<f32>,
    pub min_lod: Option<f32>,
    pub wrap_r: SamplerWrap,
    pub wrap_s: SamplerWrap,
    pub wrap_t: SamplerWrap,
    pub max_anisotropy: Option<f32>,
}

pub struct Sampler<GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub sampler: GLContext::Sampler,
}

impl<GLContext: HasContext> Sampler<GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateSampler) -> Result<Self, BoxedError> {
        let sampler = unsafe { gl.create_sampler()? };

        // TODO: only effective with multiple levels (mipmaps)
        if let Some(max_lod) = &resource.max_lod {
            unsafe {
                gl.sampler_parameter_f32(sampler, GL::TEXTURE_MAX_LOD, *max_lod);
            }
        }

        if let Some(min_lod) = &resource.min_lod {
            unsafe {
                gl.sampler_parameter_f32(sampler, GL::TEXTURE_MIN_LOD, *min_lod);
            }
        }

        // TODO: compare functions only have effect with depth textures
        if let Some(compare_func) = resource.compare_func {
            unsafe {
                gl.sampler_parameter_i32(
                    sampler,
                    GL::TEXTURE_COMPARE_FUNC,
                    u32::from(compare_func) as i32,
                );
            }
        }

        if let Some(compare_mode) = resource.compare_mode {
            unsafe {
                gl.sampler_parameter_i32(
                    sampler,
                    GL::TEXTURE_COMPARE_MODE,
                    u32::from(compare_mode) as i32,
                );
            }
        }

        unsafe {
            gl.sampler_parameter_i32(
                sampler,
                GL::TEXTURE_MAG_FILTER,
                u32::from(resource.mag_filter) as i32,
            );
        }
        unsafe {
            gl.sampler_parameter_i32(
                sampler,
                GL::TEXTURE_MIN_FILTER,
                u32::from(resource.min_filter) as i32,
            );
        }
        unsafe {
            gl.sampler_parameter_i32(
                sampler,
                GL::TEXTURE_WRAP_R,
                u32::from(resource.wrap_r) as i32,
            );
        }
        unsafe {
            gl.sampler_parameter_i32(
                sampler,
                GL::TEXTURE_WRAP_S,
                u32::from(resource.wrap_s) as i32,
            );
        }
        unsafe {
            gl.sampler_parameter_i32(
                sampler,
                GL::TEXTURE_WRAP_T,
                u32::from(resource.wrap_t) as i32,
            );
        }

        if let Some(max_anisotropy) = resource.max_anisotropy {
            unsafe {
                gl.sampler_parameter_f32(sampler, GL::TEXTURE_MAX_ANISOTROPY_EXT, max_anisotropy);
            }
        }

        Ok(Self { gl, sampler })
    }
}

impl<GLContext: HasContext> Drop for Sampler<GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_sampler(self.sampler) };
    }
}
