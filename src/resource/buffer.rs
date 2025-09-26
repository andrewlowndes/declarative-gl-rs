use crate::{
    LocalArray,
    constants::BufferUsage,
    resource::Resource,
    utils::{BoxedError, DisposableStack},
};
use glow::{self as GL, HasContext};

pub enum BufferSource<'a> {
    LocalArray(&'a LocalArray),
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
    pub size: u32,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BufferInfo {
    pub active: bool,
    pub size: u32,
    pub usage: BufferUsage,
}

impl Buffer {
    pub fn new(gl: &glow::Context, resource: CreateBuffer) -> Result<Buffer, BoxedError> {
        let mut cleanup = DisposableStack::new();
        let buffer = unsafe { gl.create_buffer()? };

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        let usage = resource.usage;

        let buffer_size;

        match resource.source {
            BufferSource::LocalArray(source) => unsafe {
                buffer_size = source.len() as u32;
                gl.buffer_data_u8_slice(GL::ARRAY_BUFFER, source.as_u8_slice(), usage.into());
            },
            BufferSource::Empty { size } => unsafe {
                buffer_size = size;
                gl.buffer_data_size(GL::ARRAY_BUFFER, size as i32, usage.into());
            },
        }

        Ok(Self {
            buffer,
            size: buffer_size,
            deleted: false,
        })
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
