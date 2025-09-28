use declarative_gl::*;

struct Resources {
    shader: Shader,
    bindings: Bindings,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.shader.delete(gl);
        self.bindings.delete(gl);
    }
}

#[derive(Default)]
struct Demo {
    resources: Option<Resources>,
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("basic.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("basic.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let bindings = Bindings::new(gl, &shader, CreateBindings::default())?;

        self.resources = Some(Resources { shader, bindings });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_ref() else {
            return Ok(());
        };

        DEFAULT_FRAMEBUFFER.clear(
            gl,
            Clear {
                color_attachments: Vec::from([ClearColor {
                    draw_buffer: 0,
                    color: Vec::from([0.1, 0.2, 0.3, 1.0]),
                }]),
                ..Default::default()
            },
        )?;

        resources.bindings.draw(
            gl,
            &resources.shader,
            Draw {
                count: 3,
                rasterize: Some(DrawRasterize {
                    viewport: Viewport {
                        x: ctx.viewport.x,
                        y: ctx.viewport.y,
                        width: ctx.viewport.width,
                        height: ctx.viewport.height,
                    },
                    draw_buffers: Vec::from([FramebufferDrawBuffer {
                        draw: true,
                        ..Default::default()
                    }]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        Ok(())
    }

    fn delete(&mut self, gl: &glow::Context) {
        self.resources
            .as_mut()
            .map(|resources| resources.delete(gl));
    }
}

fn main() {
    shared::init(Demo::default());
}
