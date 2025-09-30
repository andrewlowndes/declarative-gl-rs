use crate::{
    constants::{
        SamplerCompareFunc, SamplerCompareMode, SamplerMagFilter, SamplerMinFilter, SamplerWrap,
    },
    resource::Resource,
    utils::BoxedError,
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

pub struct Sampler {
    pub sampler: glow::Sampler,
    deleted: bool,
}

impl Sampler {
    pub fn new(gl: &glow::Context, params: CreateSampler) -> Result<Self, BoxedError> {
        let sampler = unsafe { gl.create_sampler()? };

        Self::update_sampler_params(gl, sampler, params);

        Ok(Self {
            sampler,
            deleted: false,
        })
    }

    fn update_sampler_params(gl: &glow::Context, sampler: glow::Sampler, params: CreateSampler) {
        // TODO: only effective with multiple levels (mipmaps)
        if let Some(max_lod) = &params.max_lod {
            unsafe {
                gl.sampler_parameter_f32(sampler, GL::TEXTURE_MAX_LOD, *max_lod);
            }
        }

        if let Some(min_lod) = &params.min_lod {
            unsafe {
                gl.sampler_parameter_f32(sampler, GL::TEXTURE_MIN_LOD, *min_lod);
            }
        }

        // TODO: compare functions only have effect with depth textures
        if let Some(compare_func) = params.compare_func {
            unsafe {
                gl.sampler_parameter_i32(
                    sampler,
                    GL::TEXTURE_COMPARE_FUNC,
                    u32::from(compare_func) as i32,
                );
            }
        }

        if let Some(compare_mode) = params.compare_mode {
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
                u32::from(params.mag_filter) as i32,
            );
            gl.sampler_parameter_i32(
                sampler,
                GL::TEXTURE_MIN_FILTER,
                u32::from(params.min_filter) as i32,
            );
            gl.sampler_parameter_i32(sampler, GL::TEXTURE_WRAP_R, u32::from(params.wrap_r) as i32);
            gl.sampler_parameter_i32(sampler, GL::TEXTURE_WRAP_S, u32::from(params.wrap_s) as i32);
            gl.sampler_parameter_i32(sampler, GL::TEXTURE_WRAP_T, u32::from(params.wrap_t) as i32);
        }

        if let Some(max_anisotropy) = params.max_anisotropy {
            unsafe {
                gl.sampler_parameter_f32(sampler, GL::TEXTURE_MAX_ANISOTROPY_EXT, max_anisotropy);
            }
        }
    }

    pub fn update(&self, gl: &glow::Context, params: CreateSampler) {
        Self::update_sampler_params(gl, self.sampler, params);
    }

    pub fn info(&self, gl: &glow::Context) -> SamplerInfo {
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

impl Resource for Sampler {
    fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_sampler(self.sampler) };
        self.deleted = true;
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Sampler dropped without being deleted");
        }
    }
}
