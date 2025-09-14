use declarative_gl::*;
use image::{DynamicImage, ImageReader};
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

            let shader = Shader::new(
                Arc::clone(gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 430 core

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
                        source: r#"#version 430 core
                precision highp float;

                uniform vec2 iResolution;
                uniform vec4 iMouse;
                uniform samplerCube iChannel0;

                out vec4 fragColor;

                void mainImage(out vec4 O, vec2 U);

                void main() {
                    vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                    mainImage(color, gl_FragCoord.xy);
                    fragColor = color;
                }

                const float PI = 3.14159;

                void mainImage( out vec4 fragColor, in vec2 fragCoord) {
                    float rotX = (iMouse.x / iResolution.x) * 2.0 * PI;
                    float rotY = (iMouse.y / iResolution.y) * PI;

                    vec2 uv = 2.5 * (fragCoord.xy - 0.5 * iResolution.xy) / iResolution.xx;

                    vec3 camO = vec3(cos(rotX), cos(rotY), sin(rotX));
                    vec3 camD = normalize(vec3(0)-camO);
                    vec3 camR = normalize(cross(camD, vec3(0, 1, 0)));
                    vec3 camU = cross(camR,camD);
                    
                    vec3 dir =  normalize(uv.x * camR + uv.y * camU + camD);
                    fragColor = texture(iChannel0, dir);
                }
                "#
                        .to_string(),
                    },
                    ..Default::default()
                },
            )?;

            let example_dir = Path::new(file!())
                .parent()
                .ok_or("Could not find example dir")?;

            let texture_dir = example_dir.join("textures");

            let load_img = |url| -> Result<DynamicImage, BoxedError> {
                Ok(ImageReader::open(texture_dir.join(url))?.decode()?)
            };

            let right_image = load_img("right.png")?;
            let left_image = load_img("left.png")?;
            let top_image = load_img("top.png")?;
            let bottom_image = load_img("bottom.png")?;
            let back_image = load_img("back.png")?;
            let front_image = load_img("front.png")?;

            let texture = Texture::new(
                Arc::clone(gl),
                CreateTexture {
                    ty: TextureType::TextureCubeMap(TextureCubeMap {
                        positive_x: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(right_image.width())),
                                    height: Some(Box::new(right_image.height())),
                                    source: Some(TextureSource::TypedArray(
                                        right_image.into_bytes(),
                                    )),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                        negative_x: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(left_image.width())),
                                    height: Some(Box::new(left_image.height())),
                                    source: Some(TextureSource::TypedArray(
                                        left_image.into_bytes(),
                                    )),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                        positive_y: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(top_image.width())),
                                    height: Some(Box::new(top_image.height())),
                                    source: Some(TextureSource::TypedArray(top_image.into_bytes())),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                        negative_y: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(bottom_image.width())),
                                    height: Some(Box::new(bottom_image.height())),
                                    source: Some(TextureSource::TypedArray(
                                        bottom_image.into_bytes(),
                                    )),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                        positive_z: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(back_image.width())),
                                    height: Some(Box::new(back_image.height())),
                                    source: Some(TextureSource::TypedArray(
                                        back_image.into_bytes(),
                                    )),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                },
                            }],
                        },
                        negative_z: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(front_image.width())),
                                    height: Some(Box::new(front_image.height())),
                                    source: Some(TextureSource::TypedArray(
                                        front_image.into_bytes(),
                                    )),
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

            dbg!(texture.info());

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(
                Arc::clone(gl),
                vec![Command::Draw(Box::new(Draw::new(
                    Arc::clone(gl),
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
                                        min_filter: SamplerMinFilter::Linear, // mipmaps seem to be broken so disable in this demo for now
                                        mag_filter: SamplerMagFilter::Linear,
                                        wrap_r: SamplerWrap::ClampToEdge,
                                        wrap_s: SamplerWrap::ClampToEdge,
                                        wrap_t: SamplerWrap::ClampToEdge,
                                        max_anisotropy: Some(16.0),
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
            if *mouse_down {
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
