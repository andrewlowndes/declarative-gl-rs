use declarative_gl::*;
use std::collections::HashMap;

struct Resources {
    framebuffer: Framebuffer,
    shape_shader: Shader,
    shape_shader_bindings: Bindings,
    fullscreen_shader: Shader,
    fullscreen_shader_bindings: Bindings,
    pos_buffer: Buffer,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer.delete(gl);
        self.shape_shader.delete(gl);
        self.shape_shader_bindings.delete(gl);
        self.fullscreen_shader.delete(gl);
        self.fullscreen_shader_bindings.delete(gl);
        self.pos_buffer.delete(gl);
    }
}

#[derive(Default)]
struct Demo {
    viewport_width: u32,
    viewport_height: u32,
    resources: Option<Resources>,
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let framebuffer = Framebuffer::new(gl, CreateFramebuffer::default())?;

        let shape_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: r#"

            in vec2 pos;

            void main() {
                gl_Position = vec4(pos, 0.0, 1.0);
            }
            "#
                    .to_string(),
                },
                fragment_shader: ShaderStage {
                    source: r#"
            precision highp float;
            
            out vec4 fragColor;

            void main() {
                fragColor = vec4(1.0);
            }
            "#
                    .to_string(),
                },
                ..Default::default()
            },
        )?;

        let fullscreen_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: r#"

                void main() {
                    vec2 pos;

                    switch (gl_VertexID) {
                        case 0:
                            pos = vec2(-1.0, -1.0);
                            break;
                        case 1:
                            pos = vec2(-1.0, 3.0);
                            break;
                        case 2:
                            pos = vec2(3.0, -1.0);
                            break;
                    }

                    gl_Position = vec4(pos, 0.0, 1.0);
                }
            "#
                    .to_string(),
                },
                fragment_shader: ShaderStage {
                    source: r#"
            precision highp float;
            
            out vec4 fragColor;

            void main() {
                fragColor = vec4(1.0, 0.0, 0.0, 1.0);
            }
            "#
                    .to_string(),
                },
                ..Default::default()
            },
        )?;

        let pos = vec![
            // outer triangle
            -0.5, -0.5, 0.5, -0.5, 0.0, 0.5, // cut out a smaller triangle inside
            -0.1, 0.1, 0.1, 0.1, 0.0, -0.1,
        ];

        let pos_buffer = Buffer::new(
            gl,
            CreateBuffer {
                usage: BufferUsage::StaticDraw,
                source: BufferSource::LocalArray(&LocalArray::Float32(pos)),
                ..Default::default()
            },
        )?;

        let shape_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&shape_shader),
                attributes: HashMap::from([(
                    "pos".to_string(),
                    AttributeBinding {
                        buffer: Some(&pos_buffer),
                        size: 2,
                        data: AttributeBindingData::Float(AttributeBindingDataFloat {
                            datatype: AttributeBindingFloatType::Float,
                            ..Default::default()
                        }),
                        stride: 0,
                        offset: 0,
                        divisor: 0,
                        enabled: true,
                    },
                )]),
                ..Default::default()
            },
        )?;

        let fullscreen_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&fullscreen_shader),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources {
            framebuffer,
            shape_shader,
            shape_shader_bindings,
            fullscreen_shader,
            fullscreen_shader_bindings,
            pos_buffer,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        // update the size of the framebuffer when the viewport is changed
        if self.viewport_width != ctx.viewport.width || self.viewport_height != ctx.viewport.height
        {
            self.viewport_width = ctx.viewport.width;
            self.viewport_height = ctx.viewport.height;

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
                    width: Some(ctx.viewport.width),
                    height: Some(ctx.viewport.height),
                    ..Default::default()
                },
            )?;
        }

        resources.framebuffer.clear(
            gl,
            Clear {
                color_attachments: Some(vec![ClearColor {
                    draw_buffer: 0,
                    color: Vec::from([0.0, 0.0, 0.0, 0.0]),
                }]),
                clear_depth_stencil: Some((0.0, 128)),
                ..Default::default()
            },
        )?;

        // render our shapes to the stencil buffer only
        resources.shape_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: (resources.pos_buffer.size / 2) as u32,
                shader: Some(&resources.shape_shader),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&&resources.framebuffer),
                    viewport: Viewport {
                        x: Some(ctx.viewport.x),
                        y: Some(ctx.viewport.y),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    draw_buffers: Some(vec![FramebufferDrawBuffer {
                        draw: false,
                        ..Default::default()
                    }]),
                    depth_test: Some(DepthTest {
                        func: DepthFunc::Always,
                        z_near: 0.0,
                        z_far: 1.0,
                        mask: true,
                    }),
                    stencil_test: Some(StencilTest {
                        front: StencilFace {
                            func: StencilFunc::Always,
                            r#ref: 0,
                            mask: 0xFF,
                            fail: StencilOp::Keep,
                            zfail: StencilOp::Keep,
                            zpass: StencilOp::Increment,
                        },
                        back: StencilFace {
                            func: StencilFunc::Always,
                            r#ref: 0,
                            mask: 0xFF,
                            fail: StencilOp::Keep,
                            zfail: StencilOp::Keep,
                            zpass: StencilOp::Decrement,
                        },
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        // fill the whole screen with a solid color but perform a stencil test so only the triangle excluding the backfaces are rendered
        resources.fullscreen_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.fullscreen_shader),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&&resources.framebuffer),
                    viewport: Viewport {
                        x: Some(ctx.viewport.x),
                        y: Some(ctx.viewport.y),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    stencil_test: Some(StencilTest {
                        front: StencilFace {
                            r#ref: 128,
                            func: StencilFunc::Less,
                            mask: 0xFF,
                            fail: StencilOp::Zero,
                            zfail: StencilOp::Keep,
                            zpass: StencilOp::Keep,
                        },
                        back: StencilFace {
                            r#ref: 128,
                            func: StencilFunc::Less,
                            mask: 0xFF,
                            fail: StencilOp::Zero,
                            zfail: StencilOp::Keep,
                            zpass: StencilOp::Keep,
                        },
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        resources.framebuffer.blit(
            gl,
            &DEFAULT_FRAMEBUFFER,
            Blit {
                read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                draw_buffers: Vec::from([DrawBuffer::Back]),
                src_x0: Some(0),
                src_y0: Some(0),
                src_x1: Some(ctx.viewport.width as i32),
                src_y1: Some(ctx.viewport.height as i32),
                dst_x0: Some(ctx.viewport.x),
                dst_y0: Some(ctx.viewport.y),
                dst_x1: Some(ctx.viewport.x + ctx.viewport.width as i32),
                dst_y1: Some(ctx.viewport.y + ctx.viewport.height as i32),
                color: true,
                filter: BlitFramebufferFilter::Nearest,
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
