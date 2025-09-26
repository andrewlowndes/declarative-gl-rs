use crate::{
    TextureDetails,
    constants::{
        BlitFramebufferFilter, DrawBuffer, ReadPixelsFormat, ReadPixelsType,
        TEXTURE_FORMAT_MAPPING, TextureCubeMapFace,
    },
    local_array::LocalArray,
    resource::{Buffer, Framebuffer, Texture},
    utils::{BoxedError, DisposableStack, Pack, set_pack, set_unpack},
};
use glow::{self as GL, HasContext, PixelPackData, PixelUnpackData};

#[derive(Default)]
pub struct BlitFramebuffer<'a> {
    pub read_framebuffer: Option<&'a Framebuffer>,
    pub draw_framebuffer: Option<&'a Framebuffer>,
    pub read_buffer: DrawBuffer,
    pub draw_buffers: Vec<DrawBuffer>,
    pub src_x0: Option<i32>,
    pub src_y0: Option<i32>,
    pub src_x1: Option<i32>,
    pub src_y1: Option<i32>,
    pub dst_x0: Option<i32>,
    pub dst_y0: Option<i32>,
    pub dst_x1: Option<i32>,
    pub dst_y1: Option<i32>,
    pub color: bool,
    pub depth: bool,
    pub stencil: bool,
    pub filter: BlitFramebufferFilter,
}

impl<'a> BlitFramebuffer<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        if let Some(read_framebuffer) = self.read_framebuffer.as_ref() {
            unsafe {
                gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(read_framebuffer.framebuffer));
            }

            cleanup.defer(|| unsafe {
                gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
            });
        }

        if let Some(draw_framebuffer) = self.draw_framebuffer.as_ref() {
            unsafe {
                gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(draw_framebuffer.framebuffer));
            }

            cleanup.defer(|| unsafe {
                gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None);
            });
        }

        unsafe {
            gl.read_buffer(self.read_buffer.into());
            gl.draw_buffers(
                &self
                    .draw_buffers
                    .iter()
                    .cloned()
                    .map(Into::into)
                    .collect::<Vec<_>>(),
            );
        }

        let mut mask = 0;

        if self.color {
            mask |= GL::COLOR_BUFFER_BIT;
        }

        if self.depth {
            mask |= GL::DEPTH_BUFFER_BIT;
        }

        if self.stencil {
            mask |= GL::STENCIL_BUFFER_BIT;
        }

        unsafe {
            gl.blit_framebuffer(
                self.src_x0.unwrap_or_default(),
                self.src_y0.unwrap_or_default(),
                self.src_x1.unwrap_or_default(),
                self.src_y1.unwrap_or_default(),
                self.dst_x0.unwrap_or_default(),
                self.dst_y0.unwrap_or_default(),
                self.dst_x1.unwrap_or_default(),
                self.dst_y1.unwrap_or_default(),
                mask,
                self.filter.into(),
            );
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct ReadPixels<'a> {
    pub framebuffer: Option<&'a Framebuffer>,
    pub draw_buffer: DrawBuffer,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: ReadPixelsFormat,
    pub datatype: ReadPixelsType,
    pub pack: Option<Pack>,

    pub pixels: Option<&'a mut LocalArray>,
    pub dst_offset: u32,
}

impl<'a> ReadPixels<'a> {
    pub fn run(&mut self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &self.framebuffer else {
            return Ok(());
        };

        wait_for_prev_commands(gl);

        unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
        });

        unsafe {
            gl.read_buffer(self.draw_buffer.into());
        }

        if let Some(pack) = &self.pack {
            set_pack(gl, pack);
        }

        // if there is no local array then there is nothing to copy the framebuffer to
        let Some(pixels) = self.pixels.as_mut() else {
            Err("Missing 'pixels' local array to read pixels into")?
        };

        unsafe {
            gl.read_pixels(
                self.x,
                self.y,
                self.width,
                self.height,
                self.format.into(),
                self.datatype.into(),
                glow::PixelPackData::Slice(Some(pixels.as_mut_u8_slice())),
            );
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct ReadPixelsBuffer<'a> {
    pub framebuffer: Option<&'a Framebuffer>,
    pub draw_buffer: DrawBuffer,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: ReadPixelsFormat,
    pub datatype: ReadPixelsType,
    pub pack: Option<Pack>,

    pub buffer: Option<&'a mut Buffer>,
    pub offset: u32,
}

impl<'a> ReadPixelsBuffer<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        // if there is no framebuffer then there is nothing to copy
        let Some(framebuffer) = &self.framebuffer else {
            return Ok(());
        };

        unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, Some(framebuffer.framebuffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
        });

        unsafe {
            gl.read_buffer(self.draw_buffer.into());
        }

        let Some(buffer) = &self.buffer else {
            Err("Missing 'buffer' to read pixels into")?
        };

        unsafe {
            gl.bind_buffer(GL::PIXEL_PACK_BUFFER, Some(buffer.buffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::PIXEL_PACK_BUFFER, None);
        });

        if let Some(pack) = &self.pack {
            set_pack(gl, pack);
        }

        unsafe {
            gl.read_pixels(
                self.x,
                self.y,
                self.width,
                self.height,
                self.format.into(),
                self.datatype.into(),
                PixelPackData::BufferOffset(self.offset),
            );
        }

        Ok(())
    }
}

// Copies a GPU framebuffer contents into an existing GPU 2D texture
#[derive(Default)]
pub struct CopyTexSubImage<'a> {
    pub framebuffer: Option<&'a Framebuffer>,
    pub buffer: DrawBuffer,
    pub texture: Option<&'a Texture>,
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

impl<'a> CopyTexSubImage<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        let Some(texture) = &self.texture else {
            Err("Missing 'texture' to copy framebuffer into")?
        };

        // the calls we need to make differ based on the type of the tetxure
        unsafe {
            gl.bind_framebuffer(
                GL::READ_FRAMEBUFFER,
                self.framebuffer.map(|framebuffer| framebuffer.framebuffer),
            );
        }

        cleanup.defer(|| unsafe {
            gl.bind_framebuffer(GL::READ_FRAMEBUFFER, None);
        });

        let target = texture.details.target();

        unsafe {
            gl.bind_texture(target, Some(texture.texture));
            gl.read_buffer(self.buffer.into());
        }

        match &texture.details {
            TextureDetails::Texture2D(_) => unsafe {
                gl.copy_tex_sub_image_2d(
                    GL::TEXTURE_2D,
                    self.level,
                    self.xoffset.unwrap_or_default(),
                    self.yoffset.unwrap_or_default(),
                    self.x,
                    self.y,
                    self.width,
                    self.height,
                );
            },
            TextureDetails::TextureCubeMap(_) => {
                let face = self
                    .face
                    .ok_or("Face must be specified for texture cube map")?;
                unsafe {
                    gl.copy_tex_sub_image_2d(
                        face.into(),
                        self.level,
                        self.xoffset.unwrap_or_default(),
                        self.yoffset.unwrap_or_default(),
                        self.x,
                        self.y,
                        self.width,
                        self.height,
                    );
                }
            }
            TextureDetails::Texture3D(_) => unsafe {
                gl.copy_tex_sub_image_3d(
                    GL::TEXTURE_3D,
                    self.level,
                    self.xoffset.unwrap_or_default(),
                    self.yoffset.unwrap_or_default(),
                    self.zoffset.unwrap_or_default(),
                    self.x,
                    self.y,
                    self.width,
                    self.height,
                );
            },
            TextureDetails::Texture2DArray(_) => unsafe {
                gl.copy_tex_sub_image_3d(
                    GL::TEXTURE_2D_ARRAY,
                    self.level,
                    self.xoffset.unwrap_or_default(),
                    self.yoffset.unwrap_or_default(),
                    self.zoffset.unwrap_or_default(),
                    self.x,
                    self.y,
                    self.width,
                    self.height,
                );
            },
        }

        unsafe {
            gl.bind_texture(target, None);
        }

        Ok(())
    }
}

// Copies a GPU buffer to another GPU buffer
#[derive(Default)]
pub struct CopyBufferSubData<'a> {
    pub read_buffer: Option<&'a Buffer>,
    pub write_buffer: Option<&'a Buffer>,
    pub read_offset: i32,
    pub write_offset: i32,
    pub size: i32,
}

impl<'a> CopyBufferSubData<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        let Some(read_buffer) = &self.read_buffer else {
            Err("Missing 'read_buffer' to copy from")?
        };

        let Some(write_buffer) = &self.write_buffer else {
            Err("Missing 'write_buffer' to copy into")?
        };

        unsafe {
            gl.bind_buffer(GL::COPY_READ_BUFFER, Some(read_buffer.buffer));
            gl.bind_buffer(GL::COPY_WRITE_BUFFER, Some(write_buffer.buffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::COPY_READ_BUFFER, None);
            gl.bind_buffer(GL::COPY_WRITE_BUFFER, None);
        });

        unsafe {
            gl.copy_buffer_sub_data(
                GL::COPY_READ_BUFFER,
                GL::COPY_WRITE_BUFFER,
                self.read_offset,
                self.write_offset,
                self.size,
            );
        }

        Ok(())
    }
}

// Downloads a GPU buffer data to a CPU array
#[derive(Default)]
pub struct GetBufferSubData<'a> {
    pub buffer: Option<&'a Buffer>,
    pub src_byte_offset: Option<i32>,
    pub dst_data: Option<&'a mut LocalArray>,
}

impl<'a> GetBufferSubData<'a> {
    pub fn run(&mut self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup: DisposableStack<'_> = DisposableStack::new();

        let Some(buffer) = &self.buffer else {
            Err("Missing 'buffer' to read from")?
        };

        let Some(dst_data) = self.dst_data.as_mut() else {
            Err("Missing 'dst_data' local array to ready into")?
        };

        wait_for_prev_commands(gl);

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
        });

        unsafe {
            gl.get_buffer_sub_data(
                GL::ARRAY_BUFFER,
                self.src_byte_offset.unwrap_or_default(),
                dst_data.as_mut_u8_slice(),
            );
        }

        Ok(())
    }
}

// Updates a portion of a GPU buffer with a CPU array
#[derive(Default)]
pub struct BufferSubData<'a> {
    pub src_data: Option<&'a LocalArray>,
    //pub src_offset: u32,
    pub buffer: Option<&'a Buffer>,
    pub dst_byte_offset: i32,
    //pub length: u32,
}

impl<'a> BufferSubData<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        let Some(src_data) = &self.src_data else {
            Err("Missing 'src_data' local array to read data from")?
        };

        let Some(buffer) = &self.buffer else {
            Err("Missing 'buffer' to read data into")?
        };

        wait_for_prev_commands(gl);

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer.buffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
        });

        unsafe {
            gl.buffer_sub_data_u8_slice(
                GL::ARRAY_BUFFER,
                self.dst_byte_offset,
                src_data.as_u8_slice(),
            );
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct TexSubImage<'a> {
    pub src_data: Option<&'a LocalArray>,
    pub texture: Option<&'a Texture>,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,

    // 3D/2DArray textures only
    pub zoffset: Option<i32>,
    pub depth: Option<i32>,

    // Cubemap texture only
    pub face: Option<TextureCubeMapFace>,
}

impl<'a> TexSubImage<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        let Some(src_data) = &self.src_data else {
            Err("Missing 'src_data' to read data from")?
        };

        let Some(texture) = &self.texture else {
            Err("Missing 'texture' to write data to")?
        };

        wait_for_prev_commands(gl);

        unsafe {
            gl.bind_texture(GL::TEXTURE_2D, Some(texture.texture));
        }

        cleanup.defer(|| unsafe {
            gl.bind_texture(GL::TEXTURE_2D, None);
        });

        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

        let pixels = PixelUnpackData::Slice(Some(src_data.as_u8_slice()));

        match &texture.details {
            TextureDetails::Texture2D(tex) => {
                let level =
                    tex.base.levels.get(self.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", self.level)
                    })?;

                // read the format and datatype associated to the texture level for now
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_2d(
                        GL::TEXTURE_2D,
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.width,
                        self.height,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
            TextureDetails::TextureCubeMap(tex) => {
                let face = self
                    .face
                    .ok_or("A face must be provided for a cubemap texture")?;
                let level = tex
                    .face(&face)
                    .levels
                    .get(self.level as usize)
                    .ok_or("Could not find level for the cubemap face")?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_2d(
                        face.into(),
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.width,
                        self.height,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
            TextureDetails::Texture3D(tex) => {
                let level =
                    tex.base.levels.get(self.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", self.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_3D,
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.zoffset.unwrap_or_default(),
                        self.width,
                        self.height,
                        self.depth.unwrap_or_default(),
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
            TextureDetails::Texture2DArray(tex) => {
                let level =
                    tex.base.levels.get(self.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", self.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_2D_ARRAY,
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.zoffset.unwrap_or_default(),
                        self.width,
                        self.height,
                        self.depth.unwrap_or_default(),
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        pixels,
                    );
                }
            }
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct TexSubImageBuffer<'a> {
    pub buffer: Option<&'a Buffer>,
    pub offset: u32,
    pub texture: Option<&'a Texture>,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,

    // 3D/2DArray textures only
    pub zoffset: Option<i32>,
    pub depth: Option<i32>,

    // Cubemap texture only
    pub face: Option<TextureCubeMapFace>,
}

impl<'a> TexSubImageBuffer<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        let Some(buffer) = &self.buffer else {
            Err("Missing 'buffer' to read data from")?
        };

        let Some(texture) = &self.texture else {
            Err("Missing 'texture' to write data into")?
        };

        unsafe {
            gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, Some(buffer.buffer));
            gl.bind_texture(GL::TEXTURE_2D, Some(texture.texture));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::PIXEL_UNPACK_BUFFER, None);
            gl.bind_texture(GL::TEXTURE_2D, None);
        });

        let texture_format_mapping = &TEXTURE_FORMAT_MAPPING;

        match &texture.details {
            TextureDetails::Texture2D(tex) => {
                let level =
                    tex.base.levels.get(self.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", self.level)
                    })?;

                // read the format and datatype associated to the texture level for now
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_2d(
                        GL::TEXTURE_2D,
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.width,
                        self.height,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(self.offset),
                    );
                }
            }
            TextureDetails::TextureCubeMap(tex) => {
                let face = self
                    .face
                    .ok_or("A face must be provided for a cubemap texture")?;
                let level = tex
                    .face(&face)
                    .levels
                    .get(self.level as usize)
                    .ok_or("Could not find level for the cubemap face")?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_2d(
                        face.into(),
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.width,
                        self.height,
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(self.offset),
                    );
                }
            }
            TextureDetails::Texture3D(tex) => {
                let level =
                    tex.base.levels.get(self.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", self.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_3D,
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.zoffset.unwrap_or_default(),
                        self.width,
                        self.height,
                        self.depth.unwrap_or_default(),
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(self.offset),
                    );
                }
            }
            TextureDetails::Texture2DArray(tex) => {
                let level =
                    tex.base.levels.get(self.level as usize).ok_or_else(|| {
                        format!("Texture level does not exist for {}", self.level)
                    })?;
                let format_mapping = texture_format_mapping
                    .get(&level.base.internalformat)
                    .ok_or("Invalid texture level internal format, no mapping")?;

                set_unpack(gl, level.base.unpack.as_ref());
                unsafe {
                    gl.tex_sub_image_3d(
                        GL::TEXTURE_2D_ARRAY,
                        self.level,
                        self.xoffset,
                        self.yoffset,
                        self.zoffset.unwrap_or_default(),
                        self.width,
                        self.height,
                        self.depth.unwrap_or_default(),
                        format_mapping.format.into(),
                        level.base.datatype.into(),
                        PixelUnpackData::BufferOffset(self.offset),
                    );
                }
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

pub enum Copy<'a> {
    BlitFramebuffer(BlitFramebuffer<'a>),
    CopyTexSubImage(CopyTexSubImage<'a>),
    CopyBufferSubData(CopyBufferSubData<'a>),
    TexSubImageBuffer(TexSubImageBuffer<'a>),
    ReadPixelsBuffer(ReadPixelsBuffer<'a>),
    ReadPixels(ReadPixels<'a>),
    TexSubImage(TexSubImage<'a>),
    GetBufferSubData(GetBufferSubData<'a>),
    BufferSubData(BufferSubData<'a>),
}

impl<'a> Copy<'a> {
    pub fn run(&mut self, gl: &glow::Context) -> Result<(), BoxedError> {
        match self {
            Copy::BlitFramebuffer(blit_framebuffer) => blit_framebuffer.run(gl)?,
            Copy::CopyTexSubImage(copy_tex_sub_image) => copy_tex_sub_image.run(gl)?,
            Copy::CopyBufferSubData(copy_buffer_sub_data) => copy_buffer_sub_data.run(gl)?,
            Copy::TexSubImageBuffer(tex_sub_image_buffer) => tex_sub_image_buffer.run(gl)?,
            Copy::ReadPixelsBuffer(read_pixels_buffer) => read_pixels_buffer.run(gl)?,
            Copy::ReadPixels(read_pixels) => read_pixels.run(gl)?,
            Copy::TexSubImage(tex_sub_image) => tex_sub_image.run(gl)?,
            Copy::GetBufferSubData(get_buffer_sub_data) => get_buffer_sub_data.run(gl)?,
            Copy::BufferSubData(buffer_sub_data) => buffer_sub_data.run(gl)?,
        }

        Ok(())
    }
}
*/

// a synchronous method that stalls the main thread until the GPU commands are complete
// slows down the rendering and only useful when reading back data to the GPU
fn wait_for_prev_commands(gl: &glow::Context) {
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
        gl.finish();
    }
}
