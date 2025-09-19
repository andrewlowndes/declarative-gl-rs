use declarative_gl::*;
use egui::mutex::Mutex;
use std::collections::HashMap;

fn main() -> Result<(), BoxedError> {
    let i_resolution = dynamic(LocalArray::Float32(vec![0.0, 0.0]));
    let i_frame_res = dynamic(LocalArray::Float32(vec![0.0, 0.0]));
    let i_mouse = dynamic(LocalArray::Float32(vec![0.0, 0.0, 0.0, 0.0]));

    let window_width = dynamic(0);
    let window_height = dynamic(0);
    let framebuffer_width = dynamic(0);
    let framebuffer_height = dynamic(0);

    let i_resolution_update = i_resolution.clone();
    let i_frame_res_update = i_frame_res.clone();
    let i_mouse_update = i_mouse.clone();
    let window_width_update = window_width.clone();
    let window_height_update = window_height.clone();
    let framebuffer_width_update = framebuffer_width.clone();
    let framebuffer_height_update = framebuffer_height.clone();

    let mouse_previously_down = Mutex::new(false);

    let scale = 0.01;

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
                    width: Some(Box::new(framebuffer_width.clone())),
                    height: Some(Box::new(framebuffer_height.clone())),
                    ..Default::default()
                },
            )?;

            let lines = &[[0.3, 0.3, 0.5, 0.7]];

            let num_lines = lines.len() as u32;

            let lines_array =
                LocalArray::Float32(lines.iter().flatten().cloned().collect::<Vec<_>>());

            let lines_buffer = resources.new_buffer(
                gl,
                CreateBuffer {
                    source: Some(Box::new(lines_array)),
                    usage: BufferUsage::DynamicDraw,
                    ..Default::default()
                },
            )?;

            let line_edge_shader = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"

                        uniform vec2 iResolution;
                        uniform vec2 iFrameRes;
                        uniform vec4 iMouse;

                        in vec4 line;

                        vec2 linearToScreen(in vec2 pos) {
                            return (pos * 2.0) - 1.0;
                        }

                        void main() {
                            vec2 firstPoint = length(iMouse.zw) > 0.0 ? iMouse.zw / iResolution.xy : line.xy;
                            vec2 secondPoint = length(iMouse.xy) > 0.0 ? iMouse.xy / iResolution.xy : line.zw;

                            vec2 pixelSize = 1.0 / iFrameRes;
                            vec2 extra = pixelSize * 0.7072; // 0.707106781187; // sqrt(1/2) to cover diagonal

                            // extend each line across their direction enough to definitely cover a pixel
                            vec2 dir = normalize(secondPoint - firstPoint);

                            firstPoint += -dir * extra;
                            secondPoint += dir * extra;

                            vec2 norm = normalize(vec2(firstPoint.y - secondPoint.y, secondPoint.x - firstPoint.x));
                            vec2 offset = norm * extra;

                            vec2 pos;
                            switch (gl_VertexID) {
                                case 0:
                                    pos = firstPoint - offset;
                                    break;
                                case 1:
                                    pos = firstPoint + offset;
                                    break;
                                case 2:
                                    pos = secondPoint - offset;
                                    break;
                                case 3:
                                    pos = secondPoint + offset;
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

            let line_shader = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"
                        in vec4 line;
                        
                        uniform vec2 iResolution;
                        uniform vec4 iMouse;

                        vec2 linearToScreen(in vec2 pos) {
                            return (pos * 2.0) - 1.0;
                        }
                        
                        void main() {
                            vec2 firstPoint = length(iMouse.zw) > 0.0 ? iMouse.zw / iResolution.xy : line.xy;
                            vec2 secondPoint = length(iMouse.xy) > 0.0 ? iMouse.xy / iResolution.xy : line.zw;
                        
                            vec2 pos;
                        
                            if (gl_VertexID == 0) {
                                pos = firstPoint;
                            } else {
                                pos = secondPoint;
                            }
                            
                            gl_Position = vec4(linearToScreen(pos), 0.0, 1.0);
                        }
                        "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"
                            precision highp float;

                            uniform vec2 iResolution;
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

            commands.push(Command::Draw(Box::new(Draw::new(
                gl,
                CreateDraw {
                    mode: DrawMode::TriangleStrip,
                    count: 4,
                    program: Some(Box::new(line_edge_shader)),
                    instance_count: Some(num_lines),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_resolution.clone())),
                            }),
                        ),
                        (
                            "iFrameRes".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_frame_res.clone())),
                            }),
                        ),
                        (
                            "iMouse".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_mouse.clone())),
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
                            width: Some(Box::new(framebuffer_width.clone())),
                            height: Some(Box::new(framebuffer_height.clone())),
                        },
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )?)));

            // since we are using a frambuffer for demo purposes we can blit it straight to the default framebuffer
            commands.push(Command::Copy(Copy::BlitFramebuffer(BlitFramebuffer::new(
                CreateBlitFramebuffer {
                    read_framebuffer: Some(Box::new(framebuffer.clone())),
                    read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                    draw_buffers: vec![DrawBuffer::Back],
                    src_x0: Some(Box::new(0)),
                    src_y0: Some(Box::new(0)),
                    src_x1: Some(Box::new(framebuffer_width.clone())),
                    src_y1: Some(Box::new(framebuffer_height.clone())),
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

            // draw a line on top so we can see if what pixels go through
            commands.push(Command::Draw(Box::new(Draw::new(
                gl,
                CreateDraw {
                    mode: DrawMode::Lines,
                    count: 2,
                    program: Some(Box::new(line_shader)),
                    instance_count: Some(num_lines),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_resolution.clone())),
                            }),
                        ),
                        (
                            "iMouse".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_mouse.clone())),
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

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(commands);

            Ok((rendering_loop, resources))
        },
        |ExampleContext {
             window_size,
             mouse_pos,
             mouse_down,
             ..
         }| {
            *window_width_update.lock() = window_size.0;
            *window_height_update.lock() = window_size.1;

            let framebuffer_width = ((window_size.0 as f32) * scale) as u32;
            let framebuffer_height = ((window_size.0 as f32) * scale) as u32;

            *framebuffer_width_update.lock() = framebuffer_width;
            *framebuffer_height_update.lock() = framebuffer_height;

            let mut i_resolution_raw = i_resolution_update.lock();
            let i_resolution_value = i_resolution_raw
                .as_mut_float32()
                .ok_or("iResolution should be a float")?;
            i_resolution_value[0] = window_size.0 as f32;
            i_resolution_value[1] = window_size.1 as f32;

            let mut i_frame_res_raw = i_frame_res_update.lock();
            let i_frame_res_value = i_frame_res_raw
                .as_mut_float32()
                .ok_or("iFrameRes should be a float")?;
            i_frame_res_value[0] = framebuffer_width as f32;
            i_frame_res_value[1] = framebuffer_height as f32;

            // update the iResolution and iMouse based on the latest values
            if mouse_down {
                let mut i_mouse_pos_raw = i_mouse_update.lock();
                let i_mouse_pos_value = i_mouse_pos_raw
                    .as_mut_float32()
                    .ok_or("iMouse should be a float")?;
                i_mouse_pos_value[0] = mouse_pos.0 as f32;
                i_mouse_pos_value[1] = mouse_pos.1 as f32;

                if !*mouse_previously_down.lock() {
                    i_mouse_pos_value[2] = mouse_pos.0 as f32;
                    i_mouse_pos_value[3] = mouse_pos.1 as f32;
                }

                *mouse_previously_down.lock() = true;
            } else {
                *mouse_previously_down.lock() = false;
            }

            Ok(())
        },
    )?;

    Ok(())
}
