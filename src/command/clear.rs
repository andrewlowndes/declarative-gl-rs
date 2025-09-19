use crate::{
    CloneField, DynamicField, clone_value,
    resource::Framebuffer,
    utils::{BoxedError, DisposableStack},
    write_value,
};
use glow::{self as GL, HasContext};

#[derive(Default)]
pub struct ClearColor<'a> {
    pub draw_buffer: u32,
    pub color: Option<CloneField<'a, Vec<f32>>>, // varys based on the data type of the buffer
}

pub struct CreateClear<'a, GLContext: HasContext> {
    pub framebuffer: Option<DynamicField<'a, Framebuffer<'a, GLContext>>>,
    pub color_attachments: Option<Vec<ClearColor<'a>>>,
    pub clear_depth: Option<CloneField<'a, f32>>,
    pub clear_stencil: Option<CloneField<'a, i32>>,
    pub clear_depth_stencil: Option<CloneField<'a, (f32, i32)>>,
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
    pub resource: CreateClear<'a, GLContext>,
}

impl<'a, GLContext: HasContext> Clear<'a, GLContext> {
    pub fn new(resource: CreateClear<'a, GLContext>) -> Self {
        Self { resource }
    }

    pub fn run(&mut self, gl: &GLContext) -> Result<(), BoxedError> {
        let resource = &mut self.resource;
        let mut cleanup = DisposableStack::new();

        if let Some(framebuffer) = &mut resource.framebuffer {
            write_value(framebuffer, |framebuffer| {
                framebuffer.update(gl)?;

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
                    let color = clear_color
                        .color
                        .as_ref()
                        .map(clone_value)
                        .unwrap_or_default();

                    gl.clear_buffer_f32_slice(GL::COLOR, clear_color.draw_buffer, &color);
                }
            }
        }

        if let Some(clear_depth) = resource.clear_depth.as_ref() {
            unsafe {
                gl.clear_buffer_f32_slice(GL::DEPTH, 0, &[clone_value(clear_depth)]);
            }
        }

        if let Some(clear_stencil) = resource.clear_stencil.as_ref() {
            unsafe {
                gl.clear_buffer_i32_slice(GL::STENCIL, 0, &[clone_value(clear_stencil)]);
            }
        }

        if let Some(depth_stencil) = resource.clear_depth_stencil.as_ref() {
            let (depth, stencil) = clone_value(depth_stencil);

            unsafe {
                gl.clear_buffer_depth_stencil(GL::DEPTH_STENCIL, 0, depth, stencil);
            }
        }

        Ok(())
    }
}
