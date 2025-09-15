// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use declarative_gl::*;
use eframe::{egui, egui_glow, glow};
use egui::{Label, PaintCallbackInfo, Response, Widget};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

struct App {
    example: Arc<RwLock<Example>>,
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
            example: Arc::new(RwLock::new(example)),
        })
    }

    fn custom_painting(&mut self, ui: &mut egui::Ui) {
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(300.0), egui::Sense::drag());

        // Clone locals so we can move them into the paint callback:
        let example = self.example.clone();

        let callback = egui::PaintCallback {
            rect,
            callback: std::sync::Arc::new(egui_glow::CallbackFn::new(move |info, _painter| {
                let mut writer = example.write().unwrap();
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
                Label::new("The triangle is being painted using glow (OpenGL)")
                    .selectable(false)
                    .ui(ui)
            });

            egui::Frame::canvas(ui.style()).show(ui, |ui| {
                self.custom_painting(ui);
            });
            Label::new("Drag to rotate!").selectable(false).ui(ui)
        });
    }
}

struct Example {
    angle: Arc<RwLock<LocalArray>>,
    viewport_x: Arc<RwLock<i32>>,
    viewport_y: Arc<RwLock<i32>>,
    viewport_width: Arc<RwLock<u32>>,
    viewport_height: Arc<RwLock<u32>>,
    clip_x: Arc<RwLock<i32>>,
    clip_y: Arc<RwLock<i32>>,
    clip_width: Arc<RwLock<u32>>,
    clip_height: Arc<RwLock<u32>>,

    rendering_loop: RenderingLoop<'static, glow::Context>,
}

impl Example {
    fn new(gl: Arc<glow::Context>) -> Result<Self, BoxedError> {
        let shader_version = if cfg!(target_arch = "wasm32") {
            "#version 300 es"
        } else {
            "#version 330"
        };

        let angle = Arc::new(RwLock::new(LocalArray::Float32(vec![0.0])));
        let viewport_x = Arc::new(RwLock::new(0_i32));
        let viewport_y = Arc::new(RwLock::new(0_i32));
        let viewport_width = Arc::new(RwLock::new(0_u32));
        let viewport_height = Arc::new(RwLock::new(0_u32));
        let clip_x = Arc::new(RwLock::new(0_i32));
        let clip_y = Arc::new(RwLock::new(0_i32));
        let clip_width = Arc::new(RwLock::new(0_u32));
        let clip_height = Arc::new(RwLock::new(0_u32));

        let shader = Shader::new(
            Arc::clone(&gl),
            CreateShader {
                vertex_shader: ShaderStage {
                    source: [
                        shader_version,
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
                    ]
                    .into_iter()
                    .collect(),
                },
                fragment_shader: ShaderStage {
                    source: [
                        shader_version,
                        r#"
                    precision mediump float;

                    in vec4 v_color;

                    out vec4 out_color;

                    void main() {
                        out_color = v_color;
                    }
                    "#,
                    ]
                    .into_iter()
                    .collect(),
                },
                ..Default::default()
            },
        )?;

        let rendering_loop = RenderingLoop::new(
            Arc::clone(&gl),
            vec![
                /*Command::Clear(Clear::new(
                    Arc::clone(&gl),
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
            ],
        );

        Ok(Self {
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
            let mut angle = self.angle.write().unwrap();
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

            *self.viewport_x.write().unwrap() = left_px;
            *self.viewport_y.write().unwrap() = from_bottom_px;
            *self.viewport_width.write().unwrap() = width_px as u32;
            *self.viewport_height.write().unwrap() = height_px as u32;

            let clip_size = info.clip_rect_in_pixels();

            *self.clip_x.write().unwrap() = clip_size.left_px;
            *self.clip_y.write().unwrap() = clip_size.from_bottom_px;
            *self.clip_width.write().unwrap() = clip_size.width_px as u32;
            *self.clip_height.write().unwrap() = clip_size.height_px as u32;
        }

        self.rendering_loop.run().ok();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([350.0, 380.0]),
        multisampling: 0,
        renderer: eframe::Renderer::Glow,
        hardware_acceleration: eframe::HardwareAcceleration::Required,
        ..Default::default()
    };

    eframe::run_native(
        "Example",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)?))),
    )
}
