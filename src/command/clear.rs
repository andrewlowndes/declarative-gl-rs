use crate::{
    resource::Framebuffer,
    utils::{BoxedError, DisposableStack},
};
use glow::{self as GL, HasContext};

#[derive(Default)]
pub struct ClearColor {
    pub draw_buffer: u32,
    pub color: Vec<f32>, // varys based on the data type of the buffer
}

#[derive(Default)]
pub struct Clear<'a> {
    pub framebuffer: Option<&'a Framebuffer>,
    pub color_attachments: Option<Vec<ClearColor>>,
    pub clear_depth: Option<f32>,
    pub clear_stencil: Option<i32>,
    pub clear_depth_stencil: Option<(f32, i32)>,
}

impl<'a> Clear<'a> {
    pub fn run(&self, gl: &glow::Context) -> Result<(), BoxedError> {
        let mut cleanup = DisposableStack::new();

        if let Some(framebuffer) = &self.framebuffer {
            //framebuffer.update(gl)?;
            unsafe {
                gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, Some(framebuffer.framebuffer));
            }

            cleanup.defer(|| unsafe {
                gl.bind_framebuffer(GL::DRAW_FRAMEBUFFER, None);
            });
        }

        if let Some(attachments) = &self.color_attachments {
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

        if let Some(clear_depth) = self.clear_depth {
            unsafe {
                gl.clear_buffer_f32_slice(GL::DEPTH, 0, &[clear_depth]);
            }
        }

        if let Some(clear_stencil) = self.clear_stencil {
            unsafe {
                gl.clear_buffer_i32_slice(GL::STENCIL, 0, &[clear_stencil]);
            }
        }

        if let Some(depth_stencil) = self.clear_depth_stencil {
            let (depth, stencil) = depth_stencil;

            unsafe {
                gl.clear_buffer_depth_stencil(GL::DEPTH_STENCIL, 0, depth, stencil);
            }
        }

        Ok(())
    }
}
