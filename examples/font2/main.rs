use declarative_gl::*;
use freetype::{face::KerningMode, outline::Curve};
use std::collections::HashMap;

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    (b * t) + (a * (1.0 - t))
}

#[inline]
fn lerp2(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}

#[inline]
fn quadratic_curve(curve: &[f32], t: f32) -> (f32, f32) {
    lerp2(
        lerp2((curve[0], curve[1]), (curve[2], curve[3]), t),
        lerp2((curve[2], curve[3]), (curve[4], curve[5]), t),
        t,
    )
}

#[inline]
fn cubic_curve(curve: &[f32], t: f32) -> (f32, f32) {
    lerp2(
        quadratic_curve(&curve[0..6], t),
        quadratic_curve(&curve[2..8], t),
        t,
    )
}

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

            let texture = resources.new_texture(
                gl,
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::R32f,
                                    datatype: TextureDataType::Float,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?;

            let framebuffer = resources.new_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(texture.clone())),
                        ..Default::default()
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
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

                        vec2 screenToLinear(vec2 pos) {
                            return (pos + 1.0) / 2.0;
                        }

                        out vec2 frag_uv;

                        void main() {
                            vec2 pos = vertices[gl_VertexID];
                            frag_uv = screenToLinear(pos);
                            gl_Position = vec4(pos, 0.0, 1.0);
                        }
                        "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"
                        precision highp float;

                        uniform vec3 color;
                        uniform sampler2D tex;

                        in vec2 frag_uv;
                        
                        out vec4 fragColor;

                        void main() {
                            float tex = texture(tex, frag_uv).r;
                            fragColor = vec4(abs(tex) * color, 1.0);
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
                        source: include_str!("line.vert").to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: include_str!("line.frag").to_string(),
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

            let chars = "Some text goes here :D";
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

                // the glyph metrics seem to be trash
                let font_size = 200.0;
                let scale = font_size / em_size;
                let x_offset = (x_start + metrics.horiBearingX as f32 + kerning) * scale; // + (metrics.horiBearingX) as f32;
                let y_offset = font_size; //((metrics.height + metrics.horiBearingY) as f32) * scale; // (metrics.horiBearingY) as f32;
                x_start += metrics.horiAdvance as f32; // (metrics.horiAdvance) as f32;

                let mut lines = vec![];

                for contour in outline.contours_iter() {
                    let first_point = contour.start().clone();
                    let start_point = (
                        x_offset + scale * first_point.x as f32,
                        y_offset + scale * first_point.y as f32,
                    );
                    let mut last_point = start_point.clone();

                    // TODO: coult move the x offset into a transform as a uniform in the shaders instead
                    for curve in contour {
                        match curve {
                            Curve::Line(point) => {
                                let new_last_point = (
                                    x_offset + scale * point.x as f32,
                                    y_offset + scale * point.y as f32,
                                );

                                lines.push([
                                    last_point.0,
                                    last_point.1,
                                    new_last_point.0,
                                    new_last_point.1,
                                ]);

                                last_point = new_last_point;
                            }
                            Curve::Bezier2(point, point1) => {
                                // TOOD: project into screen space coords, approximate the curve length
                                let num_points = 10;

                                let new_last_point = (
                                    x_offset + scale * point1.x as f32,
                                    y_offset + scale * point1.y as f32,
                                );

                                let curve = [
                                    last_point.0 as f32,
                                    last_point.1 as f32,
                                    x_offset + scale * point.x as f32,
                                    y_offset + scale * point.y as f32,
                                    new_last_point.0 as f32,
                                    new_last_point.1 as f32,
                                ];

                                // need to be inclusive in the points so
                                let increment = 1.0 / num_points as f32;

                                let mut t = increment;
                                let mut curve_last_point = (curve[0], curve[1]);
                                for _ in 0..num_points {
                                    let next_curve_point = quadratic_curve(&curve, t);
                                    lines.push([
                                        curve_last_point.0,
                                        curve_last_point.1,
                                        next_curve_point.0,
                                        next_curve_point.1,
                                    ]);
                                    curve_last_point = next_curve_point;
                                    t += increment;
                                }

                                last_point = new_last_point;
                            }
                            Curve::Bezier3(point, point1, point2) => {
                                let num_points = 10;

                                let new_last_point = (
                                    x_offset + scale * point2.x as f32,
                                    y_offset + scale * point2.y as f32,
                                );

                                let curve = [
                                    last_point.0 as f32,
                                    last_point.1 as f32,
                                    x_offset + scale * point.x as f32,
                                    y_offset + scale * point.y as f32,
                                    x_offset + scale * point1.x as f32,
                                    y_offset + scale * point1.y as f32,
                                    new_last_point.0 as f32,
                                    new_last_point.1 as f32,
                                ];

                                // need to be inclusive in the points so
                                let increment = 1.0 / num_points as f32;

                                let mut t = increment;
                                let mut curve_last_point = (curve[0], curve[1]);
                                for _ in 0..num_points {
                                    let next_curve_point = cubic_curve(&curve, t);
                                    lines.push([
                                        curve_last_point.0,
                                        curve_last_point.1,
                                        next_curve_point.0,
                                        next_curve_point.1,
                                    ]);
                                    curve_last_point = next_curve_point;
                                    t += increment;
                                }

                                last_point = new_last_point;
                            }
                        }
                    }

                    // implicit close
                    if start_point != last_point {
                        lines.push([last_point.0, last_point.1, start_point.0, start_point.1]);
                    }
                }

                let num_lines = lines.len() as u32;

                //manually calculate the cipher_end since the metrics seem messed up
                let Some(first_line) = lines.first() else {
                    continue;
                };

                let mut cipher_end = first_line[0].max(first_line[2]);

                for line in lines.iter().skip(1) {
                    cipher_end = cipher_end.max(line[0]).max(line[2]);
                }

                let lines_array =
                    LocalArray::Float32(lines.into_iter().flatten().collect::<Vec<_>>());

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
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(i_resolution.clone())),
                                }),
                            ),
                            (
                                "cipher_end".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(LocalArray::Float32(vec![cipher_end]))),
                                }),
                            ),
                        ]),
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
                                draw: true,
                                blend: Some(Blend {
                                    mask: BlendMask {
                                        r: true,
                                        g: false,
                                        b: false,
                                        a: false,
                                    },
                                    equation: BlendEquation::FuncAdd,
                                    func: BlendFunction {
                                        src: BlendFactor::One,
                                        dst: BlendFactor::One,
                                    },
                                    ..Default::default()
                                }),
                                ..Default::default()
                            }]),

                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)));

                // now the accumulation has been done in the framebuffer, read and highlight
                commands.push(Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(fill_shader.clone())),
                        uniforms: HashMap::from([
                            (
                                "color".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(LocalArray::Float32(vec![1.0, 0.0, 0.0]))),
                                }),
                            ),
                            (
                                "tex".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        ..Default::default()
                                    },
                                    value: Some(Box::new(texture.clone())),
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(Box::new(window_width.clone())),
                                height: Some(Box::new(window_height.clone())),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)));
            }

            // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
            /*commands.push(Command::Copy(Copy::BlitFramebuffer(BlitFramebuffer::new(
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
            ))));*/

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
