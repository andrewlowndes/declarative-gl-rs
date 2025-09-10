use std::sync::{Arc, RwLock};

use glow::{self as GL, HasContext, PixelPackData, PixelUnpackData};
use crate::{buffer::Buffer, framebuffer::{DrawBuffer, Framebuffer}, localarray::LocalArray, texture::{Texture, TextureCubeMapFace, TextureDataType, TextureFormat, TextureType, TEXTURE_FORMAT_MAPPING}, utils::{set_pack, set_unpack, DisposableStack, Pack}};

type Error = Box<dyn std::error::Error>;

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

#[derive(Debug, Clone)]
pub struct CreateBlitFramebuffer<'a, GLContext: HasContext> {
    readFramebuffer: Option<Framebuffer<'a, GLContext>>,
    drawFramebuffer: Option<Framebuffer<'a, GLContext>>,
    readBuffer: DrawBuffer,
    drawBuffers: Vec<DrawBuffer>,
    srcX0: i32,
    srcY0: i32,
    srcX1: i32,
    srcY1: i32,
    dstX0: i32,
    dstY0: i32,
    dstX1: i32,
    dstY1: i32,
    color: bool,
    depth: bool,
    stencil: bool,
    filter: BlitFramebufferFilter,
}

#[derive(Debug, Clone)]
pub struct BlitFramebuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateBlitFramebuffer<'a, GLContext>
}

impl<'a, GLContext: HasContext> BlitFramebuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateBlitFramebuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
    
        let mut cleanup = DisposableStack::new();

        let runtimeReadFramebuffer = resource.readFramebuffer.as_ref().map(|framebuffer| framebuffer.framebuffer);
        unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, runtimeReadFramebuffer); }

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None); }
        });

        let runtimeDrawFramebuffer = resource.drawFramebuffer.as_ref().map(|framebuffer| framebuffer.framebuffer);
        unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, runtimeDrawFramebuffer); }

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None); }
        });

        unsafe { gl.read_buffer(resource.readBuffer.into()); }
        unsafe { gl.draw_buffers(&resource.drawBuffers.iter().cloned().map(Into::into).collect::<Vec<_>>()); }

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

        unsafe { gl.blit_framebuffer(resource.srcX0, resource.srcY0, resource.srcX1, resource.srcY1, resource.dstX0, resource.dstY0, resource.dstX1, resource.dstY1, mask, resource.filter.into()); }

        Ok(())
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

#[derive(Debug, Clone)]
pub struct CreateReadPixels<'a, GLContext: HasContext> {
    framebuffer: Option<Framebuffer<'a, GLContext>>,
    drawBuffer: DrawBuffer,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    // Arc used mainly for the clone
    pixels: Option<Arc<RwLock<LocalArray>>>,
    dstOffset: u32,
}

#[derive(Debug, Clone)]
pub struct ReadPixels<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateReadPixels<'a, GLContext>
}

impl<'a, GLContext: HasContext> ReadPixels<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateReadPixels<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource, .. } = self;
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        waitForPrevCommands(*gl);

        unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer)); }

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None); }
        });

        unsafe { gl.read_buffer(resource.drawBuffer.into()); }

        if let Some(pack) = &resource.pack {
            set_pack(*gl, pack);
        }

        // if there is no local array then there is nothing to copy the framebuffer to
        let Some(Ok(mut pixels)) = resource.pixels.as_ref().map(|pixels| pixels.write()) else {
            return Ok(());
        };

        unsafe { gl.read_pixels(resource.x, resource.y, resource.width, resource.height, resource.format.into(), resource.datatype.into(), glow::PixelPackData::Slice(Some(pixels.as_mut_u8_slice()))); }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct CreateReadPixelsBuffer<'a, GLContext: HasContext> {
    framebuffer: Option<Framebuffer<'a, GLContext>>,
    drawBuffer: DrawBuffer,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    buffer: Option<Buffer<'a, GLContext>>,
    offset: u32,
}

#[derive(Debug, Clone)]
pub struct ReadPixelsBuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateReadPixelsBuffer<'a, GLContext>
}

impl<'a, GLContext: HasContext> ReadPixelsBuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateReadPixelsBuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup = DisposableStack::new();
        
        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer)); }

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None); }
        });

        unsafe { gl.read_buffer(resource.drawBuffer.into()); }

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        unsafe { gl.bind_buffer(GL::PIXEL_PACK_BUFFER, Some(buffer.buffer)); }

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::PIXEL_PACK_BUFFER, None); }
        });

        if let Some(pack) = &resource.pack {
            set_pack(*gl, pack);
        }

        unsafe { gl.read_pixels(resource.x, resource.y, resource.width, resource.height, resource.format.into(), resource.datatype.into(), PixelPackData::BufferOffset(resource.offset)); }

        Ok(())
    }
}

// Copies a GPU framebuffer contents into an existing GPU 2D texture
#[derive(Debug, Clone)]
pub struct CreateCopyTexSubImage<'a, GLContext: HasContext> {
    framebuffer: Option<Framebuffer<'a, GLContext>>,
    buffer: DrawBuffer,
    texture: Option<Texture<'a, GLContext>>,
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

#[derive(Debug, Clone)]
pub struct CopyTexSubImage<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateCopyTexSubImage<'a, GLContext>
}

impl<'a, GLContext: HasContext> CopyTexSubImage<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateCopyTexSubImage<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup = DisposableStack::new();
        
        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &resource.framebuffer else {
            return Ok(());
        };

        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        // the calls we need to make differ based on the type of the tetxure
        unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer)); }

        cleanup.defer(|| {
            unsafe { gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None); }
        });

        unsafe { gl.read_buffer(resource.buffer.into()); }

        let texture_target = texture.resource.ty.target();
        
        unsafe { gl.bind_texture(texture_target, Some(texture.texture)); }

        cleanup.defer(move || {
            unsafe { gl.bind_texture(texture_target, None); }
        });

        match texture.resource.ty {
            TextureType::Texture2D(_) => {
                unsafe { gl.copy_tex_sub_image_2d(GL::TEXTURE_2D, resource.level, resource.xoffset.unwrap_or_default(), resource.yoffset.unwrap_or_default(), resource.x, resource.y, resource.width, resource.height); }
            }
            TextureType::TextureCubeMap(_) => {
                let face = resource.face.ok_or("Face must be specified for texture cube map")?;
                unsafe { gl.copy_tex_sub_image_2d(face.into(), resource.level, resource.xoffset.unwrap_or_default(), resource.yoffset.unwrap_or_default(), resource.x, resource.y, resource.width, resource.height); }
            }
            TextureType::Texture3D(_) => {
                unsafe { gl.copy_tex_sub_image_3d(GL::TEXTURE_3D, resource.level, resource.xoffset.unwrap_or_default(), resource.yoffset.unwrap_or_default(), resource.zoffset.unwrap_or_default(), resource.x, resource.y, resource.width, resource.height); }
            }
            TextureType::Texture2DArray(_) => {
                unsafe { gl.copy_tex_sub_image_3d(GL::TEXTURE_2D_ARRAY, resource.level, resource.xoffset.unwrap_or_default(), resource.yoffset.unwrap_or_default(), resource.zoffset.unwrap_or_default(), resource.x, resource.y, resource.width, resource.height); }
            }
        }

        Ok(())
    }
}

// Copies a GPU buffer to another GPU buffer
#[derive(Debug, Clone)]
pub struct CreateCopyBufferSubData<'a, GLContext: HasContext> {
    readBuffer: Option<Buffer<'a, GLContext>>,
    writeBuffer: Option<Buffer<'a, GLContext>>,
    readOffset: i32,
    writeOffset: i32,
    size: i32,
}

#[derive(Debug, Clone)]
pub struct CopyBufferSubData<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateCopyBufferSubData<'a, GLContext>
}

impl<'a, GLContext: HasContext> CopyBufferSubData<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateCopyBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup = DisposableStack::new();

        let Some(read_buffer) = &resource.readBuffer else {
            return Ok(());
        };

        let Some(write_buffer) = &resource.writeBuffer else {
            return Ok(());
        };
        
        unsafe { gl.bind_buffer(GL::COPY_READ_BUFFER, Some(read_buffer.buffer)); }
        unsafe { gl.bind_buffer(GL::COPY_WRITE_BUFFER, Some(write_buffer.buffer)); }

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::COPY_READ_BUFFER, None); }
            unsafe { gl.bind_buffer(GL::COPY_WRITE_BUFFER, None); }
        });

        unsafe { gl.copy_buffer_sub_data(GL::COPY_READ_BUFFER, GL::COPY_WRITE_BUFFER, resource.readOffset, resource.writeOffset, resource.size); }

        Ok(())
    }
}

// Downloads a GPU buffer data to a CPU array
#[derive(Debug, Clone)]
pub struct CreateGetBufferSubData<'a, GLContext: HasContext> {
    buffer: Option<Buffer<'a, GLContext>>,
    srcByteOffset: i32,
    dstData: Option<Arc<RwLock<LocalArray>>>,
}

#[derive(Debug, Clone)]
pub struct GetBufferSubData<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateGetBufferSubData<'a, GLContext>
}

impl<'a, GLContext: HasContext> GetBufferSubData<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateGetBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup: DisposableStack<'_> = DisposableStack::new();

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        waitForPrevCommands(*gl);

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer)); }

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None); }
        });
        
        let Some(Ok(mut dst_data)) = resource.dstData.as_ref().map(|pixels| pixels.write()) else {
            return Ok(());
        };
        
        unsafe { gl.get_buffer_sub_data(GL::ARRAY_BUFFER, resource.srcByteOffset, dst_data.as_mut_u8_slice()); }

        Ok(())
    }
}

// Updates a portion of a GPU buffer with a CPU array
#[derive(Debug, Clone)]
pub struct CreateBufferSubData<'a, GLContext: HasContext> {
    buffer: Option<Buffer<'a, GLContext>>,
    dstByteOffset: i32,
    srcData: Option<LocalArray>,
    srcOffset: u32,
    length: u32,
}

#[derive(Debug, Clone)]
pub struct BufferSubData<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateBufferSubData<'a, GLContext>
}

impl<'a, GLContext: HasContext> BufferSubData<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateBufferSubData<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup = DisposableStack::new();
        
        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        waitForPrevCommands(*gl);

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer)); }
    
        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None); }
        });
    
        let Some(src_data) = &resource.srcData else {
            return Ok(());
        };

        unsafe { gl.buffer_sub_data_u8_slice(GL::ARRAY_BUFFER, resource.dstByteOffset, src_data.as_u8_slice()); }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct CreateTexSubImage<'a, GLContext: HasContext> {
    texture: Option<Texture<'a, GLContext>>,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: i32,
    height: i32,
    srcData: Option<LocalArray>,
    
    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<i32>,

    // Cubemap texture only
    face: Option<TextureCubeMapFace>,
}

#[derive(Debug, Clone)]
pub struct TexSubImage<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateTexSubImage<'a, GLContext>
}

impl<'a, GLContext: HasContext> TexSubImage<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateTexSubImage<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup = DisposableStack::new();
        
        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        let Some(src_data) = &resource.srcData else {
            return Ok(());
        };

        waitForPrevCommands(*gl);

        unsafe { gl.bind_texture(GL::TEXTURE_2D, Some(texture.texture)); }

        cleanup.defer(|| {
            unsafe { gl.bind_texture(GL::TEXTURE_2D, None); }
        });

        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

        match &texture.resource.ty {
            TextureType::Texture2D(tex) => {
                let level = tex.base.levels.get(resource.level as usize).ok_or_else(|| format!("Texture level does not exist for {}", resource.level))?;

                // read the format and datatype associated to the texture level for now
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_2d(GL::TEXTURE_2D, resource.level, resource.xoffset, resource.yoffset, resource.width, resource.height, formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::Slice(Some(src_data.as_u8_slice()))); }
            }
            TextureType::TextureCubeMap(tex) => {
                let face = resource.face.ok_or("A face must be provided for a cubemap texture")?;
                let level = tex.face(&face).levels.get(resource.level as usize).ok_or("Could not find level for the cubemap face")?;
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_2d(face.into(), resource.level, resource.xoffset, resource.yoffset, resource.width, resource.height, formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::Slice(Some(src_data.as_u8_slice()))); }
            }
            TextureType::Texture3D(tex) => {
                let level = tex.base.levels.get(resource.level as usize).ok_or_else(|| format!("Texture level does not exist for {}", resource.level))?;
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_3d(GL::TEXTURE_3D, resource.level, resource.xoffset, resource.yoffset, resource.zoffset.unwrap_or_default(), resource.width, resource.height, resource.depth.unwrap_or_default(), formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::Slice(Some(src_data.as_u8_slice()))); }
            }
            TextureType::Texture2DArray(tex) => {
                let level = tex.base.levels.get(resource.level as usize).ok_or_else(|| format!("Texture level does not exist for {}", resource.level))?;
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_3d(GL::TEXTURE_2D_ARRAY, resource.level, resource.xoffset, resource.yoffset, resource.zoffset.unwrap_or_default(), resource.width, resource.height, resource.depth.unwrap_or_default(), formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::Slice(Some(src_data.as_u8_slice()))); }
            }
        }
    
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct CreateTexSubImageBuffer<'a, GLContext: HasContext> {
    texture: Option<Texture<'a, GLContext>>,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: i32,
    height: i32,
    buffer: Option<Buffer<'a, GLContext>>,
    offset: u32,
    
    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<i32>,

    // Cubemap texture only
    face: Option<TextureCubeMapFace>,
}

#[derive(Debug, Clone)]
pub struct TexSubImageBuffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateTexSubImageBuffer<'a, GLContext>
}

impl<'a, GLContext: HasContext> TexSubImageBuffer<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateTexSubImageBuffer<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&self) -> Result<(), Error> {
        let Self { gl, resource } = self;
        let mut cleanup = DisposableStack::new();

        let Some(texture) = &resource.texture else {
            return Ok(());
        };

        let Some(buffer) = &resource.buffer else {
            return Ok(());
        };

        unsafe { gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, Some(buffer.buffer)); }
        unsafe { gl.bind_texture(GL::TEXTURE_2D, Some(texture.texture)); }

        cleanup.defer(|| {
            unsafe { gl.bind_texture(GL::TEXTURE_2D, None); }
            unsafe { gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, None); }
        });

        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

        match &texture.resource.ty {
            TextureType::Texture2D(tex) => {
                let level = tex.base.levels.get(resource.level as usize).ok_or_else(|| format!("Texture level does not exist for {}", resource.level))?;

                // read the format and datatype associated to the texture level for now
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_2d(GL::TEXTURE_2D, resource.level, resource.xoffset, resource.yoffset, resource.width, resource.height, formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::BufferOffset(resource.offset)); }
            }
            TextureType::TextureCubeMap(tex) => {
                let face = resource.face.ok_or("A face must be provided for a cubemap texture")?;
                let level = tex.face(&face).levels.get(resource.level as usize).ok_or("Could not find level for the cubemap face")?;
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_2d(face.into(), resource.level, resource.xoffset, resource.yoffset, resource.width, resource.height, formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::BufferOffset(resource.offset)); }
            }
            TextureType::Texture3D(tex) => {
                let level = tex.base.levels.get(resource.level as usize).ok_or_else(|| format!("Texture level does not exist for {}", resource.level))?;
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_3d(GL::TEXTURE_3D, resource.level, resource.xoffset, resource.yoffset, resource.zoffset.unwrap_or_default(), resource.width, resource.height, resource.depth.unwrap_or_default(), formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::BufferOffset(resource.offset)); }
            }
            TextureType::Texture2DArray(tex) => {
                let level = tex.base.levels.get(resource.level as usize).ok_or_else(|| format!("Texture level does not exist for {}", resource.level))?;
                let formatMapping = texture_format_mapping.get(&level.base.internalformat).ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(*gl, level.base.unpack.as_ref());
                unsafe { gl.tex_sub_image_3d(GL::TEXTURE_2D_ARRAY, resource.level, resource.xoffset, resource.yoffset, resource.zoffset.unwrap_or_default(), resource.width, resource.height, resource.depth.unwrap_or_default(), formatMapping.format.into(), level.base.datatype.into(), PixelUnpackData::BufferOffset(resource.offset)); }
            }
        }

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
#[derive(Debug, Clone)]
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

// a synchronous method that stalls the main thread until the GPU commands are complete
// slows down the rendering and only useful when reading back data to the GPU
fn waitForPrevCommands<GLContext: HasContext>(gl: &GLContext) {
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
    unsafe { gl.flush(); }
    unsafe { gl.finish(); }
}
