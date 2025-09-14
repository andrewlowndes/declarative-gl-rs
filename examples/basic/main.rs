use declarative_gl::*;
use std::sync::{Arc, RwLock};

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
                    const vec2 verts[3] = vec2[3](
                        vec2(0.5f, 1.0f),
                        vec2(0.0f, 0.0f),
                        vec2(1.0f, 0.0f)
                    );
                    out vec2 vert;
                    void main() {
                        vert = verts[gl_VertexID];
                        gl_Position = vec4(vert - 0.5, 0.0, 1.0);
                    }"#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"#version 430 core
                    precision mediump float;
                    in vec2 vert;
                    out vec4 color;
                    void main() {
                        color = vec4(vert, 0.5, 1.0);
                    }"#
                        .to_string(),
                    },
                    ..Default::default()
                },
            )?;

            let rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![
                    Command::Clear(Clear::new(
                        Arc::clone(&gl),
                        CreateClear {
                            color_attachments: Some(vec![ClearColor {
                                draw_buffer: 0,
                                color: Some(Box::new(vec![0.1, 0.2, 0.3, 1.0])),
                            }]),
                            ..Default::default()
                        },
                    )),
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            count: 3,
                            program: Some(Box::new(shader)),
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
