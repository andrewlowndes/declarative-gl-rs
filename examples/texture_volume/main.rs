use chrono::Utc;
use declarative_gl::*;
use image::ImageReader;
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, RwLock},
};

fn main() -> Result<(), BoxedError> {
    let i_time = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0])));
    let i_resolution = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0, 0.0])));
    let i_mouse = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0, 0.0, 0.0, 0.0])));

    let window_width = Arc::new(RwLock::new(0));
    let window_height = Arc::new(RwLock::new(0));

    let window_width_update = Arc::clone(&window_width);
    let window_height_update = Arc::clone(&window_height);

    let mouse_previously_down = RwLock::new(false);

    let start_time = Utc::now();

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
                uniform float iTime;
                uniform sampler3D iChannel0;
                uniform sampler2D iChannel1;

                out vec4 fragColor;

                void mainImage(out vec4 O, vec2 U);

                void main() {
                    vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                    mainImage(color, gl_FragCoord.xy);
                    fragColor = color;
                }

                float noiseNew( in vec3 x )
                {
                    return texture( iChannel0, x/32.0 ).x;    // <---------- Sample a 3D texture!
                }

                float noiseOld( in vec3 x )
                {
                    vec3 p = floor(x);
                    vec3 f = fract(x);
                    vec2 uv = (p.xy+vec2(37.0,17.0)*p.z) + f.xy;
                    vec2 rg = textureLod( iChannel1, (uv+0.5)/256.0, 0.0).yx;
                    return mix( rg.x, rg.y, f.z );
                }

                const mat3 m = mat3( 0.00,  0.80,  0.60,
                            -0.80,  0.36, -0.48,
                            -0.60, -0.48,  0.64 );

                void mainImage( out vec4 fragColor, in vec2 fragCoord )
                {
                    vec2 p = (-iResolution.xy + 2.0*fragCoord) / iResolution.y;

                    // camera movement	
                    float an = 0.1*iTime;
                    vec3 ro = vec3( 2.5*cos(an), 1.0, 2.5*sin(an) );
                    vec3 ta = vec3( 0.0, 1.0, 0.0 );
                    // camera matrix
                    vec3 ww = normalize( ta - ro );
                    vec3 uu = normalize( cross(ww,vec3(0.0,1.0,0.0) ) );
                    vec3 vv = normalize( cross(uu,ww));
                    // create view ray
                    vec3 rd = normalize( p.x*uu + p.y*vv + 1.5*ww );

                    // sphere center	
                    vec3 sc = vec3(0.0,1.0,0.0);

                    // raytrace
                    float tmin = 10000.0;
                    vec3  nor = vec3(0.0);
                    float occ = 1.0;
                    vec3  pos = vec3(0.0);
                    
                    // raytrace-plane
                    float h = (0.0-ro.y)/rd.y;
                    if( h>0.0 ) 
                    { 
                        tmin = h; 
                        nor = vec3(0.0,1.0,0.0); 
                        pos = ro + h*rd;
                        vec3 di = sc - pos;
                        float l = length(di);
                        occ = 1.0 - dot(nor,di/l)*1.0*1.0/(l*l); 
                    }

                    // raytrace-sphere
                    vec3  ce = ro - sc;
                    float b = dot( rd, ce );
                    float c = dot( ce, ce ) - 1.0;
                    h = b*b - c;
                    if( h>0.0 )
                    {
                        h = -b - sqrt(h);
                        if( h<tmin ) 
                        { 
                            tmin=h; 
                            nor = normalize(ro+h*rd-sc); 
                            occ = 0.5 + 0.5*nor.y;
                        }
                    }

                    // shading/lighting	
                    vec3 col = vec3(0.9);
                    if( tmin<100.0 )
                    {
                        pos = ro + tmin*rd;
                        float f = 0.0;
                        
                        
                        if( cos(iTime)<0.5 )
                        {
                            if( p.x<0.0 )
                            {
                                f = noiseNew( 16.0*pos );
                            }
                            else
                            {
                                f = noiseOld( 16.0*pos );
                            }
                        }
                        else
                        {
                            if( p.x<0.0 ) 
                            {
                                vec3 q = 8.0*pos;
                                f  = 0.5000*noiseNew( q ); q = m*q*2.01;
                                f += 0.2500*noiseNew( q ); q = m*q*2.02;
                                f += 0.1250*noiseNew( q ); q = m*q*2.03;
                                f += 0.0625*noiseNew( q ); q = m*q*2.01;
                            }
                            else
                            {
                                vec3 q = 8.0*pos;
                                f  = 0.5000*noiseOld( q ); q = m*q*2.01;
                                f += 0.2500*noiseOld( q ); q = m*q*2.02;
                                f += 0.1250*noiseOld( q ); q = m*q*2.03;
                                f += 0.0625*noiseOld( q ); q = m*q*2.01;
                            }
                        }
                            
                        
                        f *= sqrt(occ); // gamma de lighting only
                        col = vec3(f*1.5);
                        col = mix( col, vec3(0.9), 1.0-exp( -0.05*tmin ) );
                    }
                    
                    
                    col *= smoothstep( 0.006, 0.008, abs(p.x) );
                    
                    fragColor = vec4( col, 1.0 );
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

            let img = ImageReader::open(example_dir.join("texture.png"))?.decode()?;

            let texture = Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::Rgba,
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

            let volume = Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture3D(Texture3D {
                        base: Texture3DBase {
                            levels: vec![Texture3DLevel {
                                depth: Some(Box::new(32)),
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::R8,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(32)),
                                    height: Some(Box::new(32)),
                                    source: Some(TextureSource::TypedArray(Vec::from(
                                        &include_bytes!("volume.bin")[20..],
                                    ))),
                                    unpack: Some(Unpack {
                                        alignment: Some(UnpackAlignment::One),
                                        ..Default::default()
                                    }),
                                    ..Default::default()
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
                                "iTime".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(Arc::clone(&i_time))),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    value: Some(Box::new(volume)),
                                    sampler: Sampler {
                                        min_filter: SamplerMinFilter::LinearMipmapLinear,
                                        mag_filter: SamplerMagFilter::Linear,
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
                                    value: Some(Box::new(texture)),
                                    sampler: Sampler {
                                        min_filter: SamplerMinFilter::LinearMipmapLinear,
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

            let mut i_time_raw = i_time.write().unwrap();
            let i_time_value = i_time_raw
                .as_mut_float32()
                .ok_or("iTime should be a float")?;
            i_time_value[0] = (Utc::now() - start_time).as_seconds_f32();

            Ok(())
        },
    )?;

    Ok(())
}
