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

            let framebuffer_texture1 = Arc::new(Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?);

            let framebuffer_texture2 = Arc::new(Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?);

            let framebuffer_texture3 = Arc::new(Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?);

            let framebuffer = Framebuffer::new(
                Arc::clone(&gl),
                CreateFramebuffer {
                    color_attachments: vec![
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(framebuffer_texture1.clone())),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(framebuffer_texture2.clone())),
                            ..Default::default()
                        }),
                        ColorAttachment::Texture(TextureAttachment {
                            texture: Some(Box::new(framebuffer_texture3.clone())),
                            ..Default::default()
                        }),
                    ],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    ..Default::default()
                },
            )?;

            let shader = Shader::new(Arc::clone(&gl), CreateShader {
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
                    uniform vec4 iMouse;
                    uniform sampler2D iChannel0;

                    layout(location = 0) out vec4 fragColor;
                    layout(location = 1) out vec4 FragColor1;
                    layout(location = 2) out vec4 FragColor2;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        fragColor = color;
                    }
                    
                    // Shaderoo supports multiple render targets - here's how to use them:
                    // up to 3 additional rendertargts are available:
                    // use FragColor1, FragColor2 and FragColor3 to store extra rendertargets
                    // and reference them as textures by "Buff_A:1"..."Buff_A:3" (Buff_A:0 is equal to Buff_A)

                    mat2 MROT(float ang) { return mat2(cos(ang),sin(ang),-sin(ang),cos(ang)); }

                    float dist(vec3 pos)
                    {
                        pos+=textureLod(iChannel0,pos.xy*.35,0.).xyz*.01;
                        pos+=textureLod(iChannel0,pos.yz*.35,0.).xyz*.01;
                        pos+=textureLod(iChannel0,pos.zx*.35,0.).xyz*.01;
                        float R=.5;
                        float r=.2;
                        float d=1000.,d2;
                        pos.yz*=MROT(1.57*.5);
                        pos.x-=R*.5;
                        d2=length(pos-vec3(normalize(pos.xy)*R,0))-r;
                        d=min(d,d2);
                        pos.x+=R;
                        pos.yz*=MROT(1.57);
                        d2=length(pos-vec3(normalize(pos.xy)*R,0))-r;
                        d=min(d,d2);
                        return d;
                    }

                    float march(inout vec3 pos, vec3 dir)
                    {
                        float eps=0.001;
                        for(int i=0;i<100;i++)
                        {
                            float d=dist(pos);
                            pos+=dir*d*.7;
                            if (d<eps) return 1.0;
                        }
                        return 0.0;
                    }

                    vec3 grad(vec3 pos)
                    {
                        vec3 delta=vec3(.01,0,0);
                        return vec3(
                            dist(pos+delta.xyz)-dist(pos-delta.xyz),
                            dist(pos+delta.zxy)-dist(pos-delta.zxy),
                            dist(pos+delta.yzx)-dist(pos-delta.yzx)
                            )/(delta.x*2.);
                    }

                    void mainImage( out vec4 fragColor, in vec2 fragCoord )
                    {
                        vec2 sc=(fragCoord.xy-iResolution.xy*.5)/iResolution.x;
                        vec3 pos=vec3(0,0,2.2);
                        vec3 dir=normalize(vec3(sc,-1));
                        pos+=dir*.001;
                        pos.xy=MROT(iMouse.x/iResolution.x*6.)*pos.xy;
                        pos.yz=MROT(iMouse.y/iResolution.x*6.)*pos.yz;
                        dir.xy=MROT(iMouse.x/iResolution.x*6.)*dir.xy;
                        dir.yz=MROT(iMouse.y/iResolution.x*6.)*dir.yz;
                        float hit=march(pos,dir);
                        vec3 n=normalize(grad(pos));
                        float ao=1.; for(float sc=1.;sc>.01;sc*=.5) ao*=.7+.3*clamp(dist(pos+n*sc)/sc,0.,1.);
                        fragColor=vec4(ao,ao,ao,1);
                        FragColor1=vec4(n*.5+.5,1);
                        FragColor2=vec4(pos,1);
                    }
                    "#.to_string()
                },
                ..Default::default()
            })?;

            let shader2 = Shader::new(Arc::clone(&gl), CreateShader {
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
                    uniform vec4 iMouse;
                    uniform sampler2D iChannel0;
                    uniform sampler2D iChannel1;
                    uniform sampler2D iChannel2;

                    out vec4 fragColor;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        fragColor = color;
                    }

                    // Shaderoo supports multiple render targets - here's how to use them:
                    // up to 3 additional rendertargts are available:
                    // use FragColor1, FragColor2 and FragColor3 to store extra rendertargets
                    // and reference them as textures by "Buff_A:1"..."Buff_A:3" (Buff_A:0 is equal to Buff_A)

                    void mainImage( out vec4 fragColor, in vec2 fragCoord )
                    {
                        vec2 uv=fragCoord.xy/iResolution.xy;
                        fragColor=texture(iChannel0,uv);
                        if(uv.x>.33) fragColor=texture(iChannel1,uv);
                        if(uv.x>.66) fragColor=texture(iChannel2,uv);
                        fragColor.w=1.;
                    }
                    "#.to_string()
                },
                ..Default::default()
            })?;

            let example_dir = Path::new(file!())
                .parent()
                .ok_or("Could not find example dir")?;

            let img = ImageReader::open(example_dir.join("rand256.png"))?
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
                    ..Default::default()
                },
            )?;

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![
                    Command::Draw(Box::new(Draw::new(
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
                                            min_filter: SamplerMinFilter::Linear,
                                            mag_filter: SamplerMagFilter::Linear,
                                            wrap_r: SamplerWrap::Repeat,
                                            wrap_s: SamplerWrap::Repeat,
                                            wrap_t: SamplerWrap::Repeat,
                                            ..Default::default()
                                        },
                                    }),
                                ),
                            ]),
                            rasterize: Some(DrawRasterize {
                                framebuffer: Some(Box::new(framebuffer)),
                                viewport: Viewport {
                                    x: Some(Box::new(0)),
                                    y: Some(Box::new(0)),
                                    width: Some(Box::new(window_width.clone())),
                                    height: Some(Box::new(window_height.clone())),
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
                            program: Some(Box::new(shader2)),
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
                                        value: Some(Box::new(framebuffer_texture1)),
                                        sampler: Sampler {
                                            min_filter: SamplerMinFilter::Nearest,
                                            mag_filter: SamplerMagFilter::Nearest,
                                            wrap_r: SamplerWrap::Repeat,
                                            wrap_s: SamplerWrap::Repeat,
                                            wrap_t: SamplerWrap::Repeat,
                                            ..Default::default()
                                        },
                                    }),
                                ),
                                (
                                    "iChannel1".to_string(),
                                    UniformBinding::Sampler(UniformSampler {
                                        value: Some(Box::new(framebuffer_texture2)),
                                        sampler: Sampler {
                                            min_filter: SamplerMinFilter::Nearest,
                                            mag_filter: SamplerMagFilter::Nearest,
                                            wrap_r: SamplerWrap::Repeat,
                                            wrap_s: SamplerWrap::Repeat,
                                            wrap_t: SamplerWrap::Repeat,
                                            ..Default::default()
                                        },
                                    }),
                                ),
                                (
                                    "iChannel2".to_string(),
                                    UniformBinding::Sampler(UniformSampler {
                                        value: Some(Box::new(framebuffer_texture3)),
                                        sampler: Sampler {
                                            min_filter: SamplerMinFilter::Nearest,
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
