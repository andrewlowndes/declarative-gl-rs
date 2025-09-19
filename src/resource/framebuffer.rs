use crate::{
    CloneField, DynamicField, Resource, clone_value,
    constants::{
        ATTACHMENT_NAMES, AttachmentColorEncoding, AttachmentComponentType, AttachmentName,
        AttachmentObjectType, DRAW_BUFFERS, FramebufferStatus, RenderbufferColorInternalFormat,
        RenderbufferDepthInternalFormat, RenderbufferDepthStencilInternalFormat,
        RenderbufferInternalFormat, RenderbufferStencilInternalFormat, TextureCubeMapFace,
    },
    resource::texture::{Texture, TextureType},
    utils::{BoxedError, DisposableStack, write_value},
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

pub struct TextureAttachment<'a, GLContext: HasContext> {
    pub texture: Option<DynamicField<'a, Texture<'a, GLContext>>>,
    pub level: i32,

    // cubemap only
    pub face: Option<TextureCubeMapFace>,

    // texture 2d array / 3d only
    pub layer: Option<i32>,
}

impl<'a, GLContext: HasContext> Default for TextureAttachment<'a, GLContext> {
    fn default() -> Self {
        Self {
            texture: Default::default(),
            level: Default::default(),
            face: Default::default(),
            layer: Default::default(),
        }
    }
}

pub enum ColorAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferColor),
    Texture(TextureAttachment<'a, GLContext>),
}

pub enum DepthAttachment<'a, GLContext: HasContext> {
    Renderbuffer(RenderbufferDepth),
    Texture(TextureAttachment<'a, GLContext>),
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

impl<'a, GLContext: HasContext> Default for DepthStencilAttachmentsSeparate<'a, GLContext> {
    fn default() -> Self {
        Self {
            depth: Default::default(),
            stencil: Default::default(),
        }
    }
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
    pub width: Option<CloneField<'a, u32>>,
    pub height: Option<CloneField<'a, u32>>,
    pub samples: Option<u32>,
}

impl<'a, GLContext: HasContext> Default for CreateFramebuffer<'a, GLContext> {
    fn default() -> Self {
        Self {
            color_attachments: Default::default(),
            depth_stencil_attachments: Default::default(),
            width: Default::default(),
            height: Default::default(),
            samples: Default::default(),
        }
    }
}

pub struct Framebuffer<'a, GLContext: HasContext> {
    pub framebuffer: GLContext::Framebuffer,
    pub resource: CreateFramebuffer<'a, GLContext>,
    renderbuffers: Vec<Renderbuffer<GLContext>>,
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

impl<'a, GLContext: HasContext> Framebuffer<'a, GLContext> {
    pub fn new(
        gl: &GLContext,
        mut resource: CreateFramebuffer<'a, GLContext>,
    ) -> Result<Self, BoxedError> {
        let framebuffer = unsafe { gl.create_framebuffer()? };

        let width = resource.width.as_ref().map(clone_value).unwrap_or_default();
        let height = resource
            .height
            .as_ref()
            .map(clone_value)
            .unwrap_or_default();

        let renderbuffers =
            Self::create_renderbuffers(gl, framebuffer, &mut resource, width, height)?;

        Ok(Self {
            framebuffer,
            renderbuffers,
            resource,
            width,
            height,
            deleted: false,
        })
    }

    pub fn update(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        let resource = &mut self.resource;

        // if the dynamic fields of the framebuffer have changed then update the
        let width = resource.width.as_ref().map(clone_value).unwrap_or_default();
        let height = resource
            .height
            .as_ref()
            .map(clone_value)
            .unwrap_or_default();

        if self.width == width && self.height == height {
            return Ok(());
        }

        // delete all of the existing renderbuffers
        for renderbuffer in &mut self.renderbuffers {
            renderbuffer.delete(gl);
        }

        // regenerate the renderbuffers for the framebuffer
        let new_renderbuffers =
            Self::create_renderbuffers(gl, self.framebuffer, resource, width, height)?;

        self.renderbuffers = new_renderbuffers;
        self.width = width;
        self.height = height;

        Ok(())
    }

    fn create_renderbuffers(
        gl: &GLContext,
        framebuffer: GLContext::Framebuffer,
        resource: &mut CreateFramebuffer<'a, GLContext>,
        width: u32,
        height: u32,
    ) -> Result<Vec<Renderbuffer<GLContext>>, BoxedError> {
        let mut cleanup = DisposableStack::new();

        unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, Some(framebuffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::FRAMEBUFFER, None) };
        });

        let mut renderbuffers: Vec<Renderbuffer<GLContext>> = Vec::new();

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
        gl: &GLContext,
        attachment_name: AttachmentName,
        attachment: &mut TextureAttachment<'_, GLContext>,
    ) -> Result<(), BoxedError> {
        let Some(texture) = &mut attachment.texture else {
            return Ok(());
        };

        write_value(texture, |texture| {
            texture.update(gl)?;

            match texture.resource.ty {
                TextureType::Texture2D(_) => unsafe {
                    gl.framebuffer_texture_2d(
                        GL::FRAMEBUFFER,
                        attachment_name.into(),
                        GL::TEXTURE_2D,
                        Some(texture.texture),
                        attachment.level,
                    );
                },
                TextureType::TextureCubeMap(_) => {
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
                TextureType::Texture3D(_) | TextureType::Texture2DArray(_) => unsafe {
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
        })?;

        Ok(())
    }

    pub fn info(&self, gl: &GLContext) -> FramebufferInfo {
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

impl<'a, GLContext: HasContext> Resource<GLContext> for Framebuffer<'a, GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        for renderbuffer in &mut self.renderbuffers {
            renderbuffer.delete(gl);
        }

        unsafe { gl.delete_framebuffer(self.framebuffer) };
        self.deleted = true;
    }
}

impl<'a, GLContext: HasContext> Drop for Framebuffer<'a, GLContext> {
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

struct Renderbuffer<GLContext: HasContext> {
    pub renderbuffer: GLContext::Renderbuffer,
    pub resource: CreateRenderbuffer,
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

impl<GLContext: HasContext> Renderbuffer<GLContext> {
    fn new(
        gl: &GLContext,
        resource: CreateRenderbuffer,
    ) -> Result<Renderbuffer<GLContext>, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let renderbuffer = unsafe { gl.create_renderbuffer()? };

        unsafe {
            gl.bind_renderbuffer(GL::RENDERBUFFER, Some(renderbuffer));
        }

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::RENDERBUFFER, None) };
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
            resource,
            deleted: false,
        })
    }

    pub fn info(&self, gl: &GLContext) -> RenderbufferInfo {
        let mut cleanup = DisposableStack::new();

        let active = unsafe { gl.is_renderbuffer(self.renderbuffer) };

        unsafe { gl.bind_renderbuffer(GL::RENDERBUFFER, Some(self.renderbuffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::RENDERBUFFER, None) };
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

    pub fn delete(&mut self, gl: &GLContext) {
        unsafe { gl.delete_renderbuffer(self.renderbuffer) };
        self.deleted = true;
    }
}

impl<GLContext: HasContext> Drop for Renderbuffer<GLContext> {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Renderbuffer dropped without being deleted");
        }
    }
}
