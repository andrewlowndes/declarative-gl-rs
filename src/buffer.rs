use crate::{localarray::LocalArray, utils::DisposableStack};
use glow::{self as GL, HasContext};

type Error = Box<dyn std::error::Error>;

// TODO: infer the usage for the buffer based on it's references
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferUsage {
    StaticDraw,
    DynamicDraw,
    StreamDraw,
    StaticRead,
    DynamicRead,
    StreamRead,
    StaticCopy,
    DynamicCopy,
    StreamCopy,
}

impl From<BufferUsage> for u32 {
    fn from(value: BufferUsage) -> Self {
        match value {
            BufferUsage::StaticDraw => GL::STATIC_DRAW,
            BufferUsage::DynamicDraw => GL::DYNAMIC_DRAW,
            BufferUsage::StreamDraw => GL::STREAM_DRAW,
            BufferUsage::StaticRead => GL::STATIC_READ,
            BufferUsage::DynamicRead => GL::DYNAMIC_READ,
            BufferUsage::StreamRead => GL::STREAM_READ,
            BufferUsage::StaticCopy => GL::STATIC_COPY,
            BufferUsage::DynamicCopy => GL::DYNAMIC_COPY,
            BufferUsage::StreamCopy => GL::STREAM_COPY,
        }
    }
}

impl From<u32> for BufferUsage {
    fn from(value: u32) -> Self {
        match value {
            GL::STATIC_DRAW => BufferUsage::StaticDraw,
            GL::DYNAMIC_DRAW => BufferUsage::DynamicDraw,
            GL::STREAM_DRAW => BufferUsage::StreamDraw,
            GL::STATIC_READ => BufferUsage::StaticRead,
            GL::DYNAMIC_READ => BufferUsage::DynamicRead,
            GL::STREAM_READ => BufferUsage::StreamRead,
            GL::STATIC_COPY => BufferUsage::StaticCopy,
            GL::DYNAMIC_COPY => BufferUsage::DynamicCopy,
            GL::STREAM_COPY => BufferUsage::StreamCopy,
            _ => BufferUsage::StreamDraw,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferSource {
    pub data: LocalArray,
    pub offset: u32,
    pub length: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateBuffer {
    pub source: Option<BufferSource>,
    pub size: Option<i32>,
    pub usage: BufferUsage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub buffer: GLContext::Buffer,
    pub resource: CreateBuffer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferInfo {
    pub active: bool,
    pub size: i32,
    pub usage: BufferUsage,
}

impl<'a, GLContext: HasContext> Buffer<'a, GLContext> {
    pub fn new(
        gl: &'a GLContext,
        resource: CreateBuffer,
    ) -> Result<Self, Error> {
        let mut cleanup = DisposableStack::new();
        let buffer = unsafe { gl.create_buffer()? };

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer)) };
        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        if let Some(source) = &resource.source {
            let local_array = &source.data;

            unsafe {
                gl.buffer_data_u8_slice(
                    GL::ARRAY_BUFFER,
                    &local_array.data[(source.offset as usize)
                        ..(source.offset as usize
                            + source
                                .length
                                .map(|len| len as usize)
                                .unwrap_or(local_array.data.len()))],
                    resource.usage.into(),
                );
            }
        } else {
            unsafe {
                gl.buffer_data_size(GL::ARRAY_BUFFER, resource.size.unwrap_or_default(), resource.usage.into());
            }
        }

        Ok(Self {
            gl,
            buffer,
            resource,
        })
    }

    pub fn info(&self) -> Result<BufferInfo, Error> {
        let Self { gl, buffer, .. } = self;
        let mut cleanup = DisposableStack::new();

        let active = unsafe { gl.is_buffer(*buffer) };

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(*buffer));
        }
        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        let size = unsafe { gl.get_buffer_parameter_i32(GL::ARRAY_BUFFER, GL::BUFFER_SIZE) };
        let usage = unsafe { gl.get_buffer_parameter_i32(GL::ARRAY_BUFFER, GL::BUFFER_USAGE) };

        Ok(BufferInfo {
            active,
            size,
            usage: usage.cast_unsigned().into(),
        })
    }
}

impl<'a, GLContext: HasContext> Drop for Buffer<'a, GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_buffer(self.buffer) };
    }
}

