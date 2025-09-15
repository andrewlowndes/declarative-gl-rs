#![allow(clippy::undocumented_unsafe_blocks)]

use declarative_gl::*;
use eframe::egui_glow;
use egui::{PaintCallbackInfo, Response, Widget};
use egui_glow::glow;
use parking_lot::Mutex;
use std::{collections::HashMap, sync::Arc};

/*
pub struct App {
    /// Behind an `Arc<Mutex<…>>` so we can pass it to [`egui::PaintCallback`] and paint later.
    rotating_triangle: Arc<Mutex<RotatingTriangle>>,
    angle: f32,
}

impl App {
    pub fn new<'a>(
        cc: &'a eframe::CreationContext<'a>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let gl = cc.gl.as_ref().ok_or("Could not find opengl")?;

        Ok(Self {
            rotating_triangle: Arc::new(Mutex::new(RotatingTriangle::new(gl)?)),
            angle: 0.0,
        })
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label("The triangle is being painted using ");
                        ui.hyperlink_to("glow", "https://github.com/grovesNL/glow");
                        ui.label(" (OpenGL).");
                    });
                    ui.label("It's not a very impressive demo, but it shows you can embed 3D inside of egui.");

                    egui::Frame::canvas(ui.style()).show(ui, |ui| {
                        self.custom_painting(ui);
                    });
                    ui.label("Drag to rotate!");
                });
        });
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        if let Some(gl) = gl {
            self.rotating_triangle.lock().destroy(gl);
        }
    }
}

impl App {
    fn custom_painting(&mut self, ui: &mut egui::Ui) {
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(300.0), egui::Sense::drag());

        self.angle += response.drag_motion().x * 0.01;

        // Clone locals so we can move them into the paint callback:
        let angle = self.angle;
        let rotating_triangle = self.rotating_triangle.clone();

        let cb = egui_glow::CallbackFn::new(move |_info, painter| {
            rotating_triangle.lock().paint(painter.gl(), angle);
        });

        let callback = egui::PaintCallback {
            rect,
            callback: Arc::new(cb),
        };
        ui.painter().add(callback);
    }
}

struct RotatingTriangle {
    program: glow::Program,
    vertex_array: glow::VertexArray,
}

#[expect(unsafe_code)] // we need unsafe code to use glow
impl RotatingTriangle {
    fn new(gl: &glow::Context) -> Result<Self, Box<dyn std::error::Error>> {
        use glow::HasContext as _;

        let shader_version = egui_glow::ShaderVersion::get(gl);

        unsafe {
            let program = gl.create_program()?;

            let (vertex_shader_source, fragment_shader_source) = (
                r#"
                    const vec2 verts[3] = vec2[3](
                        vec2(0.0, 1.0),
                        vec2(-1.0, -1.0),
                        vec2(1.0, -1.0)
                    );
                    const vec4 colors[3] = vec4[3](
                        vec4(1.0, 0.0, 0.0, 1.0),
                        vec4(0.0, 1.0, 0.0, 1.0),
                        vec4(0.0, 0.0, 1.0, 1.0)
                    );
                    out vec4 v_color;
                    uniform float u_angle;
                    void main() {
                        v_color = colors[gl_VertexID];
                        gl_Position = vec4(verts[gl_VertexID], 0.0, 1.0);
                        gl_Position.x *= cos(u_angle);
                    }
                "#,
                r#"
                    precision mediump float;
                    in vec4 v_color;
                    out vec4 out_color;
                    void main() {
                        out_color = v_color;
                    }
                "#,
            );

            let shader_sources = [
                (glow::VERTEX_SHADER, vertex_shader_source),
                (glow::FRAGMENT_SHADER, fragment_shader_source),
            ];

            let mut shaders = vec![];

            for (shader_type, shader_source) in shader_sources {
                let shader = gl.create_shader(shader_type)?;
                gl.shader_source(
                    shader,
                    &format!(
                        "{}\n{}",
                        shader_version.version_declaration(),
                        shader_source
                    ),
                );
                gl.compile_shader(shader);
                assert!(
                    gl.get_shader_compile_status(shader),
                    "Failed to compile custom_3d_glow {shader_type}: {}",
                    gl.get_shader_info_log(shader)
                );

                gl.attach_shader(program, shader);
                shaders.push(shader);
            }

            gl.link_program(program);
            assert!(
                gl.get_program_link_status(program),
                "{}",
                gl.get_program_info_log(program)
            );

            for shader in shaders {
                gl.detach_shader(program, shader);
                gl.delete_shader(shader);
            }

            let vertex_array = gl.create_vertex_array()?;

            Ok(Self {
                program,
                vertex_array,
            })
        }
    }

    fn destroy(&self, gl: &glow::Context) {
        use glow::HasContext as _;
        unsafe {
            gl.delete_program(self.program);
            gl.delete_vertex_array(self.vertex_array);
        }
    }

    fn paint(&self, gl: &glow::Context, angle: f32) {
        use glow::HasContext as _;
        unsafe {
            gl.use_program(Some(self.program));
            gl.uniform_1_f32(
                gl.get_uniform_location(self.program, "u_angle").as_ref(),
                angle,
            );
            gl.bind_vertex_array(Some(self.vertex_array));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}
*/

struct App {
    example: Arc<Mutex<Example>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, BoxedError> {
        let gl = cc
            .gl
            .as_ref()
            .expect("You need to run eframe with the glow backend")
            .clone();

        let example = Example::new(gl)?;

        Ok(Self {
            example: Arc::new(Mutex::new(example)),
        })
    }

    fn custom_painting(&mut self, ui: &mut egui::Ui) {
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(300.0), egui::Sense::drag());

        // Clone locals so we can move them into the paint callback:
        let example = self.example.clone();

        // using callbacks is not something we can do really since in wasm the gl structures are not Send!
        let callback = egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, _painter| {
                let mut writer = example.lock();
                writer.paint(info, response.clone());
            })),
        };

        ui.painter().add(callback);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                egui::Label::new("The triangle is being painted using glow (OpenGL)")
                    .selectable(false)
                    .ui(ui)
            });

            egui::Frame::canvas(ui.style()).show(ui, |ui| {
                self.custom_painting(ui);
            });
            egui::Label::new("Drag to rotate!").selectable(false).ui(ui)
        });
    }
}

struct Example {
    gl: Arc<glow::Context>,
    angle: Arc<Mutex<LocalArray>>,
    viewport_x: Arc<Mutex<i32>>,
    viewport_y: Arc<Mutex<i32>>,
    viewport_width: Arc<Mutex<u32>>,
    viewport_height: Arc<Mutex<u32>>,
    clip_x: Arc<Mutex<i32>>,
    clip_y: Arc<Mutex<i32>>,
    clip_width: Arc<Mutex<u32>>,
    clip_height: Arc<Mutex<u32>>,

    rendering_loop: RenderingLoop<'static, glow::Context>,
}

impl Example {
    fn new(gl: Arc<glow::Context>) -> Result<Self, BoxedError> {
        let angle = Arc::new(Mutex::new(LocalArray::Float32(vec![0.0])));
        let viewport_x = Arc::new(Mutex::new(0_i32));
        let viewport_y = Arc::new(Mutex::new(0_i32));
        let viewport_width = Arc::new(Mutex::new(0_u32));
        let viewport_height = Arc::new(Mutex::new(0_u32));
        let clip_x = Arc::new(Mutex::new(0_i32));
        let clip_y = Arc::new(Mutex::new(0_i32));
        let clip_width = Arc::new(Mutex::new(0_u32));
        let clip_height = Arc::new(Mutex::new(0_u32));

        let shader = Arc::new(Shader::new(
            Arc::clone(&gl),
            CreateShader {
                vertex_shader: ShaderStage {
                    source: r#"
                    const vec2 verts[3] = vec2[3](
                        vec2(0.0, 1.0),
                        vec2(-1.0, -1.0),
                        vec2(1.0, -1.0)
                    );
                    const vec4 colors[3] = vec4[3](
                        vec4(1.0, 0.0, 0.0, 1.0),
                        vec4(0.0, 1.0, 0.0, 1.0),
                        vec4(0.0, 0.0, 1.0, 1.0)
                    );

                    out vec4 v_color;

                    uniform float u_angle;

                    void main() {
                        v_color = colors[gl_VertexID];
                        gl_Position = vec4(verts[gl_VertexID], 0.0, 1.0);
                        gl_Position.x *= cos(u_angle);
                    }

                    "#
                    .to_string(),
                },
                fragment_shader: ShaderStage {
                    source: r#"
                    precision mediump float;

                    in vec4 v_color;

                    out vec4 out_color;

                    void main() {
                        out_color = v_color;
                    }
                    "#
                    .to_string(),
                },
                ..Default::default()
            },
        )?);

        let rendering_loop = RenderingLoop::new(vec![
            /*Command::Clear(Clear::new(
                CreateClear {
                    color_attachments: Some(vec![ClearColor {
                        draw_buffer: 0,
                        color: Some(Box::new(vec![0.1, 0.2, 0.3, 1.0])),
                    }]),
                    ..Default::default()
                },
            )),*/
            Command::Draw(Box::new(Draw::new(
                Arc::clone(&gl),
                CreateDraw {
                    count: 3,
                    program: Some(Box::new(shader)),
                    uniforms: HashMap::from([(
                        "u_angle".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: Some(Box::new(angle.clone())),
                        }),
                    )]),
                    rasterize: Some(DrawRasterize {
                        viewport: Viewport {
                            x: Some(Box::new(viewport_x.clone())),
                            y: Some(Box::new(viewport_y.clone())),
                            width: Some(Box::new(viewport_width.clone())),
                            height: Some(Box::new(viewport_height.clone())),
                        },
                        scissor_test: Some(ScissorTest {
                            x: Some(Box::new(clip_x.clone())),
                            y: Some(Box::new(clip_y.clone())),
                            width: Some(Box::new(clip_width.clone())),
                            height: Some(Box::new(clip_height.clone())),
                        }),
                        draw_buffers: Some(vec![FramebufferDrawBuffer {
                            draw: true,
                            ..Default::default()
                        }]),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )?)),
        ]);

        Ok(Self {
            gl,
            rendering_loop,
            angle,
            viewport_x,
            viewport_y,
            viewport_width,
            viewport_height,
            clip_x,
            clip_y,
            clip_width,
            clip_height,
        })
    }

    fn paint(&mut self, info: PaintCallbackInfo, response: Response) {
        {
            let mut angle = self.angle.lock();
            let angle_val = angle.as_mut_float32().unwrap();
            angle_val[0] += response.drag_motion().x * 0.01;

            //let viewport_size = info.viewport_in_pixels();
            // need to bake own viewport settings so we get the clipping behaviour when resizing
            let left_px = (info.pixels_per_point * info.viewport.min.x).round() as i32;
            let top_px = (info.pixels_per_point * info.viewport.min.y).round() as i32;
            let right_px = (info.pixels_per_point * info.viewport.max.x).round() as i32;
            let bottom_px = (info.pixels_per_point * info.viewport.max.y).round() as i32;

            let width_px = right_px - left_px;
            let height_px = bottom_px - top_px;
            let from_bottom_px = info.screen_size_px[1] as i32 - height_px - top_px;

            *self.viewport_x.lock() = left_px;
            *self.viewport_y.lock() = from_bottom_px;
            *self.viewport_width.lock() = width_px as u32;
            *self.viewport_height.lock() = height_px as u32;

            let clip_size = info.clip_rect_in_pixels();

            *self.clip_x.lock() = clip_size.left_px;
            *self.clip_y.lock() = clip_size.from_bottom_px;
            *self.clip_width.lock() = clip_size.width_px as u32;
            *self.clip_height.lock() = clip_size.height_px as u32;
        }

        self.rendering_loop.run(&self.gl).ok();
    }
}

// When compiling to web using trunk:
#[cfg(target_arch = "wasm32")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use eframe::wasm_bindgen::JsCast as _;

    // Redirect `log` message to `console.log` and friends:
    //eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Failed to find the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not a HtmlCanvasElement");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(App::new(cc).unwrap()))),
            )
            .await;

        // Remove the loading text and spinner:
        if let Some(loading_text) = document.get_element_by_id("loading_text") {
            match start_result {
                Ok(_) => {
                    loading_text.remove();
                }
                Err(e) => {
                    loading_text.set_inner_html(
                        "<p> The app has crashed. See the developer console for details. </p>",
                    );
                    panic!("Failed to start eframe: {e:?}");
                }
            }
        }
    });

    Ok(())
}
