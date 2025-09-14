use std::sync::Arc;

use crate::{
    CloneField, ReadField, WriteField,
    buffer::Buffer,
    clone_value,
    constants::{
        BlitFramebufferFilter, DrawBuffer, ReadPixelsFormat, ReadPixelsType,
        TEXTURE_FORMAT_MAPPING, TextureCubeMapFace,
    },
    framebuffer::Framebuffer,
    local_array::LocalArray,
    texture::{Texture, TextureType},
    utils::{BoxedError, DisposableStack, Pack, read_value, set_pack, set_unpack, write_value},
};
use glow::{self as GL, HasContext, PixelPackData, PixelUnpackData};

pub struct CreateBlitFramebuffer<'a, GLContext: HasContext> {
    pub read_framebuffer: ReadField<'a, Framebuffer<'a, GLContext>>,
    pub draw_framebuffer: ReadField<'a, Framebuffer<'a, GLContext>>,
    pub read_buffer: DrawBuffer,
    pub draw_buffers: Vec<DrawBuffer>,
    pub src_x0: CloneField<'a, u32>,
    pub src_y0: CloneField<'a, u32>,
    pub src_x1: CloneField<'a, u32>,
    pub src_y1: CloneField<'a, u32>,
    pub dst_x0: CloneField<'a, u32>,
    pub dst_y0: CloneField<'a, u32>,
    pub dst_x1: CloneField<'a, u32>,
    pub dst_y1: CloneField<'a, u32>,
    pub color: bool,
    pub depth: bool,
    pub stencil: bool,
    pub filter: BlitFramebufferFilter,
}

impl<'a, GLContext: HasContext> Default for CreateBlitFramebuffer<'a, GLContext> {
    fn default() -> Self {
        Self {
            read_framebuffer: Default::default(),
            draw_framebuffer: Default::default(),
            read_buffer: Default::default(),
            draw_buffers: Default::default(),
            src_x0: Default::default(),
            src_y0: Default::default(),
            src_x1: Default::default(),
            src_y1: Default::default(),
            dst_x0: Default::default(),
            dst_y0: Default::default(),
            dst_x1: Default::default(),
            dst_y1: Default::default(),
            color: Default::default(),
            depth: Default::default(),
            stencil: Default::default(),
            filter: Default::default(),
        }
    }
}

pub struct BlitFramebuffer<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateBlitFramebuffer<'a, GLContext>,
}

impl<'a, GLContext: HasContext> BlitFramebuffer<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateBlitFramebuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;

        let mut cleanup = DisposableStack::new();

        if let Some(read_framebuffer) = resource.read_framebuffer.as_ref() {
            read_value(read_framebuffer, |framebuffer| {
                unsafe {
                    gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer));
                }
                Ok(())
            })?;

            cleanup.defer(|| unsafe {
                gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
            });
        }

        if let Some(draw_framebuffer) = resource.draw_framebuffer.as_ref() {
            read_value(draw_framebuffer, |framebuffer| {
                unsafe {
                    gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(framebuffer.framebuffer));
                }
                Ok(())
            })?;

            cleanup.defer(|| unsafe {
                gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None);
            });
        }

        unsafe {
            gl.read_buffer(resource.read_buffer.into());
        }
        unsafe {
            gl.draw_buffers(
                &resource
                    .draw_buffers
                    .iter()
                    .cloned()
                    .map(Into::into)
                    .collect::<Vec<_>>(),
            );
        }

        let mut mask = 0;

        if resource.color {
            mask |= GL::COLOR_BUFFER_BIT;
        }

        if resource.depth {
            mask |= GL::DEPTH_BUFFER_BIT;
        }

        if resource.stencil {
            mask |= GL::STENCIL_BUFFER_BIT;
        }

        unsafe {
            gl.blit_framebuffer(
                resource
                    .src_x0
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .src_y0
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .src_x1
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .src_y1
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .dst_x0
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .dst_y0
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .dst_x1
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                resource
                    .dst_y1
                    .as_ref()
                    .map(clone_value)
                    .unwrap_or_default() as i32,
                mask,
                resource.filter.into(),
            );
        }

        Ok(())
    }
}

pub struct CreateReadPixels<'a, GLContext: HasContext> {
    pub framebuffer: ReadField<'a, Framebuffer<'a, GLContext>>,
    pub draw_buffer: DrawBuffer,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: ReadPixelsFormat,
    pub datatype: ReadPixelsType,
    pub pack: Option<Pack>,

    // Arc used mainly for the clone
    pub pixels: WriteField<'a, LocalArray>,
    pub dst_offset: u32,
}

impl<'a, GLContext: HasContext> Default for CreateReadPixels<'a, GLContext> {
    fn default() -> Self {
        Self {
            framebuffer: Default::default(),
            draw_buffer: Default::default(),
            x: Default::default(),
            y: Default::default(),
            width: Default::default(),
            height: Default::default(),
            format: Default::default(),
            datatype: Default::default(),
            pack: Default::default(),
            pixels: Default::default(),
            dst_offset: Default::default(),
        }
    }
}

pub struct ReadPixels<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateReadPixels<'a, GLContext>,
}

impl<'a, GLContext: HasContext> ReadPixels<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateReadPixels<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &mut self.resource;
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl.as_ref());

        read_value(framebuffer, |framebuffer| {
            unsafe {
                gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
        });

        unsafe {
            gl.read_buffer(resource.draw_buffer.into());
        }

        if let Some(pack) = &resource.pack {
            set_pack(gl.as_ref(), pack);
        }

        // if there is no local array then there is nothing to copy the framebuffer to
        let Some(pixels) = resource.pixels.as_mut() else {
            return Ok(());
        };

        write_value(pixels, |pixels| {
            unsafe {
                gl.read_pixels(
                    resource.x,
                    resource.y,
                    resource.width,
                    resource.height,
                    resource.format.into(),
                    resource.datatype.into(),
                    glow::PixelPackData::Slice(Some(pixels.as_mut_u8_slice())),
                );
            }
            Ok(())
        })?;

        Ok(())
    }
}

pub struct CreateReadPixelsBuffer<'a, GLContext: HasContext> {
    pub framebuffer: ReadField<'a, Framebuffer<'a, GLContext>>,
    pub draw_buffer: DrawBuffer,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: ReadPixelsFormat,
    pub datatype: ReadPixelsType,
    pub pack: Option<Pack>,

    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub offset: u32,
}

impl<'a, GLContext: HasContext> Default for CreateReadPixelsBuffer<'a, GLContext> {
    fn default() -> Self {
        Self {
            framebuffer: Default::default(),
            draw_buffer: Default::default(),
            x: Default::default(),
            y: Default::default(),
            width: Default::default(),
            height: Default::default(),
            format: Default::default(),
            datatype: Default::default(),
            pack: Default::default(),
            buffer: Default::default(),
            offset: Default::default(),
        }
    }
}

pub struct ReadPixelsBuffer<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateReadPixelsBuffer<'a, GLContext>,
}

impl<'a, GLContext: HasContext> ReadPixelsBuffer<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateReadPixelsBuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        read_value(framebuffer, |framebuffer| {
            unsafe {
                gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
        });

        unsafe {
            gl.read_buffer(resource.draw_buffer.into());
        }

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        read_value(buffer, |buffer| {
            unsafe {
                gl.bind_buffer(GL::PIXEL_PACK_BUFFER, Some(buffer.buffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::PIXEL_PACK_BUFFER, None);
        });

        if let Some(pack) = &resource.pack {
            set_pack(gl.as_ref(), pack);
        }

        unsafe {
            gl.read_pixels(
                resource.x,
                resource.y,
                resource.width,
                resource.height,
                resource.format.into(),
                resource.datatype.into(),
                PixelPackData::BufferOffset(resource.offset),
            );
        }

        Ok(())
    }
}

// Copies a GPU framebuffer contents into an existing GPU 2D texture
pub struct CreateCopyTexSubImage<'a, GLContext: HasContext> {
    pub framebuffer: ReadField<'a, Framebuffer<'a, GLContext>>,
    pub buffer: DrawBuffer,
    pub texture: ReadField<'a, Texture<'a, GLContext>>,
    pub level: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub xoffset: Option<i32>,
    pub yoffset: Option<i32>,

    // 3D/2DArray textures only
    pub zoffset: Option<i32>,

    // Cubemap only
    pub face: Option<TextureCubeMapFace>,
}

impl<'a, GLContext: HasContext> Default for CreateCopyTexSubImage<'a, GLContext> {
    fn default() -> Self {
        Self {
            framebuffer: Default::default(),
            buffer: Default::default(),
            texture: Default::default(),
            level: Default::default(),
            x: Default::default(),
            y: Default::default(),
            width: Default::default(),
            height: Default::default(),
            xoffset: Default::default(),
            yoffset: Default::default(),
            zoffset: Default::default(),
            face: Default::default(),
        }
    }
}

pub struct CopyTexSubImage<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateCopyTexSubImage<'a, GLContext>,
}

impl<'a, GLContext: HasContext> CopyTexSubImage<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateCopyTexSubImage<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        // the calls we need to make differ based on the type of the tetxure
        read_value(framebuffer, |framebuffer| {
            unsafe {
                gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
        });

        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        read_value(texture, |texture| {
            let target = texture.resource.ty.target();

            unsafe {
                gl.bind_texture(target, Some(texture.texture));
            }
            unsafe {
                gl.read_buffer(resource.buffer.into());
            }

            match texture.resource.ty {
                TextureType::Texture2D(_) => unsafe {
                    gl.copy_tex_sub_image_2d(
                        GL::TEXTURE_2D,
                        resource.level,
                        resource.xoffset.unwrap_or_default(),
                        resource.yoffset.unwrap_or_default(),
                        resource.x,
                        resource.y,
                        resource.width,
                        resource.height,
                    );
                },
                TextureType::TextureCubeMap(_) => {
                    let face = resource
                        .face
                        .ok_or("Face must be specified for texture cube map")?;
                    unsafe {
                        gl.copy_tex_sub_image_2d(
                            face.into(),
                            resource.level,
                            resource.xoffset.unwrap_or_default(),
                            resource.yoffset.unwrap_or_default(),
                            resource.x,
                            resource.y,
                            resource.width,
                            resource.height,
                        );
                    }
                }
                TextureType::Texture3D(_) => unsafe {
                    gl.copy_tex_sub_image_3d(
                        GL::TEXTURE_3D,
                        resource.level,
                        resource.xoffset.unwrap_or_default(),
                        resource.yoffset.unwrap_or_default(),
                        resource.zoffset.unwrap_or_default(),
                        resource.x,
                        resource.y,
                        resource.width,
                        resource.height,
                    );
                },
                TextureType::Texture2DArray(_) => unsafe {
                    gl.copy_tex_sub_image_3d(
                        GL::TEXTURE_2D_ARRAY,
                        resource.level,
                        resource.xoffset.unwrap_or_default(),
                        resource.yoffset.unwrap_or_default(),
                        resource.zoffset.unwrap_or_default(),
                        resource.x,
                        resource.y,
                        resource.width,
                        resource.height,
                    );
                },
            }

            unsafe {
                gl.bind_texture(target, None);
            }

            Ok(())
        })?;

        Ok(())
    }
}

// Copies a GPU buffer to another GPU buffer
pub struct CreateCopyBufferSubData<'a, GLContext: HasContext> {
    pub read_buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub write_buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub read_offset: i32,
    pub write_offset: i32,
    pub size: i32,
}

impl<'a, GLContext: HasContext> Default for CreateCopyBufferSubData<'a, GLContext> {
    fn default() -> Self {
        Self {
            read_buffer: Default::default(),
            write_buffer: Default::default(),
            read_offset: Default::default(),
            write_offset: Default::default(),
            size: Default::default(),
        }
    }
}

pub struct CopyBufferSubData<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateCopyBufferSubData<'a, GLContext>,
}

impl<'a, GLContext: HasContext> CopyBufferSubData<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateCopyBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        let Some(read_buffer) = &resource.read_buffer else {
            return Ok(());
        };

        read_value(read_buffer, |read_buffer| {
            unsafe {
                gl.bind_buffer(GL::COPY_READ_BUFFER, Some(read_buffer.buffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::COPY_READ_BUFFER, None);
        });

        let Some(write_buffer) = &resource.write_buffer else {
            return Ok(());
        };

        read_value(write_buffer, |write_buffer| {
            unsafe {
                gl.bind_buffer(GL::COPY_WRITE_BUFFER, Some(write_buffer.buffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::COPY_WRITE_BUFFER, None);
        });

        unsafe {
            gl.copy_buffer_sub_data(
                GL::COPY_READ_BUFFER,
                GL::COPY_WRITE_BUFFER,
                resource.read_offset,
                resource.write_offset,
                resource.size,
            );
        }

        Ok(())
    }
}

// Downloads a GPU buffer data to a CPU array
pub struct CreateGetBufferSubData<'a, GLContext: HasContext> {
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub src_byte_offset: Option<i32>,
    pub dst_data: WriteField<'a, LocalArray>,
}

impl<'a, GLContext: HasContext> Default for CreateGetBufferSubData<'a, GLContext> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            src_byte_offset: Default::default(),
            dst_data: Default::default(),
        }
    }
}

pub struct GetBufferSubData<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateGetBufferSubData<'a, GLContext>,
}

impl<'a, GLContext: HasContext> GetBufferSubData<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateGetBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &mut self.resource;
        let mut cleanup: DisposableStack<'_> = DisposableStack::new();

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl.as_ref());

        read_value(buffer, |buffer| {
            unsafe {
                gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
        });

        let Some(dst_data) = resource.dst_data.as_mut() else {
            return Ok(());
        };

        write_value(dst_data, |dst_data| {
            unsafe {
                gl.get_buffer_sub_data(
                    GL::ARRAY_BUFFER,
                    resource.src_byte_offset.unwrap_or_default(),
                    dst_data.as_mut_u8_slice(),
                );
            }
            Ok(())
        })?;

        Ok(())
    }
}

// Updates a portion of a GPU buffer with a CPU array
pub struct CreateBufferSubData<'a, GLContext: HasContext> {
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub dst_byte_offset: i32,
    pub src_data: ReadField<'a, LocalArray>,
    pub src_offset: u32,
    pub length: u32,
}

impl<'a, GLContext: HasContext> Default for CreateBufferSubData<'a, GLContext> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            dst_byte_offset: Default::default(),
            src_data: Default::default(),
            src_offset: Default::default(),
            length: Default::default(),
        }
    }
}

pub struct BufferSubData<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateBufferSubData<'a, GLContext>,
}

impl<'a, GLContext: HasContext> BufferSubData<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl.as_ref());

        read_value(buffer, |buffer| {
            unsafe {
                gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer));
            }
            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
        });

        let Some(src_data) = &resource.src_data else {
            return Ok(());
        };

        read_value(src_data, |src_data| {
            unsafe {
                gl.buffer_sub_data_u8_slice(
                    GL::ARRAY_BUFFER,
                    resource.dst_byte_offset,
                    src_data.as_u8_slice(),
                );
            }
            Ok(())
        })?;

        Ok(())
    }
}

pub struct CreateTexSubImage<'a, GLContext: HasContext> {
    pub texture: ReadField<'a, Texture<'a, GLContext>>,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub src_data: ReadField<'a, LocalArray>,

    // 3D/2DArray textures only
    pub zoffset: Option<i32>,
    pub depth: Option<i32>,

    // Cubemap texture only
    pub face: Option<TextureCubeMapFace>,
}

impl<'a, GLContext: HasContext> Default for CreateTexSubImage<'a, GLContext> {
    fn default() -> Self {
        Self {
            texture: Default::default(),
            level: Default::default(),
            xoffset: Default::default(),
            yoffset: Default::default(),
            width: Default::default(),
            height: Default::default(),
            src_data: Default::default(),
            zoffset: Default::default(),
            depth: Default::default(),
            face: Default::default(),
        }
    }
}

pub struct TexSubImage<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateTexSubImage<'a, GLContext>,
}

impl<'a, GLContext: HasContext> TexSubImage<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateTexSubImage<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        let Some(src_data) = &resource.src_data else {
            return Ok(());
        };

        wait_for_prev_commands(gl.as_ref());

        read_value(texture, |texture| {
            unsafe {
                gl.bind_texture(GL::TEXTURE_2D, Some(texture.texture));
            }

            cleanup.defer(|| unsafe {
                gl.bind_texture(GL::TEXTURE_2D, None);
            });

            let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

            read_value(src_data, |src_data| {
                let pixels = PixelUnpackData::Slice(Some(src_data.as_u8_slice()));

                match &texture.resource.ty {
                    TextureType::Texture2D(tex) => {
                        let level =
                            tex.base
                                .levels
                                .get(resource.level as usize)
                                .ok_or_else(|| {
                                    format!("Texture level does not exist for {}", resource.level)
                                })?;

                        // read the format and datatype associated to the texture level for now
                        let format_mapping = texture_format_mapping
                            .get(&level.base.internalformat)
                            .ok_or("Invalid texture level internal format, no mapping")?;

                        set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                        unsafe {
                            gl.tex_sub_image_2d(
                                GL::TEXTURE_2D,
                                resource.level,
                                resource.xoffset,
                                resource.yoffset,
                                resource.width,
                                resource.height,
                                format_mapping.format.into(),
                                level.base.datatype.into(),
                                pixels,
                            );
                        }
                    }
                    TextureType::TextureCubeMap(tex) => {
                        let face = resource
                            .face
                            .ok_or("A face must be provided for a cubemap texture")?;
                        let level = tex
                            .face(&face)
                            .levels
                            .get(resource.level as usize)
                            .ok_or("Could not find level for the cubemap face")?;
                        let format_mapping = texture_format_mapping
                            .get(&level.base.internalformat)
                            .ok_or("Invalid texture level internal format, no mapping")?;

                        set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                        unsafe {
                            gl.tex_sub_image_2d(
                                face.into(),
                                resource.level,
                                resource.xoffset,
                                resource.yoffset,
                                resource.width,
                                resource.height,
                                format_mapping.format.into(),
                                level.base.datatype.into(),
                                pixels,
                            );
                        }
                    }
                    TextureType::Texture3D(tex) => {
                        let level =
                            tex.base
                                .levels
                                .get(resource.level as usize)
                                .ok_or_else(|| {
                                    format!("Texture level does not exist for {}", resource.level)
                                })?;
                        let format_mapping = texture_format_mapping
                            .get(&level.base.internalformat)
                            .ok_or("Invalid texture level internal format, no mapping")?;

                        set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                        unsafe {
                            gl.tex_sub_image_3d(
                                GL::TEXTURE_3D,
                                resource.level,
                                resource.xoffset,
                                resource.yoffset,
                                resource.zoffset.unwrap_or_default(),
                                resource.width,
                                resource.height,
                                resource.depth.unwrap_or_default(),
                                format_mapping.format.into(),
                                level.base.datatype.into(),
                                pixels,
                            );
                        }
                    }
                    TextureType::Texture2DArray(tex) => {
                        let level =
                            tex.base
                                .levels
                                .get(resource.level as usize)
                                .ok_or_else(|| {
                                    format!("Texture level does not exist for {}", resource.level)
                                })?;
                        let format_mapping = texture_format_mapping
                            .get(&level.base.internalformat)
                            .ok_or("Invalid texture level internal format, no mapping")?;

                        set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                        unsafe {
                            gl.tex_sub_image_3d(
                                GL::TEXTURE_2D_ARRAY,
                                resource.level,
                                resource.xoffset,
                                resource.yoffset,
                                resource.zoffset.unwrap_or_default(),
                                resource.width,
                                resource.height,
                                resource.depth.unwrap_or_default(),
                                format_mapping.format.into(),
                                level.base.datatype.into(),
                                pixels,
                            );
                        }
                    }
                }

                Ok(())
            })?;

            Ok(())
        })?;

        Ok(())
    }
}

pub struct CreateTexSubImageBuffer<'a, GLContext: HasContext> {
    pub texture: ReadField<'a, Texture<'a, GLContext>>,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub buffer: ReadField<'a, Buffer<'a, GLContext>>,
    pub offset: u32,

    // 3D/2DArray textures only
    pub zoffset: Option<i32>,
    pub depth: Option<i32>,

    // Cubemap texture only
    pub face: Option<TextureCubeMapFace>,
}

impl<'a, GLContext: HasContext> Default for CreateTexSubImageBuffer<'a, GLContext> {
    fn default() -> Self {
        Self {
            texture: Default::default(),
            level: Default::default(),
            xoffset: Default::default(),
            yoffset: Default::default(),
            width: Default::default(),
            height: Default::default(),
            buffer: Default::default(),
            offset: Default::default(),
            zoffset: Default::default(),
            depth: Default::default(),
            face: Default::default(),
        }
    }
}

pub struct TexSubImageBuffer<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateTexSubImageBuffer<'a, GLContext>,
}

impl<'a, GLContext: HasContext> TexSubImageBuffer<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateTexSubImageBuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        read_value(buffer, |buffer| {
            unsafe {
                gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, Some(buffer.buffer));
            }

            Ok(())
        })?;

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, None);
        });

        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        read_value(texture, |texture| {
            unsafe {
                gl.bind_texture(GL::TEXTURE_2D, Some(texture.texture));
            }

            cleanup.defer(|| unsafe {
                gl.bind_texture(GL::TEXTURE_2D, None);
            });

            let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

            match &texture.resource.ty {
                TextureType::Texture2D(tex) => {
                    let level = tex
                        .base
                        .levels
                        .get(resource.level as usize)
                        .ok_or_else(|| {
                            format!("Texture level does not exist for {}", resource.level)
                        })?;

                    // read the format and datatype associated to the texture level for now
                    let format_mapping = texture_format_mapping
                        .get(&level.base.internalformat)
                        .ok_or("Invalid texture level internal format, no mapping")?;

                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                    unsafe {
                        gl.tex_sub_image_2d(
                            GL::TEXTURE_2D,
                            resource.level,
                            resource.xoffset,
                            resource.yoffset,
                            resource.width,
                            resource.height,
                            format_mapping.format.into(),
                            level.base.datatype.into(),
                            PixelUnpackData::BufferOffset(resource.offset),
                        );
                    }
                }
                TextureType::TextureCubeMap(tex) => {
                    let face = resource
                        .face
                        .ok_or("A face must be provided for a cubemap texture")?;
                    let level = tex
                        .face(&face)
                        .levels
                        .get(resource.level as usize)
                        .ok_or("Could not find level for the cubemap face")?;
                    let format_mapping = texture_format_mapping
                        .get(&level.base.internalformat)
                        .ok_or("Invalid texture level internal format, no mapping")?;

                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                    unsafe {
                        gl.tex_sub_image_2d(
                            face.into(),
                            resource.level,
                            resource.xoffset,
                            resource.yoffset,
                            resource.width,
                            resource.height,
                            format_mapping.format.into(),
                            level.base.datatype.into(),
                            PixelUnpackData::BufferOffset(resource.offset),
                        );
                    }
                }
                TextureType::Texture3D(tex) => {
                    let level = tex
                        .base
                        .levels
                        .get(resource.level as usize)
                        .ok_or_else(|| {
                            format!("Texture level does not exist for {}", resource.level)
                        })?;
                    let format_mapping = texture_format_mapping
                        .get(&level.base.internalformat)
                        .ok_or("Invalid texture level internal format, no mapping")?;

                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                    unsafe {
                        gl.tex_sub_image_3d(
                            GL::TEXTURE_3D,
                            resource.level,
                            resource.xoffset,
                            resource.yoffset,
                            resource.zoffset.unwrap_or_default(),
                            resource.width,
                            resource.height,
                            resource.depth.unwrap_or_default(),
                            format_mapping.format.into(),
                            level.base.datatype.into(),
                            PixelUnpackData::BufferOffset(resource.offset),
                        );
                    }
                }
                TextureType::Texture2DArray(tex) => {
                    let level = tex
                        .base
                        .levels
                        .get(resource.level as usize)
                        .ok_or_else(|| {
                            format!("Texture level does not exist for {}", resource.level)
                        })?;
                    let format_mapping = texture_format_mapping
                        .get(&level.base.internalformat)
                        .ok_or("Invalid texture level internal format, no mapping")?;

                    set_unpack(gl.as_ref(), level.base.unpack.as_ref());
                    unsafe {
                        gl.tex_sub_image_3d(
                            GL::TEXTURE_2D_ARRAY,
                            resource.level,
                            resource.xoffset,
                            resource.yoffset,
                            resource.zoffset.unwrap_or_default(),
                            resource.width,
                            resource.height,
                            resource.depth.unwrap_or_default(),
                            format_mapping.format.into(),
                            level.base.datatype.into(),
                            PixelUnpackData::BufferOffset(resource.offset),
                        );
                    }
                }
            }

            Ok(())
        })?;

        Ok(())
    }
}

/*
match (from, to) {
    (Framebuffer(), Framebuffer()) => BlitFramebuffer,
    (Framebuffer(), Buffer()) => ReadPixelsBuffer,
    (Framebuffer(), Texture()) => CopyTexSubImage,
    (Framebuffer(), LocalArray()) => ReadPixels,

    (Buffer(), Buffer()) => CopyBufferSubData,
    (Buffer(), Texture()) => TexSubImageBuffer,
    (Buffer(), LocalArray()) => GetBufferSubData,

    (LocalArray(), Buffer()) => BufferSubData,
    (LocalArray(), Texture()) => TexSubImage,
}
*/

pub enum Copy<'a, GLContext: HasContext> {
    BlitFramebuffer(BlitFramebuffer<'a, GLContext>),
    CopyTexSubImage(CopyTexSubImage<'a, GLContext>),
    CopyBufferSubData(CopyBufferSubData<'a, GLContext>),
    TexSubImageBuffer(TexSubImageBuffer<'a, GLContext>),
    ReadPixelsBuffer(ReadPixelsBuffer<'a, GLContext>),
    ReadPixels(ReadPixels<'a, GLContext>),
    TexSubImage(TexSubImage<'a, GLContext>),
    GetBufferSubData(GetBufferSubData<'a, GLContext>),
    BufferSubData(BufferSubData<'a, GLContext>),
}

impl<'a, GLContext: HasContext> Copy<'a, GLContext> {
    pub fn run(&mut self) -> Result<(), BoxedError> {
        match self {
            Copy::BlitFramebuffer(blit_framebuffer) => blit_framebuffer.run()?,
            Copy::CopyTexSubImage(copy_tex_sub_image) => copy_tex_sub_image.run()?,
            Copy::CopyBufferSubData(copy_buffer_sub_data) => copy_buffer_sub_data.run()?,
            Copy::TexSubImageBuffer(tex_sub_image_buffer) => tex_sub_image_buffer.run()?,
            Copy::ReadPixelsBuffer(read_pixels_buffer) => read_pixels_buffer.run()?,
            Copy::ReadPixels(read_pixels) => read_pixels.run()?,
            Copy::TexSubImage(tex_sub_image) => tex_sub_image.run()?,
            Copy::GetBufferSubData(get_buffer_sub_data) => get_buffer_sub_data.run()?,
            Copy::BufferSubData(buffer_sub_data) => buffer_sub_data.run()?,
        }

        Ok(())
    }
}

// a synchronous method that stalls the main thread until the GPU commands are complete
// slows down the rendering and only useful when reading back data to the GPU
fn wait_for_prev_commands<GLContext: HasContext>(gl: &GLContext) {
    /*let sync = gl.fenceSync(GL::SYNC_GPU_COMMANDS_COMPLETE, 0);

    if (sync === None) {
        throw new Error("Could not create sync object");
    }

    let status = gl.clientWaitSync(sync, GL::SYNC_FLUSH_COMMANDS_BIT, GL::MAX_CLIENT_WAIT_TIMEOUT_WEBGL);

    match status {
        GL::WAIT_FAILED =>
        GL::TIMEOUT_EXPIRED => {
            throw new Error(`Failed to wait for previous commands to finish: {status}`);
        }
        GL::CONDITION_SATISFIED =>
        GL::ALREADY_SIGNALED => {

        }
    }

    gl.deleteSync(sync);*/
    unsafe {
        gl.flush();
    }
    unsafe {
        gl.finish();
    }
}
