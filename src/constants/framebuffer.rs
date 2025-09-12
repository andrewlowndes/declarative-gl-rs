use glow as GL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderbufferColorInternalFormat {
    R8,
    R8UI,
    R8I,
    R16UI,
    R16I,
    R32UI,
    R32I,
    RG8,
    RG8UI,
    RG8I,
    RG16UI,
    RG16I,
    RG32UI,
    RG32I,
    RGB8,
    RGBA8,
    SRGB8_ALPHA8,
    RGBA4,
    RGB565,
    RGB5_A1,
    RGB10_A2,
    RGBA8UI,
    RGBA8I,
    RGB10_A2UI,
    RGBA16UI,
    RGBA16I,
    RGBA32I,
    RGBA32UI,
}

impl From<RenderbufferColorInternalFormat> for u32 {
    fn from(value: RenderbufferColorInternalFormat) -> Self {
        match value {
            RenderbufferColorInternalFormat::R8 => GL::R8,
            RenderbufferColorInternalFormat::R8UI => GL::R8UI,
            RenderbufferColorInternalFormat::R8I => GL::R8I,
            RenderbufferColorInternalFormat::R16UI => GL::R16UI,
            RenderbufferColorInternalFormat::R16I => GL::R16I,
            RenderbufferColorInternalFormat::R32UI => GL::R32UI,
            RenderbufferColorInternalFormat::R32I => GL::R32I,
            RenderbufferColorInternalFormat::RG8 => GL::RG8,
            RenderbufferColorInternalFormat::RG8UI => GL::RG8UI,
            RenderbufferColorInternalFormat::RG8I => GL::RG8I,
            RenderbufferColorInternalFormat::RG16UI => GL::RG16UI,
            RenderbufferColorInternalFormat::RG16I => GL::RG16I,
            RenderbufferColorInternalFormat::RG32UI => GL::RG32UI,
            RenderbufferColorInternalFormat::RG32I => GL::RG32I,
            RenderbufferColorInternalFormat::RGB8 => GL::RGB8,
            RenderbufferColorInternalFormat::RGBA8 => GL::RGBA8,
            RenderbufferColorInternalFormat::SRGB8_ALPHA8 => GL::SRGB8_ALPHA8,
            RenderbufferColorInternalFormat::RGBA4 => GL::RGBA4,
            RenderbufferColorInternalFormat::RGB565 => GL::RGB565,
            RenderbufferColorInternalFormat::RGB5_A1 => GL::RGB5_A1,
            RenderbufferColorInternalFormat::RGB10_A2 => GL::RGB10_A2,
            RenderbufferColorInternalFormat::RGBA8UI => GL::RGBA8UI,
            RenderbufferColorInternalFormat::RGBA8I => GL::RGBA8I,
            RenderbufferColorInternalFormat::RGB10_A2UI => GL::RGB10_A2UI,
            RenderbufferColorInternalFormat::RGBA16UI => GL::RGBA16UI,
            RenderbufferColorInternalFormat::RGBA16I => GL::RGBA16I,
            RenderbufferColorInternalFormat::RGBA32I => GL::RGBA32I,
            RenderbufferColorInternalFormat::RGBA32UI => GL::RGBA32UI,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderbufferDepthInternalFormat {
    DEPTH_COMPONENT16,
    DEPTH_COMPONENT24,
    DEPTH_COMPONENT32F,
}

impl From<RenderbufferDepthInternalFormat> for u32 {
    fn from(value: RenderbufferDepthInternalFormat) -> Self {
        match value {
            RenderbufferDepthInternalFormat::DEPTH_COMPONENT16 => GL::DEPTH_COMPONENT16,
            RenderbufferDepthInternalFormat::DEPTH_COMPONENT24 => GL::DEPTH_COMPONENT24,
            RenderbufferDepthInternalFormat::DEPTH_COMPONENT32F => GL::DEPTH_COMPONENT32F,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderbufferStencilInternalFormat {
    STENCIL_INDEX8
}

impl From<RenderbufferStencilInternalFormat> for u32 {
    fn from(value: RenderbufferStencilInternalFormat) -> Self {
        match value {
            RenderbufferStencilInternalFormat::STENCIL_INDEX8 => GL::STENCIL_INDEX8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderbufferDepthStencilInternalFormat {
    DEPTH_STENCIL,
    DEPTH24_STENCIL8,
    DEPTH32F_STENCIL8,
}

impl From<RenderbufferDepthStencilInternalFormat> for u32 {
    fn from(value: RenderbufferDepthStencilInternalFormat) -> Self {
        match value {
            RenderbufferDepthStencilInternalFormat::DEPTH_STENCIL => GL::DEPTH_STENCIL,
            RenderbufferDepthStencilInternalFormat::DEPTH24_STENCIL8 => GL::DEPTH24_STENCIL8,
            RenderbufferDepthStencilInternalFormat::DEPTH32F_STENCIL8 => GL::DEPTH32F_STENCIL8,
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

impl From<u32> for RenderbufferInternalFormat {
    fn from(value: u32) -> Self {
        match value {
            GL::R8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R8),
            GL::R8UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R8UI),
            GL::R8I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R8I),
            GL::R16UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R16UI),
            GL::R16I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R16I),
            GL::R32UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R32UI),
            GL::R32I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::R32I),
            GL::RG8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG8),
            GL::RG8UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG8UI),
            GL::RG8I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG8I),
            GL::RG16UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG16UI),
            GL::RG16I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG16I),
            GL::RG32UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG32UI),
            GL::RG32I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RG32I),
            GL::RGB8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGB8),
            GL::RGBA8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA8),
            GL::SRGB8_ALPHA8 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::SRGB8_ALPHA8),
            GL::RGBA4 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA4),
            GL::RGB565 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGB565),
            GL::RGB5_A1 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGB5_A1),
            GL::RGB10_A2 => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGB10_A2),
            GL::RGBA8UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA8UI),
            GL::RGBA8I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA8I),
            GL::RGB10_A2UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGB10_A2UI),
            GL::RGBA16UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA16UI),
            GL::RGBA16I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA16I),
            GL::RGBA32I => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA32I),
            GL::RGBA32UI => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA32UI),
            GL::DEPTH_COMPONENT16 => RenderbufferInternalFormat::Depth(RenderbufferDepthInternalFormat::DEPTH_COMPONENT16),
            GL::DEPTH_COMPONENT24 => RenderbufferInternalFormat::Depth(RenderbufferDepthInternalFormat::DEPTH_COMPONENT24),
            GL::DEPTH_COMPONENT32F => RenderbufferInternalFormat::Depth(RenderbufferDepthInternalFormat::DEPTH_COMPONENT32F),
            GL::STENCIL_INDEX8 => RenderbufferInternalFormat::Stencil(RenderbufferStencilInternalFormat::STENCIL_INDEX8),
            GL::DEPTH_STENCIL => RenderbufferInternalFormat::DepthStencil(RenderbufferDepthStencilInternalFormat::DEPTH_STENCIL),
            GL::DEPTH24_STENCIL8 => RenderbufferInternalFormat::DepthStencil(RenderbufferDepthStencilInternalFormat::DEPTH24_STENCIL8),
            GL::DEPTH32F_STENCIL8 => RenderbufferInternalFormat::DepthStencil(RenderbufferDepthStencilInternalFormat::DEPTH32F_STENCIL8),
            _ => RenderbufferInternalFormat::Color(RenderbufferColorInternalFormat::RGBA8),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorAttachmentName {
    COLOR_ATTACHMENT0,
    COLOR_ATTACHMENT1,
    COLOR_ATTACHMENT2,
    COLOR_ATTACHMENT3,
    COLOR_ATTACHMENT4,
    COLOR_ATTACHMENT5,
    COLOR_ATTACHMENT6,
    COLOR_ATTACHMENT7,
    COLOR_ATTACHMENT8,
    COLOR_ATTACHMENT9,
    COLOR_ATTACHMENT10,
    COLOR_ATTACHMENT11,
    COLOR_ATTACHMENT12,
    COLOR_ATTACHMENT13,
    COLOR_ATTACHMENT14,
    COLOR_ATTACHMENT15,
}

impl From<ColorAttachmentName> for u32 {
    fn from(value: ColorAttachmentName) -> Self {
        match value {
            ColorAttachmentName::COLOR_ATTACHMENT0 => GL::COLOR_ATTACHMENT0,
            ColorAttachmentName::COLOR_ATTACHMENT1 => GL::COLOR_ATTACHMENT1,
            ColorAttachmentName::COLOR_ATTACHMENT2 => GL::COLOR_ATTACHMENT2,
            ColorAttachmentName::COLOR_ATTACHMENT3 => GL::COLOR_ATTACHMENT3,
            ColorAttachmentName::COLOR_ATTACHMENT4 => GL::COLOR_ATTACHMENT4,
            ColorAttachmentName::COLOR_ATTACHMENT5 => GL::COLOR_ATTACHMENT5,
            ColorAttachmentName::COLOR_ATTACHMENT6 => GL::COLOR_ATTACHMENT6,
            ColorAttachmentName::COLOR_ATTACHMENT7 => GL::COLOR_ATTACHMENT7,
            ColorAttachmentName::COLOR_ATTACHMENT8 => GL::COLOR_ATTACHMENT8,
            ColorAttachmentName::COLOR_ATTACHMENT9 => GL::COLOR_ATTACHMENT9,
            ColorAttachmentName::COLOR_ATTACHMENT10 => GL::COLOR_ATTACHMENT10,
            ColorAttachmentName::COLOR_ATTACHMENT11 => GL::COLOR_ATTACHMENT11,
            ColorAttachmentName::COLOR_ATTACHMENT12 => GL::COLOR_ATTACHMENT12,
            ColorAttachmentName::COLOR_ATTACHMENT13 => GL::COLOR_ATTACHMENT13,
            ColorAttachmentName::COLOR_ATTACHMENT14 => GL::COLOR_ATTACHMENT14,
            ColorAttachmentName::COLOR_ATTACHMENT15 => GL::COLOR_ATTACHMENT15,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentName {
    Color(ColorAttachmentName),
    DEPTH_ATTACHMENT,
    STENCIL_ATTACHMENT,
    DEPTH_STENCIL_ATTACHMENT,
}

impl From<AttachmentName> for u32 {
    fn from(value: AttachmentName) -> Self {
        match value {
            AttachmentName::Color(color_attachment_name) => color_attachment_name.into(),
            AttachmentName::DEPTH_ATTACHMENT => GL::DEPTH_ATTACHMENT,
            AttachmentName::STENCIL_ATTACHMENT => GL::STENCIL_ATTACHMENT,
            AttachmentName::DEPTH_STENCIL_ATTACHMENT => GL::DEPTH_STENCIL_ATTACHMENT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawBuffer {
    BACK,
    NONE,
    Color(ColorAttachmentName)
}

impl From<DrawBuffer> for u32 {
    fn from(value: DrawBuffer) -> Self {
        match value {
            DrawBuffer::BACK => GL::BACK,
            DrawBuffer::NONE => GL::NONE,
            DrawBuffer::Color(color_attachment_name) => color_attachment_name.into(),
        }
    }
}

pub const DRAW_BUFFERS: &[ColorAttachmentName] = &[
    ColorAttachmentName::COLOR_ATTACHMENT0,
    ColorAttachmentName::COLOR_ATTACHMENT1,
    ColorAttachmentName::COLOR_ATTACHMENT2,
    ColorAttachmentName::COLOR_ATTACHMENT3,
    ColorAttachmentName::COLOR_ATTACHMENT4,
    ColorAttachmentName::COLOR_ATTACHMENT5,
    ColorAttachmentName::COLOR_ATTACHMENT6,
    ColorAttachmentName::COLOR_ATTACHMENT7,
    ColorAttachmentName::COLOR_ATTACHMENT8,
    ColorAttachmentName::COLOR_ATTACHMENT9,
    ColorAttachmentName::COLOR_ATTACHMENT10,
    ColorAttachmentName::COLOR_ATTACHMENT11,
    ColorAttachmentName::COLOR_ATTACHMENT12,
    ColorAttachmentName::COLOR_ATTACHMENT13,
    ColorAttachmentName::COLOR_ATTACHMENT14,
    ColorAttachmentName::COLOR_ATTACHMENT15,
];

pub const ATTACHMENT_NAMES: &[AttachmentName] = &[
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT0),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT1),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT2),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT3),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT4),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT5),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT6),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT7),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT8),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT9),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT10),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT11),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT12),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT13),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT14),
    AttachmentName::Color(ColorAttachmentName::COLOR_ATTACHMENT15),
    AttachmentName::DEPTH_ATTACHMENT,
    AttachmentName::STENCIL_ATTACHMENT,
    AttachmentName::DEPTH_STENCIL_ATTACHMENT
];


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FramebufferStatus {
    COMPLETE,
    INCOMPLETE_ATTACHMENT,
    INCOMPLETE_MISSING_ATTACHMENT,
    INCOMPLETE_DIMENSIONS,
    UNSUPPORTED,
    INCOMPLETE_MULTISAMPLE,
}

impl From<u32> for FramebufferStatus {
    fn from(value: u32) -> Self {
        match value {
            GL::FRAMEBUFFER_COMPLETE => FramebufferStatus::COMPLETE,
            GL::FRAMEBUFFER_INCOMPLETE_ATTACHMENT => FramebufferStatus::INCOMPLETE_ATTACHMENT,
            GL::FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT => FramebufferStatus::INCOMPLETE_MISSING_ATTACHMENT,
            GL::FRAMEBUFFER_INCOMPLETE_DIMENSIONS => FramebufferStatus::INCOMPLETE_DIMENSIONS,
            GL::FRAMEBUFFER_UNSUPPORTED => FramebufferStatus::UNSUPPORTED,
            GL::FRAMEBUFFER_INCOMPLETE_MULTISAMPLE => FramebufferStatus::INCOMPLETE_MULTISAMPLE,
            _ => FramebufferStatus::UNSUPPORTED,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentObjectType {
    TEXTURE,
    RENDERBUFFER,
    NONE,
}

impl From<u32> for AttachmentObjectType {
    fn from(value: u32) -> Self {
        match value {
            GL::TEXTURE => AttachmentObjectType::TEXTURE,
            GL::RENDERBUFFER => AttachmentObjectType::RENDERBUFFER,
            GL::NONE => AttachmentObjectType::NONE,
            _ => AttachmentObjectType::NONE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentComponentType {
    FLOAT,
    INT,
    UNSIGNED_INT,
    SIGNED_NORMALIZED,
    UNSIGNED_NORMALIZED,
}

impl From<u32> for AttachmentComponentType {
    fn from(value: u32) -> Self {
        match value {
            GL::FLOAT => AttachmentComponentType::FLOAT,
            GL::INT => AttachmentComponentType::INT,
            GL::UNSIGNED_INT => AttachmentComponentType::UNSIGNED_INT,
            GL::SIGNED_NORMALIZED => AttachmentComponentType::SIGNED_NORMALIZED,
            GL::UNSIGNED_NORMALIZED => AttachmentComponentType::UNSIGNED_NORMALIZED,
            _ => AttachmentComponentType::FLOAT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentColorEncoding {
    LINEAR,
    SRGB,
}

impl From<u32> for AttachmentColorEncoding {
    fn from(value: u32) -> Self {
        match value {
            GL::LINEAR => AttachmentColorEncoding::LINEAR,
            GL::SRGB => AttachmentColorEncoding::SRGB,
            _ => AttachmentColorEncoding::LINEAR,
        }
    }
}
