use declarative_gl::*;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

fn main() -> Result<(), BoxedError> {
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

            let shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 430 core

                in vec2 pos;

                void main() {
                    gl_Position = vec4(pos, 0.0, 1.0);
                }
                "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"#version 430 core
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
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 430 core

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
                        source: r#"#version 430 core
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

            let pos_len = pos.len();

            let pos_buffer = Buffer::new(
                Arc::clone(&gl),
                CreateBuffer {
                    usage: BufferUsage::StaticDraw,
                    source: Some(Box::new(LocalArray::Float32(pos))),
                    ..Default::default()
                },
            )?;

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![
                    Command::Clear(Clear::new(
                        Arc::clone(&gl),
                        CreateClear {
                            color_attachments: Some(vec![ClearColor {
                                draw_buffer: 0,
                                color: Some(Box::new(vec![0.0, 0.0, 0.0, 0.0])),
                            }]),
                            clear_depth_stencil: Some(Box::new((0.0, 128))),
                            ..Default::default()
                        },
                    )),
                    // render our shapes to the stencil buffer only
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            mode: DrawMode::Triangles,
                            count: (pos_len / 2) as u32,
                            program: Some(Box::new(shader)),
                            attributes: HashMap::from([(
                                "pos".to_string(),
                                AttributeBinding {
                                    buffer: Some(Box::new(pos_buffer)),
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
                            rasterize: Some(DrawRasterize {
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
                    )?)),
                    // fill the whole screen with a solid color but perform a stencil test so only the triangle excluding the backfaces are rendered
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            mode: DrawMode::Triangles,
                            count: 3,
                            program: Some(Box::new(fullscreen_shader)),
                            rasterize: Some(DrawRasterize {
                                viewport: Viewport {
                                    x: Some(Box::new(0)),
                                    y: Some(Box::new(0)),
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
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
                    )?)),
                ],
            );

            Ok(rendering_loop)
        },
        |ExampleContext { window_size, .. }| {
            *window_width_update.write().unwrap() = window_size.0;
            *window_height_update.write().unwrap() = window_size.1;

            Ok(())
        },
    )?;

    Ok(())
}
