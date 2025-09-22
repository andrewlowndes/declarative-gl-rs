use declarative_gl::*;
use freetype::outline::Curve;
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

            let framebuffer = resources.new_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Renderbuffer(RenderbufferColor {
                        internal_format: RenderbufferColorInternalFormat::R16f,
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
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

            // to fill the shape we create triangle mesh for each line making up the edge of the shape
            // and use the stencil buffer to accumulate the winding value for each fragment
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

            let em_size = face.em_size() as f32;

            let chars = "This is an example of rendering text with subpixel precision by computing the analytical coverage :D";
            let mut x_start = 0.0;
            //let mut prev_char: Option<char> = None;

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

                /*
                let kerning = if let Some(prev_char) = prev_char {
                    face.get_kerning(
                        face.get_char_index(prev_char as usize).unwrap(),
                        face.get_char_index(char as usize).unwrap(),
                        KerningMode::KerningDefault,
                    )?
                    .x as f32
                } else {
                    0.0
                };
                */

                //prev_char = Some(char);

                // the glyph metrics seem to be trash
                let font_size = 100.0;
                let scale = font_size / em_size;
                let x_offset = (x_start) * scale; // + (metrics.horiBearingX) as f32;
                let y_offset = font_size; //((metrics.height + metrics.horiBearingY) as f32) * scale; // (metrics.horiBearingY) as f32;
                let cipher_end =
                    (x_start + metrics.horiBearingX as f32 + metrics.width as f32) * scale;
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
                                let control_point = (
                                    x_offset + scale * point.x as f32,
                                    y_offset + scale * point.y as f32,
                                );

                                let new_last_point = (
                                    x_offset + scale * point1.x as f32,
                                    y_offset + scale * point1.y as f32,
                                );

                                let curve = [
                                    last_point.0,
                                    last_point.1,
                                    control_point.0,
                                    control_point.1,
                                    new_last_point.0,
                                    new_last_point.1,
                                ];

                                // TOOD: project into screen space coords, approximate the curve length
                                //let num_points = 10;
                                // use the height of the curve for now to determine the number of splits to form lines
                                let curve_height =
                                    last_point.1.max(control_point.1).max(new_last_point.1)
                                        - last_point.1.min(control_point.1).min(new_last_point.1);
                                let num_points = (curve_height).ceil() as u32;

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
                                let control_point = (
                                    x_offset + scale * point.x as f32,
                                    y_offset + scale * point.y as f32,
                                );

                                let control_point2 = (
                                    x_offset + scale * point1.x as f32,
                                    y_offset + scale * point2.y as f32,
                                );

                                let new_last_point = (
                                    x_offset + scale * point2.x as f32,
                                    y_offset + scale * point2.y as f32,
                                );

                                let curve = [
                                    last_point.0,
                                    last_point.1,
                                    control_point.0,
                                    control_point.1,
                                    control_point2.0,
                                    control_point2.1,
                                    new_last_point.0,
                                    new_last_point.1,
                                ];

                                // TOOD: project into screen space coords, approximate the curve length
                                //let num_points = 10;
                                // use the height of the curve for now to determine the number of splits to form lines
                                let curve_height = last_point
                                    .1
                                    .max(control_point.1)
                                    .max(new_last_point.1)
                                    .max(control_point2.1)
                                    - last_point
                                        .1
                                        .min(control_point.1)
                                        .min(new_last_point.1)
                                        .min(control_point2.1);
                                let num_points = (curve_height).ceil() as u32;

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
                    /*if start_point != last_point {
                        lines.push([last_point.0, last_point.1, start_point.0, start_point.1]);
                    }*/
                }

                let num_lines = lines.len() as u32;

                //manually calculate the cipher_end since the metrics seem messed up
                /*
                let Some(first_line) = lines.first() else {
                    continue;
                };

                let mut cipher_end = first_line[0].max(first_line[2]);

                for line in lines.iter().skip(1) {
                    cipher_end = cipher_end.max(line[0]).max(line[2]);
                }
                */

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
