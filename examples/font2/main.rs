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

struct Resources {
    framebuffer: Framebuffer,
    shader: Shader,
    bindings: Bindings,
    lines_buffer: Buffer,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer.delete(gl);
        self.shader.delete(gl);
        self.bindings.delete(gl);
        self.lines_buffer.delete(gl);
    }
}

#[derive(Default)]
struct Demo {
    num_lines: u32,
    resources: Option<Resources>,
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let framebuffer = Framebuffer::new(gl, CreateFramebuffer::default())?;

        let shader = Shader::new(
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

        let example_dir = std::path::Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        let library = freetype::Library::init()?;
        let face = library.new_face(
            example_dir.join("../shared/assets/open-sans.regular.ttf"),
            0,
        )?;

        let em_size = face.em_size() as f32;

        let chars = "This is an example of rendering text with subpixel precision by computing the analytical coverage :D";
        let mut x_start = 0.0;

        let mut lines = Vec::new();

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

            // the glyph metrics seem to be trash
            let font_size = 40.0;
            let scale = font_size / em_size;
            let x_offset = x_start * scale;
            let y_offset = font_size;
            //let cipher_end =
            //    (x_start + metrics.horiBearingX as f32 + metrics.width as f32) * scale;
            x_start += metrics.horiAdvance as f32;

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
        }

        self.num_lines = lines.len() as u32;

        let lines_array = LocalArray::Float32(lines.into_iter().flatten().collect::<Vec<_>>());

        let lines_buffer = Buffer::new(
            gl,
            CreateBuffer {
                source: BufferSource::LocalArray(&lines_array),
                usage: BufferUsage::StaticDraw,
                ..Default::default()
            },
        )?;

        let bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&shader),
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
            shader,
            bindings,
            framebuffer,
            lines_buffer,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        resources.framebuffer.update(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Renderbuffer(RenderbufferColor {
                    internal_format: RenderbufferColorInternalFormat::R16f,
                })],
                width: Some(ctx.viewport.width),
                height: Some(ctx.viewport.height),
                ..Default::default()
            },
        )?;

        // to fill the shape we create triangle mesh for each line making up the edge of the shape
        // and use the stencil buffer to accumulate the winding value for each fragment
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

        // draw all of the lines in one command since the number of vertices is fixed for each line
        resources.bindings.draw(
            gl,
            Draw {
                mode: DrawMode::TriangleStrip,
                count: 4,
                shader: Some(&resources.shader),
                instance_count: Some(self.num_lines),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &LocalArray::Float32(vec![
                                ctx.viewport.width as f32,
                                ctx.viewport.height as f32,
                            ]),
                        }),
                    ),
                    (
                        "cipher_end".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &LocalArray::Float32(Vec::from([ctx.viewport.width as f32])),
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
                        draw: true,
                        blend: Some(Blend {
                            equation: BlendEquation::FuncAdd,
                            func: BlendFunction {
                                src: BlendFactor::One,
                                dst: BlendFactor::One,
                            },
                            ..Default::default()
                        }),
                        mask: Some(ColorMask {
                            red: true,
                            green: false,
                            blue: false,
                            alpha: false,
                        }),
                        ..Default::default()
                    }]),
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
