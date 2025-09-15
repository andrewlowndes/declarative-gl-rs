use glow as GL;
use std::{collections::HashSet, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShaderTransformFeedbackBufferMode {
    InterleavedAttribs,
    #[default]
    SeparateAttribs,
}

impl From<ShaderTransformFeedbackBufferMode> for u32 {
    fn from(value: ShaderTransformFeedbackBufferMode) -> Self {
        match value {
            ShaderTransformFeedbackBufferMode::InterleavedAttribs => GL::INTERLEAVED_ATTRIBS,
            ShaderTransformFeedbackBufferMode::SeparateAttribs => GL::SEPARATE_ATTRIBS,
        }
    }
}

impl From<u32> for ShaderTransformFeedbackBufferMode {
    fn from(value: u32) -> Self {
        match value {
            GL::INTERLEAVED_ATTRIBS => ShaderTransformFeedbackBufferMode::InterleavedAttribs,
            GL::SEPARATE_ATTRIBS => ShaderTransformFeedbackBufferMode::SeparateAttribs,
            _ => ShaderTransformFeedbackBufferMode::InterleavedAttribs,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DerivativeHint {
    Fastest,
    Nicest,
    #[default]
    DontCare,
}

impl From<DerivativeHint> for u32 {
    fn from(value: DerivativeHint) -> Self {
        match value {
            DerivativeHint::Fastest => GL::FASTEST,
            DerivativeHint::Nicest => GL::NICEST,
            DerivativeHint::DontCare => GL::DONT_CARE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ActiveUniformType {
    #[default]
    Float,
    FloatVec2,
    FloatVec3,
    FloatVec4,
    Int,
    IntVec2,
    IntVec3,
    IntVec4,
    UnsignedInt,
    UnsignedIntVec2,
    UnsignedIntVec3,
    UnsignedIntVec4,
    Bool,
    BoolVec2,
    BoolVec3,
    BoolVec4,
    FloatMat2,
    FloatMat3,
    FloatMat4,
    FloatMat2x3,
    FloatMat2x4,
    FloatMat3x2,
    FloatMat3x4,
    FloatMat4x2,
    FloatMat4x3,
    Sampler2d,
    Sampler2dShadow,
    Sampler2dArray,
    Sampler2dArrayShadow,
    Sampler3d,
    SamplerCube,
    SamplerCubeShadow,
    IntSampler2d,
    IntSampler2dArray,
    IntSampler3d,
    IntSamplerCube,
    UnsignedIntSampler2d,
    UnsignedIntSampler2dArray,
    UnsignedIntSampler3d,
    UnsignedIntSamplerCube,
}

impl From<u32> for ActiveUniformType {
    fn from(value: u32) -> Self {
        match value {
            GL::FLOAT => ActiveUniformType::Float,
            GL::FLOAT_VEC2 => ActiveUniformType::FloatVec2,
            GL::FLOAT_VEC3 => ActiveUniformType::FloatVec3,
            GL::FLOAT_VEC4 => ActiveUniformType::FloatVec4,
            GL::INT => ActiveUniformType::Int,
            GL::INT_VEC2 => ActiveUniformType::IntVec2,
            GL::INT_VEC3 => ActiveUniformType::IntVec3,
            GL::INT_VEC4 => ActiveUniformType::IntVec4,
            GL::UNSIGNED_INT => ActiveUniformType::UnsignedInt,
            GL::UNSIGNED_INT_VEC2 => ActiveUniformType::UnsignedIntVec2,
            GL::UNSIGNED_INT_VEC3 => ActiveUniformType::UnsignedIntVec3,
            GL::UNSIGNED_INT_VEC4 => ActiveUniformType::UnsignedIntVec4,
            GL::BOOL => ActiveUniformType::Bool,
            GL::BOOL_VEC2 => ActiveUniformType::BoolVec2,
            GL::BOOL_VEC3 => ActiveUniformType::BoolVec3,
            GL::BOOL_VEC4 => ActiveUniformType::BoolVec4,
            GL::FLOAT_MAT2 => ActiveUniformType::FloatMat2,
            GL::FLOAT_MAT3 => ActiveUniformType::FloatMat3,
            GL::FLOAT_MAT4 => ActiveUniformType::FloatMat4,
            GL::FLOAT_MAT2x3 => ActiveUniformType::FloatMat2x3,
            GL::FLOAT_MAT2x4 => ActiveUniformType::FloatMat2x4,
            GL::FLOAT_MAT3x2 => ActiveUniformType::FloatMat3x2,
            GL::FLOAT_MAT3x4 => ActiveUniformType::FloatMat3x4,
            GL::FLOAT_MAT4x2 => ActiveUniformType::FloatMat4x2,
            GL::FLOAT_MAT4x3 => ActiveUniformType::FloatMat4x3,
            GL::SAMPLER_2D => ActiveUniformType::Sampler2d,
            GL::SAMPLER_2D_SHADOW => ActiveUniformType::Sampler2dShadow,
            GL::SAMPLER_2D_ARRAY => ActiveUniformType::Sampler2dArray,
            GL::SAMPLER_2D_ARRAY_SHADOW => ActiveUniformType::Sampler2dArrayShadow,
            GL::SAMPLER_3D => ActiveUniformType::Sampler3d,
            GL::SAMPLER_CUBE => ActiveUniformType::SamplerCube,
            GL::SAMPLER_CUBE_SHADOW => ActiveUniformType::SamplerCubeShadow,
            GL::INT_SAMPLER_2D => ActiveUniformType::IntSampler2d,
            GL::INT_SAMPLER_2D_ARRAY => ActiveUniformType::IntSampler2dArray,
            GL::INT_SAMPLER_3D => ActiveUniformType::IntSampler3d,
            GL::INT_SAMPLER_CUBE => ActiveUniformType::IntSamplerCube,
            GL::UNSIGNED_INT_SAMPLER_2D => ActiveUniformType::UnsignedIntSampler2d,
            GL::UNSIGNED_INT_SAMPLER_2D_ARRAY => ActiveUniformType::UnsignedIntSampler2dArray,
            GL::UNSIGNED_INT_SAMPLER_3D => ActiveUniformType::UnsignedIntSampler3d,
            GL::UNSIGNED_INT_SAMPLER_CUBE => ActiveUniformType::UnsignedIntSamplerCube,
            _ => ActiveUniformType::Float,
        }
    }
}

impl From<ActiveUniformType> for u32 {
    fn from(value: ActiveUniformType) -> Self {
        match value {
            ActiveUniformType::Float => GL::FLOAT,
            ActiveUniformType::FloatVec2 => GL::FLOAT_VEC2,
            ActiveUniformType::FloatVec3 => GL::FLOAT_VEC3,
            ActiveUniformType::FloatVec4 => GL::FLOAT_VEC4,
            ActiveUniformType::Int => GL::INT,
            ActiveUniformType::IntVec2 => GL::INT_VEC2,
            ActiveUniformType::IntVec3 => GL::INT_VEC3,
            ActiveUniformType::IntVec4 => GL::INT_VEC4,
            ActiveUniformType::UnsignedInt => GL::UNSIGNED_INT,
            ActiveUniformType::UnsignedIntVec2 => GL::UNSIGNED_INT_VEC2,
            ActiveUniformType::UnsignedIntVec3 => GL::UNSIGNED_INT_VEC3,
            ActiveUniformType::UnsignedIntVec4 => GL::UNSIGNED_INT_VEC4,
            ActiveUniformType::Bool => GL::BOOL,
            ActiveUniformType::BoolVec2 => GL::BOOL_VEC2,
            ActiveUniformType::BoolVec3 => GL::BOOL_VEC3,
            ActiveUniformType::BoolVec4 => GL::BOOL_VEC4,
            ActiveUniformType::FloatMat2 => GL::FLOAT_MAT2,
            ActiveUniformType::FloatMat3 => GL::FLOAT_MAT3,
            ActiveUniformType::FloatMat4 => GL::FLOAT_MAT4,
            ActiveUniformType::FloatMat2x3 => GL::FLOAT_MAT2x3,
            ActiveUniformType::FloatMat2x4 => GL::FLOAT_MAT2x4,
            ActiveUniformType::FloatMat3x2 => GL::FLOAT_MAT3x2,
            ActiveUniformType::FloatMat3x4 => GL::FLOAT_MAT3x4,
            ActiveUniformType::FloatMat4x2 => GL::FLOAT_MAT4x2,
            ActiveUniformType::FloatMat4x3 => GL::FLOAT_MAT4x3,
            ActiveUniformType::Sampler2d => GL::SAMPLER_2D,
            ActiveUniformType::Sampler2dShadow => GL::SAMPLER_2D_SHADOW,
            ActiveUniformType::Sampler2dArray => GL::SAMPLER_2D_ARRAY,
            ActiveUniformType::Sampler2dArrayShadow => GL::SAMPLER_2D_ARRAY_SHADOW,
            ActiveUniformType::Sampler3d => GL::SAMPLER_3D,
            ActiveUniformType::SamplerCube => GL::SAMPLER_CUBE,
            ActiveUniformType::SamplerCubeShadow => GL::SAMPLER_CUBE_SHADOW,
            ActiveUniformType::IntSampler2d => GL::INT_SAMPLER_2D,
            ActiveUniformType::IntSampler2dArray => GL::INT_SAMPLER_2D_ARRAY,
            ActiveUniformType::IntSampler3d => GL::INT_SAMPLER_3D,
            ActiveUniformType::IntSamplerCube => GL::INT_SAMPLER_CUBE,
            ActiveUniformType::UnsignedIntSampler2d => GL::UNSIGNED_INT_SAMPLER_2D,
            ActiveUniformType::UnsignedIntSampler2dArray => GL::UNSIGNED_INT_SAMPLER_2D_ARRAY,
            ActiveUniformType::UnsignedIntSampler3d => GL::UNSIGNED_INT_SAMPLER_3D,
            ActiveUniformType::UnsignedIntSamplerCube => GL::UNSIGNED_INT_SAMPLER_CUBE,
        }
    }
}

pub static UNIFORM_SAMPLER_TYPES: LazyLock<HashSet<ActiveUniformType>> = LazyLock::new(|| {
    HashSet::from([
        ActiveUniformType::Sampler2d,
        ActiveUniformType::Sampler2dShadow,
        ActiveUniformType::Sampler2dArray,
        ActiveUniformType::Sampler2dArrayShadow,
        ActiveUniformType::Sampler3d,
        ActiveUniformType::SamplerCube,
        ActiveUniformType::SamplerCubeShadow,
        ActiveUniformType::IntSampler2d,
        ActiveUniformType::IntSampler2dArray,
        ActiveUniformType::IntSampler3d,
        ActiveUniformType::IntSamplerCube,
        ActiveUniformType::UnsignedIntSampler2d,
        ActiveUniformType::UnsignedIntSampler2dArray,
        ActiveUniformType::UnsignedIntSampler3d,
        ActiveUniformType::UnsignedIntSamplerCube,
    ])
});
