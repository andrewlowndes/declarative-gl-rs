use crate::{
    BoxedError, Resource,
    constants::{
        SamplerCompareFunc, SamplerCompareMode, SamplerMagFilter, SamplerMinFilter, SamplerWrap,
    },
};
use glow::{self as GL, HasContext};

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

#[derive(Debug)]
pub struct SamplerInfo {
    pub compare_func: SamplerCompareFunc,
    pub compare_mode: SamplerCompareMode,
    pub mag_filter: SamplerMagFilter,
    pub min_filter: SamplerMinFilter,
    pub max_lod: f32,
    pub min_lod: f32,
    pub wrap_r: SamplerWrap,
    pub wrap_s: SamplerWrap,
    pub wrap_t: SamplerWrap,
}

pub struct Sampler<GLContext: HasContext> {
    pub sampler: GLContext::Sampler,
    deleted: bool,
}

impl<GLContext: HasContext> Sampler<GLContext> {
    pub fn new(gl: &GLContext, resource: CreateSampler) -> Result<Self, BoxedError> {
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

        Ok(Self {
            sampler,
            deleted: false,
        })
    }

    pub fn info(&self, gl: &GLContext) -> SamplerInfo {
        let compare_func =
            unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_COMPARE_FUNC) };
        let compare_mode =
            unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_COMPARE_MODE) };
        let mag_filter =
            unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_MAG_FILTER) };
        let max_lod = unsafe { gl.get_sampler_parameter_f32(self.sampler, GL::TEXTURE_MAX_LOD) };
        let min_filter =
            unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_MIN_FILTER) };
        let min_lod = unsafe { gl.get_sampler_parameter_f32(self.sampler, GL::TEXTURE_MIN_LOD) };
        let wrap_r = unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_WRAP_R) };
        let wrap_s = unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_WRAP_S) };
        let wrap_t = unsafe { gl.get_sampler_parameter_i32(self.sampler, GL::TEXTURE_WRAP_T) };

        SamplerInfo {
            compare_func: (compare_func as u32).into(),
            compare_mode: (compare_mode as u32).into(),
            mag_filter: (mag_filter as u32).into(),
            max_lod,
            min_filter: (min_filter as u32).into(),
            min_lod,
            wrap_r: (wrap_r as u32).into(),
            wrap_s: (wrap_s as u32).into(),
            wrap_t: (wrap_t as u32).into(),
        }
    }
}

impl<GLContext: HasContext> Resource<GLContext> for Sampler<GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        unsafe { gl.delete_sampler(self.sampler) };
        self.deleted = true;
    }
}

impl<GLContext: HasContext> Drop for Sampler<GLContext> {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Sampler dropped without being deleted");
        }
    }
}
