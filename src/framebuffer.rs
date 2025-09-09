use std::collections::HashMap;
use glow::{self as GL, HasContext};
use crate::{texture::{Texture, TextureCubeMapFace, TextureType}, utils::DisposableStack};

type Error = Box<dyn std::error::Error>;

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

#[derive(Debug, Clone)]
pub struct RenderbufferColor {
    pub internalformat: RenderbufferColorInternalFormat,
}

#[derive(Debug, Clone)]
pub struct RenderbufferDepth {
    pub internalformat: RenderbufferDepthInternalFormat,
}

#[derive(Debug, Clone)]
pub struct RenderbufferStencil {
    pub internalformat: RenderbufferStencilInternalFormat,
}

#[derive(Debug, Clone)]
pub struct RenderbufferDepthStencil {
    pub internalformat: RenderbufferDepthStencilInternalFormat,
}

#[derive(Debug, Clone)]
pub enum Renderbuffer {
    Color(RenderbufferColor),
    Depth(RenderbufferDepth),
    Stencil(RenderbufferStencil),
    DepthStencil(RenderbufferDepthStencil),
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

#[derive(Debug, Clone)]
pub struct TextureAttachment<'a, GLContext: HasContext> {
    pub texture: Option<Texture<'a, GLContext>>,
    pub level: i32,
    
    // cubemap only
    pub face: Option<TextureCubeMapFace>,

    // texture 2d array / 3d only
    pub layer: Option<i32>,
}

#[derive(Debug, Clone)]
pub enum ColorAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferColor),
    Texture(TextureAttachment<'a, GLContext>),
}

#[derive(Debug, Clone)]
pub enum DepthAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferDepth),
    Texture(TextureAttachment<'a, GLContext>)
}

#[derive(Debug, Clone)]
pub enum StencilAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferStencil),
    Texture(TextureAttachment<'a, GLContext>),
}

#[derive(Debug, Clone)]
pub enum DepthStencilAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferDepthStencil),
    Texture(TextureAttachment<'a, GLContext>),
}

#[derive(Debug, Clone)]
pub enum Attachment<'a, GLContext: HasContext> {
    Color(ColorAttachment<'a, GLContext>),
    Depth(DepthAttachment<'a, GLContext>),
    Stencil(StencilAttachment<'a, GLContext>),
    DepthStencil(DepthStencilAttachment<'a, GLContext>),
}

#[derive(Debug, Clone)]
pub struct DepthStencilAttachmentsSeparate<'a, GLContext: HasContext> {
    pub depth: Option<DepthAttachment<'a, GLContext>>,
    pub stencil: Option<StencilAttachment<'a, GLContext>>,
}

#[derive(Debug, Clone)]
pub struct DepthStencilAttachmentsCombined<'a, GLContext: HasContext> {
    pub attachment: DepthStencilAttachment<'a, GLContext>,
}

#[derive(Debug, Clone)]
pub enum DepthStencilAttachments<'a, GLContext: HasContext> {
    Separate(DepthStencilAttachmentsSeparate<'a, GLContext>),
    Combined(DepthStencilAttachmentsCombined<'a, GLContext>),
}

#[derive(Debug, Clone)]
pub struct CreateFramebuffer<'a, GLContext: HasContext> {
    pub color_attachments: Vec<ColorAttachment<'a, GLContext>>,
    pub depth_stencil_attachments: Option<DepthStencilAttachments<'a, GLContext>>,
    pub width: isize,
    pub height: isize,
    pub samples: Option<isize>,
}

#[derive(Debug, Clone)]
pub struct Framebuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub framebuffer: GLContext::Framebuffer,
    pub renderbuffers: Vec<GLContext::Renderbuffer>,
}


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

#[derive(Debug, Clone, PartialEq)]
pub struct AttachmentInfo {
    pub objectType: AttachmentObjectType,
    //objectName: ,
    pub textureLevel: i32,
    pub textureCubeMapFace: TextureCubeMapFace,
    pub textureLayer: i32,
    pub alphaSize: i32,
    pub blueSize: i32,
    pub colorEncoding: AttachmentColorEncoding,
    pub componentType: AttachmentComponentType,
    pub depthSize: i32,
    pub greenSize: i32,
    pub redSize: i32,
    pub stencilSize: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderbufferInfo {
    pub active: bool,
    pub width: i32,
    pub height: i32,
    pub internalFormat: RenderbufferInternalFormat,
    pub greenSize: i32,
    pub blueSize: i32,
    pub redSize: i32,
    pub alphaSize: i32,
    pub depthSize: i32,
    pub stencilSize: i32,
    pub samples: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramebufferInfo {
    pub active: bool,
    pub status: FramebufferStatus,
    pub attachments: HashMap<AttachmentName, AttachmentInfo>,
    pub renderbuffers: Vec<RenderbufferInfo>,
}

impl<'a, GLContext: HasContext> Framebuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateFramebuffer<'_, GLContext>) -> Result<Self, Error> {
        let mut cleanup = DisposableStack::new();

        let framebuffer = unsafe { gl.create_framebuffer()? };

        unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, Some(framebuffer)) };
        
        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, None) };
            unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, None) };
        });

        let mut renderbuffers: Vec<GLContext::Renderbuffer> = Vec::new();

        let create_renderbuffer = |name: u32, internalformat: u32| -> Result<GLContext::Renderbuffer, Error> {
            let renderbuffer = unsafe { gl.create_renderbuffer()? };
            
            unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, Some(renderbuffer)); }

            if let Some(samples) = resource.samples {
                unsafe { gl.renderbuffer_storage_multisample(GL::RENDERBUFFER, samples as i32, internalformat, resource.width as i32, resource.height as i32); }
            } else {
                unsafe { gl.renderbuffer_storage(GL::RENDERBUFFER, internalformat, resource.width as i32, resource.height as i32); }
            }

            unsafe { gl.framebuffer_renderbuffer(GL::FRAMEBUFFER, name, GL::RENDERBUFFER, Some(renderbuffer)); }

            Ok(renderbuffer)
        };

        let bind_texture = |name: u32, attachment: &TextureAttachment<'_, GLContext>| -> Result<(), Error> {
            let Some(texture) = &attachment.texture else {
                return Ok(());
            };

            match texture.resource.ty {
                TextureType::Texture2D(_) => {
                    unsafe { gl.framebuffer_texture_2d(GL::FRAMEBUFFER, name, GL::TEXTURE_2D, Some(texture.texture), attachment.level); }
                },
                TextureType::TextureCubeMap(_) => {
                    let Some(face) = attachment.face else {
                        Err("A face must be specified for cubemap textures attachments")?
                    };
 
                    unsafe { gl.framebuffer_texture_2d(GL::FRAMEBUFFER, name, face.into(), Some(texture.texture), attachment.level); }
                },
                TextureType::Texture3D(_) |
                TextureType::Texture2DArray(_) => {
                    unsafe { gl.framebuffer_texture_layer(GL::FRAMEBUFFER, name, Some(texture.texture), attachment.level, attachment.layer.unwrap_or_default()); }
                },
            }

            Ok(())
        };

        for (index, attachment) in resource.color_attachments.iter().enumerate() {
            let attachment_name = u32::from(*DRAW_BUFFERS.get(index).ok_or("Could not find draw buffer for index")?);

            match attachment {
                ColorAttachment::Renderbuffer(renderbuffer) => {
                    renderbuffers.push(create_renderbuffer(attachment_name, renderbuffer.internalformat.into())?);
                },
                ColorAttachment::Texture(texture_attachment) => {
                    bind_texture(attachment_name, texture_attachment)?;
                },
            }
        }

        if let Some(depth_stencil_attachment) = &resource.depth_stencil_attachments {
            match depth_stencil_attachment {
                DepthStencilAttachments::Separate(attachments) => {
                    if let Some(depth_attachment) = &attachments.depth {
                        let attachment_name = u32::from(AttachmentName::DEPTH_ATTACHMENT);

                        match depth_attachment {
                            DepthAttachment::Renderbuffer(renderbuffer) => {
                                renderbuffers.push(create_renderbuffer(attachment_name, renderbuffer.internalformat.into())?);
                            },
                            DepthAttachment::Texture(texture_attachment) => {
                                bind_texture(attachment_name, texture_attachment)?;
                            },
                        }
                    }

                    if let Some(stencil_attachment) = &attachments.stencil {
                        let attachment_name = u32::from(AttachmentName::STENCIL_ATTACHMENT);

                        match stencil_attachment {
                            StencilAttachment::Renderbuffer(renderbuffer) => {
                                renderbuffers.push(create_renderbuffer(attachment_name, renderbuffer.internalformat.into())?);
                            },
                            StencilAttachment::Texture(texture_attachment) => {
                                bind_texture(attachment_name, texture_attachment)?;
                            },
                        }
                    }
                },
                DepthStencilAttachments::Combined(attachments) => {
                    let attachment_name = u32::from(AttachmentName::DEPTH_STENCIL_ATTACHMENT);

                    match &attachments.attachment {
                        DepthStencilAttachment::Renderbuffer(renderbuffer) => {
                            renderbuffers.push(create_renderbuffer(attachment_name, renderbuffer.internalformat.into())?);
                        },
                        DepthStencilAttachment::Texture(texture_attachment) => {
                            bind_texture(attachment_name, texture_attachment)?;
                        },
                    }
                },
            }
        }

        Ok(Self { gl, framebuffer, renderbuffers })
    }

    pub fn info(&self) -> FramebufferInfo {
        let Self { gl, framebuffer, renderbuffers, .. } = self;
        let mut cleanup = DisposableStack::new();
       
        let active = unsafe { gl.is_framebuffer(*framebuffer) };

        unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, Some(*framebuffer)) };
        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, None) };
        });

        let status: FramebufferStatus = unsafe { gl.check_framebuffer_status(GL::FRAMEBUFFER).into() };

        let mut attachments = HashMap::new();

        for attachment_name in ATTACHMENT_NAMES {
            let attachment = u32::from(*attachment_name);

            //let objectName = gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME);
            let objectType = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE) };
            let textureLevel = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL) };
            let textureCubeMapFace = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE) };
            let alphaSize = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE) };
            let blueSize = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_BLUE_SIZE) };
            let colorEncoding = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING) };
            let componentType = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE) };
            let depthSize = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE) };
            let greenSize = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_GREEN_SIZE) };
            let redSize = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_RED_SIZE) };
            let stencilSize = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE) };
            let textureLayer = unsafe { gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER) };
        
            attachments.insert(*attachment_name, AttachmentInfo {
                objectType: AttachmentObjectType::from(objectType as u32),
                //objectName,
                textureLevel,
                textureCubeMapFace: TextureCubeMapFace::from(textureCubeMapFace as u32),
                alphaSize,
                blueSize,
                colorEncoding: AttachmentColorEncoding::from(colorEncoding as u32),
                componentType: AttachmentComponentType::from(componentType as u32),
                depthSize,
                greenSize,
                redSize,
                stencilSize,
                textureLayer,
            });
        }

        // can get specific info on the renderbuffers too
        let mut renderbuffer_infos = Vec::<RenderbufferInfo>::new();

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::RENDERBUFFER, None) };
        });

        for runtimeRenderbuffer in renderbuffers {
            let active = unsafe { gl.is_renderbuffer(*runtimeRenderbuffer) };

            unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, Some(*runtimeRenderbuffer)) };

            let width = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_WIDTH) };
            let height = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_HEIGHT) };
            let internalFormat = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_INTERNAL_FORMAT) };
            let greenSize = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_GREEN_SIZE) };
            let blueSize = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_BLUE_SIZE) };
            let redSize = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_RED_SIZE) };
            let alphaSize = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_ALPHA_SIZE) };
            let depthSize = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_DEPTH_SIZE) };
            let stencilSize = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_STENCIL_SIZE) };
            let samples = unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_SAMPLES) };

            renderbuffer_infos.push(RenderbufferInfo {
                active,
                width,
                height,
                internalFormat: RenderbufferInternalFormat::from(internalFormat as u32),
                greenSize,
                blueSize,
                redSize,
                alphaSize,
                depthSize,
                stencilSize,
                samples,
            });
        }

        return FramebufferInfo {
            active,
            status,
            attachments,
            renderbuffers: renderbuffer_infos,
        };
    }
}

impl<'a, GLContext: HasContext> Drop for Framebuffer<'a, GLContext> {
    fn drop(&mut self) {
        for renderbuffer in self.renderbuffers.drain(..) {
            unsafe { self.gl.delete_renderbuffer(renderbuffer) };
        }

        unsafe { self.gl.delete_framebuffer(self.framebuffer) };
    }
}
