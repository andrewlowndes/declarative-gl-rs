use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlitFramebufferFilter {
    #[default]
    Nearest,
    Linear,
}

impl From<BlitFramebufferFilter> for u32 {
    fn from(value: BlitFramebufferFilter) -> Self {
        match value {
            BlitFramebufferFilter::Nearest => GL::NEAREST,
            BlitFramebufferFilter::Linear => GL::LINEAR,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReadPixelsType {
    #[default]
    UnsignedByte,
    UnsignedShort565,
    UnsignedShort4444,
    UnsignedShort5551,
    Float,
    Byte,
    UnsignedInt2101010Rev,
    HalfFloat,
    Short,
    UnsignedShort,
    Int,
    UnsignedInt,
    UnsignedInt10f11f11fRev,
    UnsignedInt5999Rev,
}

impl From<ReadPixelsType> for u32 {
    fn from(value: ReadPixelsType) -> Self {
        match value {
            ReadPixelsType::UnsignedByte => GL::UNSIGNED_BYTE,
            ReadPixelsType::UnsignedShort565 => GL::UNSIGNED_SHORT_5_6_5,
            ReadPixelsType::UnsignedShort4444 => GL::UNSIGNED_SHORT_4_4_4_4,
            ReadPixelsType::UnsignedShort5551 => GL::UNSIGNED_SHORT_5_5_5_1,
            ReadPixelsType::Float => GL::FLOAT,
            ReadPixelsType::Byte => GL::BYTE,
            ReadPixelsType::UnsignedInt2101010Rev => GL::UNSIGNED_INT_2_10_10_10_REV,
            ReadPixelsType::HalfFloat => GL::HALF_FLOAT,
            ReadPixelsType::Short => GL::SHORT,
            ReadPixelsType::UnsignedShort => GL::UNSIGNED_SHORT,
            ReadPixelsType::Int => GL::INT,
            ReadPixelsType::UnsignedInt => GL::UNSIGNED_INT,
            ReadPixelsType::UnsignedInt10f11f11fRev => GL::UNSIGNED_INT_10F_11F_11F_REV,
            ReadPixelsType::UnsignedInt5999Rev => GL::UNSIGNED_INT_5_9_9_9_REV,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReadPixelsFormat {
    Alpha,
    Rgb,
    #[default]
    Rgba,
    Red,
    Rg,
    RedInteger,
    RgInteger,
    RgbInteger,
    RgbaInteger,
}

impl From<ReadPixelsFormat> for u32 {
    fn from(value: ReadPixelsFormat) -> Self {
        match value {
            ReadPixelsFormat::Alpha => GL::ALPHA,
            ReadPixelsFormat::Rgb => GL::RGB,
            ReadPixelsFormat::Rgba => GL::RGBA,
            ReadPixelsFormat::Red => GL::RED,
            ReadPixelsFormat::Rg => GL::RG,
            ReadPixelsFormat::RedInteger => GL::RED_INTEGER,
            ReadPixelsFormat::RgInteger => GL::RG_INTEGER,
            ReadPixelsFormat::RgbInteger => GL::RGB_INTEGER,
            ReadPixelsFormat::RgbaInteger => GL::RGBA_INTEGER,
        }
    }
}
