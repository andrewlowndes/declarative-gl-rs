use declarative_gl::*;
use image::ImageReader;
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, RwLock},
};

fn main() -> Result<(), BoxedError> {
    let i_resolution = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0, 0.0])));
    let i_mouse = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0, 0.0, 0.0, 0.0])));

    let window_width = Arc::new(RwLock::new(0));
    let window_height = Arc::new(RwLock::new(0));

    let window_width_update = Arc::clone(&window_width);
    let window_height_update = Arc::clone(&window_height);

    let mouse_previously_down = RwLock::new(false);

    example(
        |ExampleContext {
             gl, window_size, ..
         }| {
            *window_width.write().unwrap() = window_size.0;
            *window_height.write().unwrap() = window_size.1;

            dbg!(window_size);

            let shader = Shader::new(Arc::clone(&gl), CreateShader {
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
                "#.to_string(),
            },
            fragment_shader: ShaderStage {
                source: r#"#version 410 core
                precision highp float;

                uniform vec2 iResolution;
                uniform vec4 iMouse;
                uniform sampler2D iChannel0;

                out vec4 fragColor;

                void mainImage(out vec4 O, vec2 U);

                void main() {
                    vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                    mainImage(color, gl_FragCoord.xy);
                    fragColor = color;
                }

                const float NUM_PLEATS = 20.0;
                const float MAX_SHADOW = 0.3;
                const float PLEAT_HEIGHT = 4.0; // pixel wave amplitude
                const float GRAB_AMOUNT = 0.5;

                const float TAU = 6.2831852;

                void mainImage( out vec4 fragColor, in vec2 fragCoord )
                {
                    vec2 uv = fragCoord/iResolution.xy;
                    
                    vec2 grabPos = iMouse.xy / iResolution.xy;
                    
                    //move left and right
                    uv.x = (uv.x - grabPos.x) / (1.0 - grabPos.x);
                    
                    //grab distance offset
                    uv.x += abs(uv.y - grabPos.y) * (1.0 - uv.x) * GRAB_AMOUNT * grabPos.x;
                    
                    //pleats
                    float pleatZ = (cos(uv.x * TAU * NUM_PLEATS) + 1.0) / 2.0;
                    
                    //pleat position offset
                    uv.y += pleatZ * PLEAT_HEIGHT * grabPos.x / iResolution.y;
                    
                    //no texture hit
                    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) {
                        fragColor = vec4(vec3(0.0), 1.0);
                        return;
                    }
                    
                    //pleat shadow
                    vec3 shadow = vec3(pleatZ * MAX_SHADOW * clamp(grabPos.x * 2.0, 0.0, 1.0));
                    shadow = mix(shadow, vec3(MAX_SHADOW), grabPos.x); //fade to solid colour to hide aliasing

                    fragColor = texture(iChannel0, uv) - vec4(shadow, 0.0);
                }
                "#.to_string()
            },
            ..Default::default()
        })?;

            let example_dir = Path::new(file!())
                .parent()
                .ok_or("Could not find example dir")?;

            let img = ImageReader::open(example_dir.join("texture.jpg"))?
                .decode()?
                .flipv();

            let texture = Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgb,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(img.width())),
                                    height: Some(Box::new(img.height())),
                                    source: Some(TextureSource::TypedArray(img.into_bytes())),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                    }),
                    generate_mipmap: Some(MipmapHint::Nicest),
                    ..Default::default()
                },
            )?;

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![Command::Draw(Box::new(Draw::new(
                    Arc::clone(&gl),
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(shader)),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_resolution))),
                                }),
                            ),
                            (
                                "iMouse".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_mouse))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(texture)),
                                    sampler: Sampler {
                                        min_filter: SamplerMinFilter::LinearMipmapLinear,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::Repeat,
                                        wrap_s: SamplerWrap::Repeat,
                                        wrap_t: SamplerWrap::Repeat,
                                        ..Default::default()
                                    },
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
                )?))],
            );

            Ok(rendering_loop)
        },
        |ExampleContext {
             window_size,
             mouse_pos,
             mouse_down,
             ..
         }| {
            *window_width_update.write().unwrap() = window_size.0;
            *window_height_update.write().unwrap() = window_size.1;

            let mut i_resolution_raw = i_resolution.write().unwrap();
            let i_resolution_value = i_resolution_raw
                .as_mut_float32()
                .ok_or("iResolution should be a float")?;
            i_resolution_value[0] = window_size.0 as f32;
            i_resolution_value[1] = window_size.1 as f32;

            // update the iResolution and iMouse based on the latest values
            if mouse_down {
                let mut i_mouse_pos_raw = i_mouse.write().unwrap();
                let i_mouse_pos_value = i_mouse_pos_raw
                    .as_mut_float32()
                    .ok_or("iResolution should be a float")?;
                i_mouse_pos_value[0] = mouse_pos.0 as f32;
                i_mouse_pos_value[1] = mouse_pos.1 as f32;

                if !*mouse_previously_down.read().unwrap() {
                    i_mouse_pos_value[2] = mouse_pos.0 as f32;
                    i_mouse_pos_value[3] = mouse_pos.1 as f32;
                }

                *mouse_previously_down.write().unwrap() = true;
            } else {
                *mouse_previously_down.write().unwrap() = false;
            }

            Ok(())
        },
    )?;

    Ok(())
}
