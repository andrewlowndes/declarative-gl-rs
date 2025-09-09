
pub struct CopyCommandBase {
    command: 'copy',
}

pub enum BlitFramebufferFilter =
    | GL['NEAREST']
    | GL['LINEAR']


pub struct BlitFramebuffer extends CopyCommandBase {
    from: Framebuffer['resource'],
    to: Framebuffer['resource'],

    readFramebuffer: Option<FramebufferId>,
    drawFramebuffer: Option<FramebufferId>,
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

pub enum ReadPixelsType =
    | GL['UNSIGNED_BYTE']
    | GL['UNSIGNED_SHORT_5_6_5']
    | GL['UNSIGNED_SHORT_4_4_4_4']
    | GL['UNSIGNED_SHORT_5_5_5_1']
    | GL['FLOAT']
    | GL['BYTE']
    | GL['UNSIGNED_INT_2_10_10_10_REV']
    | GL['HALF_FLOAT']
    | GL['SHORT']
    | GL['UNSIGNED_SHORT']
    | GL['INT']
    | GL['UNSIGNED_INT']
    | GL['UNSIGNED_INT_10F_11F_11F_REV']
    | GL['UNSIGNED_INT_5_9_9_9_REV']

pub enum ReadPixelsFormat =
    | GL['ALPHA']
    | GL['RGB']
    | GL['RGBA']
    | GL['RED']
    | GL['RG']
    | GL['RED_INTEGER']
    | GL['RG_INTEGER']
    | GL['RGB_INTEGER']
    | GL['RGBA_INTEGER']

pub struct ReadPixels extends CopyCommandBase {
    from: Framebuffer['resource'],
    to: LocalArray['resource'],

    framebuffer: FramebufferId,
    drawBuffer: DrawBuffer,
    x: i32,
    y: i32,
    width: isize,
    height: isize,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    pixels: LocalArrayId,
    dstOffset: u32,
}

pub struct ReadPixelsBuffer extends CopyCommandBase {
    from: Framebuffer['resource'],
    to: Buffer['resource'],

    framebuffer: FramebufferId,
    drawBuffer: DrawBuffer,
    x: i32,
    y: i32,
    width: isize,
    height: isize,
    format: ReadPixelsFormat,
    datatype: ReadPixelsType,
    pack: Option<Pack>,

    buffer: BufferId,
    offset: i32ptr,
}

// Copies a GPU framebuffer contents into an existing GPU 2D texture
pub struct CopyTexSubImage extends CopyCommandBase {
    from: Framebuffer['resource'],
    to: Texture['resource'],

    framebuffer: FramebufferId,
    buffer: DrawBuffer,
    texture: TextureId,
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

// Copies a GPU buffer to another GPU buffer
pub struct CopyBufferSubData extends CopyCommandBase {
    from: Buffer['resource'],
    to: Buffer['resource'],

    readBuffer: BufferId,
    writeBuffer: BufferId,
    readOffset: i32ptr,
    writeOffset: i32ptr,
    size: isize,
}

// Downloads a GPU buffer data to a CPU array
pub struct GetBufferSubData extends CopyCommandBase {
    from: Buffer['resource'],
    to: LocalArray['resource'],

    buffer: BufferId,
    srcByteOffset: i32ptr,
    dstData: LocalArrayId,
    dstOffset: u32,
    length: u32,
}

// Updates a portion of a GPU buffer with a CPU array
pub struct BufferSubData extends CopyCommandBase {
    from: LocalArray['resource'],
    to: Buffer['resource'],

    buffer: BufferId,
    dstByteOffset: i32ptr,
    srcData: LocalArrayId,
    srcOffset: u32,
    length: u32,
}

pub struct TexSubImage extends CopyCommandBase {
    from: LocalArray['resource'],
    to: Texture['resource'],

    texture: TextureId,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: isize,
    height: isize,
    srcData: LocalArrayId,
    
    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<isize>,

    // Cubemap texture only
    face: Option<TextureCubeMapFace>,
}

pub struct TexSubImageBuffer extends CopyCommandBase {
    from: Buffer['resource'],
    to: Texture['resource'],

    texture: TextureId,
    level: i32,
    xoffset: i32, 
    yoffset: i32, 
    width: isize, 
    height: isize,
    format: TextureFormat,
    datatype: TextureDataType,
    buffer: BufferId,
    offset: i32ptr,

    // 3D/2DArray textures only
    zoffset: Option<i32>,
    depth: Option<isize>,

    // Cubemap texture only
    face: Option<TextureCubeMapFace>,
}

pub enum Copy =
    | BlitFramebuffer // Framebuffer (GPU) -> Framebuffer (GPU)
    | CopyTexSubImage // Framebuffer (GPU) -> Texture (GPU)
    | CopyBufferSubData // Buffer (GPU) -> Buffer (GPU)
    | TexSubImageBuffer // Buffer (GPU) -> Texture (GPU)
    | ReadPixelsBuffer // Framebuffer (GPU) -> Buffer (GPU)
    | ReadPixels // Framebuffer (GPU) -> LocalArray (CPU) (SLOW)
    | TexSubImage // LocalArray (CPU) -> Texture (GPU)  (SLOW)
    | GetBufferSubData // Buffer (GPU) -> LocalArray (CPU)  (SLOW)
    | BufferSubData // LocalArray (CPU) -> Buffer (GPU)  (SLOW)

pub fn runCommandBlitFramebuffer(command: BlitFramebuffer, { runtime, gl }: Pick<Context, 'runtime' | 'gl'>) {
    let cleanup = DisposableStack::new();

    let runtimeReadFramebuffer = (command.readFramebuffer !== undefined ? runtime.getFramebuffer(command.readFramebuffer).framebuffer : None);
    gl.bindFramebuffer(GL::READ_FRAMEBUFFER, runtimeReadFramebuffer);
    cleanup.defer(|| {
        gl.bindFramebuffer(GL::READ_FRAMEBUFFER, None);
    });

    let runtimeDrawFramebuffer = (command.drawFramebuffer !== undefined ? runtime.getFramebuffer(command.drawFramebuffer).framebuffer : None);
    gl.bindFramebuffer(GL::DRAW_FRAMEBUFFER, runtimeDrawFramebuffer);
    cleanup.defer(|| {
        gl.bindFramebuffer(GL::DRAW_FRAMEBUFFER, None);
    });

    gl.readBuffer(command.readBuffer);
    gl.drawBuffers(command.drawBuffers);

    let mask = 0;

    if (command.color) mask |= GL::COLOR_BUFFER_BIT;
    if (command.depth) mask |= GL::DEPTH_BUFFER_BIT;
    if (command.stencil) mask |= GL::STENCIL_BUFFER_BIT;

    gl.blitFramebuffer(command.srcX0, command.srcY0, command.srcX1, command.srcY1, command.dstX0, command.dstY0, command.dstX1, command.dstY1, mask, command.filter);
}

pub fn runCommandCopyTexSubImage(command: CopyTexSubImage, { gl, resources, runtime }: Pick<Context, 'gl' | 'resources' | 'runtime'>) {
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

pub fn runCommandCopyBufferSubData(command: CopyBufferSubData, { gl, runtime }: Pick<Context, 'gl' | 'runtime'>) {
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

pub fn runCommandTexSubImageBuffer(command: TexSubImageBuffer, { gl, resources, runtime }: Pick<Context, 'gl' | 'resources' | 'runtime'>) {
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

// a synchronous method that stalls the main thread until the GPU commands are complete
// slows down the rendering and only useful when reading back data to the GPU
fn waitForPrevCommands(gl: GL) {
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
    gl.flush();
    gl.finish();
}

pub fn runCommandReadPixels(command: ReadPixels, { gl, runtime, resources }: Pick<Context, 'gl' | 'runtime' | 'resources'>) {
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

pub fn runCommandReadPixelsBuffer(command: ReadPixelsBuffer, { gl, runtime }: Pick<Context, 'gl' | 'runtime'>) {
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

pub fn runCommandTexSubImage(command: TexSubImage, { gl, resources, runtime }: Pick<Context, 'gl' | 'resources' | 'runtime'>) {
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

pub fn runCommandGetBufferSubData(command: GetBufferSubData, { gl, runtime, resources }: Pick<Context, 'gl' | 'runtime' | 'resources'>) {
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

pub fn runCommandBufferSubData(command: BufferSubData, { gl, runtime, resources }: Pick<Context, 'gl' | 'runtime' | 'resources'>) {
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

pub fn runCommandCopy(command: Copy, ctx: Context) {
    match command.from {
        "buffer" => {
            match command.to {
                "buffer" => {
                    runCommandCopyBufferSubData(command, ctx);
                    
                }
                "texture" => {
                    runCommandTexSubImageBuffer(command, ctx);
                    
                }
                "local_array" => {
                    runCommandGetBufferSubData(command, ctx);
                    
                }
                
            }

            
        }
        "framebuffer" => {
            match command.to {
                "buffer" => {
                    runCommandReadPixelsBuffer(command, ctx);
                    
                }
                "framebuffer" => {
                    runCommandBlitFramebuffer(command, ctx);
                    
                }
                "texture" => {
                    runCommandCopyTexSubImage(command, ctx);
                    
                }
                "local_array" => {
                    runCommandReadPixels(command, ctx);
                    
                }
                
            }

            
        }
        "local_array" => {
            match command.to {
                "buffer" => {
                    runCommandBufferSubData(command, ctx);
                    
                }
                "texture" => {
                    runCommandTexSubImage(command, ctx);
                    
                }
                
            }

            
        }
        
    }
}
