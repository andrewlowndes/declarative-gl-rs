use declarative_gl::*;
use std::collections::HashMap;

struct Resources {
    shader: Shader,
    bindings: Bindings,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.shader.delete(gl);
        self.bindings.delete(gl);
    }
}

struct Demo {
    triangle_count: u32,
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            triangle_count: 65536,
            resources: None,
        }
    }
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let geo_shader_code = include_str!("geo_shader.glsl");

        let shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: [
                        r#"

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
                        r#"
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

        let bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&shader),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources { shader, bindings });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_ref() else {
            return Ok(());
        };

        DEFAULT_FRAMEBUFFER.clear(
            gl,
            Clear {
                color_attachments: Some(vec![ClearColor {
                    draw_buffer: 0,
                    color: Vec::from([0.0, 0.0, 0.0, 0.0]),
                }]),
                clear_depth: Some(1.0),
                ..Default::default()
            },
        )?;

        resources.bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: self.triangle_count * 3,
                shader: Some(&resources.shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &LocalArray::Float32(vec![
                                ctx.viewport.width as f32,
                                ctx.viewport.height as f32,
                            ]),
                        }),
                    ),
                    (
                        "iMouse".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.mouse_pos,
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
                        x: Some(ctx.viewport.x),
                        y: Some(ctx.viewport.y),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    draw_buffers: Some(vec![FramebufferDrawBuffer {
                        draw: true,
                        ..Default::default()
                    }]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        Ok(())
    }

    fn delete(&mut self, gl: &glow::Context) {
        self.resources
            .as_mut()
            .map(|resources| resources.delete(gl));
    }
}

fn main() {
    shared::init(Demo::default());
}
