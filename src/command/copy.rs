use crate::{
    buffer::Buffer,
    constants::{
        command::copy::{BlitFramebufferFilter, ReadPixelsFormat, ReadPixelsType},
        framebuffer::DrawBuffer,
        texture::{TEXTURE_FORMAT_MAPPING, TextureCubeMapFace},
    },
    framebuffer::Framebuffer,
    local_array::LocalArray,
    texture::{Texture, TextureType},
    utils::{
        BoxedError, DisposableStack, Pack, ReadValue, WriteValue, read_value, set_pack, set_unpack,
        write_value,
    },
};
use glow::{self as GL, HasContext, PixelPackData, PixelUnpackData};

pub struct CreateBlitFramebuffer<'a, GLContext: HasContext> {
    read_framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    draw_framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    read_buffer: DrawBuffer,
    draw_buffers: Vec<DrawBuffer>,
    src_x0: i32,
    src_y0: i32,
    src_x1: i32,
    src_y1: i32,
    dst_x0: i32,
    dst_y0: i32,
    dst_x1: i32,
    dst_y1: i32,
    color: bool,
    depth: bool,
    stencil: bool,
    filter: BlitFramebufferFilter,
}

pub struct BlitFramebuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateBlitFramebuffer<'a, GLContext>,
}

impl<'a, GLContext: HasContext> BlitFramebuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateBlitFramebuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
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
                resource.src_x0,
                resource.src_y0,
                resource.src_x1,
                resource.src_y1,
                resource.dst_x0,
                resource.dst_y0,
                resource.dst_x1,
                resource.dst_y1,
                mask,
                resource.filter.into(),
            );
        }

        Ok(())
    }
}

pub struct CreateReadPixels<'a, GLContext: HasContext> {
    framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    draw_buffer: DrawBuffer,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    // Arc used mainly for the clone
    pixels: Option<Box<dyn WriteValue<LocalArray, Error = BoxedError>>>,
    dst_offset: u32,
}

pub struct ReadPixels<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateReadPixels<'a, GLContext>,
}

impl<'a, GLContext: HasContext> ReadPixels<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateReadPixels<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
        let resource = &mut self.resource;
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl);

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
            set_pack(gl, pack);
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
    framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    draw_buffer: DrawBuffer,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    offset: u32,
}

pub struct ReadPixelsBuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateReadPixelsBuffer<'a, GLContext>,
}

impl<'a, GLContext: HasContext> ReadPixelsBuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateReadPixelsBuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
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
            set_pack(gl, pack);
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
    framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    buffer: DrawBuffer,
    texture: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError>>>,
    level: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    xoffset: Option<i32>,
    yoffset: Option<i32>,

    // 3D/2DArray textures only
    zoffset: Option<i32>,

    // Cubemap only
    face: Option<TextureCubeMapFace>,
}

pub struct CopyTexSubImage<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateCopyTexSubImage<'a, GLContext>,
}

impl<'a, GLContext: HasContext> CopyTexSubImage<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateCopyTexSubImage<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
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
    read_buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    write_buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    read_offset: i32,
    write_offset: i32,
    size: i32,
}

pub struct CopyBufferSubData<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateCopyBufferSubData<'a, GLContext>,
}

impl<'a, GLContext: HasContext> CopyBufferSubData<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateCopyBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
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
    buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    src_byte_offset: i32,
    dst_data: Option<Box<dyn WriteValue<LocalArray, Error = BoxedError>>>,
}

pub struct GetBufferSubData<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateGetBufferSubData<'a, GLContext>,
}

impl<'a, GLContext: HasContext> GetBufferSubData<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateGetBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
        let resource = &mut self.resource;
        let mut cleanup: DisposableStack<'_> = DisposableStack::new();

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl);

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
                    resource.src_byte_offset,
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
    buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    dst_byte_offset: i32,
    src_data: Option<Box<dyn ReadValue<LocalArray, Error = BoxedError>>>,
    src_offset: u32,
    length: u32,
}

pub struct BufferSubData<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateBufferSubData<'a, GLContext>,
}

impl<'a, GLContext: HasContext> BufferSubData<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl);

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
    texture: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError>>>,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: i32,
    height: i32,
    src_data: Option<Box<dyn ReadValue<LocalArray, Error = BoxedError>>>,

    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<i32>,

    // Cubemap texture only
    face: Option<TextureCubeMapFace>,
}

pub struct TexSubImage<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateTexSubImage<'a, GLContext>,
}

impl<'a, GLContext: HasContext> TexSubImage<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateTexSubImage<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        let Some(src_data) = &resource.src_data else {
            return Ok(());
        };

        wait_for_prev_commands(gl);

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

                        set_unpack(gl, level.base.unpack.as_ref());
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

                        set_unpack(gl, level.base.unpack.as_ref());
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

                        set_unpack(gl, level.base.unpack.as_ref());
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

                        set_unpack(gl, level.base.unpack.as_ref());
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
    texture: Option<Box<dyn ReadValue<Texture<'a, GLContext>, Error = BoxedError>>>,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: i32,
    height: i32,
    buffer: Option<Box<dyn ReadValue<Buffer<'a, GLContext>, Error = BoxedError>>>,
    offset: u32,

    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<i32>,

    // Cubemap texture only
    face: Option<TextureCubeMapFace>,
}

pub struct TexSubImageBuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateTexSubImageBuffer<'a, GLContext>,
}

impl<'a, GLContext: HasContext> TexSubImageBuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateTexSubImageBuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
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

                    set_unpack(gl, level.base.unpack.as_ref());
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

                    set_unpack(gl, level.base.unpack.as_ref());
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

                    set_unpack(gl, level.base.unpack.as_ref());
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

                    set_unpack(gl, level.base.unpack.as_ref());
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
