use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlitFramebufferFilter {
    NEAREST,
    LINEAR,
}

impl From<BlitFramebufferFilter> for u32 {
    fn from(value: BlitFramebufferFilter) -> Self {
        match value {
            BlitFramebufferFilter::NEAREST => GL::NEAREST,
            BlitFramebufferFilter::LINEAR => GL::LINEAR,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadPixelsType {
    UNSIGNED_BYTE,
    UNSIGNED_SHORT_5_6_5,
    UNSIGNED_SHORT_4_4_4_4,
    UNSIGNED_SHORT_5_5_5_1,
    FLOAT,
    BYTE,
    UNSIGNED_INT_2_10_10_10_REV,
    HALF_FLOAT,
    SHORT,
    UNSIGNED_SHORT,
    INT,
    UNSIGNED_INT,
    UNSIGNED_INT_10F_11F_11F_REV,
    UNSIGNED_INT_5_9_9_9_REV,
}

impl From<ReadPixelsType> for u32 {
    fn from(value: ReadPixelsType) -> Self {
        match value {
            ReadPixelsType::UNSIGNED_BYTE => GL::UNSIGNED_BYTE,
            ReadPixelsType::UNSIGNED_SHORT_5_6_5 => GL::UNSIGNED_SHORT_5_6_5,
            ReadPixelsType::UNSIGNED_SHORT_4_4_4_4 => GL::UNSIGNED_SHORT_4_4_4_4,
            ReadPixelsType::UNSIGNED_SHORT_5_5_5_1 => GL::UNSIGNED_SHORT_5_5_5_1,
            ReadPixelsType::FLOAT => GL::FLOAT,
            ReadPixelsType::BYTE => GL::BYTE,
            ReadPixelsType::UNSIGNED_INT_2_10_10_10_REV => GL::UNSIGNED_INT_2_10_10_10_REV,
            ReadPixelsType::HALF_FLOAT => GL::HALF_FLOAT,
            ReadPixelsType::SHORT => GL::SHORT,
            ReadPixelsType::UNSIGNED_SHORT => GL::UNSIGNED_SHORT,
            ReadPixelsType::INT => GL::INT,
            ReadPixelsType::UNSIGNED_INT => GL::UNSIGNED_INT,
            ReadPixelsType::UNSIGNED_INT_10F_11F_11F_REV => GL::UNSIGNED_INT_10F_11F_11F_REV,
            ReadPixelsType::UNSIGNED_INT_5_9_9_9_REV => GL::UNSIGNED_INT_5_9_9_9_REV,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadPixelsFormat {
    ALPHA,
    RGB,
    RGBA,
    RED,
    RG,
    RED_INTEGER,
    RG_INTEGER,
    RGB_INTEGER,
    RGBA_INTEGER,
}

impl From<ReadPixelsFormat> for u32 {
    fn from(value: ReadPixelsFormat) -> Self {
        match value {
            ReadPixelsFormat::ALPHA => GL::ALPHA,
            ReadPixelsFormat::RGB => GL::RGB,
            ReadPixelsFormat::RGBA => GL::RGBA,
            ReadPixelsFormat::RED => GL::RED,
            ReadPixelsFormat::RG => GL::RG,
            ReadPixelsFormat::RED_INTEGER => GL::RED_INTEGER,
            ReadPixelsFormat::RG_INTEGER => GL::RG_INTEGER,
            ReadPixelsFormat::RGB_INTEGER => GL::RGB_INTEGER,
            ReadPixelsFormat::RGBA_INTEGER => GL::RGBA_INTEGER,
        }
    }
}
