use crate::{
    constants::BufferUsage,
    resource::Resource,
    utils::{BoxedError, DisposableStack},
};
use glow::{self as GL, HasContext};

pub enum BufferSource<'a> {
    LocalArray(&'a [u8]),
    Empty { size: u32 },
}

impl<'a> Default for BufferSource<'a> {
    fn default() -> Self {
        Self::Empty { size: 0 }
    }
}

#[derive(Default)]
pub struct CreateBuffer<'a> {
    pub source: BufferSource<'a>,
    pub usage: BufferUsage,
}

pub struct Buffer {
    pub buffer: glow::Buffer,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BufferInfo {
    pub active: bool,
    pub size: u32,
    pub usage: BufferUsage,
}

// Copies a GPU buffer to another GPU buffer
#[derive(Default)]
pub struct CopyBuffer {
    pub read_offset: i32,
    pub write_offset: i32,
    pub size: i32,
}

// Downloads a GPU buffer data to a CPU array
#[derive(Default)]
pub struct GetBufferSubData {
    pub src_byte_offset: i32,
}

// Updates a portion of a GPU buffer with a CPU array
#[derive(Default)]
pub struct BufferSubData {
    //pub src_offset: u32,
    pub dst_byte_offset: i32,
    //pub length: u32,
}

impl Buffer {
    pub fn new(gl: &glow::Context, params: CreateBuffer) -> Result<Buffer, BoxedError> {
        let buffer = unsafe { gl.create_buffer()? };

        Self::create_buffer(gl, buffer, params);

        Ok(Self {
            buffer,
            deleted: false,
        })
    }

    fn create_buffer(gl: &glow::Context, buffer: glow::Buffer, params: CreateBuffer) {
        let mut cleanup = DisposableStack::new();

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        let usage = params.usage;

        match params.source {
            BufferSource::LocalArray(source) => unsafe {
                gl.buffer_data_u8_slice(GL::ARRAY_BUFFER, source, usage.into());
            },
            BufferSource::Empty { size } => unsafe {
                gl.buffer_data_size(GL::ARRAY_BUFFER, size as i32, usage.into());
            },
        }
    }

    pub fn update(&self, gl: &glow::Context, params: CreateBuffer) {
        Self::create_buffer(gl, self.buffer, params);
    }

    pub fn copy_buffer(
        &self,
        gl: &glow::Context,
        write_buffer: &Buffer,
        params: CopyBuffer,
    ) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        unsafe {
            gl.bind_buffer(GL::COPY_READ_BUFFER, Some(self.buffer));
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
                params.read_offset,
                params.write_offset,
                params.size,
            );
        }

        Ok(())
    }

    pub fn get_buffer_sub_data(
        &self,
        gl: &glow::Context,
        dst_data: &mut [u8],
        params: GetBufferSubData,
    ) -> Result<(), BoxedError> {
        let mut cleanup: DisposableStack<'_> = DisposableStack::new();

        unsafe {
            gl.flush();
            gl.finish();
        }

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(self.buffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
        });

        unsafe {
            gl.get_buffer_sub_data(GL::ARRAY_BUFFER, params.src_byte_offset, dst_data);
        }

        Ok(())
    }

    pub fn buffer_sub_data(
        &self,
        gl: &glow::Context,
        src_data: &[u8],
        params: BufferSubData,
    ) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        unsafe {
            gl.flush();
            gl.finish();
        }

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(self.buffer));
        }

        cleanup.defer(|| unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, None);
        });

        unsafe {
            gl.buffer_sub_data_u8_slice(GL::ARRAY_BUFFER, params.dst_byte_offset, src_data);
        }

        Ok(())
    }

    pub fn info(&self, gl: &glow::Context) -> Result<BufferInfo, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let active = unsafe { gl.is_buffer(self.buffer) };

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(self.buffer));
        }
        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        let size = unsafe { gl.get_buffer_parameter_i32(GL::ARRAY_BUFFER, GL::BUFFER_SIZE) } as u32;
        let usage =
            unsafe { gl.get_buffer_parameter_i32(GL::ARRAY_BUFFER, GL::BUFFER_USAGE) } as u32;

        Ok(BufferInfo {
            active,
            size,
            usage: usage.into(),
        })
    }
}

impl Resource for Buffer {
    fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_buffer(self.buffer) };
        self.deleted = true;
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Buffer dropped without being deleted");
        }
    }
}
