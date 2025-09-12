use std::{collections::HashSet, sync::LazyLock};

use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformFeedbackBufferMode {
    InterleavedAttribs,
    SeparateAttribs,
}

impl From<TransformFeedbackBufferMode> for u32 {
    fn from(value: TransformFeedbackBufferMode) -> Self {
        match value {
            TransformFeedbackBufferMode::InterleavedAttribs => GL::INTERLEAVED_ATTRIBS,
            TransformFeedbackBufferMode::SeparateAttribs => GL::SEPARATE_ATTRIBS,
        }
    }
}

impl From<u32> for TransformFeedbackBufferMode {
    fn from(value: u32) -> Self {
        match value {
            GL::INTERLEAVED_ATTRIBS => TransformFeedbackBufferMode::InterleavedAttribs,
            GL::SEPARATE_ATTRIBS => TransformFeedbackBufferMode::SeparateAttribs,
            _ => TransformFeedbackBufferMode::InterleavedAttribs,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DerivativeHint {
    Fastest,
    Nicest,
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


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActiveUniformType {
    FLOAT,
    FLOAT_VEC2,
    FLOAT_VEC3,
    FLOAT_VEC4,
    INT,
    INT_VEC2,
    INT_VEC3,
    INT_VEC4,
    UNSIGNED_INT,
    UNSIGNED_INT_VEC2,
    UNSIGNED_INT_VEC3,
    UNSIGNED_INT_VEC4,
    BOOL,
    BOOL_VEC2,
    BOOL_VEC3,
    BOOL_VEC4,
    FLOAT_MAT2,
    FLOAT_MAT3,
    FLOAT_MAT4,
    FLOAT_MAT2x3,
    FLOAT_MAT2x4,
    FLOAT_MAT3x2,
    FLOAT_MAT3x4,
    FLOAT_MAT4x2,
    FLOAT_MAT4x3,
    SAMPLER_2D,
    SAMPLER_2D_SHADOW,
    SAMPLER_2D_ARRAY,
    SAMPLER_2D_ARRAY_SHADOW,
    SAMPLER_3D,
    SAMPLER_CUBE,
    SAMPLER_CUBE_SHADOW,
    INT_SAMPLER_2D,
    INT_SAMPLER_2D_ARRAY,
    INT_SAMPLER_3D,
    INT_SAMPLER_CUBE,
    UNSIGNED_INT_SAMPLER_2D,
    UNSIGNED_INT_SAMPLER_2D_ARRAY,
    UNSIGNED_INT_SAMPLER_3D,
    UNSIGNED_INT_SAMPLER_CUBE,
}

impl From<u32> for ActiveUniformType {
    fn from(value: u32) -> Self {
        match value {
            GL::FLOAT => ActiveUniformType::FLOAT,
            GL::FLOAT_VEC2 => ActiveUniformType::FLOAT_VEC2,
            GL::FLOAT_VEC3 => ActiveUniformType::FLOAT_VEC3,
            GL::FLOAT_VEC4 => ActiveUniformType::FLOAT_VEC4,
            GL::INT => ActiveUniformType::INT,
            GL::INT_VEC2 => ActiveUniformType::INT_VEC2,
            GL::INT_VEC3 => ActiveUniformType::INT_VEC3,
            GL::INT_VEC4 => ActiveUniformType::INT_VEC4,
            GL::UNSIGNED_INT => ActiveUniformType::UNSIGNED_INT,
            GL::UNSIGNED_INT_VEC2 => ActiveUniformType::UNSIGNED_INT_VEC2,
            GL::UNSIGNED_INT_VEC3 => ActiveUniformType::UNSIGNED_INT_VEC3,
            GL::UNSIGNED_INT_VEC4 => ActiveUniformType::UNSIGNED_INT_VEC4,
            GL::BOOL => ActiveUniformType::BOOL,
            GL::BOOL_VEC2 => ActiveUniformType::BOOL_VEC2,
            GL::BOOL_VEC3 => ActiveUniformType::BOOL_VEC3,
            GL::BOOL_VEC4 => ActiveUniformType::BOOL_VEC4,
            GL::FLOAT_MAT2 => ActiveUniformType::FLOAT_MAT2,
            GL::FLOAT_MAT3 => ActiveUniformType::FLOAT_MAT3,
            GL::FLOAT_MAT4 => ActiveUniformType::FLOAT_MAT4,
            GL::FLOAT_MAT2x3 => ActiveUniformType::FLOAT_MAT2x3,
            GL::FLOAT_MAT2x4 => ActiveUniformType::FLOAT_MAT2x4,
            GL::FLOAT_MAT3x2 => ActiveUniformType::FLOAT_MAT3x2,
            GL::FLOAT_MAT3x4 => ActiveUniformType::FLOAT_MAT3x4,
            GL::FLOAT_MAT4x2 => ActiveUniformType::FLOAT_MAT4x2,
            GL::FLOAT_MAT4x3 => ActiveUniformType::FLOAT_MAT4x3,
            GL::SAMPLER_2D => ActiveUniformType::SAMPLER_2D,
            GL::SAMPLER_2D_SHADOW => ActiveUniformType::SAMPLER_2D_SHADOW,
            GL::SAMPLER_2D_ARRAY => ActiveUniformType::SAMPLER_2D_ARRAY,
            GL::SAMPLER_2D_ARRAY_SHADOW => ActiveUniformType::SAMPLER_2D_ARRAY_SHADOW,
            GL::SAMPLER_3D => ActiveUniformType::SAMPLER_3D,
            GL::SAMPLER_CUBE => ActiveUniformType::SAMPLER_CUBE,
            GL::SAMPLER_CUBE_SHADOW => ActiveUniformType::SAMPLER_CUBE_SHADOW,
            GL::INT_SAMPLER_2D => ActiveUniformType::INT_SAMPLER_2D,
            GL::INT_SAMPLER_2D_ARRAY => ActiveUniformType::INT_SAMPLER_2D_ARRAY,
            GL::INT_SAMPLER_3D => ActiveUniformType::INT_SAMPLER_3D,
            GL::INT_SAMPLER_CUBE => ActiveUniformType::INT_SAMPLER_CUBE,
            GL::UNSIGNED_INT_SAMPLER_2D => ActiveUniformType::UNSIGNED_INT_SAMPLER_2D,
            GL::UNSIGNED_INT_SAMPLER_2D_ARRAY => ActiveUniformType::UNSIGNED_INT_SAMPLER_2D_ARRAY,
            GL::UNSIGNED_INT_SAMPLER_3D => ActiveUniformType::UNSIGNED_INT_SAMPLER_3D,
            GL::UNSIGNED_INT_SAMPLER_CUBE => ActiveUniformType::UNSIGNED_INT_SAMPLER_CUBE,
            _ => ActiveUniformType::FLOAT,
        }
    }
}

impl From<ActiveUniformType> for u32 {
    fn from(value: ActiveUniformType) -> Self {
        match value {
            ActiveUniformType::FLOAT => GL::FLOAT,
            ActiveUniformType::FLOAT_VEC2 => GL::FLOAT_VEC2,
            ActiveUniformType::FLOAT_VEC3 => GL::FLOAT_VEC3,
            ActiveUniformType::FLOAT_VEC4 => GL::FLOAT_VEC4,
            ActiveUniformType::INT => GL::INT,
            ActiveUniformType::INT_VEC2 => GL::INT_VEC2,
            ActiveUniformType::INT_VEC3 => GL::INT_VEC3,
            ActiveUniformType::INT_VEC4 => GL::INT_VEC4,
            ActiveUniformType::UNSIGNED_INT => GL::UNSIGNED_INT,
            ActiveUniformType::UNSIGNED_INT_VEC2 => GL::UNSIGNED_INT_VEC2,
            ActiveUniformType::UNSIGNED_INT_VEC3 => GL::UNSIGNED_INT_VEC3,
            ActiveUniformType::UNSIGNED_INT_VEC4 => GL::UNSIGNED_INT_VEC4,
            ActiveUniformType::BOOL => GL::BOOL,
            ActiveUniformType::BOOL_VEC2 => GL::BOOL_VEC2,
            ActiveUniformType::BOOL_VEC3 => GL::BOOL_VEC3,
            ActiveUniformType::BOOL_VEC4 => GL::BOOL_VEC4,
            ActiveUniformType::FLOAT_MAT2 => GL::FLOAT_MAT2,
            ActiveUniformType::FLOAT_MAT3 => GL::FLOAT_MAT3,
            ActiveUniformType::FLOAT_MAT4 => GL::FLOAT_MAT4,
            ActiveUniformType::FLOAT_MAT2x3 => GL::FLOAT_MAT2x3,
            ActiveUniformType::FLOAT_MAT2x4 => GL::FLOAT_MAT2x4,
            ActiveUniformType::FLOAT_MAT3x2 => GL::FLOAT_MAT3x2,
            ActiveUniformType::FLOAT_MAT3x4 => GL::FLOAT_MAT3x4,
            ActiveUniformType::FLOAT_MAT4x2 => GL::FLOAT_MAT4x2,
            ActiveUniformType::FLOAT_MAT4x3 => GL::FLOAT_MAT4x3,
            ActiveUniformType::SAMPLER_2D => GL::SAMPLER_2D,
            ActiveUniformType::SAMPLER_2D_SHADOW => GL::SAMPLER_2D_SHADOW,
            ActiveUniformType::SAMPLER_2D_ARRAY => GL::SAMPLER_2D_ARRAY,
            ActiveUniformType::SAMPLER_2D_ARRAY_SHADOW => GL::SAMPLER_2D_ARRAY_SHADOW,
            ActiveUniformType::SAMPLER_3D => GL::SAMPLER_3D,
            ActiveUniformType::SAMPLER_CUBE => GL::SAMPLER_CUBE,
            ActiveUniformType::SAMPLER_CUBE_SHADOW => GL::SAMPLER_CUBE_SHADOW,
            ActiveUniformType::INT_SAMPLER_2D => GL::INT_SAMPLER_2D,
            ActiveUniformType::INT_SAMPLER_2D_ARRAY => GL::INT_SAMPLER_2D_ARRAY,
            ActiveUniformType::INT_SAMPLER_3D => GL::INT_SAMPLER_3D,
            ActiveUniformType::INT_SAMPLER_CUBE => GL::INT_SAMPLER_CUBE,
            ActiveUniformType::UNSIGNED_INT_SAMPLER_2D => GL::UNSIGNED_INT_SAMPLER_2D,
            ActiveUniformType::UNSIGNED_INT_SAMPLER_2D_ARRAY => GL::UNSIGNED_INT_SAMPLER_2D_ARRAY,
            ActiveUniformType::UNSIGNED_INT_SAMPLER_3D => GL::UNSIGNED_INT_SAMPLER_3D,
            ActiveUniformType::UNSIGNED_INT_SAMPLER_CUBE => GL::UNSIGNED_INT_SAMPLER_CUBE,
        }
    }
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
