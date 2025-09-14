use declarative_gl::*;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

fn main() -> Result<(), BoxedError> {
    let i_resolution = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0, 0.0])));

    let window_width = Arc::new(RwLock::new(0));
    let window_height = Arc::new(RwLock::new(0));

    let window_width_update = Arc::clone(&window_width);
    let window_height_update = Arc::clone(&window_height);

    example(
        |ExampleContext {
             gl, window_size, ..
         }| {
            *window_width.write().unwrap() = window_size.0;
            *window_height.write().unwrap() = window_size.1;

            let framebuffer = Arc::new(RwLock::new(Framebuffer::new(
                Arc::clone(&gl),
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
                    ..Default::default()
                },
            )?));

            let lines = &[
                [0.74120, -0.01030, 0.71340, 0.05570],
                [0.38820, -0.12890, 0.41110, -0.19780],
                [1.40040, -0.28080, 1.18990, -0.28080],
                [1.18990, -0.28080, 1.18990, -0.36470],
                [1.18990, -0.36470, 1.49320, -0.36520],
                [1.49320, -0.36520, 1.49320, -0.09960],
                [1.48240, -0.51560, 1.39700, -0.49220],
                [1.40040, -0.14750, 1.40040, -0.28080],
            ];

            let num_lines = lines.len() as u32;

            let lines_array =
                LocalArray::Float32(lines.iter().flatten().cloned().collect::<Vec<_>>());

            let lines_buffer = Arc::new(Buffer::new(
                Arc::clone(&gl),
                CreateBuffer {
                    source: Some(Box::new(lines_array)),
                    usage: BufferUsage::DynamicDraw,
                    ..Default::default()
                },
            )?);

            let quadratic_curves = [
                [0.61960, -0.07670, 0.68550, -0.03130, 0.74120, -0.01030],
                [0.71340, 0.05570, 0.63620, 0.02780, 0.55960, -0.03220],
                [0.55960, -0.03220, 0.48000, 0.01220, 0.38380, 0.01220],
                [0.38380, 0.01220, 0.28660, 0.01220, 0.20750, -0.03470],
                [0.20750, -0.03470, 0.12840, -0.08150, 0.08570, -0.16650],
                [0.08570, -0.16650, 0.04300, -0.25150, 0.04300, -0.35790],
                [0.04300, -0.35790, 0.04300, -0.46390, 0.08590, -0.55080],
                [0.08590, -0.55080, 0.12890, -0.63770, 0.20830, -0.68310],
                [0.20830, -0.68310, 0.28760, -0.72850, 0.38570, -0.72850],
                [0.38570, -0.72850, 0.48490, -0.72850, 0.56450, -0.68140],
                [0.56450, -0.68140, 0.64400, -0.63430, 0.68580, -0.54960],
                [0.68580, -0.54960, 0.72750, -0.46480, 0.72750, -0.35840],
                [0.72750, -0.35840, 0.72750, -0.27000, 0.70070, -0.19950],
                [0.70070, -0.19950, 0.67380, -0.12890, 0.61960, -0.07670],
                [0.41110, -0.19780, 0.49320, -0.17480, 0.54640, -0.12940],
                [0.54640, -0.12940, 0.62990, -0.20560, 0.62990, -0.35840],
                [0.62990, -0.35840, 0.62990, -0.44530, 0.60030, -0.51030],
                [0.60030, -0.51030, 0.57080, -0.57520, 0.51390, -0.61110],
                [0.51390, -0.61110, 0.45700, -0.64700, 0.38620, -0.64700],
                [0.38620, -0.64700, 0.28030, -0.64700, 0.21040, -0.57450],
                [0.21040, -0.57450, 0.14060, -0.50200, 0.14060, -0.35790],
                [0.14060, -0.35790, 0.14060, -0.21830, 0.20970, -0.14360],
                [0.20970, -0.14360, 0.27880, -0.06880, 0.38620, -0.06880],
                [0.38620, -0.06880, 0.43700, -0.06880, 0.48190, -0.08790],
                [0.48190, -0.08790, 0.43750, -0.11670, 0.38820, -0.12890],
                [1.49320, -0.09960, 1.42330, -0.04390, 1.34910, -0.01590],
                [1.34910, -0.01590, 1.27490, 0.01220, 1.19680, 0.01220],
                [1.19680, 0.01220, 1.09130, 0.01220, 1.00510, -0.03300],
                [1.00510, -0.03300, 0.91890, -0.07810, 0.87500, -0.16360],
                [0.87500, -0.16360, 0.83110, -0.24900, 0.83110, -0.35450],
                [0.83110, -0.35450, 0.83110, -0.45900, 0.87480, -0.54960],
                [0.87480, -0.54960, 0.91850, -0.64010, 1.00050, -0.68410],
                [1.00050, -0.68410, 1.08250, -0.72800, 1.18950, -0.72800],
                [1.18950, -0.72800, 1.26710, -0.72800, 1.32980, -0.70290],
                [1.32980, -0.70290, 1.39260, -0.67770, 1.42820, -0.63280],
                [1.42820, -0.63280, 1.46390, -0.58790, 1.48240, -0.51560],
                [1.39700, -0.49220, 1.38090, -0.54690, 1.35690, -0.57810],
                [1.35690, -0.57810, 1.33300, -0.60940, 1.28860, -0.62820],
                [1.28860, -0.62820, 1.24410, -0.64700, 1.18990, -0.64700],
                [1.18990, -0.64700, 1.12500, -0.64700, 1.07760, -0.62720],
                [1.07760, -0.62720, 1.03030, -0.60740, 1.00120, -0.57520],
                [1.00120, -0.57520, 0.97220, -0.54300, 0.95610, -0.50440],
                [0.95610, -0.50440, 0.92870, -0.43800, 0.92870, -0.36040],
                [0.92870, -0.36040, 0.92870, -0.26460, 0.96170, -0.20020],
                [0.96170, -0.20020, 0.99460, -0.13570, 1.05760, -0.10450],
                [1.05760, -0.10450, 1.12060, -0.07320, 1.19140, -0.07320],
                [1.19140, -0.07320, 1.25290, -0.07320, 1.31150, -0.09690],
                [1.31150, -0.09690, 1.37010, -0.12060, 1.40040, -0.14750],
            ];

            let fill_shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 410 core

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
                        source: r#"#version 410 core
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

            let line_shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 410 core

                        uniform mat4 transform;

                        in vec4 line;

                        void main() {
                            vec4 pos;

                            switch (gl_VertexID) {
                                case 0:
                                    pos = transform * vec4(line.xy, 0.0, 1.0);
                                    pos.x = 1.0;
                                    break;
                                case 1:
                                    pos = transform * vec4(line.xy, 0.0, 1.0);
                                    break;
                                case 2:
                                    pos = transform * vec4(line.zw, 0.0, 1.0);
                                    pos.x = 1.0;
                                    break;
                                case 3:
                                    pos = transform * vec4(line.zw, 0.0, 1.0);
                                    break;
                            }

                            gl_Position = pos;
                        }
                        "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"#version 410 core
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

            let quadratic_shader = Arc::new(Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 410 core

                        // the curve is passed through as a uniform
                        uniform vec2 curve[3];
                        uniform vec2 iResolution;
                        uniform int numPoints;
                        uniform mat4 transform;

                        vec2 quadratic_bezier(vec2 a, vec2 b, vec2 c, float t) {
                            return mix(mix(a, b, t), mix(b, c, t), t);
                        }

                        void main() {            
                            // if odd just lookup the curve position and use it directly
                            vec4 pos;
                            
                            if (gl_VertexID % 2 == 1) {
                                pos = transform * vec4(quadratic_bezier(curve[0], curve[1], curve[2], (float(gl_VertexID - 1) / 2.0) / float(numPoints - 1)), 0.0, 1.0);
                            } else {
                                pos = transform * vec4(quadratic_bezier(curve[0], curve[1], curve[2], (float(gl_VertexID) / 2.0) / float(numPoints - 1)), 0.0, 1.0);
                                
                                // TODO: pass in aabb for the current shape so we can trim the right side as we don't need to render outside the shape
                                pos.x = 1.0;
                            }

                            gl_Position = pos;
                        }
                        "#.to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"#version 410 core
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
            )?);

            let frag_shader_code = r#"#version 410 core
                precision highp float;

                uniform vec2 iResolution;

                flat in vec4 fragLine;

                out vec4 fragColor;

                const float PI = 3.14159265359;

                float det2(in vec2 p1, in vec2 p2) {
                    return (p1.x * p2.y) - (p1.y * p2.x);
                }

                // calculates the percentage coverage that a line divides a circle
                // https://www.desmos.com/calculator/9st1xn5kla
                float coverageOfCircle(in vec2 pos, in vec2 a, in vec2 b, in float radius) {
                    vec2 dir = b - a;
                    vec2 dirToCircle = pos - a;
                    float radiusSquared = radius * radius;

                    vec2 closestPointOnLine = ((dot(dirToCircle, dir) / dot(dir, dir)) * dir) + a;
                    float segmentHeight = max(0.0, radius - distance(closestPointOnLine, pos) * sign(det2(dir, dirToCircle)));
                    float sectorHeight = radius - segmentHeight;
                    float segmentArea = radiusSquared * acos(max(-1.0, 1.0 - segmentHeight / radius)) - sectorHeight*sqrt(max(0.0, radiusSquared - sectorHeight*sectorHeight));
                    
                    return segmentArea / (PI * radiusSquared);
                }

                void main() {
                    float coverage = coverageOfCircle(gl_FragCoord.xy, fragLine.xy, fragLine.zw, 0.5);

                    fragColor = vec4(coverage, 0.0, 0.0, 1.0);
                }
            "#;

            let line_edge_shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 410 core

                        uniform mat4 transform;
                        uniform vec2 iResolution;

                        in vec4 line;
                        
                        flat out vec4 fragLine;

                        vec2 screenSpaceToFragCoord(vec2 a) {
                            return ((a + 1.0) / 2.0) * iResolution.xy;
                        }

                        void main() {
                            vec4 firstPoint = transform * vec4(line.xy, 0.0, 1.0);
                            vec4 secondPoint = transform * vec4(line.zw, 0.0, 1.0);

                            fragLine = vec4(
                                screenSpaceToFragCoord(firstPoint.xy),
                                screenSpaceToFragCoord(secondPoint.xy)
                            );

                            if (gl_VertexID == 0) {
                                gl_Position = firstPoint;
                            } else {
                                gl_Position = secondPoint;
                            }
                        }
                        "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: frag_shader_code.to_string(),
                    },
                    ..Default::default()
                },
            )?;

            let quadratic_edge_shader = Arc::new(Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 410 core

                         // the curve is passed through as a uniform
                        uniform vec2 curve[3];
                        uniform vec2 iResolution;
                        uniform int numPoints;
                        uniform mat4 transform;

                        flat out vec4 fragLine;

                        vec2 quadratic_bezier(vec2 a, vec2 b, vec2 c, float t) {
                            return mix(mix(a, b, t), mix(b, c, t), t);
                        }

                        vec2 screenSpaceToFragCoord(vec2 a) {
                            return ((a + 1.0) / 2.0) * iResolution.xy;
                        }

                        void main() {            
                            vec4 pos = transform * vec4(quadratic_bezier(curve[0], curve[1], curve[2], float(gl_VertexID) / float(numPoints - 1)), 0.0, 1.0);
                            
                            // use the next vertex as the line endpoint so we can estimate the coverage
                            vec4 prevPos = transform * vec4(quadratic_bezier(curve[0], curve[1], curve[2], float(gl_VertexID + 1) / float(numPoints - 1)), 0.0, 1.0);

                            fragLine = vec4(screenSpaceToFragCoord(pos.xy), screenSpaceToFragCoord(prevPos.xy));

                            gl_Position = pos;
                        }
                        "#.to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: frag_shader_code.to_string(),
                    },
                    ..Default::default()
                },
            )?);

            let scale = 0.6;
            let transform = Arc::new(LocalArray::Float32(vec![
                scale, 0.0, 0.0, 0.0, 0.0, -scale, 0.0, 0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, 0.0,
                1.0,
            ]));

            let mut commands = vec![];

            // to fill the shape we create triangle mesh for each line and curve to the edge of the shape
            // and use the stencil buffer to accumulate the winding value for each fragment
            // this will be limited to 128 layers tho I doubt this is applicable to any vectors in practice
            // using the stencil buffer means all of the shapes can be drawn at the same time (to the depth buffer)
            commands.push(Command::Clear(Clear::new(
                Arc::clone(&gl),
                CreateClear {
                    framebuffer: Some(Box::new(framebuffer.clone())),
                    color_attachments: Some(vec![ClearColor {
                        draw_buffer: 0,
                        color: Some(Box::new(vec![0.0, 0.0, 0.0, 1.0])),
                    }]),
                    clear_depth_stencil: Some(Box::new((0.0, 128))),
                    ..Default::default()
                },
            )));

            // draw all of the lines in one command since the number of vertices is fixed for each line
            commands.push(Command::Draw(Box::new(Draw::new(
                Arc::clone(&gl),
                CreateDraw {
                    mode: DrawMode::TriangleStrip,
                    count: 4,
                    program: Some(Box::new(line_shader)),
                    instance_count: Some(num_lines),
                    uniforms: HashMap::from([(
                        "transform".to_string(),
                        UniformBinding::Matrix(UniformMatrix {
                            value: Some(Box::new(transform.clone())),
                            transpose: false,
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
                    Arc::clone(&gl),
                    CreateDraw {
                        mode: DrawMode::TriangleStrip,
                        count: num_points * 2,
                        program: Some(Box::new(quadratic_shader.clone())),
                        uniforms: HashMap::from([
                            (
                                "transform".to_string(),
                                UniformBinding::Matrix(UniformMatrix {
                                    value: Some(Box::new(transform.clone())),
                                    transpose: false,
                                }),
                            ),
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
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
                                    value: Some(Box::new(LocalArray::Float32(Vec::from(curve)))),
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

            // fill the whole screen with a solid color but perform a stencil test so only the triangle excluding the backfaces are rendered
            commands.push(Command::Draw(Box::new(Draw::new(
                Arc::clone(&gl),
                CreateDraw {
                    mode: DrawMode::Triangles,
                    count: 3,
                    program: Some(Box::new(fill_shader)),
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

            // we can override the edge values by computing the coverage of the shape at each edge fragment
            // we can compute these by calculating the coverage of the shape within each pixel
            // for now this is estimated by assuming the line covers the whole pixel and only a single line goes through a pixel (not correct for small text or shape edges)

            commands.push(Command::Draw(Box::new(Draw::new(
                Arc::clone(&gl),
                CreateDraw {
                    mode: DrawMode::Lines,
                    count: 2,
                    program: Some(Box::new(line_edge_shader)),
                    instance_count: Some(num_lines),
                    uniforms: HashMap::from([
                        (
                            "transform".to_string(),
                            UniformBinding::Matrix(UniformMatrix {
                                value: Some(Box::new(transform.clone())),
                                transpose: false,
                            }),
                        ),
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(Arc::clone(&i_resolution))),
                            }),
                        ),
                    ]),
                    attributes: HashMap::from([(
                        "line".to_string(),
                        AttributeBinding {
                            buffer: Some(Box::new(lines_buffer)),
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
                    Arc::clone(&gl),
                    CreateDraw {
                        mode: DrawMode::LineStrip,
                        count: num_points,
                        program: Some(Box::new(quadratic_edge_shader.clone())),
                        uniforms: HashMap::from([
                            (
                                "transform".to_string(),
                                UniformBinding::Matrix(UniformMatrix {
                                    value: Some(Box::new(transform.clone())),
                                    transpose: false,
                                }),
                            ),
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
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
                                    value: Some(Box::new(LocalArray::Float32(Vec::from(curve)))),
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
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)));
            }

            // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
            commands.push(Command::Copy(Copy::BlitFramebuffer(BlitFramebuffer::new(
                Arc::clone(&gl),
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
            let rendering_loop = RenderingLoop::new(Arc::clone(&gl), commands);

            Ok(rendering_loop)
        },
        |ExampleContext { window_size, .. }| {
            *window_width_update.write().unwrap() = window_size.0;
            *window_height_update.write().unwrap() = window_size.1;

            let mut i_resolution_raw = i_resolution.write().unwrap();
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
