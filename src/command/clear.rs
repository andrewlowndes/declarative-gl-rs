use std::sync::Arc;

use crate::{
    framebuffer::Framebuffer,
    utils::{BoxedError, DisposableStack, ReadValue, read_value},
};
use glow::{self as GL, HasContext};

#[derive(Default)]
pub struct ClearColor {
    pub draw_buffer: u32,
    pub color: Vec<f32>, // varys based on the data type of the buffer
}

pub struct CreateClear<'a, GLContext: HasContext> {
    pub framebuffer: Option<Box<dyn ReadValue<Framebuffer<GLContext>, Error = BoxedError> + 'a>>,
    pub color_attachments: Option<Vec<ClearColor>>,
    pub clear_depth: Option<f32>,
    pub clear_stencil: Option<i32>,
    pub clear_depth_stencil: Option<(f32, i32)>,
}

impl<'a, GLContext: HasContext> Default for CreateClear<'a, GLContext> {
    fn default() -> Self {
        Self {
            framebuffer: Default::default(),
            color_attachments: Default::default(),
            clear_depth: Default::default(),
            clear_stencil: Default::default(),
            clear_depth_stencil: Default::default(),
        }
    }
}

pub struct Clear<'a, GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub resource: CreateClear<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Clear<'a, GLContext> {
    pub fn new(gl: Arc<GLContext>, resource: CreateClear<'a, GLContext>) -> Self {
        Self { gl, resource }
    }

    pub fn run(&mut self) -> Result<(), BoxedError> {
        let gl = &self.gl;
        let resource = &self.resource;
        let mut cleanup = DisposableStack::new();

        if let Some(framebuffer) = &resource.framebuffer {
            read_value(framebuffer, |framebuffer| {
                unsafe {
                    gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(framebuffer.framebuffer));
                }
                Ok(())
            })?;

            cleanup.defer(|| unsafe {
                gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None);
            });
        }

        if let Some(attachments) = &resource.color_attachments {
            for clear_color in attachments {
                unsafe {
                    gl.clear_buffer_f32_slice(
                        GL::COLOR,
                        clear_color.draw_buffer,
                        &clear_color.color,
                    );
                }
            }
        }

        if let Some(clear_depth) = resource.clear_depth {
            unsafe {
                gl.clear_buffer_f32_slice(GL::DEPTH, 0, &[clear_depth]);
            }
        }

        if let Some(clear_stencil) = resource.clear_stencil {
            unsafe {
                gl.clear_buffer_i32_slice(GL::STENCIL, 0, &[clear_stencil]);
            }
        }

        if let Some((depth, stencil)) = resource.clear_depth_stencil {
            unsafe {
                gl.clear_buffer_depth_stencil(GL::DEPTH_STENCIL, 0, depth, stencil);
            }
        }

        Ok(())
    }
}
