use declarative_gl::*;
use freetype::outline::Curve;
use std::collections::HashMap;

struct Resources {
    framebuffer: Framebuffer,
    fill_shader: Shader,
    line_shader: Shader,
    quadratic_shader: Shader,
    cubic_shader: Shader,
    fill_shader_bindings: Bindings,
    line_shader_bindings: Bindings,
    quadratic_shader_bindings: Bindings,
    cubic_shader_bindings: Bindings,
    lines_buffer: Buffer,
    lines: Vec<[f32; 4]>,
    quadratic_curves: Vec<[f32; 6]>,
    cubic_curves: Vec<[f32; 8]>,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer.delete(gl);
        self.fill_shader.delete(gl);
        self.line_shader.delete(gl);
        self.quadratic_shader.delete(gl);
        self.cubic_shader.delete(gl);
        self.lines_buffer.delete(gl);
        self.fill_shader_bindings.delete(gl);
        self.line_shader_bindings.delete(gl);
        self.quadratic_shader_bindings.delete(gl);
        self.cubic_shader_bindings.delete(gl);
    }
}

#[derive(Default)]
struct Demo {
    resources: Option<Resources>,
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let framebuffer = Framebuffer::new(gl, CreateFramebuffer::default())?;

        let fill_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("fill.frag").to_string(),
                },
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
                    source: include_str!("red.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let quadratic_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("quadratic.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("red.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let cubic_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("cubic.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("red.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let example_dir = std::path::Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        let library = freetype::Library::init()?;
        let face = library.new_face(
            example_dir.join("../shared/assets/open-sans.regular.ttf"),
            0,
        )?;
        let em_size = face.em_size() as f32;

        let chars = "This is an example. More text can just go here...";
        let mut x_start = 0.0;

        let mut lines = Vec::new();
        let mut quadratic_curves = Vec::new();
        let mut cubic_curves = Vec::new();

        for char in chars.chars() {
            face.load_char(
                char as usize,
                freetype::face::LoadFlag::NO_BITMAP | freetype::face::LoadFlag::NO_SCALE,
            )?;

            let glyph = face.glyph();

            let Some(outline) = glyph.outline() else {
                continue;
            };

            let metrics = glyph.metrics();

            let font_size = 60.0;
            let scale = font_size / em_size;
            let x_offset = x_start * scale; // + (metrics.horiBearingX) as f32;
            let y_offset = font_size; //((metrics.height + metrics.horiBearingY) as f32) * scale; // (metrics.horiBearingY) as f32;
            x_start += metrics.horiAdvance as f32; // (metrics.horiAdvance) as f32;

            for contour in outline.contours_iter() {
                // formulate lines and quadratics from the segments
                let start_point = contour.start().clone();
                let mut last_point = start_point.clone();

                // TODO: coult move the x offset into a transform as a uniform in the shaders instead
                for curve in contour {
                    match curve {
                        Curve::Line(point) => {
                            lines.push([
                                x_offset + scale * last_point.x as f32,
                                y_offset + scale * last_point.y as f32,
                                x_offset + scale * point.x as f32,
                                y_offset + scale * point.y as f32,
                            ]);
                            last_point = point;
                        }
                        Curve::Bezier2(point, point1) => {
                            quadratic_curves.push([
                                x_offset + scale * last_point.x as f32,
                                y_offset + scale * last_point.y as f32,
                                x_offset + scale * point.x as f32,
                                y_offset + scale * point.y as f32,
                                x_offset + scale * point1.x as f32,
                                y_offset + scale * point1.y as f32,
                            ]);
                            last_point = point1;
                        }
                        Curve::Bezier3(point, point1, point2) => {
                            cubic_curves.push([
                                x_offset + scale * last_point.x as f32,
                                y_offset + scale * last_point.y as f32,
                                x_offset + scale * point.x as f32,
                                y_offset + scale * point.y as f32,
                                x_offset + scale * point1.x as f32,
                                y_offset + scale * point1.y as f32,
                                x_offset + scale * point2.x as f32,
                                y_offset + scale * point2.y as f32,
                            ]);
                            last_point = point2;
                        }
                    }
                }

                // implicit close
                /*if start_point != last_point {
                    lines.push([
                        x_offset + scale * last_point.x as f32,
                        y_offset + scale * last_point.y as f32,
                        x_offset + scale * start_point.x as f32,
                        y_offset + scale * start_point.y as f32,
                    ]);
                }*/
            }
        }

        let lines_array = LocalArray::Float32(lines.iter().flatten().cloned().collect::<Vec<_>>());

        let lines_buffer = Buffer::new(
            gl,
            CreateBuffer {
                source: BufferSource::LocalArray(&lines_array),
                usage: BufferUsage::StaticDraw,
                ..Default::default()
            },
        )?;

        let fill_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&fill_shader),
                ..Default::default()
            },
        )?;

        let line_shader_bindings = Bindings::new(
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

        let quadratic_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&quadratic_shader),
                ..Default::default()
            },
        )?;

        let cubic_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&cubic_shader),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources {
            framebuffer,
            fill_shader,
            fill_shader_bindings,
            line_shader,
            line_shader_bindings,
            quadratic_shader,
            quadratic_shader_bindings,
            cubic_shader,
            cubic_shader_bindings,
            lines_buffer,
            lines,
            quadratic_curves,
            cubic_curves,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        let i_resolution = LocalArray::Float32(Vec::from([
            ctx.viewport.width as f32,
            ctx.viewport.height as f32,
        ]));

        // resize the framebuffer to fit the window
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
                samples: Some(4),
                ..Default::default()
            },
        )?;

        // to fill the shape we create triangle mesh for each line and curve to the edge of the shape
        // and use the stencil buffer to accumulate the winding value for each fragment
        // this will be limited to 128 layers tho I doubt this is applicable to any vectors in practice
        // using the stencil buffer means all of the shapes can be drawn at the same time (to the depth buffer)
        resources.framebuffer.clear(
            gl,
            Clear {
                color_attachments: Some(vec![ClearColor {
                    draw_buffer: 0,
                    color: Vec::from([0.0, 0.0, 0.0, 1.0]),
                }]),
                clear_depth_stencil: Some((0.0, 128)),
                ..Default::default()
            },
        )?;

        // draw all of the lines in one command since the number of vertices is fixed for each line
        resources.line_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::TriangleStrip,
                count: 4,
                instance_count: Some(resources.lines.len() as u32),
                shader: Some(&resources.line_shader),
                uniforms: HashMap::from([(
                    "iResolution".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: &i_resolution,
                    }),
                )]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&resources.framebuffer),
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

        for curve in &resources.quadratic_curves {
            // guestimate the number of points just based on the height of the bounding box of the quadratic curve after transformation into screen-space (not even tight aabb)
            //let point_heights = [curve[1], curve[3], curve[5]];
            //let curve_height = point_heights.iter().max() - point_heights.iter().min();
            let num_points = 10;

            resources.quadratic_shader_bindings.draw(
                gl,
                Draw {
                    mode: DrawMode::TriangleStrip,
                    count: num_points * 2,
                    shader: Some(&resources.quadratic_shader),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &i_resolution,
                            }),
                        ),
                        (
                            "numPoints".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &LocalArray::Int32(Vec::from([num_points as i32])),
                            }),
                        ),
                        (
                            "curve".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &LocalArray::Float32(Vec::from(curve)),
                            }),
                        ),
                    ]),
                    rasterize: Some(DrawRasterize {
                        framebuffer: Some(&resources.framebuffer),
                        viewport: Viewport {
                            x: Some(0),
                            y: Some(0),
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
        }

        for curve in &resources.cubic_curves {
            // TODO: guess the number of points by estimating the curve length in screen space
            let num_points = 10;

            resources.cubic_shader_bindings.draw(
                gl,
                Draw {
                    mode: DrawMode::TriangleStrip,
                    count: num_points * 2,
                    shader: Some(&resources.cubic_shader),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &i_resolution,
                            }),
                        ),
                        (
                            "numPoints".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &LocalArray::Int32(Vec::from([num_points as i32])),
                            }),
                        ),
                        (
                            "curve".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &LocalArray::Float32(Vec::from(curve)),
                            }),
                        ),
                    ]),
                    rasterize: Some(DrawRasterize {
                        framebuffer: Some(&resources.framebuffer),
                        viewport: Viewport {
                            x: Some(0),
                            y: Some(0),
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
        }

        // fill the whole screen with a solid color but perform a stencil test so only the triangle excluding the backfaces are rendered
        resources.fill_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.fill_shader),
                uniforms: HashMap::from([(
                    "color".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: &LocalArray::Float32(Vec::from([1.0, 1.0, 1.0])),
                    }),
                )]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&resources.framebuffer),
                    viewport: Viewport {
                        x: Some(0),
                        y: Some(0),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    stencil_test: Some(StencilTest {
                        front: StencilFace {
                            r#ref: 128,
                            func: StencilFunc::Notequal,
                            mask: 0xFF,
                            fail: StencilOp::Zero,
                            zfail: StencilOp::Keep,
                            zpass: StencilOp::Keep,
                        },
                        back: StencilFace {
                            r#ref: 128,
                            func: StencilFunc::Notequal,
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

        // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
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
