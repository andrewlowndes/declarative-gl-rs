use declarative_gl::*;
use parking_lot::Mutex;
use std::{collections::HashMap, sync::Arc};

fn main() -> Result<(), BoxedError> {
    let i_resolution = Arc::new(Mutex::new(LocalArray::Float32(vec![0.0, 0.0])));
    let i_frame = Arc::new(Mutex::new(LocalArray::Int32(vec![-1])));
    let window_width = Arc::new(Mutex::new(0));
    let window_height = Arc::new(Mutex::new(0));

    let window_width_update = Arc::clone(&window_width);
    let window_height_update = Arc::clone(&window_height);
    let i_resolution_update = Arc::clone(&i_resolution);
    let i_frame_update = Arc::clone(&i_frame);

    example(
        move |gl| {
            let gl = gl.as_ref();

            let mut resources = Resources::new();

            let framebuffer = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Renderbuffer(RenderbufferColor {
                        internal_format: RenderbufferColorInternalFormat::Rgba8,
                    })],
                    width: Some(Box::new(window_width.clone())),
                    height: Some(Box::new(window_height.clone())),
                    ..Default::default()
                },
            )?;

            let common_code = r#"
                #define R iResolution.xy
                #define Main void mainImage(out vec4 Q, in vec2 U)
                #define R3 vec3(100)
                float d1 (vec3 U) {
                    U = floor(U);
                    return U.x+U.y*R3.x+U.z*R3.x*R3.y;
                }
                vec3 d3 (float i) {
                    return vec3(mod(i,R3.x) , mod(floor(i/R3.x),R3.y), floor(i/R3.x/R3.y));
                }
                vec2 d2 (vec3 U) {
                    //U = clamp(U,vec3(0),R3);
                    U = mod(U,R3);
                    float i = d1(U);
                    return vec2(mod(i,1000.),floor(i/1000.));
                }
                vec3 d3 (vec2 u) {
                    u = floor(u);
                    float i = u.x+u.y*1000.;
                    return d3(i);
                }
            "#;

            let cubemap_program = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"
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
                        source: [r#"
                        precision highp float;

                        uniform vec2 iResolution;
                        uniform samplerCube iChannel0;
                        uniform int iFrame;
                        uniform vec3 corners[4];

                        void mainCubemap( out vec4 Q, in vec2 U, in vec3 _, in vec3 d );

                        out vec4 outColor;

                        void main() {
                            vec4 fragColor = vec4(1e20);

                            vec3 ro = vec3(0.0);
                            vec2 uv = gl_FragCoord.xy / iResolution.xy;
                            
                            vec3 dir = normalize(mix(mix(corners[0], corners[1], uv.x ), mix(corners[2], corners[3], uv.x), uv.y));
                            mainCubemap(fragColor, gl_FragCoord.xy, ro, dir);
                            
                            outColor = fragColor;
                        }

                        "#,common_code,r#"

                        int face (vec3 dir){
                            if        (dir.x>max(abs(dir.y),abs(dir.z))){
                                return 0;
                            } else if (dir.y>max(abs(dir.z),abs(dir.x))){
                                return 1;
                            } else if (dir.z>max(abs(dir.x),abs(dir.y))){
                                return 2;
                            } else if (-dir.x>max(abs(dir.y),abs(dir.z))){
                                return 3;
                            } else if (-dir.y>max(abs(dir.z),abs(dir.x))){
                                return 4;
                            } else if (-dir.z>max(abs(dir.x),abs(dir.y))){
                                return 5;
                            } else return -1;
                        }
                        vec4 TX (vec2 U, int i) {
                            ivec3 p = ivec3(U,i);
                            vec2 x = vec2(p-512) + 0.5;
                            vec3 d;
                                if (p.z==0){     d = vec3( 512,-x.y,-x.x);
                            } else if (p.z==1){     d = vec3( x.x, 512, x.y);
                            } else if (p.z==2){     d = vec3( x.x,-x.y, 512);
                            } else if (p.z==3){     d = vec3(-512,-x.y, x.x);
                            } else if (p.z==4){     d = vec3( x.x,-512,-x.y);
                            } else if (p.z==5){     d = vec3(-x.x,-x.y,-512);
                            } else d = vec3(0);
                            return texture(iChannel0,d);
                        }
                        vec4 TX (vec3 v, int i) {
                            return TX(d2(v),i);
                        }
                        vec4 LN (vec3 u, int i) {
                            vec3 f = floor(u);
                            vec3 c = ceil(u);
                            #define G(_) TX(_, i);
                            vec4 _000 = G(vec3(f));
                            vec4 _001 = G(vec3(f.xy,c.z));
                            vec4 _010 = G(vec3(f.x,c.y,f.z));
                            vec4 _011 = G(vec3(f.x,c.yz));
                            vec4 _100 = G(vec3(c.x,f.yz));
                            vec4 _101 = G(vec3(c.x,f.y,c.z));
                            vec4 _110 = G(vec3(c.xy,f.z));
                            vec4 _111 = G(vec3(c));
                            vec4 _00 = mix(_000,_001,fract(u.z));
                            vec4 _01 = mix(_010,_011,fract(u.z));
                            vec4 _10 = mix(_100,_101,fract(u.z));
                            vec4 _11 = mix(_110,_111,fract(u.z));
                            vec4 _0 = mix(_00,_01,fract(u.y));
                            vec4 _1 = mix(_10,_11,fract(u.y));
                            return mix(_0,_1,fract(u.x));
                        }
                        vec4 T (vec3 v, int i) {
                            if (iFrame%8==0) {
                                v -= TX(v,0).xyz;
                                v -= LN(v,0).xyz;
                                v -= LN(v,0).xyz;
                                v -= LN(v,0).xyz;
                                v -= TX(v,0).xyz;
                                v -= LN(v,0).xyz;
                                v -= LN(v,0).xyz;
                                v -= LN(v,0).xyz;
                                return LN(v,i);
                            } else return TX(v,i);
                        }
                        void mainCubemap( out vec4 Q, in vec2 U, in vec3 _, in vec3 d )
                        {
                            int f = face(d);
                            if (f > 1||U.x>=1000.||U.y>=1000.) discard;
                            vec3 v = d3(U);
                            if (f == 0) {
                                Q = T(v,0);
                                vec4 px = T(v+vec3(1,0,0),0);
                                vec4 nx = T(v-vec3(1,0,0),0);
                                vec4 py = T(v+vec3(0,1,0),0);
                                vec4 ny = T(v-vec3(0,1,0),0);
                                vec4 pz = T(v+vec3(0,0,1),0);
                                vec4 nz = T(v-vec3(0,0,1),0);
                                //Q.w = 1./6.*(px+nx+py+ny+pz+nz).w;
                                if (iFrame%2==0)
                                Q.w -= 1./2.*(px.x-nx.x+py.y-ny.y+pz.z-nz.z);
                                else 
                                Q.xyz -= 1./2.*vec3(px.w-nx.w,py.w-ny.w,pz.w-nz.w);
                                Q.y += .01*T(v,1).w;
                                if (v.x<1.||R3.x-v.x<2.||
                                    v.y<1.||R3.y-v.y<2.||
                                    v.z<1.||R3.z-v.z<2.) Q.xyz *= 0.;
                            } else if (f == 1) {
                                Q = T(v,1);
                                Q *= 1.-.005*(4.-vec4(1,2,3,4));
                                Q = mix(Q,length(Q)*vec4(1./sqrt(4.)),.01);
                                {
                                    if (length(v - vec3(.5,.1,.5)*R3) < 10.) Q = 2.*vec4(5,1,0,1);
                                }
                            }
                        }
                        "#].into_iter().collect(),
                    },
                    ..Default::default()
                },
            )?;

            let image_program = resources.new_shader(
                gl,
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"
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
                        source: [
                            r#"
                        precision highp float;

                        uniform vec2 iResolution;
                        uniform int iFrame;
                        uniform samplerCube iChannel0;

                        out vec4 _fragColor;

                        void mainImage(out vec4 O, vec2 U);

                        void main() {
                            vec4 color = vec4(1e20);
                            mainImage(color, gl_FragCoord.xy);
                            _fragColor = color;
                        }

                        "#,
                            common_code,
                            r#"
                        vec4 TX (vec2 U, int i) {
                            ivec3 p = ivec3(U,i);
                            vec2 x = vec2(p-512) + 0.5;
                            vec3 d;
                                if (p.z==0){     d = vec3( 512,-x.y,-x.x);
                            } else if (p.z==1){     d = vec3( x.x, 512, x.y);
                            } else if (p.z==2){     d = vec3( x.x,-x.y, 512);
                            } else if (p.z==3){     d = vec3(-512,-x.y, x.x);
                            } else if (p.z==4){     d = vec3( x.x,-512,-x.y);
                            } else if (p.z==5){     d = vec3(-x.x,-x.y,-512);
                            } else d = vec3(0);
                            return texture(iChannel0,d);
                        }
                        vec4 TX (vec3 v, int i) {
                            return TX(d2(v),i);
                        }
                        vec4 LN (vec3 u, int i) {
                            vec3 f = floor(u);
                            vec3 c = ceil(u);
                            #define G(_) TX(_, i);
                            vec4 _000 = G(vec3(f));
                            vec4 _001 = G(vec3(f.xy,c.z));
                            vec4 _010 = G(vec3(f.x,c.y,f.z));
                            vec4 _011 = G(vec3(f.x,c.yz));
                            vec4 _100 = G(vec3(c.x,f.yz));
                            vec4 _101 = G(vec3(c.x,f.y,c.z));
                            vec4 _110 = G(vec3(c.xy,f.z));
                            vec4 _111 = G(vec3(c));
                            vec4 _00 = mix(_000,_001,fract(u.z));
                            vec4 _01 = mix(_010,_011,fract(u.z));
                            vec4 _10 = mix(_100,_101,fract(u.z));
                            vec4 _11 = mix(_110,_111,fract(u.z));
                            vec4 _0 = mix(_00,_01,fract(u.y));
                            vec4 _1 = mix(_10,_11,fract(u.y));
                            return mix(_0,_1,fract(u.x));
                        }
                        Main {
                            Q = vec4(0.0);
                            if (iFrame %4>0)discard;
                            for (float i = 0.; i < 100.; i++) {
                                Q += .02*LN(vec3(U/R.y*100.,i),1);
                            }
                        }
                        "#,
                        ]
                        .into_iter()
                        .collect(),
                    },
                    ..Default::default()
                },
            )?;

            let texture_width = Box::new(1024);
            let texture_height = Box::new(1024);

            // since the cubemap shader can be self-referencial we double the textures and framebuffers
            let cubemap_framebuffer_texture1 = resources.new_mut_texture(
                gl,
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
            )?;

            let cubemap_framebuffer_texture2 = resources.new_mut_texture(
                gl,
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
            )?;

            // note: swapping textures after creating buffers has not affect on the attachment already specified
            let cubemap_framebuffer_positive_x1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::PositiveX),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_negative_x1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::NegativeX),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_positive_y1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::PositiveY),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_negative_y1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::NegativeY),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_positive_z1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::PositiveZ),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_negative_z1 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::NegativeZ),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_positive_x2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::PositiveX),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_negative_x2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::NegativeX),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_positive_y2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::PositiveY),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_negative_y2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::NegativeY),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_positive_z2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::PositiveZ),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let cubemap_framebuffer_negative_z2 = resources.new_mut_framebuffer(
                gl,
                CreateFramebuffer {
                    color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                        texture: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                        level: 0,
                        face: Some(TextureCubeMapFace::NegativeZ),
                        ..Default::default()
                    })],
                    width: Some(texture_width.clone()),
                    height: Some(texture_height.clone()),
                    ..Default::default()
                },
            )?;

            let tex_resolution = Arc::new(LocalArray::Float32(vec![
                (*texture_width.clone()) as f32,
                (*texture_height.clone()) as f32,
            ]));

            let left_top_front = vec![-1.0, 1.0, -1.0];
            let left_top_back = vec![-1.0, 1.0, 1.0];
            let right_top_front = vec![1.0, 1.0, -1.0];
            let right_top_back = vec![1.0, 1.0, 1.0];
            let left_bottom_front = vec![-1.0, -1.0, -1.0];
            let left_bottom_back = vec![-1.0, -1.0, 1.0];
            let right_bottom_front = vec![1.0, -1.0, -1.0];
            let right_bottom_back = vec![1.0, -1.0, 1.0];

            let positive_x_points = Arc::new(LocalArray::Float32(
                [
                    right_top_back.clone(),
                    right_top_front.clone(),
                    right_bottom_back.clone(),
                    right_bottom_front.clone(),
                ]
                .concat(),
            ));

            let negative_x_points = Arc::new(LocalArray::Float32(
                [
                    left_top_front.clone(),
                    left_top_back.clone(),
                    left_bottom_front.clone(),
                    left_bottom_back.clone(),
                ]
                .concat(),
            ));

            let positive_y_points = Arc::new(LocalArray::Float32(
                [
                    left_top_front.clone(),
                    right_top_front.clone(),
                    left_top_back.clone(),
                    right_top_back.clone(),
                ]
                .concat(),
            ));

            let negative_y_points = Arc::new(LocalArray::Float32(
                [
                    left_bottom_back.clone(),
                    right_bottom_back.clone(),
                    left_bottom_front.clone(),
                    right_bottom_front.clone(),
                ]
                .concat(),
            ));

            let positive_z_points = Arc::new(LocalArray::Float32(
                [
                    left_top_back.clone(),
                    right_top_back.clone(),
                    left_bottom_back.clone(),
                    right_bottom_back.clone(),
                ]
                .concat(),
            ));

            let negative_z_points = Arc::new(LocalArray::Float32(
                [
                    right_top_front.clone(),
                    left_top_front.clone(),
                    right_bottom_front.clone(),
                    left_bottom_front.clone(),
                ]
                .concat(),
            ));

            let mut first_commands = vec![];

            let cubemap_draws = [
                (
                    positive_x_points.clone(),
                    cubemap_framebuffer_positive_x1.clone(),
                ),
                (
                    negative_x_points.clone(),
                    cubemap_framebuffer_negative_x1.clone(),
                ),
                (
                    positive_y_points.clone(),
                    cubemap_framebuffer_positive_y1.clone(),
                ),
                (
                    negative_y_points.clone(),
                    cubemap_framebuffer_negative_y1.clone(),
                ),
                (
                    positive_z_points.clone(),
                    cubemap_framebuffer_positive_z1.clone(),
                ),
                (
                    negative_z_points.clone(),
                    cubemap_framebuffer_negative_z1.clone(),
                ),
            ];

            for (corners, framebuffer) in cubemap_draws {
                first_commands.push(Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(cubemap_program.clone())),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(tex_resolution.clone())),
                                }),
                            ),
                            (
                                "iFrame".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(i_frame.clone())),
                                }),
                            ),
                            (
                                "corners".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(corners)),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::ClampToEdge,
                                        wrap_s: SamplerWrap::ClampToEdge,
                                        wrap_t: SamplerWrap::ClampToEdge,
                                        ..Default::default()
                                    },
                                    value: Some(Box::new(cubemap_framebuffer_texture2.clone())),
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(framebuffer)),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(texture_width.clone()),
                                height: Some(texture_height.clone()),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)));
            }

            first_commands.push(Command::Draw(Box::new(Draw::new(
                gl,
                CreateDraw {
                    mode: DrawMode::Triangles,
                    count: 3,
                    program: Some(Box::new(image_program.clone())),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_resolution.clone())),
                            }),
                        ),
                        (
                            "iFrame".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_frame.clone())),
                            }),
                        ),
                        (
                            "iChannel0".to_string(),
                            UniformBinding::Sampler(UniformSampler {
                                sampler: CreateSampler {
                                    min_filter: SamplerMinFilter::Nearest,
                                    mag_filter: SamplerMagFilter::Nearest,
                                    wrap_r: SamplerWrap::ClampToEdge,
                                    wrap_s: SamplerWrap::ClampToEdge,
                                    wrap_t: SamplerWrap::ClampToEdge,
                                    ..Default::default()
                                },
                                value: Some(Box::new(cubemap_framebuffer_texture1.clone())),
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
                            draw: true,
                            ..Default::default()
                        }]),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )?)));

            first_commands.push(Command::Copy(Copy::BlitFramebuffer(BlitFramebuffer::new(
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

            let mut second_commands = vec![];

            let cubemap_draws = [
                (positive_x_points, cubemap_framebuffer_positive_x2.clone()),
                (negative_x_points, cubemap_framebuffer_negative_x2.clone()),
                (positive_y_points, cubemap_framebuffer_positive_y2.clone()),
                (negative_y_points, cubemap_framebuffer_negative_y2.clone()),
                (positive_z_points, cubemap_framebuffer_positive_z2.clone()),
                (negative_z_points, cubemap_framebuffer_negative_z2.clone()),
            ];

            for (corners, framebuffer) in cubemap_draws {
                second_commands.push(Command::Draw(Box::new(Draw::new(
                    gl,
                    CreateDraw {
                        mode: DrawMode::Triangles,
                        count: 3,
                        program: Some(Box::new(cubemap_program.clone())),
                        uniforms: HashMap::from([
                            (
                                "iResolution".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(tex_resolution.clone())),
                                }),
                            ),
                            (
                                "iFrame".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(i_frame.clone())),
                                }),
                            ),
                            (
                                "corners".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(corners)),
                                }),
                            ),
                            (
                                "iChannel0".to_string(),
                                UniformBinding::Sampler(UniformSampler {
                                    sampler: CreateSampler {
                                        min_filter: SamplerMinFilter::Nearest,
                                        mag_filter: SamplerMagFilter::Nearest,
                                        wrap_r: SamplerWrap::ClampToEdge,
                                        wrap_s: SamplerWrap::ClampToEdge,
                                        wrap_t: SamplerWrap::ClampToEdge,
                                        ..Default::default()
                                    },
                                    value: Some(Box::new(cubemap_framebuffer_texture1.clone())),
                                }),
                            ),
                        ]),
                        rasterize: Some(DrawRasterize {
                            framebuffer: Some(Box::new(framebuffer)),
                            viewport: Viewport {
                                x: Some(Box::new(0)),
                                y: Some(Box::new(0)),
                                width: Some(texture_width.clone()),
                                height: Some(texture_height.clone()),
                            },
                            draw_buffers: Some(vec![FramebufferDrawBuffer {
                                draw: true,
                                ..Default::default()
                            }]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)));
            }

            second_commands.push(Command::Draw(Box::new(Draw::new(
                gl,
                CreateDraw {
                    mode: DrawMode::Triangles,
                    count: 3,
                    program: Some(Box::new(image_program)),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_resolution.clone())),
                            }),
                        ),
                        (
                            "iFrame".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: Some(Box::new(i_frame.clone())),
                            }),
                        ),
                        (
                            "iChannel0".to_string(),
                            UniformBinding::Sampler(UniformSampler {
                                sampler: CreateSampler {
                                    min_filter: SamplerMinFilter::Nearest,
                                    mag_filter: SamplerMagFilter::Nearest,
                                    wrap_r: SamplerWrap::ClampToEdge,
                                    wrap_s: SamplerWrap::ClampToEdge,
                                    wrap_t: SamplerWrap::ClampToEdge,
                                    ..Default::default()
                                },
                                value: Some(Box::new(cubemap_framebuffer_texture2.clone())),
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
                            draw: true,
                            ..Default::default()
                        }]),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )?)));

            second_commands.push(Command::Copy(Copy::BlitFramebuffer(BlitFramebuffer::new(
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

            let rendering_loop = RenderingLoop::new_double(first_commands, second_commands);

            Ok((rendering_loop, resources))
        },
        move |ExampleContext { window_size, .. }| {
            *window_width_update.lock() = window_size.0;
            *window_height_update.lock() = window_size.1;

            let mut i_resolution_raw = i_resolution_update.lock();
            let i_resolution_value = i_resolution_raw
                .as_mut_float32()
                .ok_or("iResolution should be a float")?;
            i_resolution_value[0] = window_size.0 as f32;
            i_resolution_value[1] = window_size.1 as f32;

            let mut i_frame_raw = i_frame_update.lock();
            let i_frame_value = i_frame_raw
                .as_mut_int32()
                .ok_or("iFrame should be an int")?;
            i_frame_value[0] += 1;

            Ok(())
        },
    )?;

    Ok(())
}
