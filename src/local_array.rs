#[derive(Debug, Clone)]
pub enum LocalArray {
    Int8(Vec<i8>),
    Uint8(Vec<u8>),
    Int16(Vec<i16>),
    Uint16(Vec<u16>),
    Int32(Vec<i32>),
    Uint32(Vec<u32>),
    Float32(Vec<f32>),
    Float64(Vec<f64>),
}

impl LocalArray {
    pub fn as_int8(&self) -> Option<&[i8]> {
        match self {
            Self::Int8(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_uint8(&self) -> Option<&[u8]> {
        match self {
            Self::Uint8(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_int16(&self) -> Option<&[i16]> {
        match self {
            Self::Int16(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_uint16(&self) -> Option<&[u16]> {
        match self {
            Self::Uint16(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_int32(&self) -> Option<&[i32]> {
        match self {
            Self::Int32(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_uint32(&self) -> Option<&[u32]> {
        match self {
            Self::Uint32(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_float32(&self) -> Option<&[f32]> {
        match self {
            Self::Float32(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_float64(&self) -> Option<&[f64]> {
        match self {
            Self::Float64(val) => Some(val),
            _ => None,
        }
    }

    pub fn as_mut_int8(&mut self) -> Option<&mut [i8]> {
        match self {
            Self::Int8(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_uint8(&mut self) -> Option<&mut [u8]> {
        match self {
            Self::Uint8(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_int16(&mut self) -> Option<&mut [i16]> {
        match self {
            Self::Int16(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_uint16(&mut self) -> Option<&mut [u16]> {
        match self {
            Self::Uint16(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_int32(&mut self) -> Option<&mut [i32]> {
        match self {
            Self::Int32(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_uint32(&mut self) -> Option<&mut [u32]> {
        match self {
            Self::Uint32(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_float32(&mut self) -> Option<&mut [f32]> {
        match self {
            Self::Float32(val) => Some(val),
            _ => None,
        }
    }
    pub fn as_mut_float64(&mut self) -> Option<&mut [f64]> {
        match self {
            Self::Float64(val) => Some(val),
            _ => None,
        }
    }

    pub fn as_u8_slice(&self) -> &[u8] {
        match self {
            LocalArray::Int8(items) => as_u8_slice(items.as_slice()),
            LocalArray::Uint8(items) => items.as_slice(),
            LocalArray::Int16(items) => as_u8_slice(items.as_slice()),
            LocalArray::Uint16(items) => as_u8_slice(items.as_slice()),
            LocalArray::Int32(items) => as_u8_slice(items.as_slice()),
            LocalArray::Uint32(items) => as_u8_slice(items.as_slice()),
            LocalArray::Float32(items) => as_u8_slice(items.as_slice()),
            LocalArray::Float64(items) => as_u8_slice(items.as_slice()),
        }
    }

    pub fn as_mut_u8_slice(&mut self) -> &mut [u8] {
        match self {
            LocalArray::Int8(items) => as_mut_u8_slice(items.as_mut_slice()),
            LocalArray::Uint8(items) => items.as_mut_slice(),
            LocalArray::Int16(items) => as_mut_u8_slice(items.as_mut_slice()),
            LocalArray::Uint16(items) => as_mut_u8_slice(items.as_mut_slice()),
            LocalArray::Int32(items) => as_mut_u8_slice(items.as_mut_slice()),
            LocalArray::Uint32(items) => as_mut_u8_slice(items.as_mut_slice()),
            LocalArray::Float32(items) => as_mut_u8_slice(items.as_mut_slice()),
            LocalArray::Float64(items) => as_mut_u8_slice(items.as_mut_slice()),
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            LocalArray::Int8(items) => items.is_empty(),
            LocalArray::Uint8(items) => items.is_empty(),
            LocalArray::Int16(items) => items.is_empty(),
            LocalArray::Uint16(items) => items.is_empty(),
            LocalArray::Int32(items) => items.is_empty(),
            LocalArray::Uint32(items) => items.is_empty(),
            LocalArray::Float32(items) => items.is_empty(),
            LocalArray::Float64(items) => items.is_empty(),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            LocalArray::Int8(items) => items.len(),
            LocalArray::Uint8(items) => items.len(),
            LocalArray::Int16(items) => items.len(),
            LocalArray::Uint16(items) => items.len(),
            LocalArray::Int32(items) => items.len(),
            LocalArray::Uint32(items) => items.len(),
            LocalArray::Float32(items) => items.len(),
            LocalArray::Float64(items) => items.len(),
        }
    }
}

pub fn as_u8_slice<T>(buffer: &[T]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts::<u8>(
            buffer.as_ptr() as *const u8,
            std::mem::size_of_val(buffer),
        )
    }
}

pub fn as_mut_u8_slice<T>(buffer: &mut [T]) -> &mut [u8] {
    unsafe {
        core::slice::from_raw_parts_mut::<u8>(
            buffer.as_ptr() as *mut u8,
            std::mem::size_of_val(buffer),
        )
    }
}
