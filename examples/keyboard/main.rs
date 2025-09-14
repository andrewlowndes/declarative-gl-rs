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

    let keyboard_data = Arc::new(RwLock::new(LocalArray::Uint8(zeros::<u8>(256 * 3))));

    example(
        |ExampleContext {
             gl, window_size, ..
         }| {
            *window_width.write().unwrap() = window_size.0;
            *window_height.write().unwrap() = window_size.1;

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
                    uniform sampler2D iChannel1;

                    out vec4 fragColor;

                    void mainImage(out vec4 O, vec2 U);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainImage(color, gl_FragCoord.xy);
                        fragColor = color;
                    }

                    // just debugging keyboard texture and scan codes!
                    const float GLYPHS_PER_UV = 16.;
                    const float FONT_TEX_BIAS = 127./255.;

                    vec2 font_from_screen(vec2 tpos, float font_size, vec2 char_pos) {    
                        return (tpos/font_size + char_pos + 0.5)/GLYPHS_PER_UV;
                    }

                    vec3 sample_grad_dist(vec2 uv, float font_size) {
                        vec3 grad_dist = (textureLod(iChannel0, uv, 0.).yzw - FONT_TEX_BIAS) * font_size;

                        grad_dist.y = -grad_dist.y;
                        grad_dist.xy = normalize(grad_dist.xy + 1e-5);
                        
                        return grad_dist;
                        
                    }

                    const vec2 TABLE_RES = vec2(16, 16);
                    const vec2 CELL_DIMS = vec2(1.5, 1);
                    const vec2 TABLE_DIMS = TABLE_RES * CELL_DIMS;

                    float MARGIN = 2.0;

                    void mainImage( out vec4 fragColor, in vec2 fragCoord ) {
                        vec3 color = vec3(1);
                        
                        float scl = 1.0 / floor( iResolution.y / (TABLE_RES.y + MARGIN) );    
                        
                        vec2 p = (fragCoord - 0.5 - 0.5*iResolution.xy)*scl + 0.5*TABLE_DIMS;
                        
                        vec2 b = abs(p - 0.5*TABLE_DIMS) - 0.5*TABLE_DIMS;
                        float dbox = max(b.x, b.y);
                        
                        if (dbox < 0.) {
                            vec2 cell = floor(p/CELL_DIMS);
                            
                            int keycode = int(cell.x) + int((15.-cell.y)*16.);
                            
                            bool hit = false;
                            
                            bvec3 ktex;
                            for (int i=0; i<3; ++i) {
                                ktex[i] = texelFetch(iChannel1, ivec2(keycode, i), 0).x > 0.;
                            }
                            
                            color = ktex[0] ? vec3(1, 0.25, 0.25) : vec3(0.8);
                                        
                            float dtext = 1e5;

                            const int place[3] = int[3]( 100, 10, 1 );
                            bool nonzero = false;
                            
                            float i0 = (keycode >= 100 ? 1.0 : keycode >= 10 ? 1.5 : 2.0);

                            for (int i=0; i<3; ++i) {
                                int digit = keycode / place[i];
                                keycode -= digit * place[i];
                                
                                if (digit > 0 || nonzero || i == 2) {
                                    vec2 p0 = (cell + vec2(0.5 + (float(i)-i0)*0.3, 0.5))*CELL_DIMS;
                                    vec2 uv = font_from_screen((p - p0), 1.0, vec2(digit, 12));
                                    vec2 dbox = abs(p - p0) - 0.5;
                                    dtext = min(dtext, max(max(dbox.x, dbox.y), sample_grad_dist(uv, 1.0).z));
                                    nonzero = true;
                                }

                            }
                            
                            vec3 textcolor = ktex[2] ? vec3(0) : (ktex[1] || ktex[0]) ? vec3(1) : vec3(0.9);
                            
                            if (ktex[1]) {
                                vec2 q = (p/CELL_DIMS - cell);
                                float b = pow( 24.0*q.x*q.y*(1.0-q.x)*(1.0-q.y), 0.5 );
                                color = mix(color, vec3(1.0, 1.0, 0.25), 1.0-b);
                            }
                            
                            color = mix(color, textcolor, smoothstep(0.5*scl, -0.5*scl, dtext));        
                                        
                            vec2 p0 = floor(p/CELL_DIMS + 0.5)*CELL_DIMS;
                            vec2 dp0 = abs(p - p0);
                            dbox = min(abs(dbox), min(abs(dp0.x), abs(dp0.y)));
                            
                        }
                        
                        color *= smoothstep(0., scl, abs(dbox));
                    
                        fragColor = vec4(color, 1);
                    }
                    "#.to_string()
                },
                ..Default::default()
            })?;

            let keyboard_texture = Arc::new(Texture::new(
                Arc::clone(&gl),
                CreateTexture {
                    ty: TextureType::Texture2D(Texture2D {
                        base: Texture2DBase {
                            levels: vec![Texture2DLevel {
                                base: TextureLevelBase {
                                    internalformat: TextureInternalFormat::R8,
                                    datatype: TextureDataType::UnsignedByte,
                                    width: Some(Box::new(256)),
                                    height: Some(Box::new(3)),
                                    ..Default::default()
                                },
                            }],
                        },
                    }),
                    ..Default::default()
                },
            )?);

            let example_dir = Path::new(file!())
                .parent()
                .ok_or("Could not find example dir")?;

            let img = ImageReader::open(example_dir.join("font.png"))?
                .decode()?
                .flipv();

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

            // we can vary the number of points based on approximate curve length on the screen
            let rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![
                    Command::Copy(Copy::TexSubImage(TexSubImage::new(
                        Arc::clone(&gl),
                        CreateTexSubImage {
                            texture: Some(Box::new(keyboard_texture.clone())),
                            width: 256,
                            height: 3,
                            src_data: Some(Box::new(keyboard_data.clone())),
                            ..Default::default()
                        },
                    ))),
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
                                (
                                    "iChannel1".to_string(),
                                    UniformBinding::Sampler(UniformSampler {
                                        value: Some(Box::new(keyboard_texture)),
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
             keys_down,
             keys_toggle,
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

            // update the keys pressed by cloning the window_keys
            let mut keyboard_data_raw = keyboard_data.write().unwrap();
            let keyboard_data_value = keyboard_data_raw
                .as_mut_uint8()
                .ok_or("keyboard data should be a float")?;

            let mut keyboard_values = [
                as_u8_slice(keys_down),
                &zeros::<u8>(256),
                as_u8_slice(keys_toggle),
            ]
            .concat();

            keyboard_data_value.swap_with_slice(keyboard_values.as_mut_slice());

            Ok(())
        },
    )?;

    Ok(())
}
