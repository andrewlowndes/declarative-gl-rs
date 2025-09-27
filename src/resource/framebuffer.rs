use crate::{
    Resource, TextureDetails,
    constants::{
        ATTACHMENT_NAMES, AttachmentColorEncoding, AttachmentComponentType, AttachmentName,
        AttachmentObjectType, DRAW_BUFFERS, FramebufferStatus, RenderbufferColorInternalFormat,
        RenderbufferDepthInternalFormat, RenderbufferDepthStencilInternalFormat,
        RenderbufferInternalFormat, RenderbufferStencilInternalFormat, TextureCubeMapFace,
    },
    resource::texture::Texture,
    utils::{BoxedError, DisposableStack},
};
use glow::{self as GL, HasContext};
use std::collections::HashMap;

#[derive(Default)]
pub struct RenderbufferColor {
    pub internal_format: RenderbufferColorInternalFormat,
}

#[derive(Default)]
pub struct RenderbufferDepth {
    pub internal_format: RenderbufferDepthInternalFormat,
}

#[derive(Default)]
pub struct RenderbufferStencil {
    pub internal_format: RenderbufferStencilInternalFormat,
}

#[derive(Default)]
pub struct RenderbufferDepthStencil {
    pub internal_format: RenderbufferDepthStencilInternalFormat,
}

#[derive(Default)]
pub struct TextureAttachment<'a> {
    pub texture: Option<&'a Texture>,
    pub level: i32,

    // cubemap only
    pub face: Option<TextureCubeMapFace>,

    // texture 2d array / 3d only
    pub layer: Option<i32>,
}

pub enum ColorAttachment<'a> {
    Renderbuffer(RenderbufferColor),
    Texture(TextureAttachment<'a>),
}

pub enum DepthAttachment<'a> {
    Renderbuffer(RenderbufferDepth),
    Texture(TextureAttachment<'a>),
}

pub enum StencilAttachment<'a> {
    Renderbuffer(RenderbufferStencil),
    Texture(TextureAttachment<'a>),
}

pub enum DepthStencilAttachment<'a> {
    Renderbuffer(RenderbufferDepthStencil),
    Texture(TextureAttachment<'a>),
}

pub enum Attachment<'a> {
    Color(ColorAttachment<'a>),
    Depth(DepthAttachment<'a>),
    Stencil(StencilAttachment<'a>),
    DepthStencil(DepthStencilAttachment<'a>),
}

#[derive(Default)]
pub struct DepthStencilAttachmentsSeparate<'a> {
    pub depth: Option<DepthAttachment<'a>>,
    pub stencil: Option<StencilAttachment<'a>>,
}

pub struct DepthStencilAttachmentsCombined<'a> {
    pub attachment: DepthStencilAttachment<'a>,
}

pub enum DepthStencilAttachments<'a> {
    Separate(DepthStencilAttachmentsSeparate<'a>),
    Combined(DepthStencilAttachmentsCombined<'a>),
}

#[derive(Default)]
pub struct CreateFramebuffer<'a> {
    pub color_attachments: Vec<ColorAttachment<'a>>,
    pub depth_stencil_attachments: Option<DepthStencilAttachments<'a>>,

    // size and samples relate to renderbuffer attachments only
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub samples: Option<u32>,
}

pub struct Framebuffer {
    pub framebuffer: glow::Framebuffer,
    renderbuffers: Vec<Renderbuffer>,
    width: u32,
    height: u32,
    deleted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttachmentInfo {
    pub object_type: AttachmentObjectType,
    //objectName: ,
    pub texture_level: i32,
    pub texture_cube_map_face: TextureCubeMapFace,
    pub texture_layer: i32,
    pub alpha_size: i32,
    pub blue_size: i32,
    pub color_encoding: AttachmentColorEncoding,
    pub component_type: AttachmentComponentType,
    pub depth_size: i32,
    pub green_size: i32,
    pub red_size: i32,
    pub stencil_size: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramebufferInfo {
    pub active: bool,
    pub status: FramebufferStatus,
    pub attachments: HashMap<AttachmentName, AttachmentInfo>,
    pub renderbuffers: Vec<RenderbufferInfo>,
}

impl Framebuffer {
    pub fn new(
        gl: &glow::Context,
        mut resource: CreateFramebuffer<'_>,
    ) -> Result<Self, BoxedError> {
        let framebuffer = unsafe { gl.create_framebuffer()? };

        let width = resource.width.unwrap_or_default();
        let height = resource.height.unwrap_or_default();

        let renderbuffers =
            Self::create_renderbuffers(gl, framebuffer, &mut resource, width, height)?;

        Ok(Self {
            framebuffer,
            renderbuffers,
            width,
            height,
            deleted: false,
        })
    }

    pub fn update(
        &mut self,
        gl: &glow::Context,
        mut resource: CreateFramebuffer<'_>,
    ) -> Result<(), BoxedError> {
        // if the dynamic fields of the framebuffer have changed then update the resource
        let width = resource.width.unwrap_or_default();
        let height = resource.height.unwrap_or_default();

        if self.width == width && self.height == height {
            return Ok(());
        }

        // delete all of the existing renderbuffers
        for renderbuffer in &mut self.renderbuffers {
            renderbuffer.delete(gl);
        }

        // regenerate the renderbuffers for the framebuffer
        let new_renderbuffers =
            Self::create_renderbuffers(gl, self.framebuffer, &mut resource, width, height)?;

        self.renderbuffers = new_renderbuffers;
        self.width = width;
        self.height = height;

        Ok(())
    }

    fn create_renderbuffers(
        gl: &glow::Context,
        framebuffer: glow::Framebuffer,
        resource: &mut CreateFramebuffer<'_>,
        width: u32,
        height: u32,
    ) -> Result<Vec<Renderbuffer>, BoxedError> {
        let mut cleanup = DisposableStack::new();

        unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, Some(framebuffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, None) };
        });

        let mut renderbuffers: Vec<Renderbuffer> = Vec::new();

        for (index, attachment) in resource.color_attachments.iter_mut().enumerate() {
            let attachment_name = AttachmentName::Color(
                *DRAW_BUFFERS
                    .get(index)
                    .ok_or("Could not find draw buffer for index")?,
            );

            match attachment {
                ColorAttachment::Renderbuffer(renderbuffer) => {
                    renderbuffers.push(Renderbuffer::new(
                        gl,
                        CreateRenderbuffer {
                            width,
                            height,
                            samples: resource.samples,
                            attachment_name,
                            internal_format: RenderbufferInternalFormat::Color(
                                renderbuffer.internal_format,
                            ),
                        },
                    )?);
                }
                ColorAttachment::Texture(texture_attachment) => {
                    Self::bind_texture(gl, attachment_name, texture_attachment)?;
                }
            }
        }

        if let Some(depth_stencil_attachment) = &mut resource.depth_stencil_attachments {
            match depth_stencil_attachment {
                DepthStencilAttachments::Separate(attachments) => {
                    if let Some(depth_attachment) = &mut attachments.depth {
                        match depth_attachment {
                            DepthAttachment::Renderbuffer(renderbuffer) => {
                                renderbuffers.push(Renderbuffer::new(
                                    gl,
                                    CreateRenderbuffer {
                                        width,
                                        height,
                                        samples: resource.samples,
                                        attachment_name: AttachmentName::DepthAttachment,
                                        internal_format: RenderbufferInternalFormat::Depth(
                                            renderbuffer.internal_format,
                                        ),
                                    },
                                )?);
                            }
                            DepthAttachment::Texture(texture_attachment) => {
                                Self::bind_texture(
                                    gl,
                                    AttachmentName::DepthAttachment,
                                    texture_attachment,
                                )?;
                            }
                        }
                    }

                    if let Some(stencil_attachment) = &mut attachments.stencil {
                        match stencil_attachment {
                            StencilAttachment::Renderbuffer(renderbuffer) => {
                                renderbuffers.push(Renderbuffer::new(
                                    gl,
                                    CreateRenderbuffer {
                                        width,
                                        height,
                                        samples: resource.samples,
                                        attachment_name: AttachmentName::StencilAttachment,
                                        internal_format: RenderbufferInternalFormat::Stencil(
                                            renderbuffer.internal_format,
                                        ),
                                    },
                                )?);
                            }
                            StencilAttachment::Texture(texture_attachment) => {
                                Self::bind_texture(
                                    gl,
                                    AttachmentName::StencilAttachment,
                                    texture_attachment,
                                )?;
                            }
                        }
                    }
                }
                DepthStencilAttachments::Combined(attachments) => match &mut attachments.attachment
                {
                    DepthStencilAttachment::Renderbuffer(renderbuffer) => {
                        renderbuffers.push(Renderbuffer::new(
                            gl,
                            CreateRenderbuffer {
                                width,
                                height,
                                samples: resource.samples,
                                attachment_name: AttachmentName::DepthStencilAttachment,
                                internal_format: RenderbufferInternalFormat::DepthStencil(
                                    renderbuffer.internal_format,
                                ),
                            },
                        )?);
                    }
                    DepthStencilAttachment::Texture(texture_attachment) => {
                        Self::bind_texture(
                            gl,
                            AttachmentName::DepthStencilAttachment,
                            texture_attachment,
                        )?;
                    }
                },
            }
        }

        Ok(renderbuffers)
    }

    // assumes the framebuffer is already bound
    fn bind_texture(
        gl: &glow::Context,
        attachment_name: AttachmentName,
        attachment: &mut TextureAttachment<'_>,
    ) -> Result<(), BoxedError> {
        let Some(texture) = &mut attachment.texture else {
            return Ok(());
        };

        //texture.update(gl)?;
        /*
        let mut cleanup = DisposableStack::new();

        let target = texture.details.target();

        unsafe { gl.bind_texture(target, Some(texture.texture)) };

        cleanup.defer(move || {
            unsafe { gl.bind_texture(target, None) };
        });
        */

        match texture.details {
            TextureDetails::Texture2D(_) => unsafe {
                gl.framebuffer_texture_2d(
                    GL::FRAMEBUFFER,
                    attachment_name.into(),
                    GL::TEXTURE_2D,
                    Some(texture.texture),
                    attachment.level,
                );
            },
            TextureDetails::TextureCubeMap(_) => {
                let Some(face) = attachment.face else {
                    Err("A face must be specified for cubemap textures attachments")?
                };

                unsafe {
                    gl.framebuffer_texture_2d(
                        GL::FRAMEBUFFER,
                        attachment_name.into(),
                        face.into(),
                        Some(texture.texture),
                        attachment.level,
                    );
                }
            }
            TextureDetails::Texture3D(_) | TextureDetails::Texture2DArray(_) => unsafe {
                gl.framebuffer_texture_layer(
                    GL::FRAMEBUFFER,
                    attachment_name.into(),
                    Some(texture.texture),
                    attachment.level,
                    attachment.layer.unwrap_or_default(),
                );
            },
        }

        Ok(())
    }

    pub fn info(&self, gl: &glow::Context) -> FramebufferInfo {
        let Self {
            framebuffer,
            renderbuffers,
            ..
        } = self;
        let mut cleanup = DisposableStack::new();

        let active = unsafe { gl.is_framebuffer(*framebuffer) };

        unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, Some(*framebuffer)) };
        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, None) };
        });

        let status: FramebufferStatus =
            unsafe { gl.check_framebuffer_status(GL::FRAMEBUFFER).into() };

        let mut attachments = HashMap::new();

        for attachment_name in ATTACHMENT_NAMES {
            let attachment = u32::from(*attachment_name);

            //let objectName = gl.get_framebuffer_attachment_parameter_i32(GL::FRAMEBUFFER, attachment, GL::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME);
            let object_type = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE,
                )
            };
            let texture_level = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL,
                )
            };
            let texture_cube_map_face = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE,
                )
            };
            let alpha_size = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE,
                )
            };
            let blue_size = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_BLUE_SIZE,
                )
            };
            let color_encoding = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING,
                )
            };
            let component_type = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE,
                )
            };
            let depth_size = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE,
                )
            };
            let green_size = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_GREEN_SIZE,
                )
            };
            let red_size = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_RED_SIZE,
                )
            };
            let stencil_size = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE,
                )
            };
            let texture_layer = unsafe {
                gl.get_framebuffer_attachment_parameter_i32(
                    GL::FRAMEBUFFER,
                    attachment,
                    GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER,
                )
            };

            attachments.insert(
                *attachment_name,
                AttachmentInfo {
                    object_type: AttachmentObjectType::from(object_type as u32),
                    //objectName,
                    texture_level,
                    texture_cube_map_face: TextureCubeMapFace::from(texture_cube_map_face as u32),
                    alpha_size,
                    blue_size,
                    color_encoding: AttachmentColorEncoding::from(color_encoding as u32),
                    component_type: AttachmentComponentType::from(component_type as u32),
                    depth_size,
                    green_size,
                    red_size,
                    stencil_size,
                    texture_layer,
                },
            );
        }

        let renderbuffer_infos = renderbuffers
            .iter()
            .map(|renderbuffer| renderbuffer.info(gl))
            .collect();

        FramebufferInfo {
            active,
            status,
            attachments,
            renderbuffers: renderbuffer_infos,
        }
    }
}

impl Resource for Framebuffer {
    fn delete(&mut self, gl: &glow::Context) {
        for renderbuffer in &mut self.renderbuffers {
            renderbuffer.delete(gl);
        }

        unsafe { gl.delete_framebuffer(self.framebuffer) };
        self.deleted = true;
    }
}

impl Drop for Framebuffer {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Framebuffer dropped without being deleted");
        }
    }
}

struct CreateRenderbuffer {
    width: u32,
    height: u32,
    samples: Option<u32>,
    attachment_name: AttachmentName,
    internal_format: RenderbufferInternalFormat,
}

struct Renderbuffer {
    pub renderbuffer: glow::Renderbuffer,
    deleted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderbufferInfo {
    pub active: bool,
    pub width: i32,
    pub height: i32,
    pub internal_format: RenderbufferInternalFormat,
    pub green_size: i32,
    pub blue_size: i32,
    pub red_size: i32,
    pub alpha_size: i32,
    pub depth_size: i32,
    pub stencil_size: i32,
    pub samples: i32,
}

impl Renderbuffer {
    fn new(gl: &glow::Context, resource: CreateRenderbuffer) -> Result<Renderbuffer, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let renderbuffer = unsafe { gl.create_renderbuffer()? };

        unsafe {
            gl.bind_renderbuffer(GL::RENDERBUFFER, Some(renderbuffer));
        }

        cleanup.defer(|| {
            unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, None) };
        });

        if let Some(samples) = resource.samples {
            unsafe {
                gl.renderbuffer_storage_multisample(
                    GL::RENDERBUFFER,
                    samples as i32,
                    resource.internal_format.into(),
                    resource.width as i32,
                    resource.height as i32,
                );
            }
        } else {
            unsafe {
                gl.renderbuffer_storage(
                    GL::RENDERBUFFER,
                    resource.internal_format.into(),
                    resource.width as i32,
                    resource.height as i32,
                );
            }
        }

        unsafe {
            gl.framebuffer_renderbuffer(
                GL::FRAMEBUFFER,
                resource.attachment_name.into(),
                GL::RENDERBUFFER,
                Some(renderbuffer),
            );
        }

        Ok(Self {
            renderbuffer,
            deleted: false,
        })
    }

    pub fn info(&self, gl: &glow::Context) -> RenderbufferInfo {
        let mut cleanup = DisposableStack::new();

        let active = unsafe { gl.is_renderbuffer(self.renderbuffer) };

        unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, Some(self.renderbuffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, None) };
        });

        let width =
            unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_WIDTH) };
        let height =
            unsafe { gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_HEIGHT) };

        let internal_format = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_INTERNAL_FORMAT)
        };
        let green_size = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_GREEN_SIZE)
        };
        let blue_size = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_BLUE_SIZE)
        };
        let red_size = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_RED_SIZE)
        };
        let alpha_size = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_ALPHA_SIZE)
        };
        let depth_size = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_DEPTH_SIZE)
        };
        let stencil_size = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_STENCIL_SIZE)
        };
        let samples = unsafe {
            gl.get_renderbuffer_parameter_i32(GL::RENDERBUFFER, GL::RENDERBUFFER_SAMPLES)
        };

        RenderbufferInfo {
            active,
            width,
            height,
            internal_format: RenderbufferInternalFormat::from(internal_format as u32),
            green_size,
            blue_size,
            red_size,
            alpha_size,
            depth_size,
            stencil_size,
            samples,
        }
    }

    pub fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_renderbuffer(self.renderbuffer) };
        self.deleted = true;
    }
}

impl Drop for Renderbuffer {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Renderbuffer dropped without being deleted");
        }
    }
}
