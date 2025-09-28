use declarative_gl::*;
use std::collections::HashMap;
use usvg::tiny_skia_path::{PathSegment, Point};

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

struct PathResource {
    lines_buffer: Buffer,
    num_lines: u32,
    bindings: Bindings,
    fill: LocalArray,
    aabb_right: LocalArray,
    winding: LocalArray,
}

impl PathResource {
    fn delete(&mut self, gl: &glow::Context) {
        self.lines_buffer.delete(gl);
        self.bindings.delete(gl);
    }
}

struct Resources {
    framebuffer: Framebuffer,
    shader: Shader,
    paths: Vec<PathResource>,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer.delete(gl);
        self.shader.delete(gl);

        for path in &mut self.paths {
            path.delete(gl);
        }
    }
}

#[derive(Default)]
struct Demo {
    resources: Option<Resources>,
}

impl Demo {
    fn create_path_resource(
        gl: &glow::Context,
        shader: &Shader,
        path: &usvg::Path,
    ) -> Result<Option<PathResource>, BoxedError> {
        // skip drawing if not visible
        if !path.is_visible() {
            return Ok(None);
        }

        // just handle fill for now
        let Some(fill) = path.fill() else {
            return Ok(None);
        };

        // only support solid fill color for now
        let usvg::Paint::Color(fill_color) = fill.paint() else {
            return Ok(None);
        };

        // formulate lines from the segments
        let mut first_point: Option<Point> = None;
        let mut last_point: Option<Point> = None;

        let mut lines = Vec::new();

        for segment in path.data().segments() {
            match segment {
                PathSegment::MoveTo(point) => {
                    if first_point.is_none() {
                        first_point = Some(point.clone());
                    }

                    last_point = Some(point);
                }
                PathSegment::LineTo(point) => {
                    let Some(from_point) = last_point.as_mut() else {
                        break;
                    };

                    lines.push([from_point.x, from_point.y, point.x, point.y]);
                    last_point = Some(point);
                }
                PathSegment::QuadTo(point, point1) => {
                    let Some(from_point) = last_point.as_mut() else {
                        break;
                    };

                    let curve = [
                        from_point.x,
                        from_point.y,
                        point.x,
                        point.y,
                        point1.x,
                        point1.y,
                    ];

                    // TOOD: project into screen space coords, approximate the curve length
                    //let num_points = 10;
                    // use the height of the curve for now to determine the number of splits to form lines
                    let curve_height = from_point.y.max(point.y).max(point1.y)
                        - from_point.y.min(point.y).min(point1.y);
                    let num_points = ((curve_height).ceil() as u32).max(2);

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

                    last_point = Some(point1);
                }
                PathSegment::CubicTo(point, point1, point2) => {
                    let Some(from_point) = last_point.as_mut() else {
                        break;
                    };

                    let curve = [
                        from_point.x,
                        from_point.y,
                        point.x,
                        point.y,
                        point1.x,
                        point1.y,
                        point2.x,
                        point2.y,
                    ];

                    // TOOD: project into screen space coords, approximate the curve length
                    //let num_points = 10;
                    // use the height of the curve for now to determine the number of splits to form lines
                    let curve_height = from_point.y.max(point.y).max(point1.y).max(point2.y)
                        - from_point.y.min(point.y).min(point1.y).min(point2.y);

                    let num_points = ((curve_height).ceil() as u32).max(2);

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

                    last_point = Some(point2);
                }
                PathSegment::Close => {
                    let Some(from_point) = last_point.as_mut() else {
                        break;
                    };

                    let Some(to_point) = first_point.as_mut() else {
                        break;
                    };

                    lines.push([from_point.x, from_point.y, to_point.x, to_point.y]);
                }
            }
        }

        let num_lines = lines.len() as u32;

        let line_aabb = path.abs_bounding_box();

        let aabb_left = line_aabb.left();
        let aabb_right = line_aabb.right();

        // we need to know the winding of the shape atm since we write the whole shape directly to the framebuffer in one draw call during blending
        // so find an 'outer' vertical line (non-zero height) and then check the orientation (is it going up or down)
        let Some(outside_line) = lines
            .iter()
            .find(|line| line[0] == aabb_left || line[2] == aabb_left && line[1] != line[3])
        else {
            Err("Unable to determine SVG shape winding")?
        };

        let winding = if outside_line[3] > outside_line[1] {
            1
        } else {
            -1
        };

        let lines_buffer = Buffer::new(
            gl,
            CreateBuffer {
                source: BufferSource::LocalArray(&LocalArray::Float32(
                    lines.into_iter().flatten().collect::<Vec<_>>(),
                )),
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

        let fill = LocalArray::Float32(Vec::from([
            fill_color.red as f32 / 255.0,
            fill_color.green as f32 / 255.0,
            fill_color.blue as f32 / 255.0,
            1.0,
        ]));

        Ok(Some(PathResource {
            lines_buffer,
            num_lines,
            fill,
            bindings,
            aabb_right: LocalArray::Float32(Vec::from([aabb_right])),
            winding: LocalArray::Int32(Vec::from([winding])),
        }))
    }

    fn create_group_resources(
        gl: &glow::Context,
        shader: &Shader,
        group: &usvg::Group,
    ) -> Result<Vec<PathResource>, BoxedError> {
        let mut path_resources = Vec::new();

        for child_node in group.children() {
            match child_node {
                usvg::Node::Group(group) => {
                    // need a recursive structure (requires a struct with access to the props)
                    let mut new_path_resources = Self::create_group_resources(gl, shader, group)?;
                    path_resources.append(&mut new_path_resources);
                }
                usvg::Node::Path(path) => {
                    if let Some(path_resource) = Self::create_path_resource(gl, shader, path)? {
                        path_resources.push(path_resource);
                    }
                }
                usvg::Node::Image(_) => todo!(),
                usvg::Node::Text(_) => todo!(),
            }
        }

        Ok(path_resources)
    }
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

        let svg_str = include_str!("./example.svg");
        let svg = usvg::Tree::from_str(svg_str, &usvg::Options::default())?;

        // go through all of the svg paths and create resources to render them
        // note: to support clip paths / patterns and masks we should do more than this
        let paths = Self::create_group_resources(gl, &shader, svg.root())?;

        self.resources = Some(Resources {
            shader,
            framebuffer,
            paths,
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
                    internal_format: RenderbufferColorInternalFormat::Rgba32f,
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
        // TODO: alpha blending
        for path in &resources.paths {
            path.bindings.draw(
                gl,
                Draw {
                    mode: DrawMode::TriangleStrip,
                    count: 4,
                    shader: Some(&resources.shader),
                    instance_count: Some(path.num_lines),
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
                            "max_width".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &path.aabb_right,
                            }),
                        ),
                        (
                            "winding".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &path.winding,
                            }),
                        ),
                        (
                            "fill_color".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray { value: &path.fill }),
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
                            ..Default::default()
                        }]),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )?;
        }

        // blit upside down since the svg coords are from the top left
        resources.framebuffer.blit(
            gl,
            &DEFAULT_FRAMEBUFFER,
            Blit {
                read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                draw_buffers: Vec::from([DrawBuffer::Back]),
                src_x0: Some(0),
                src_y0: Some(ctx.viewport.height as i32),
                src_x1: Some(ctx.viewport.width as i32),
                src_y1: Some(0),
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
