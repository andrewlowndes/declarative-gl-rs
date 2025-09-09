#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalArrayType {
    Int8,
    Uint8,
    Int16,
    Uint16,
    Int32,
    Uint32,
    Float32,
    Float64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalArray {
    pub ty: LocalArrayType,
    pub data: Vec<u8>,
}
