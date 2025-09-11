use glow::{self as GL, HasContext};
use crate::{framebuffer::Framebuffer, utils::{read_value, BoxedError, DisposableStack, ReadValue}};


pub struct ClearColor {
    pub drawBuffer: u32,
    pub color: Vec<f32>, // varys based on the data type of the buffer
}


pub struct CreateClear<'a, GLContext: HasContext> {
    pub framebuffer: Option<Box<dyn ReadValue<Framebuffer<'a, GLContext>, Error = BoxedError>>>,
    pub colorAttachments: Option<Vec<ClearColor>>,
    pub clearDepth: Option<f32>,
    pub clearStencil: Option<i32>,
    pub clearDepthStencil: Option<(f32, i32)>,
}


pub struct Clear<'a, GLContext: HasContext> {
    gl: &'a GLContext,
    pub resource: CreateClear<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Clear<'a, GLContext> {
    pub fn new(gl: &'a GLContext, resource: CreateClear<'a, GLContext>) -> Self {
         Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        if let Some(framebuffer) = &resource.framebuffer {
            read_value(framebuffer, |framebuffer| {
                unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(framebuffer.framebuffer)); }
                Ok(())
            })?;

            cleanup.defer(|| {
                unsafe { gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None); }
            });
        }

        if let Some(attachments) = &resource.colorAttachments {
            for clearColor in attachments {
                unsafe { gl.clear_buffer_f32_slice(GL::COLOR, clearColor.drawBuffer, &clearColor.color); }
            }
        }

        if let Some(clearDepth) = resource.clearDepth {
            unsafe { gl.clear_buffer_f32_slice(GL::DEPTH, 0, &[clearDepth]); }
        }

        if let Some(clearStencil) = resource.clearStencil {
            unsafe { gl.clear_buffer_i32_slice(GL::STENCIL, 0, &[clearStencil]); }
        }

        if let Some((depth, stencil)) = resource.clearDepthStencil {
            unsafe { gl.clear_buffer_depth_stencil(GL::DEPTH_STENCIL, 0, depth, stencil); }
        }

        Ok(())
    }
}
