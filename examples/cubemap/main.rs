use declarative_gl::*;
use std::{
    collections::HashMap,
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

            let cubemap_shader = Shader::new(Arc::clone(&gl), CreateShader {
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
                    "#.to_string(),
                },
                fragment_shader: ShaderStage {
                    source: r#"#version 430 core
                    precision highp float;

                    uniform vec2 iResolution;

                    void mainCubemap( out vec4 Q, in vec2 U, in vec3 _, in vec3 d );

                    // seems too slow to try and run this for all faces at once so just render one face at a time
                    
                    // render to all 6 faces at the same time by storing each face in a different layer
                    layout(location = 0) out vec4 _positiveXColor;
                    layout(location = 1) out vec4 _negativeXColor;
                    layout(location = 2) out vec4 _positiveYColor;
                    layout(location = 3) out vec4 _negativeYColor;
                    layout(location = 4) out vec4 _positiveZColor;
                    layout(location = 5) out vec4 _negativeZColor;

                    const vec3 _LEFT_TOP_FRONT = vec3(-1.0, 1.0, -1.0);
                    const vec3 _LEFT_TOP_BACK = vec3(-1.0, 1.0, 1.0);
                    const vec3 _RIGHT_TOP_FRONT = vec3(1.0, 1.0, -1.0);
                    const vec3 _RIGHT_TOP_BACK = vec3(1.0, 1.0, 1.0);
                    const vec3 _LEFT_BOTTOM_FRONT = vec3(-1.0, -1.0, -1.0);
                    const vec3 _LEFT_BOTTOM_BACK = vec3(-1.0, -1.0, 1.0);
                    const vec3 _RIGHT_BOTTOM_FRONT = vec3(1.0, -1.0, -1.0);
                    const vec3 _RIGHT_BOTTOM_BACK = vec3(1.0, -1.0, 1.0);

                    void main() {
                        vec4 positiveXColor = vec4(0.0, 0.0, 0.0, 1.0);
                        vec4 negativeXColor = vec4(0.0, 0.0, 0.0, 1.0);
                        vec4 positiveYColor = vec4(0.0, 0.0, 0.0, 1.0);
                        vec4 negativeYColor = vec4(0.0, 0.0, 0.0, 1.0);
                        vec4 positiveZColor = vec4(0.0, 0.0, 0.0, 1.0);
                        vec4 negativeZColor = vec4(0.0, 0.0, 0.0, 1.0);

                        vec3 ro = vec3(0.0);
                        vec2 uv = gl_FragCoord.xy / iResolution.xy;
                        
                        vec3 positiveXDir = normalize(mix(mix(_RIGHT_TOP_BACK, _RIGHT_TOP_FRONT, uv.x ), mix(_RIGHT_BOTTOM_BACK, _RIGHT_BOTTOM_FRONT, uv.x), uv.y));
                        mainCubemap(positiveXColor, gl_FragCoord.xy, ro, positiveXDir);
                        
                        vec3 negativeXDir = normalize(mix(mix(_LEFT_TOP_FRONT, _LEFT_TOP_BACK, uv.x ), mix(_LEFT_BOTTOM_FRONT, _LEFT_BOTTOM_BACK, uv.x), uv.y));
                        mainCubemap(negativeXColor, gl_FragCoord.xy, ro, negativeXDir);
                        
                        vec3 positiveYDir = normalize(mix(mix(_LEFT_TOP_FRONT, _RIGHT_TOP_FRONT, uv.x ), mix(_LEFT_TOP_BACK, _RIGHT_TOP_BACK, uv.x), uv.y));
                        mainCubemap(positiveYColor, gl_FragCoord.xy, ro, positiveYDir);
                        
                        vec3 negativeYDir = normalize(mix(mix(_LEFT_BOTTOM_BACK, _RIGHT_BOTTOM_BACK, uv.x ), mix(_LEFT_BOTTOM_FRONT, _RIGHT_BOTTOM_FRONT, uv.x), uv.y));
                        mainCubemap(negativeYColor, gl_FragCoord.xy, ro, negativeYDir);
                        
                        vec3 positiveZDir = normalize(mix(mix(_LEFT_TOP_BACK, _RIGHT_TOP_BACK, uv.x ), mix(_LEFT_BOTTOM_BACK, _RIGHT_BOTTOM_BACK, uv.x), uv.y));
                        mainCubemap(positiveZColor, gl_FragCoord.xy, ro, positiveZDir);
                        
                        vec3 negativeZDir = normalize(mix(mix(_RIGHT_TOP_FRONT, _LEFT_TOP_FRONT, uv.x ), mix(_RIGHT_BOTTOM_FRONT, _LEFT_BOTTOM_FRONT, uv.x), uv.y));
                        mainCubemap(negativeZColor, gl_FragCoord.xy, ro, negativeZDir);

                        _positiveXColor = positiveXColor;
                        _negativeXColor = negativeXColor;
                        _positiveYColor = positiveYColor;
                        _negativeYColor = negativeYColor;
                        _positiveZColor = positiveZColor;
                        _negativeZColor = negativeZColor;
                    }
                    
                    void mainCubemap( out vec4 fragColor, in vec2 fragCoord, in vec3 rayOri, in vec3 rayDir ) {
                        vec3 col = 0.5 + 0.5*rayDir;
                        fragColor = vec4(col,1.0);
                    }
                    "#.to_string()
                },
                ..Default::default()
            })?;

            let image_shader = Shader::new(
                Arc::clone(&gl),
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

                    precision highp float;
        
                    uniform vec2 iResolution;
                    uniform vec4 iMouse;
                    uniform samplerCube iChannel0;

                    out vec4 _fragColor;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        _fragColor = color;
                    }
                    
                    const float PI = 3.14159;

                    void mainImage( out vec4 fragColor, in vec2 fragCoord ) {
                        float rotX = (iMouse.x / iResolution.x) * 2.0 * PI;
                        float rotY = (iMouse.y / iResolution.y) * PI;

                        vec2 uv = 2.5 * (fragCoord.xy - 0.5 * iResolution.xy) / iResolution.xx;

                        vec3 camO = vec3(cos(rotX), cos(rotY), sin(rotX));
                        vec3 camD = normalize(vec3(0)-camO);
                        vec3 camR = normalize(cross(camD, vec3(0, 1, 0)));
                        vec3 camU = cross(camR,camD);
                        
                        vec3 dir =  round(normalize(uv.x * camR + uv.y * camU + camD));
                        fragColor = texture(iChannel0, dir);
                    }
                    "#
                        .to_string(),
                    },
                    ..Default::default()
                },
            )?;

            let texture_width = Box::new(1024);
            let texture_height = Box::new(1024);

            let tex_resolution = Arc::new(LocalArray::Float32(vec![
                (*texture_width.clone()) as f32,
                (*texture_height.clone()) as f32,
            ]));

            let cubemap_framebuffer_texture = Arc::new(RwLock::new(Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::TextureCubeMap(TextureCubeMap {
                        positive_x: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba16f,
                                    datatype: TextureDataType::HalfFloat,
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                    ..Default::default()
                                },
                            }],
                        },
                        negative_x: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba16f,
                                    datatype: TextureDataType::HalfFloat,
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                    ..Default::default()
                                },
                            }],
                        },
                        positive_y: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba16f,
                                    datatype: TextureDataType::HalfFloat,
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                    ..Default::default()
                                },
                            }],
                        },
                        negative_y: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba16f,
                                    datatype: TextureDataType::HalfFloat,
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                    ..Default::default()
                                },
                            }],
                        },
                        positive_z: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba16f,
                                    datatype: TextureDataType::HalfFloat,
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                    ..Default::default()
                                },
                            }],
                        },
                        negative_z: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba16f,
                                    datatype: TextureDataType::HalfFloat,
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?));

            let cubemap_framebuffer = Arc::new(RwLock::new(Framebuffer::new(
                Arc::clone(&gl),
                CreateFramebuffer {
                    color_attachments: vec![
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(cubemap_framebuffer_texture.clone())),
                            level: 0,
                            face: Some(TextureCubeMapFace::PositiveX),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(cubemap_framebuffer_texture.clone())),
                            level: 0,
                            face: Some(TextureCubeMapFace::NegativeX),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(cubemap_framebuffer_texture.clone())),
                            level: 0,
                            face: Some(TextureCubeMapFace::PositiveY),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(cubemap_framebuffer_texture.clone())),
                            level: 0,
                            face: Some(TextureCubeMapFace::NegativeY),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(cubemap_framebuffer_texture.clone())),
                            level: 0,
                            face: Some(TextureCubeMapFace::PositiveZ),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(cubemap_framebuffer_texture.clone())),
                            level: 0,
                            face: Some(TextureCubeMapFace::NegativeZ),
                            ..Default::default()
                        }),
                    ],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?));

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            mode: DrawMode::Triangles,
                            count: 3,
                            program: Some(Box::new(cubemap_shader)),
                            uniforms: HashMap::from([(
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&tex_resolution))),
                                }),
                            )]),
                            rasterize: Some(DrawRasterize {
                                framebuffer: Some(Box::new(cubemap_framebuffer)),
                                viewport: Viewport {
                                    x: Some(Box::new(0)),
                                    y: Some(Box::new(0)),
                                    width: Some(texture_width.clone()),
                                    height: Some(texture_height.clone()),
                                },
                                draw_buffers: Some(vec![
                                    FramebufferDrawBuffer {
                                        draw: true,
                                        ..Default::default()
                                    },
                                    FramebufferDrawBuffer {
                                        draw: true,
                                        ..Default::default()
                                    },
                                    FramebufferDrawBuffer {
                                        draw: true,
                                        ..Default::default()
                                    },
                                    FramebufferDrawBuffer {
                                        draw: true,
                                        ..Default::default()
                                    },
                                    FramebufferDrawBuffer {
                                        draw: true,
                                        ..Default::default()
                                    },
                                    FramebufferDrawBuffer {
                                        draw: true,
                                        ..Default::default()
                                    },
                                ]),
                                ..Default::default()
                            }),
                            ..Default::default()
                        },
                    )?)),
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            mode: DrawMode::Triangles,
                            count: 3,
                            program: Some(Box::new(image_shader)),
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
                                        value: Some(Box::new(cubemap_framebuffer_texture)),
                                        sampler: Sampler {
                                            min_filter: SamplerMinFilter::Nearest,
                                            mag_filter: SamplerMagFilter::Nearest,
                                            wrap_r: SamplerWrap::ClampToEdge,
                                            wrap_s: SamplerWrap::ClampToEdge,
                                            wrap_t: SamplerWrap::ClampToEdge,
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
                    )?)),
                ],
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
