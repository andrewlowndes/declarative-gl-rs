use crate::{
    LocalArray,
    constants::BufferUsage,
    resource::Resource,
    utils::{BoxedError, DisposableStack, DynamicField, read_value},
};
use glow::{self as GL, HasContext};

/*
pub struct BufferSource {
    pub data: LocalArray,
    //pub offset: u32,
    //pub length: Option<u32>,
}*/

#[derive(Default)]
pub struct CreateBuffer<'a> {
    pub source: Option<DynamicField<'a, LocalArray>>,
    pub size: Option<i32>,
    pub usage: BufferUsage,
}

pub struct Buffer<'a, GLContext: HasContext> {
    pub buffer: GLContext::Buffer,
    pub resource: CreateBuffer<'a>,
    deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BufferInfo {
    pub active: bool,
    pub size: i32,
    pub usage: BufferUsage,
}

impl<'a, GLContext: HasContext> Buffer<'a, GLContext> {
    pub fn new(
        gl: &GLContext,
        resource: CreateBuffer<'a>,
    ) -> Result<Buffer<'a, GLContext>, BoxedError> {
        let mut cleanup = DisposableStack::new();
        let buffer = unsafe { gl.create_buffer()? };

        unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, Some(buffer)) };

        cleanup.defer(|| {
            unsafe { gl.bind_buffer(GL::ARRAY_BUFFER, None) };
        });

        let usage = resource.usage;

        if let Some(source) = &resource.source {
            read_value(source, |value| {
                unsafe {
                    gl.buffer_data_u8_slice(GL::ARRAY_BUFFER, value.as_u8_slice(), usage.into());
                }

                Ok(())
            })?;
        } else {
            unsafe {
                gl.buffer_data_size(
                    GL::ARRAY_BUFFER,
                    resource.size.unwrap_or_default(),
                    usage.into(),
                );
            }
        }

        Ok(Self {
            buffer,
            resource,
            deleted: false,
        })
    }

    pub fn info(&self, gl: &GLContext) -> Result<BufferInfo, BoxedError> {
        let mut cleanup = DisposableStack::new();

        let active = unsafe { gl.is_buffer(self.buffer) };

        unsafe {
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(self.buffer));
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

impl<'a, GLContext: HasContext> Resource<GLContext> for Buffer<'a, GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        unsafe { gl.delete_buffer(self.buffer) };
        self.deleted = true;
    }
}

impl<'a, GLContext: HasContext> Drop for Buffer<'a, GLContext> {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Buffer dropped without being deleted");
        }
    }
}
