use declarative_gl::*;
use freetype::{face::KerningMode, outline::Curve};
use std::collections::HashMap;

fn main() -> Result<(), BoxedError> {
    let i_resolution = dynamic(LocalArray::Float32(vec![0.0, 0.0]));

    let window_width = dynamic(0);
    let window_height = dynamic(0);

    let i_resolution_update = i_resolution.clone();
    let window_width_update = window_width.clone();
    let window_height_update = window_height.clone();

    example(
        move |gl| {
            let gl = gl.as_ref();

            let mut resources = Resources::new();

            let framebuffer = resources.new_framebuffer(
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
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    samples: Some(4),
                    ..Default::default()
                },
            )?;

            let fill_shader = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"

                        const vec2 vertices[3] = vec2[3](
                            vec2(-1.0, -1.0),
                            vec2(3.0, -1.0),
                            vec2(-1.0, 3.0)
                        );

                        void main() {
                            gl_Position = vec4(vertices[gl_VertexID], 0.0, 1.0);
                        }
                        "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"
                        precision highp float;

                        uniform vec3 color;
                        
                        out vec4 fragColor;

                        void main() {
                            fragColor = vec4(color, 1.0);
                        }
                        "#
                        .to_string(),
                    },
                    ..Default::default()
                },
            )?;

            let line_shader = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"

                        uniform vec2 iResolution;
                        in vec4 line;

                        vec2 linearToScreen(in vec2 pos) {
                            return (pos * 2.0) - 1.0;
                        }

                        void main() {
                            vec2 pos;

                            switch (gl_VertexID) {
                                case 0:
                                    pos = line.xy / iResolution;
                                    pos.x = 1.0;
                                    break;
                                case 1:
                                    pos = line.xy / iResolution;
                                    break;
                                case 2:
                                    pos = line.zw / iResolution;
                                    pos.x = 1.0;
                                    break;
                                case 3:
                                    pos = line.zw / iResolution;
                                    break;
                            }

                            gl_Position = vec4(linearToScreen(pos), 0.0, 1.0);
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

            let quadratic_shader = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"

                        // the curve is passed through as a uniform
                        uniform vec2 curve[3];
                        uniform vec2 iResolution;
                        uniform int numPoints;

                        vec2 linearToScreen(in vec2 pos) {
                            return (pos * 2.0) - 1.0;
                        }

                        vec2 quadratic_bezier(vec2 a, vec2 b, vec2 c, float t) {
                            return mix(mix(a, b, t), mix(b, c, t), t);
                        }

                        void main() {            
                            // if odd just lookup the curve position and use it directly
                            vec2 pos;
                            
                            if (gl_VertexID % 2 == 1) {
                                pos = quadratic_bezier(curve[0], curve[1], curve[2], (float(gl_VertexID - 1) / 2.0) / float(numPoints - 1));
                            } else {
                                pos = quadratic_bezier(curve[0], curve[1], curve[2], (float(gl_VertexID) / 2.0) / float(numPoints - 1));
                                
                                // TODO: pass in aabb for the current shape so we can trim the right side as we don't need to render outside the shape
                                pos.x = iResolution.x;
                            }

                            gl_Position = vec4(linearToScreen((pos / iResolution)), 0.0, 1.0);
                        }
                        "#.to_string(),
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

            let cubic_shader = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"

                        // the curve is passed through as a uniform
                        uniform vec2 curve[4];
                        uniform vec2 iResolution;
                        uniform int numPoints;

                        vec2 linearToScreen(in vec2 pos) {
                            return (pos * 2.0) - 1.0;
                        }

                        vec2 quadratic_bezier(vec2 a, vec2 b, vec2 c, float t) {
                            return mix(mix(a, b, t), mix(b, c, t), t);
                        }

                        vec2 cubic_bezier(vec2 a, vec2 b, vec2 c, vec2 d, float t) {
                            return mix(quadratic_bezier(a, b, c, t), quadratic_bezier(b, c, d, t), t);
                        }

                        void main() {            
                            // if odd just lookup the curve position and use it directly
                            vec2 pos;
                            
                            if (gl_VertexID % 2 == 1) {
                                pos = cubic_bezier(curve[0], curve[1], curve[2], curve[3], (float(gl_VertexID - 1) / 2.0) / float(numPoints - 1));
                            } else {
                                pos = cubic_bezier(curve[0], curve[1], curve[2], curve[3], (float(gl_VertexID) / 2.0) / float(numPoints - 1));
                                
                                // TODO: pass in aabb for the current shape so we can trim the right side as we don't need to render outside the shape
                                pos.x = iResolution.x;
                            }

                            gl_Position = vec4(linearToScreen((pos / iResolution)), 0.0, 1.0);
                        }
                        "#.to_string(),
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

            let mut commands = vec![];

            // to fill the shape we create triangle mesh for each line and curve to the edge of the shape
            // and use the stencil buffer to accumulate the winding value for each fragment
            // this will be limited to 128 layers tho I doubt this is applicable to any vectors in practice
            // using the stencil buffer means all of the shapes can be drawn at the same time (to the depth buffer)
            commands.push(Command::Clear(Clear::new(CreateClear {
                framebuffer: Some(Box::new(framebuffer.clone())),
                color_attachments: Some(vec![ClearColor {
                    draw_buffer: 0,
                    color: Some(Box::new(vec![0.0, 0.0, 0.0, 1.0])),
                }]),
                ..Default::default()
            })));

            let example_dir = std::path::Path::new(file!())
                .parent()
                .ok_or("Could not find example dir")?;

            let library = freetype::Library::init()?;
            let face = library.new_face(example_dir.join("./open-sans.regular.ttf"), 0)?;

            //face.set_pixel_sizes(0, 1)?;

            let em_size = face.em_size() as f32;

            let chars = "This is an example. More text can just go here...";
            let mut x_start = 0.0;
            let mut prev_char: Option<char> = None;

            for char in chars.chars() {
                face.load_char(
                    char as usize,
                    freetype::face::LoadFlag::NO_BITMAP | freetype::face::LoadFlag::NO_SCALE,
                )?;

                let glyph = face.glyph();

                let Some(outline) = glyph.outline() else {
                    continue;
                };

                commands.push(Command::Clear(Clear::new(CreateClear {
                    framebuffer: Some(Box::new(framebuffer.clone())),
                    clear_depth_stencil: Some(Box::new((0.0, 128))),
                    ..Default::default()
                })));

                let metrics = glyph.metrics();

                let kerning = if let Some(prev_char) = prev_char {
                    face.get_kerning(
                        face.get_char_index(prev_char as usize).unwrap(),
                        face.get_char_index(char as usize).unwrap(),
                        KerningMode::KerningUnscaled,
                    )?
                    .x as f32
                } else {
                    0.0
                };

                prev_char = Some(char);

                let font_size = 60.0;
                let scale = font_size / em_size;
                let x_offset = (x_start + metrics.horiBearingX as f32 + kerning) * scale; // + (metrics.horiBearingX) as f32;
                let y_offset = font_size; //((metrics.height + metrics.horiBearingY) as f32) * scale; // (metrics.horiBearingY) as f32;
                x_start += metrics.horiAdvance as f32; // (metrics.horiAdvance) as f32;

                for contour in outline.contours_iter() {
                    // formulate lines and quadratics from the segments
                    let mut lines = vec![];
                    let mut quadratic_curves = vec![];
                    let mut cubic_curves = vec![];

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
                    if start_point != last_point {
                        lines.push([
                            x_offset + scale * last_point.x as f32,
                            y_offset + scale * last_point.y as f32,
                            x_offset + scale * start_point.x as f32,
                            y_offset + scale * start_point.y as f32,
                        ]);
                    }

                    let num_lines = lines.len() as u32;

                    let lines_array =
                        LocalArray::Float32(lines.iter().flatten().cloned().collect::<Vec<_>>());

                    let lines_buffer = resources.new_buffer(
                        gl,
                        CreateBuffer {
                            source: Some(Box::new(lines_array)),
                            usage: BufferUsage::StaticDraw,
                            ..Default::default()
                        },
                    )?;

                    // draw all of the lines in one command since the number of vertices is fixed for each line
                    commands.push(Command::Draw(Box::new(Draw::new(
                        gl,
                        CreateDraw {
                            mode: DrawMode::TriangleStrip,
                            count: 4,
                            program: Some(Box::new(line_shader.clone())),
                            instance_count: Some(num_lines),
                            uniforms: HashMap::from([(
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(i_resolution.clone())),
                                }),
                            )]),
                            attributes: HashMap::from([(
                                "line".to_string(),
                                AttributeBinding {
                                    buffer: Some(Box::new(lines_buffer.clone())),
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
                            rasterize: Some(DrawRasterize {
                                framebuffer: Some(Box::new(framebuffer.clone())),
                                viewport: Viewport {
                                    x: Some(Box::new(0)),
                                    y: Some(Box::new(0)),
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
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
                    )?)));

                    for curve in &quadratic_curves {
                        // guestimate the number of points just based on the height of the bounding box of the quadratic curve after transformation into screen-space (not even tight aabb)
                        //let point_heights = [curve[1], curve[3], curve[5]];
                        //let curve_height = point_heights.iter().max() - point_heights.iter().min();
                        let num_points = 10;

                        commands.push(Command::Draw(Box::new(Draw::new(
                            gl,
                            CreateDraw {
                                mode: DrawMode::TriangleStrip,
                                count: num_points * 2,
                                program: Some(Box::new(quadratic_shader.clone())),
                                uniforms: HashMap::from([
                                    (
                                        "iResolution".to_string(),
                                        UniformBinding::LocalArray(UniformLocalArray {
                                            value: Some(Box::new(i_resolution.clone())),
                                        }),
                                    ),
                                    (
                                        "numPoints".to_string(),
                                        UniformBinding::LocalArray(UniformLocalArray {
                                            value: Some(Box::new(LocalArray::Int32(vec![
                                                num_points as i32,
                                            ]))),
                                        }),
                                    ),
                                    (
                                        "curve".to_string(),
                                        UniformBinding::LocalArray(UniformLocalArray {
                                            value: Some(Box::new(LocalArray::Float32(Vec::from(
                                                curve,
                                            )))),
                                        }),
                                    ),
                                ]),
                                rasterize: Some(DrawRasterize {
                                    framebuffer: Some(Box::new(framebuffer.clone())),
                                    viewport: Viewport {
                                        x: Some(Box::new(0)),
                                        y: Some(Box::new(0)),
                                        width: Some(Box::new(window_width.clone())),
                                        height: Some(Box::new(window_height.clone())),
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
                        )?)));
                    }

                    for curve in &cubic_curves {
                        // TODO: guess the number of points by estimating the curve length in screen space
                        let num_points = 10;

                        commands.push(Command::Draw(Box::new(Draw::new(
                            gl,
                            CreateDraw {
                                mode: DrawMode::TriangleStrip,
                                count: num_points * 2,
                                program: Some(Box::new(cubic_shader.clone())),
                                uniforms: HashMap::from([
                                    (
                                        "iResolution".to_string(),
                                        UniformBinding::LocalArray(UniformLocalArray {
                                            value: Some(Box::new(i_resolution.clone())),
                                        }),
                                    ),
                                    (
                                        "numPoints".to_string(),
                                        UniformBinding::LocalArray(UniformLocalArray {
                                            value: Some(Box::new(LocalArray::Int32(vec![
                                                num_points as i32,
                                            ]))),
                                        }),
                                    ),
                                    (
                                        "curve".to_string(),
                                        UniformBinding::LocalArray(UniformLocalArray {
                                            value: Some(Box::new(LocalArray::Float32(Vec::from(
                                                curve,
                                            )))),
                                        }),
                                    ),
                                ]),
                                rasterize: Some(DrawRasterize {
                                    framebuffer: Some(Box::new(framebuffer.clone())),
                                    viewport: Viewport {
                                        x: Some(Box::new(0)),
                                        y: Some(Box::new(0)),
                                        width: Some(Box::new(window_width.clone())),
                                        height: Some(Box::new(window_height.clone())),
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
                        )?)));
                    }
                }

                // fill the whole screen with a solid color but perform a stencil test so only the triangle excluding the backfaces are rendered
                commands.push(Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(fill_shader.clone())),
                        uniforms: HashMap::from([(
                            "color".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(LocalArray::Float32(vec![1.0, 1.0, 1.0]))),
                            }),
                        )]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(framebuffer.clone())),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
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
                )?)));
            }

            // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
            commands.push(Command::Copy(Copy::BlitFramebuffer(BlitFramebuffer::new(
                CreateBlitFramebuffer {
                    read_framebuffer: Some(Box::new(framebuffer.clone())),
                    read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                    draw_buffers: vec![DrawBuffer::Back],
                    src_x0: Some(Box::new(0)),
                    src_y0: Some(Box::new(0)),
                    src_x1: Some(Box::new(window_width.clone())),
                    src_y1: Some(Box::new(window_height.clone())),
                    dst_x0: Some(Box::new(0)),
                    dst_y0: Some(Box::new(0)),
                    dst_x1: Some(Box::new(window_width.clone())),
                    dst_y1: Some(Box::new(window_height.clone())),
                    color: true,
                    depth: false,
                    stencil: false,
                    filter: BlitFramebufferFilter::Nearest,
                    ..Default::default()
                },
            ))));

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(commands);

            Ok((rendering_loop, resources))
        },
        |ExampleContext { window_size, .. }| {
            *window_width_update.lock() = window_size.0;
            *window_height_update.lock() = window_size.1;

            let mut i_resolution_raw = i_resolution_update.lock();
            let i_resolution_value = i_resolution_raw
                .as_mut_float32()
                .ok_or("iResolution should be a float")?;
            i_resolution_value[0] = window_size.0 as f32;
            i_resolution_value[1] = window_size.1 as f32;

            Ok(())
        },
    )?;

    Ok(())
}
