#![allow(clippy::undocumented_unsafe_blocks)]

use declarative_gl::*;
use eframe::{egui, egui_glow, glow};
use egui::{Label, PaintCallbackInfo, Response, Widget};
use parking_lot::Mutex;
use std::{collections::HashMap, sync::Arc};

struct App<'a> {
    example: Arc<Mutex<Example<'static>>>,
    resources: Resources<'a, glow::Context>,
}

impl<'a> App<'a> {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, BoxedError> {
        let gl = cc
            .gl
            .as_ref()
            .expect("You need to run eframe with the glow backend")
            .clone();

        let mut resources = Resources::new();

        let example = Example::new(gl.as_ref(), &mut resources)?;

        Ok(Self {
            example: dynamic(example),
            resources,
        })
    }
}

impl<'a> eframe::App for App<'a> {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                Label::new("The triangle is being painted using glow (OpenGL)")
                    .selectable(false)
                    .ui(ui)
            });

            egui::Frame::canvas(ui.style()).show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::Vec2::splat(300.0), egui::Sense::drag());

                // Clone locals so we can move them into the paint callback:
                let example = self.example.clone();

                // using callbacks is not something we can do really since in wasm the gl structures are not Send!
                let callback = egui::PaintCallback {
                    rect,
                    callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                        let mut writer = example.lock();
                        writer.paint(&painter.gl(), info, response.clone());
                    })),
                };

                ui.painter().add(callback);
            });
            Label::new("Drag to rotate!").selectable(false).ui(ui)
        });
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        let Some(gl) = gl else {
            return;
        };

        self.example.lock().delete(gl);
        self.resources.delete(gl);
    }
}

struct Example<'a> {
    angle: Arc<Mutex<LocalArray>>,
    viewport_x: Arc<Mutex<i32>>,
    viewport_y: Arc<Mutex<i32>>,
    viewport_width: Arc<Mutex<u32>>,
    viewport_height: Arc<Mutex<u32>>,
    clip_x: Arc<Mutex<i32>>,
    clip_y: Arc<Mutex<i32>>,
    clip_width: Arc<Mutex<u32>>,
    clip_height: Arc<Mutex<u32>>,
    rendering_loop: RenderingLoop<'a, glow::Context>,
}

impl<'a> Example<'a> {
    fn new(
        gl: &glow::Context,
        resources: &mut Resources<'a, glow::Context>,
    ) -> Result<Self, BoxedError> {
        let angle = dynamic(LocalArray::Float32(vec![0.0]));
        let viewport_x = dynamic(0_i32);
        let viewport_y = dynamic(0_i32);
        let viewport_width = dynamic(0_u32);
        let viewport_height = dynamic(0_u32);
        let clip_x = dynamic(0_i32);
        let clip_y = dynamic(0_i32);
        let clip_width = dynamic(0_u32);
        let clip_height = dynamic(0_u32);

        let shader = resources.new_shader(
            gl,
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
        )?;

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
                gl,
                CreateDraw {
                    count: 3,
                    program: Some(Box::new(shader.clone())),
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

        Ok(Example {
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

    fn paint(&mut self, gl: &glow::Context, info: PaintCallbackInfo, response: Response) {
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

        self.rendering_loop.run(&gl).ok();
    }

    fn delete(&self, gl: &glow::Context) {
        self.rendering_loop.delete(gl);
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
