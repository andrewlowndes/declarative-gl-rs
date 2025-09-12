use crate::{
    constants::BufferUsage,
    local_array::LocalArray,
    utils::{BoxedError, DisposableStack, ReadValue, read_value},
};
use glow::{self as GL, HasContext};
use std::sync::Arc;

/*
pub struct BufferSource {
    pub data: LocalArray,
    //pub offset: u32,
    //pub length: Option<u32>,
}*/

#[derive(Default)]
pub struct CreateBuffer<'a> {
    pub source: Option<Box<dyn ReadValue<LocalArray, Error = BoxedError> + 'a>>,
    pub size: Option<i32>,
    pub usage: BufferUsage,
}

pub struct Buffer<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub buffer: GLContext::Buffer,
    pub resource: CreateBuffer<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BufferInfo {
    pub active: bool,
    pub size: i32,
    pub usage: BufferUsage,
}

impl<'a, GLContext: HasContext> Buffer<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateBuffer<'a>) -> Result<Self, BoxedError> {
        let mut cleanup = DisposableStack::new();
        let buffer = unsafe { gl.create_buffer()? };

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        if let Some(source) = &resource.source {
            read_value(source, |value| {
                unsafe {
                    gl.buffer_data_u8_slice(
                        GL::ARRAY_BUFFER,
                        value.as_u8_slice(),
                        resource.usage.into(),
                    );
                }

                Ok(())
            })?;
        } else {
            unsafe {
                gl.buffer_data_size(
                    GL::ARRAY_BUFFER,
                    resource.size.unwrap_or_default(),
                    resource.usage.into(),
                );
            }
        }

        Ok(Self {
            gl: Arc::clone(&gl),
            buffer,
            resource,
        })
    }

    pub fn info(&self) -> Result<BufferInfo, BoxedError> {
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
