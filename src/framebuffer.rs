use std::collections::HashMap;
use glow::{self as GL, HasContext};
use crate::{constants::{framebuffer::{AttachmentColorEncoding, AttachmentComponentType, AttachmentName, AttachmentObjectType, FramebufferStatus, RenderbufferColorInternalFormat, RenderbufferDepthInternalFormat, RenderbufferDepthStencilInternalFormat, RenderbufferInternalFormat, RenderbufferStencilInternalFormat, ATTACHMENT_NAMES, DRAW_BUFFERS}, texture::TextureCubeMapFace}, texture::{Texture, TextureType}, utils::{read_value, BoxedError, DisposableStack, ReadValue}};

pub struct RenderbufferColor {
    pub internalformat: RenderbufferColorInternalFormat,
}

pub struct RenderbufferDepth {
    pub internalformat: RenderbufferDepthInternalFormat,
}

pub struct RenderbufferStencil {
    pub internalformat: RenderbufferStencilInternalFormat,
}

pub struct RenderbufferDepthStencil {
    pub internalformat: RenderbufferDepthStencilInternalFormat,
}

pub enum Renderbuffer {
    Color(RenderbufferColor),
    Depth(RenderbufferDepth),
    Stencil(RenderbufferStencil),
    DepthStencil(RenderbufferDepthStencil),
}

pub struct TextureAttachment<'a, GLContext: HasContext> {
    pub texture: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError> + 'a>>,
    pub level: i32,
    
    // cubemap only
    pub face: Option<TextureCubeMapFace>,

    // texture 2d array / 3d only
    pub layer: Option<i32>,
}

pub enum ColorAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferColor),
    Texture(TextureAttachment<'a, GLContext>),
}

pub enum DepthAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferDepth),
    Texture(TextureAttachment<'a, GLContext>)
}

pub enum StencilAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferStencil),
    Texture(TextureAttachment<'a, GLContext>),
}

pub enum DepthStencilAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferDepthStencil),
    Texture(TextureAttachment<'a, GLContext>),
}

pub enum Attachment<'a, GLContext: HasContext> {
    Color(ColorAttachment<'a, GLContext>),
    Depth(DepthAttachment<'a, GLContext>),
    Stencil(StencilAttachment<'a, GLContext>),
    DepthStencil(DepthStencilAttachment<'a, GLContext>),
}

pub struct DepthStencilAttachmentsSeparate<'a, GLContext: HasContext> {
    pub depth: Option<DepthAttachment<'a, GLContext>>,
    pub stencil: Option<StencilAttachment<'a, GLContext>>,
}

pub struct DepthStencilAttachmentsCombined<'a, GLContext: HasContext> {
    pub attachment: DepthStencilAttachment<'a, GLContext>,
}

pub enum DepthStencilAttachments<'a, GLContext: HasContext> {
    Separate(DepthStencilAttachmentsSeparate<'a, GLContext>),
    Combined(DepthStencilAttachmentsCombined<'a, GLContext>),
}

pub struct CreateFramebuffer<'a, GLContext: HasContext> {
    pub color_attachments: Vec<ColorAttachment<'a, GLContext>>,
    pub depth_stencil_attachments: Option<DepthStencilAttachments<'a, GLContext>>,
    pub width: isize,
    pub height: isize,
    pub samples: Option<isize>,
}


pub struct Framebuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub framebuffer: GLContext::Framebuffer,
    pub renderbuffers: Vec<GLContext::Renderbuffer>,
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
    pub fn new(gl: &'a GLContext, resource: CreateFramebuffer<'_, GLContext>) -> Result<Self, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let framebuffer = unsafe { gl.create_framebuffer()? };

        unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, Some(framebuffer)) };
        
        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, None) };
            unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, None) };
        });

        let mut renderbuffers: Vec<GLContext::Renderbuffer> = Vec::new();

        let create_renderbuffer = |name: u32, internalformat: u32| -> Result<GLContext::Renderbuffer, BoxedError> {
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

        let bind_texture = |name: u32, attachment: &TextureAttachment<'_, GLContext>| -> Result<(), BoxedError> {
            let Some(texture) = &attachment.texture else {
                return Ok(());
            };

            read_value(texture, |texture| {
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
            })?;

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
