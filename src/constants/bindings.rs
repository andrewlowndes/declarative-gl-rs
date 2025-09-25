use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttributeBindingFloatType {
    Byte,
    Short,
    UnsignedByte,
    UnsignedShort,
    #[default]
    Float,
    HalfFloat,
    Int,
    UnsignedInt,
    Int2101010Rev,
    UnsignedInt2101010Rev,
}

impl From<AttributeBindingFloatType> for u32 {
    fn from(value: AttributeBindingFloatType) -> Self {
        match value {
            AttributeBindingFloatType::Byte => GL::BYTE,
            AttributeBindingFloatType::Short => GL::SHORT,
            AttributeBindingFloatType::UnsignedByte => GL::UNSIGNED_BYTE,
            AttributeBindingFloatType::UnsignedShort => GL::UNSIGNED_SHORT,
            AttributeBindingFloatType::Float => GL::FLOAT,
            AttributeBindingFloatType::HalfFloat => GL::HALF_FLOAT,
            AttributeBindingFloatType::Int => GL::INT,
            AttributeBindingFloatType::UnsignedInt => GL::UNSIGNED_INT,
            AttributeBindingFloatType::Int2101010Rev => GL::INT_2_10_10_10_REV,
            AttributeBindingFloatType::UnsignedInt2101010Rev => GL::UNSIGNED_INT_2_10_10_10_REV,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttributeBindingIntType {
    Byte,
    Short,
    #[default]
    Int,
}

impl From<AttributeBindingIntType> for u32 {
    fn from(value: AttributeBindingIntType) -> Self {
        match value {
            AttributeBindingIntType::Byte => GL::BYTE,
            AttributeBindingIntType::Short => GL::SHORT,
            AttributeBindingIntType::Int => GL::INT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttributeBindingUintType {
    Byte,
    Short,
    #[default]
    Int,
}

impl From<AttributeBindingUintType> for u32 {
    fn from(value: AttributeBindingUintType) -> Self {
        match value {
            AttributeBindingUintType::Byte => GL::UNSIGNED_BYTE,
            AttributeBindingUintType::Short => GL::UNSIGNED_SHORT,
            AttributeBindingUintType::Int => GL::UNSIGNED_INT,
        }
    }
}
