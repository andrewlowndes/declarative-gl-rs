use declarative_gl::*;
use std::collections::HashMap;

struct Resources {
    framebuffer: Framebuffer,
    lines_buffer: Buffer,
    line_edge_shader: Shader,
    line_edge_bindings: Bindings,
    line_shader: Shader,
    line_bindings: Bindings,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer.delete(gl);
        self.lines_buffer.delete(gl);
        self.line_edge_shader.delete(gl);
        self.line_edge_bindings.delete(gl);
        self.line_shader.delete(gl);
        self.line_bindings.delete(gl);
    }
}

struct Demo {
    scale: f32,
    lines: Vec<Vec<f32>>,
    num_lines: u32,
    resources: Option<Resources>,
}

impl Demo {
    fn new() -> Self {
        let lines = Vec::from([Vec::from([0.3, 0.3, 0.5, 0.7])]);
        let num_lines = lines.len() as u32;
        let scale = 0.01;

        Self {
            scale,
            lines,
            num_lines,
            resources: None,
        }
    }
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let framebuffer = Framebuffer::new(gl, CreateFramebuffer::default())?;

        let lines_array =
            LocalArray::Float32(self.lines.iter().flatten().cloned().collect::<Vec<_>>());

        let lines_buffer = Buffer::new(
            gl,
            CreateBuffer {
                source: BufferSource::LocalArray(&lines_array),
                usage: BufferUsage::DynamicDraw,
                ..Default::default()
            },
        )?;

        let line_edge_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("line_edge.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("line_edge.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let line_edge_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&line_edge_shader),
                attributes: HashMap::from([(
                    "line".to_string(),
                    AttributeBinding {
                        buffer: Some(&lines_buffer),
                        size: 4,
                        data: AttributeBindingData::Float(AttributeBindingDataFloat {
                            datatype: AttributeBindingFloatType::Float,
                            ..Default::default()
                        }),
                        stride: 0,
                        offset: 0,
                        divisor: 1,
                        enabled: true,
                    },
                )]),
                ..Default::default()
            },
        )?;

        let line_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("line.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("line.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let line_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&line_shader),
                attributes: HashMap::from([(
                    "line".to_string(),
                    AttributeBinding {
                        buffer: Some(&lines_buffer),
                        size: 4,
                        data: AttributeBindingData::Float(AttributeBindingDataFloat {
                            datatype: AttributeBindingFloatType::Float,
                            ..Default::default()
                        }),
                        stride: 0,
                        offset: 0,
                        divisor: 1,
                        enabled: true,
                    },
                )]),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources {
            framebuffer,
            lines_buffer,
            line_edge_shader,
            line_edge_bindings,
            line_shader,
            line_bindings,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        let framebuffer_width = (ctx.viewport.width as f32 * self.scale) as u32;
        let framebuffer_height = (ctx.viewport.height as f32 * self.scale) as u32;

        let i_resolution = LocalArray::Float32(Vec::from([
            ctx.viewport.width as f32,
            ctx.viewport.height as f32,
        ]));

        // resize the framebuffer if the size is different
        resources.framebuffer.update(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Renderbuffer(RenderbufferColor {
                    internal_format: RenderbufferColorInternalFormat::Rgba8,
                })],
                depth_stencil_attachments: Some(DepthStencilAttachments::Combined(
                    DepthStencilAttachmentsCombined {
                        attachment: DepthStencilAttachment::Renderbuffer(
                            RenderbufferDepthStencil {
                                internal_format:
                                    RenderbufferDepthStencilInternalFormat::Depth24Stencil8,
                            },
                        ),
                    },
                )),
                width: Some(framebuffer_width),
                height: Some(framebuffer_height),
                ..Default::default()
            },
        )?;

        resources.framebuffer.clear(
            gl,
            Clear {
                color_attachments: Some(vec![ClearColor {
                    draw_buffer: 0,
                    color: Vec::from([0.0, 0.0, 0.0, 1.0]),
                }]),
                ..Default::default()
            },
        )?;

        resources.line_edge_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::TriangleStrip,
                count: 4,
                instance_count: Some(self.num_lines),
                shader: Some(&resources.line_edge_shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &i_resolution,
                        }),
                    ),
                    (
                        "iFrameRes".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &LocalArray::Float32(vec![
                                framebuffer_width as f32,
                                framebuffer_height as f32,
                            ]),
                        }),
                    ),
                    (
                        "iMouse".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.mouse_pos,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&resources.framebuffer),
                    viewport: Viewport {
                        x: Some(0),
                        y: Some(0),
                        width: Some(framebuffer_width),
                        height: Some(framebuffer_height),
                    },
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
        resources.framebuffer.blit(
            gl,
            &DEFAULT_FRAMEBUFFER,
            Blit {
                read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                draw_buffers: Vec::from([DrawBuffer::Back]),
                src_x0: Some(0),
                src_y0: Some(0),
                src_x1: Some(framebuffer_width as i32),
                src_y1: Some(framebuffer_height as i32),
                dst_x0: Some(ctx.viewport.x),
                dst_y0: Some(ctx.viewport.y),
                dst_x1: Some(ctx.viewport.x + ctx.viewport.width as i32),
                dst_y1: Some(ctx.viewport.y + ctx.viewport.height as i32),
                color: true,
                depth: false,
                stencil: false,
                filter: BlitFramebufferFilter::Nearest,
                ..Default::default()
            },
        )?;

        // draw a line on top so we can see if what pixels go through
        resources.line_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Lines,
                count: 2,
                instance_count: Some(self.num_lines),
                shader: Some(&resources.line_shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &i_resolution,
                        }),
                    ),
                    (
                        "iMouse".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.mouse_pos,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    viewport: Viewport {
                        x: Some(ctx.viewport.x),
                        y: Some(ctx.viewport.y),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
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
    shared::init(Demo::new());
}
