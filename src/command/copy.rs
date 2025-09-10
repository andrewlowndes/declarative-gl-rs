use glow::{self as GL, HasContext};
use crate::{buffer::Buffer, framebuffer::{DrawBuffer, Framebuffer}, localarray::LocalArray, texture::{Texture, TextureCubeMapFace, TextureDataType, TextureFormat}, utils::{DisposableStack, Pack}};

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

    pub fn run(&self) {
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
    width: isize,
    height: isize,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    pixels: Option<LocalArray>,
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

    pub fn run(&self) {
        let cleanup = DisposableStack::new();

        waitForPrevCommands(gl);

        let framebuffer = runtime.getFramebuffer(command.framebuffer);
        gl.bindFramebuffer(GL::READ_FRAMEBUFFER, framebuffer.framebuffer);
        cleanup.defer(|| {
            gl.bindFramebuffer(GL::READ_FRAMEBUFFER, None);
        });

        gl.readBuffer(command.drawBuffer);

        let localArray = resources.getLocalArray(command.pixels);

        if (command.pack !== undefined) {
            setPack(gl, command.pack);
        }

        gl.readPixels(command.x, command.y, command.width, command.height, command.format, command.datatype, localArray.data, command.dstOffset);
    }
}

#[derive(Debug, Clone)]
pub struct CreateReadPixelsBuffer<'a, GLContext: HasContext> {
    framebuffer: Option<Framebuffer<'a, GLContext>>,
    drawBuffer: DrawBuffer,
    x: i32,
    y: i32,
    width: isize,
    height: isize,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    buffer: Option<Buffer<'a, GLContext>>,
    offset: i32,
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

    pub fn run(&self) {
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        let runtimeFramebuffer = runtime.getFramebuffer(command.framebuffer);
        gl.bindFramebuffer(GL::READ_FRAMEBUFFER, runtimeFramebuffer.framebuffer);
        cleanup.defer(|| {
            gl.bindFramebuffer(GL::READ_FRAMEBUFFER, None);
        });

        gl.readBuffer(command.drawBuffer);

        let runtimeBuffer = runtime.getBuffer(command.buffer);
        gl.bindBuffer(GL::PIXEL_PACK_BUFFER, runtimeBuffer.buffer);
        cleanup.defer(|| {
            gl.bindBuffer(GL::PIXEL_PACK_BUFFER, None);
        });

        if (command.pack !== undefined) {
            setPack(gl, command.pack);
        }

        gl.readPixels(command.x, command.y, command.width, command.height, command.format, command.datatype, command.offset);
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
    width: isize,
    height: isize,
    xoffset: i32,
    yoffset: i32,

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

    pub fn run(&self) {
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        // the calls we need to make differ based on the type of the tetxure
        let textureResource = resources.getTexture(command.texture);
        let runtimeTexture = runtime.getTexture(command.texture);

        let runtimeFramebuffer = runtime.getFramebuffer(command.framebuffer);
        gl.bindFramebuffer(GL::READ_FRAMEBUFFER, runtimeFramebuffer.framebuffer);

        cleanup.defer(|| {
            gl.bindFramebuffer(GL::READ_FRAMEBUFFER, None);
        });

        gl.readBuffer(command.buffer);

        match textureResource.type {
            "texture2D" => {
                gl.bindTexture(GL::TEXTURE_2D, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_2D, None);
                });

                gl.copyTexSubImage2D(GL::TEXTURE_2D, command.level, command.xoffset ?? 0, command.yoffset ?? 0, command.x, command.y, command.width, command.height);

                
            }
            "textureCubemap" => {
                let face = command.face;

                if (face === undefined) {
                    throw new Error("Face must be specified for textureCubmap");
                }

                let faceResource = textureResource.faces[face];
                
                if (faceResource === undefined) {
                    throw new Error("Could not find face in texture resource");
                }

                gl.bindTexture(GL::TEXTURE_CUBE_MAP, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_CUBE_MAP, None);
                });

                gl.copyTexSubImage2D(TEXTURE_CUBE_MAP_FACE_MAPPING[face], command.level, command.xoffset ?? 0, command.yoffset ?? 0, command.x, command.y, command.width, command.height);
                
            }
            "texture3D" => {
                gl.bindTexture(GL::TEXTURE_3D, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_3D, None);
                });
                
                gl.copyTexSubImage3D(GL::TEXTURE_3D, command.level, command.xoffset ?? 0, command.yoffset ?? 0, command.zoffset ?? 0, command.x, command.y, command.width, command.height);

                
            }
            "texture2DArray" => {
                gl.bindTexture(GL::TEXTURE_2D_ARRAY, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_2D_ARRAY, None);
                });
                gl.copyTexSubImage3D(GL::TEXTURE_2D_ARRAY, command.level, command.xoffset ?? 0, command.yoffset ?? 0, command.zoffset ?? 0, command.x, command.y, command.width, command.height);

                
            }
            
        }
    }
}

// Copies a GPU buffer to another GPU buffer
#[derive(Debug, Clone)]
pub struct CreateCopyBufferSubData<'a, GLContext: HasContext> {
    readBuffer: Option<Buffer<'a, GLContext>>,
    writeBuffer: Option<Buffer<'a, GLContext>>,
    readOffset: i32,
    writeOffset: i32,
    size: isize,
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

    pub fn run(&self) {
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();
        
        let readBuffer = runtime.getBuffer(command.readBuffer);
        let writeBuffer = runtime.getBuffer(command.writeBuffer);

        gl.bindBuffer(gl.COPY_READ_BUFFER, readBuffer.buffer);
        cleanup.defer(|| {
            gl.bindBuffer(GL::COPY_READ_BUFFER, None);
        });
        
        gl.bindBuffer(gl.COPY_WRITE_BUFFER, writeBuffer.buffer);
        cleanup.defer(|| {
            gl.bindBuffer(GL::COPY_WRITE_BUFFER, None);
        });

        gl.copyBufferSubData(gl.COPY_READ_BUFFER, gl.COPY_WRITE_BUFFER, command.readOffset, command.writeOffset, command.size);
    }
}

// Downloads a GPU buffer data to a CPU array
#[derive(Debug, Clone)]
pub struct CreateGetBufferSubData<'a, GLContext: HasContext> {
    buffer: Option<Buffer<'a, GLContext>>,
    srcByteOffset: i32,
    dstData: Option<LocalArray>,
    dstOffset: u32,
    length: u32,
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

    pub fn run(&self) {
            let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        waitForPrevCommands(gl);

        let runtimeBuffer = runtime.getBuffer(command.buffer);
        let runtimeLocalArray = resources.getLocalArray(command.dstData);

        gl.bindBuffer(GL::ARRAY_BUFFER, runtimeBuffer.buffer);
        cleanup.defer(|| {
            gl.bindBuffer(GL::ARRAY_BUFFER, None);
        });
        
        gl.getBufferSubData(GL::ARRAY_BUFFER, command.srcByteOffset, runtimeLocalArray.data, command.dstOffset, command.length);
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

    pub fn run(&self) {
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        waitForPrevCommands(gl);

        let runtimeBuffer = runtime.getBuffer(command.buffer);
        let runtimeLocalArray = resources.getLocalArray(command.srcData);

        gl.bindBuffer(GL::ARRAY_BUFFER, runtimeBuffer.buffer);
        cleanup.defer(|| {
            gl.bindBuffer(GL::ARRAY_BUFFER, None);
        });

        gl.bufferSubData(GL::ARRAY_BUFFER, command.dstByteOffset, runtimeLocalArray.data, command.srcOffset, command.length);
    }
}

#[derive(Debug, Clone)]
pub struct CreateTexSubImage<'a, GLContext: HasContext> {
    texture: Option<Texture<'a, GLContext>>,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: isize,
    height: isize,
    srcData: Option<LocalArray>,
    
    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<isize>,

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

    pub fn run(&self) {
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        waitForPrevCommands(gl);

        let textureResource = resources.getTexture(command.texture);
        let runtimeTexture = runtime.getTexture(command.texture);
        let srcData = resources.getLocalArray(command.srcData);

        match textureResource.type {
            "texture2D" => {
                gl.bindTexture(GL::TEXTURE_2D, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_2D, None);
                });

                // read the format and datatype associated to the texture level for now
                let level = textureResource.levels[command.level];
                let formatMapping = TEXTURE_FORMAT_MAPPING[level.internalformat];

                setUnpack(gl, level.unpack);
                gl.texSubImage2D(GL::TEXTURE_2D, command.level, command.xoffset, command.yoffset, command.width, command.height, formatMapping.format, level.datatype, srcData.data);

                
            }
            "textureCubemap" => {
                let face = command.face;

                if (face === undefined) {
                    throw new Error("A face must be provided for a cubemap texture");
                }
                
                gl.bindTexture(GL::TEXTURE_CUBE_MAP, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_CUBE_MAP, None);
                });

                let level = textureResource.faces[face].levels[command.level];
                let formatMapping = TEXTURE_FORMAT_MAPPING[level.internalformat];

                setUnpack(gl, level.unpack);
                gl.texSubImage2D(TEXTURE_CUBE_MAP_FACE_MAPPING[face], command.level, command.xoffset, command.yoffset, command.width, command.height, formatMapping.format, level.datatype, srcData.data);
                
            }
            "texture3D" => {
                gl.bindTexture(GL::TEXTURE_3D, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_3D, None);
                });

                let level = textureResource.levels[command.level];
                let formatMapping = TEXTURE_FORMAT_MAPPING[level.internalformat];

                setUnpack(gl, level.unpack);
                gl.texSubImage3D(GL::TEXTURE_3D, command.level, command.xoffset, command.yoffset, command.zoffset ?? 0, command.width, command.height, command.depth ?? 0, formatMapping.format, level.datatype, srcData.data);

                
            }
            "texture2DArray" => {
                gl.bindTexture(GL::TEXTURE_2D_ARRAY, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_2D_ARRAY, None);
                });

                let level = textureResource.levels[command.level];
                let formatMapping = TEXTURE_FORMAT_MAPPING[level.internalformat];

                setUnpack(gl, level.unpack);
                gl.texSubImage3D(GL::TEXTURE_2D_ARRAY, command.level, command.xoffset, command.yoffset, command.zoffset ?? 0, command.width, command.height, command.depth ?? 0, formatMapping.format, level.datatype, srcData.data);

                
            }
            
        }
    }
}

#[derive(Debug, Clone)]
pub struct CreateTexSubImageBuffer<'a, GLContext: HasContext> {
    texture: Option<Texture<'a, GLContext>>,
    level: i32,
    xoffset: i32, 
    yoffset: i32, 
    width: isize, 
    height: isize,
    format: TextureFormat,
    datatype: TextureDataType,
    buffer: Option<Buffer<'a, GLContext>>,
    offset: i32,

    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<isize>,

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

    pub fn run(&self) {
        let Self { gl, resource } = self;
        let cleanup = DisposableStack::new();

        let textureResource = resources.getTexture(command.texture);
        let runtimeTexture = runtime.getTexture(command.texture);
        let runtimeBuffer = runtime.getBuffer(command.buffer);

        gl.bindBuffer(GL::PIXEL_UNPACK_BUFFER, runtimeBuffer.buffer);

        cleanup.defer(|| {
            gl.bindBuffer(GL::PIXEL_UNPACK_BUFFER, None);
        });

        match textureResource.type {
            "texture2D" => {
                gl.bindTexture(GL::TEXTURE_2D, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_2D, None);
                });

                gl.texSubImage2D(GL::TEXTURE_2D, command.level, command.xoffset, command.yoffset, command.width, command.height, command.format, command.datatype, command.offset);
            }
            "textureCubemap" => {
                let face = command.face;

                if (face === undefined) {
                    throw new Error("A face must be provided for a cubemap texture");
                }
                
                gl.bindTexture(GL::TEXTURE_CUBE_MAP, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_CUBE_MAP, None);
                });

                gl.texSubImage2D(TEXTURE_CUBE_MAP_FACE_MAPPING[face], command.level, command.xoffset, command.yoffset, command.width, command.height, command.format, command.datatype, command.offset);
            }
            "texture3D" => {
                gl.bindTexture(GL::TEXTURE_3D, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_3D, None);
                });

                gl.texSubImage3D(GL::TEXTURE_3D, command.level, command.xoffset, command.yoffset, command.zoffset ?? 0, command.width, command.height, command.depth ?? 0, command.format, command.datatype, command.offset);
            }
            "texture2DArray" => {
                gl.bindTexture(GL::TEXTURE_2D_ARRAY, runtimeTexture.texture);
                cleanup.defer(|| {
                    gl.bindTexture(GL::TEXTURE_2D_ARRAY, None);
                });

                gl.texSubImage3D(GL::TEXTURE_2D_ARRAY, command.level, command.xoffset, command.yoffset, command.zoffset ?? 0, command.width, command.height, command.depth ?? 0, command.format, command.datatype, command.offset);
            }
        }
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
