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
}

fn as_u8_slice<T>(buffer: &[T]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts::<u8>(
            buffer.as_ptr() as *const u8,
            std::mem::size_of_val(buffer),
        )
    }
}

fn as_mut_u8_slice<T>(buffer: &mut [T]) -> &mut [u8] {
    unsafe {
        core::slice::from_raw_parts_mut::<u8>(
            buffer.as_ptr() as *mut u8,
            std::mem::size_of_val(buffer),
        )
    }
}
