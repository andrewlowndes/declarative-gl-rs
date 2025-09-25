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
    i_mouse: LocalArray,
    scale: f32,
    mouse_previously_down: bool,
    resources: Option<Resources>,
    lines: Vec<Vec<f32>>,
    num_lines: u32,
}

impl Demo {
    fn new() -> Self {
        let lines = vec![vec![0.3, 0.3, 0.5, 0.7]];
        let num_lines = lines.len() as u32;
        let i_mouse = LocalArray::Float32(vec![0.0, 0.0, 0.0, 0.0]);
        let scale = 0.01;

        Self {
            i_mouse,
            scale,
            mouse_previously_down: false,
            resources: None,
            lines,
            num_lines,
        }
    }
}

impl shared::Example for Demo {
    fn init(&mut self, gl: &glow::Context) -> Result<(), BoxedError> {
        let framebuffer = Framebuffer::new(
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
                width: Some(0),
                height: Some(0),
                ..Default::default()
            },
        )?;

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
                program: Some(&line_edge_shader),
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
                program: Some(&line_shader),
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

        if ctx.response.is_pointer_button_down_on() {
            let mouse_pos = ctx.response.interact_pointer_pos().unwrap_or_default();

            if let Some(i_mouse) = self.i_mouse.as_mut_float32() {
                i_mouse[0] = mouse_pos.x;
                i_mouse[1] = ctx.viewport.height as f32 - mouse_pos.y;

                if !self.mouse_previously_down {
                    i_mouse[2] = mouse_pos.x;
                    i_mouse[3] = ctx.viewport.height as f32 - mouse_pos.y;
                }
            }

            self.mouse_previously_down = true;
        } else {
            self.mouse_previously_down = false;
        }

        let framebuffer_width = (ctx.viewport.width as f32 * self.scale) as u32;
        let framebuffer_height = (ctx.viewport.height as f32 * self.scale) as u32;

        let i_resolution =
            LocalArray::Float32(vec![ctx.viewport.width as f32, ctx.viewport.height as f32]);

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

        Clear {
            framebuffer: Some(&resources.framebuffer),
            color_attachments: Some(vec![ClearColor {
                draw_buffer: 0,
                color: vec![0.0, 0.0, 0.0, 1.0],
            }]),
            ..Default::default()
        }
        .run(&gl)?;

        Draw {
            mode: DrawMode::TriangleStrip,
            count: 4,
            instance_count: Some(self.num_lines),
            program: Some(&resources.line_edge_shader),
            bindings: Some(&resources.line_edge_bindings),
            uniforms: HashMap::from([
                (
                    "iResolution".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: Some(&i_resolution),
                    }),
                ),
                (
                    "iFrameRes".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: Some(&LocalArray::Float32(vec![
                            framebuffer_width as f32,
                            framebuffer_height as f32,
                        ])),
                    }),
                ),
                (
                    "iMouse".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: Some(&self.i_mouse),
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
        }
        .run(&gl)?;

        // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
        BlitFramebuffer {
            read_framebuffer: Some(&resources.framebuffer),
            read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
            draw_buffers: vec![DrawBuffer::Back],
            src_x0: Some(0),
            src_y0: Some(0),
            src_x1: Some(framebuffer_width),
            src_y1: Some(framebuffer_height),
            dst_x0: Some(0),
            dst_y0: Some(0),
            dst_x1: Some(ctx.viewport.width),
            dst_y1: Some(ctx.viewport.height),
            color: true,
            depth: false,
            stencil: false,
            filter: BlitFramebufferFilter::Nearest,
            ..Default::default()
        }
        .run(gl)?;

        // draw a line on top so we can see if what pixels go through
        Draw {
            mode: DrawMode::Lines,
            count: 2,
            instance_count: Some(self.num_lines),
            program: Some(&resources.line_shader),
            bindings: Some(&resources.line_bindings),
            uniforms: HashMap::from([
                (
                    "iResolution".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: Some(&i_resolution),
                    }),
                ),
                (
                    "iMouse".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: Some(&self.i_mouse),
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
        }
        .run(gl)?;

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
