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

            let triangle_count = 65536;

            let geo_shader_code = r#"

            // UV6(idx) gives 0,0->1,1 coordinates for a group of 6 vertices (2 trianges = 1 quad)
            //
            //  0,1     1,1   4-----3
            //    +-----+     |   /   2
            //    |     |     | /   / |
            //    |     |     5   /   |
            //    +-----+       0-----1
            //  0,0     1,0
            //vec2 UV6(int idx) { int i3=idx/3; idx-=i3*3; vec2 uv=vec2((idx&1)|(idx>>1),idx>>1); return uv+float(i3&1)*(1.-2.*uv); }
            vec2 UV6(int idx) { int i3=idx/3; idx-=i3*3; ivec2 uv=ivec2(idx&1,0)|(idx>>1); return vec2(uv+(i3&1)*(1-2*uv)); }

            #define FRUSTUM(l,r,b,t,n,f) mat4( 2.*(n)/((r)-(l)),0,0,0, 0,2.*(n)/((t)-(b)),0,0, ((r)+(l))/((r)-(l)),((t)+(b))/((t)-(b)), ((n)+(f))/((n)-(f)),-1, 0,0,2.*(f)*(n)/((n)-(f)),0 )
            #define PIH 1.57079632679
            #define THNUM 102
            #define PHNUM 320

            void mainGeom( out vec4 vertCoord, out vec4 vertAttrib[3], int vertIndex )
            {
                vec2 idx2=vec2(vertIndex/6/THNUM,vertIndex/6%THNUM)+UV6(vertIndex);
                vec4 cs=cos((idx2/vec2(PHNUM,THNUM)).xxyy*PIH*4.-vec2(0,PIH).xyxy);
                // position, normal of torus
                vec3 n=vec3(cs.xy*cs.z,cs.w), pos=vec3(cs.xy,0)+n*.25;
                vec3 pos0 = pos;
                // rotate object
                pos.xz*=mat2( cos( iMouse.x/100. + PIH*vec4(0,1,-1,0) ) );
                pos.yz*=mat2( cos(-iMouse.y/100. + PIH*vec4(0,1,-1,0) ) );
                // zoom in/out
                pos.z -= 2.*exp2(-0.0/5000.);
                // projection
                float aspect=iResolution.y/iResolution.x;
                vertCoord = FRUSTUM(-.1,.1,-.1*aspect,.1*aspect,.1,100.)*vec4(pos,1);
                // no translations, rotations, frustum when we capture obj
                //if(iCaptureGeom!=0) vertCoord = vec4(pos0,1);
                // normal and uv -> fragment shader
                vertAttrib[0] = vec4(n,1);
                vertAttrib[1] = vec4(idx2,0,0);
            }

            void mainFragment( out vec4 fragColor, vec4 fragCoord, vec4 vertAttrib[3] )
            {
                vec3 n  = vertAttrib[0].xyz;
                vec2 uv = vertAttrib[1].xy;  // 0,0..PHNUM,THNUM
                vec2 uvq=fract(uv); // uv of quad 0,0..1,1
                fragColor.xyz = n*.5+.5;
                fragColor.xyz *= 1.5-2.*dot(uvq-.5,uvq-.5);
                fragColor.w = 1.;
            }
            "#;

            let shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: [
                            r#"#version 430 core

                    uniform vec2 iResolution;
                    uniform vec4 iMouse;

                    void mainGeom( out vec4 vertCoord, out vec4 vertAttrib[3], int vertIndex );

                    out vec4 varyingVertAttrib[3];

                    void main() {
                        vec4 position = vec4(0.0, 0.0, 0.0, 1.0);
                        vec4 vertAttrib[3] = vec4[3](
                            vec4(0.0),
                            vec4(0.0),
                            vec4(0.0)
                        );

                        mainGeom(position, vertAttrib, gl_VertexID);
                        varyingVertAttrib = vertAttrib;
                        gl_Position = position;
                    }
                    "#,
                            geo_shader_code,
                        ]
                        .concat()
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: [
                            r#"#version 430 core
                    precision highp float;

                    uniform vec2 iResolution;
                    uniform float iTime;
                    uniform vec4 iMouse;

                    in vec4 varyingVertAttrib[3];

                    out vec4 fragColor;

                    void mainFragment(out vec4 fragColor, vec4 fragCoord, vec4 vertAttrib[3]);

                    void main() {
                        vec4 color = vec4(0.0, 0.0, 0.0, 1.0);
                        mainFragment(color, gl_FragCoord, varyingVertAttrib);
                        fragColor = color;
                    }
                    "#,
                            geo_shader_code,
                        ]
                        .concat()
                        .to_string(),
                    },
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
                            clear_depth: Some(Box::new(1.0)),
                            ..Default::default()
                        },
                    )),
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            mode: DrawMode::Triangles,
                            count: triangle_count * 3,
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
                            ]),
                            rasterize: Some(DrawRasterize {
                                depth_test: Some(DepthTest {
                                    func: DepthFunc::Less,
                                    z_near: 0.0,
                                    z_far: 1.0,
                                    mask: true,
                                    ..Default::default()
                                }),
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
