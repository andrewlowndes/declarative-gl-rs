use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderbufferColorInternalFormat {
    R8,
    R8ui,
    R8i,
    R16ui,
    R16i,
    R32ui,
    R32i,
    Rg8,
    Rg8ui,
    Rg8i,
    Rg16ui,
    Rg16i,
    Rg32ui,
    Rg32i,
    Rgb8,
    #[default]
    Rgba8,
    Srgb8Alpha8,
    Rgba4,
    Rgb565,
    Rgb5A1,
    Rgb10A2,
    Rgba8ui,
    Rgba8i,
    Rgb10A2ui,
    Rgba16ui,
    Rgba16i,
    Rgba32i,
    Rgba32ui,
    R16f,
    Rg16f,
    Rgba16f,
    R32f,
    Rg32f,
    Rgba32f,
    R11fG11fB10f,
}

impl From<RenderbufferColorInternalFormat> for u32 {
    fn from(value: RenderbufferColorInternalFormat) -> Self {
        match value {
            RenderbufferColorInternalFormat::R8 => GL::R8,
            RenderbufferColorInternalFormat::R8ui => GL::R8UI,
            RenderbufferColorInternalFormat::R8i => GL::R8I,
            RenderbufferColorInternalFormat::R16ui => GL::R16UI,
            RenderbufferColorInternalFormat::R16i => GL::R16I,
            RenderbufferColorInternalFormat::R32ui => GL::R32UI,
            RenderbufferColorInternalFormat::R32i => GL::R32I,
            RenderbufferColorInternalFormat::Rg8 => GL::RG8,
            RenderbufferColorInternalFormat::Rg8ui => GL::RG8UI,
            RenderbufferColorInternalFormat::Rg8i => GL::RG8I,
            RenderbufferColorInternalFormat::Rg16ui => GL::RG16UI,
            RenderbufferColorInternalFormat::Rg16i => GL::RG16I,
            RenderbufferColorInternalFormat::Rg32ui => GL::RG32UI,
            RenderbufferColorInternalFormat::Rg32i => GL::RG32I,
            RenderbufferColorInternalFormat::Rgb8 => GL::RGB8,
            RenderbufferColorInternalFormat::Rgba8 => GL::RGBA8,
            RenderbufferColorInternalFormat::Srgb8Alpha8 => GL::SRGB8_ALPHA8,
            RenderbufferColorInternalFormat::Rgba4 => GL::RGBA4,
            RenderbufferColorInternalFormat::Rgb565 => GL::RGB565,
            RenderbufferColorInternalFormat::Rgb5A1 => GL::RGB5_A1,
            RenderbufferColorInternalFormat::Rgb10A2 => GL::RGB10_A2,
            RenderbufferColorInternalFormat::Rgba8ui => GL::RGBA8UI,
            RenderbufferColorInternalFormat::Rgba8i => GL::RGBA8I,
            RenderbufferColorInternalFormat::Rgb10A2ui => GL::RGB10_A2UI,
            RenderbufferColorInternalFormat::Rgba16ui => GL::RGBA16UI,
            RenderbufferColorInternalFormat::Rgba16i => GL::RGBA16I,
            RenderbufferColorInternalFormat::Rgba32i => GL::RGBA32I,
            RenderbufferColorInternalFormat::Rgba32ui => GL::RGBA32UI,
            RenderbufferColorInternalFormat::R16f => GL::R16F,
            RenderbufferColorInternalFormat::Rg16f => GL::RG16F,
            RenderbufferColorInternalFormat::Rgba16f => GL::RGBA16F,
            RenderbufferColorInternalFormat::R32f => GL::R32F,
            RenderbufferColorInternalFormat::Rg32f => GL::RG32F,
            RenderbufferColorInternalFormat::Rgba32f => GL::RGBA32F,
            RenderbufferColorInternalFormat::R11fG11fB10f => GL::R11F_G11F_B10F,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderbufferDepthInternalFormat {
    DepthComponent16,
    #[default]
    DepthComponent24,
    DepthComponent32f,
}

impl From<RenderbufferDepthInternalFormat> for u32 {
    fn from(value: RenderbufferDepthInternalFormat) -> Self {
        match value {
            RenderbufferDepthInternalFormat::DepthComponent16 => GL::DEPTH_COMPONENT16,
            RenderbufferDepthInternalFormat::DepthComponent24 => GL::DEPTH_COMPONENT24,
            RenderbufferDepthInternalFormat::DepthComponent32f => GL::DEPTH_COMPONENT32F,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderbufferStencilInternalFormat {
    #[default]
    StencilIndex8,
}

impl From<RenderbufferStencilInternalFormat> for u32 {
    fn from(value: RenderbufferStencilInternalFormat) -> Self {
        match value {
            RenderbufferStencilInternalFormat::StencilIndex8 => GL::STENCIL_INDEX8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderbufferDepthStencilInternalFormat {
    DepthStencil,
    #[default]
    Depth24Stencil8,
    Depth32fStencil8,
}

impl From<RenderbufferDepthStencilInternalFormat> for u32 {
    fn from(value: RenderbufferDepthStencilInternalFormat) -> Self {
        match value {
            RenderbufferDepthStencilInternalFormat::DepthStencil => GL::DEPTH_STENCIL,
            RenderbufferDepthStencilInternalFormat::Depth24Stencil8 => GL::DEPTH24_STENCIL8,
            RenderbufferDepthStencilInternalFormat::Depth32fStencil8 => GL::DEPTH32F_STENCIL8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderbufferInternalFormat {
    Color(RenderbufferColorInternalFormat),
    Depth(RenderbufferDepthInternalFormat),
    Stencil(RenderbufferStencilInternalFormat),
    DepthStencil(RenderbufferDepthStencilInternalFormat),
}

impl Default for RenderbufferInternalFormat {
    fn default() -> Self {
        Self::Color(Default::default())
    }
}

impl From<RenderbufferInternalFormat> for u32 {
    fn from(value: RenderbufferInternalFormat) -> Self {
        match value {
            RenderbufferInternalFormat::Color(format) => format.into(),
            RenderbufferInternalFormat::Depth(format) => format.into(),
            RenderbufferInternalFormat::Stencil(format) => format.into(),
            RenderbufferInternalFormat::DepthStencil(format) => format.into(),
        }
    }
}

impl From<u32> for RenderbufferInternalFormat {
    fn from(value: u32) -> Self {
        match value {
            GL::R8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R8),
            GL::R8UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R8ui),
            GL::R8I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R8i),
            GL::R16UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R16ui),
            GL::R16I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R16i),
            GL::R32UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R32ui),
            GL::R32I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R32i),
            GL::RG8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg8),
            GL::RG8UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg8ui),
            GL::RG8I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg8i),
            GL::RG16UI => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg16ui)
            }
            GL::RG16I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg16i),
            GL::RG32UI => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg32ui)
            }
            GL::RG32I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rg32i),
            GL::RGB8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgb8),
            GL::RGBA8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba8),
            GL::SRGB8_ALPHA8 => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Srgb8Alpha8)
            }
            GL::RGBA4 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba4),
            GL::RGB565 => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgb565)
            }
            GL::RGB5_A1 => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgb5A1)
            }
            GL::RGB10_A2 => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgb10A2)
            }
            GL::RGBA8UI => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba8ui)
            }
            GL::RGBA8I => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba8i)
            }
            GL::RGB10_A2UI => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgb10A2ui)
            }
            GL::RGBA16UI => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba16ui)
            }
            GL::RGBA16I => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba16i)
            }
            GL::RGBA32I => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba32i)
            }
            GL::RGBA32UI => {
                RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba32ui)
            }
            GL::DEPTH_COMPONENT16 => {
                RenderbufferInternalFormat::Depth(RenderbufferDepthInternalFormat::DepthComponent16)
            }
            GL::DEPTH_COMPONENT24 => {
                RenderbufferInternalFormat::Depth(RenderbufferDepthInternalFormat::DepthComponent24)
            }
            GL::DEPTH_COMPONENT32F => RenderbufferInternalFormat::Depth(
                RenderbufferDepthInternalFormat::DepthComponent32f,
            ),
            GL::STENCIL_INDEX8 => RenderbufferInternalFormat::Stencil(
                RenderbufferStencilInternalFormat::StencilIndex8,
            ),
            GL::DEPTH_STENCIL => RenderbufferInternalFormat::DepthStencil(
                RenderbufferDepthStencilInternalFormat::DepthStencil,
            ),
            GL::DEPTH24_STENCIL8 => RenderbufferInternalFormat::DepthStencil(
                RenderbufferDepthStencilInternalFormat::Depth24Stencil8,
            ),
            GL::DEPTH32F_STENCIL8 => RenderbufferInternalFormat::DepthStencil(
                RenderbufferDepthStencilInternalFormat::Depth32fStencil8,
            ),
            _ => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::Rgba8),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColorAttachmentName {
    #[default]
    ColorAttachment0,
    ColorAttachment1,
    ColorAttachment2,
    ColorAttachment3,
    ColorAttachment4,
    ColorAttachment5,
    ColorAttachment6,
    ColorAttachment7,
    ColorAttachment8,
    ColorAttachment9,
    ColorAttachment10,
    ColorAttachment11,
    ColorAttachment12,
    ColorAttachment13,
    ColorAttachment14,
    ColorAttachment15,
}

impl From<ColorAttachmentName> for u32 {
    fn from(value: ColorAttachmentName) -> Self {
        match value {
            ColorAttachmentName::ColorAttachment0 => GL::COLOR_ATTACHMENT0,
            ColorAttachmentName::ColorAttachment1 => GL::COLOR_ATTACHMENT1,
            ColorAttachmentName::ColorAttachment2 => GL::COLOR_ATTACHMENT2,
            ColorAttachmentName::ColorAttachment3 => GL::COLOR_ATTACHMENT3,
            ColorAttachmentName::ColorAttachment4 => GL::COLOR_ATTACHMENT4,
            ColorAttachmentName::ColorAttachment5 => GL::COLOR_ATTACHMENT5,
            ColorAttachmentName::ColorAttachment6 => GL::COLOR_ATTACHMENT6,
            ColorAttachmentName::ColorAttachment7 => GL::COLOR_ATTACHMENT7,
            ColorAttachmentName::ColorAttachment8 => GL::COLOR_ATTACHMENT8,
            ColorAttachmentName::ColorAttachment9 => GL::COLOR_ATTACHMENT9,
            ColorAttachmentName::ColorAttachment10 => GL::COLOR_ATTACHMENT10,
            ColorAttachmentName::ColorAttachment11 => GL::COLOR_ATTACHMENT11,
            ColorAttachmentName::ColorAttachment12 => GL::COLOR_ATTACHMENT12,
            ColorAttachmentName::ColorAttachment13 => GL::COLOR_ATTACHMENT13,
            ColorAttachmentName::ColorAttachment14 => GL::COLOR_ATTACHMENT14,
            ColorAttachmentName::ColorAttachment15 => GL::COLOR_ATTACHMENT15,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentName {
    Color(ColorAttachmentName),
    DepthAttachment,
    StencilAttachment,
    DepthStencilAttachment,
}

impl Default for AttachmentName {
    fn default() -> Self {
        Self::Color(Default::default())
    }
}

impl From<AttachmentName> for u32 {
    fn from(value: AttachmentName) -> Self {
        match value {
            AttachmentName::Color(color_attachment_name) => color_attachment_name.into(),
            AttachmentName::DepthAttachment => GL::DEPTH_ATTACHMENT,
            AttachmentName::StencilAttachment => GL::STENCIL_ATTACHMENT,
            AttachmentName::DepthStencilAttachment => GL::DEPTH_STENCIL_ATTACHMENT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DrawBuffer {
    #[default]
    Back,
    None,
    Color(ColorAttachmentName),
}

impl From<DrawBuffer> for u32 {
    fn from(value: DrawBuffer) -> Self {
        match value {
            DrawBuffer::Back => GL::BACK,
            DrawBuffer::None => GL::NONE,
            DrawBuffer::Color(color_attachment_name) => color_attachment_name.into(),
        }
    }
}

pub const DRAW_BUFFERS: &[ColorAttachmentName] = &[
    ColorAttachmentName::ColorAttachment0,
    ColorAttachmentName::ColorAttachment1,
    ColorAttachmentName::ColorAttachment2,
    ColorAttachmentName::ColorAttachment3,
    ColorAttachmentName::ColorAttachment4,
    ColorAttachmentName::ColorAttachment5,
    ColorAttachmentName::ColorAttachment6,
    ColorAttachmentName::ColorAttachment7,
    ColorAttachmentName::ColorAttachment8,
    ColorAttachmentName::ColorAttachment9,
    ColorAttachmentName::ColorAttachment10,
    ColorAttachmentName::ColorAttachment11,
    ColorAttachmentName::ColorAttachment12,
    ColorAttachmentName::ColorAttachment13,
    ColorAttachmentName::ColorAttachment14,
    ColorAttachmentName::ColorAttachment15,
];

pub const ATTACHMENT_NAMES: &[AttachmentName] = &[
    AttachmentName::Color(ColorAttachmentName::ColorAttachment0),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment1),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment2),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment3),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment4),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment5),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment6),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment7),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment8),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment9),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment10),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment11),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment12),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment13),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment14),
    AttachmentName::Color(ColorAttachmentName::ColorAttachment15),
    AttachmentName::DepthAttachment,
    AttachmentName::StencilAttachment,
    AttachmentName::DepthStencilAttachment,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FramebufferStatus {
    Complete,
    IncompleteAttachment,
    IncompleteMissingAttachment,
    IncompleteDimensions,
    #[default]
    Unsupported,
    IncompleteMultisample,
}

impl From<u32> for FramebufferStatus {
    fn from(value: u32) -> Self {
        match value {
            GL::FRAMEBUFFER_COMPLETE => FramebufferStatus::Complete,
            GL::FRAMEBUFFER_INCOMPLETE_ATTACHMENT => FramebufferStatus::IncompleteAttachment,
            GL::FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT => {
                FramebufferStatus::IncompleteMissingAttachment
            }
            GL::FRAMEBUFFER_INCOMPLETE_DIMENSIONS => FramebufferStatus::IncompleteDimensions,
            GL::FRAMEBUFFER_UNSUPPORTED => FramebufferStatus::Unsupported,
            GL::FRAMEBUFFER_INCOMPLETE_MULTISAMPLE => FramebufferStatus::IncompleteMultisample,
            _ => FramebufferStatus::Unsupported,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttachmentObjectType {
    Texture,
    Renderbuffer,
    #[default]
    None,
}

impl From<u32> for AttachmentObjectType {
    fn from(value: u32) -> Self {
        match value {
            GL::TEXTURE => AttachmentObjectType::Texture,
            GL::RENDERBUFFER => AttachmentObjectType::Renderbuffer,
            GL::NONE => AttachmentObjectType::None,
            _ => AttachmentObjectType::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttachmentComponentType {
    Float,
    Int,
    #[default]
    UnsignedInt,
    SignedNormalized,
    UnsignedNormalized,
}

impl From<u32> for AttachmentComponentType {
    fn from(value: u32) -> Self {
        match value {
            GL::FLOAT => AttachmentComponentType::Float,
            GL::INT => AttachmentComponentType::Int,
            GL::UNSIGNED_INT => AttachmentComponentType::UnsignedInt,
            GL::SIGNED_NORMALIZED => AttachmentComponentType::SignedNormalized,
            GL::UNSIGNED_NORMALIZED => AttachmentComponentType::UnsignedNormalized,
            _ => AttachmentComponentType::Float,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AttachmentColorEncoding {
    #[default]
    Linear,
    Srgb,
}

impl From<u32> for AttachmentColorEncoding {
    fn from(value: u32) -> Self {
        match value {
            GL::LINEAR => AttachmentColorEncoding::Linear,
            GL::SRGB => AttachmentColorEncoding::Srgb,
            _ => AttachmentColorEncoding::Linear,
        }
    }
}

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
