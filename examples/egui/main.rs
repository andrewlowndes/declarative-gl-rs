// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use declarative_gl::*;
use eframe::{egui, egui_glow, glow};
use egui::{Label, PaintCallbackInfo, Response, Widget};
use parking_lot::Mutex;
use std::{collections::HashMap, sync::Arc};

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

        let example = Example::new(gl.as_ref())?;

        Ok(Self {
            example: Arc::new(Mutex::new(example)),
        })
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
                let (rect, response) =
                    ui.allocate_exact_size(egui::Vec2::splat(300.0), egui::Sense::drag());

                // Clone locals so we can move them into the paint callback:
                let example = self.example.clone();

                // using callbacks is not something we can do really since in wasm the gl structures are not Send!
                let callback = egui::PaintCallback {
                    rect,
                    callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                        let mut writer = example.lock();
                        writer.paint(&painter.gl(), info, response.clone()).unwrap();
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
    }
}

struct Example {
    angle: LocalArray,
    shader: Shader,
    bindings: Bindings,
}

impl Example {
    fn new(gl: &glow::Context) -> Result<Self, BoxedError> {
        let angle = LocalArray::Float32(Vec::from([0.0]));

        let shader = Shader::new(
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

        let bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&shader),
                ..Default::default()
            },
        )?;

        Ok(Example {
            angle,
            shader,
            bindings,
        })
    }

    fn paint(
        &mut self,
        gl: &glow::Context,
        info: PaintCallbackInfo,
        response: Response,
    ) -> Result<(), BoxedError> {
        self.angle
            .as_mut_float32()
            .map(|angle| angle[0] += response.drag_motion().x * 0.01);

        //let viewport_size = info.viewport_in_pixels();
        // need to bake own viewport settings so we get the clipping behaviour when resizing
        let left_px = (info.pixels_per_point * info.viewport.min.x).round() as i32;
        let top_px = (info.pixels_per_point * info.viewport.min.y).round() as i32;
        let right_px = (info.pixels_per_point * info.viewport.max.x).round() as i32;
        let bottom_px = (info.pixels_per_point * info.viewport.max.y).round() as i32;

        let width_px = right_px - left_px;
        let height_px = bottom_px - top_px;
        let from_bottom_px = info.screen_size_px[1] as i32 - height_px - top_px;

        let clip_size = info.clip_rect_in_pixels();

        let viewport_x = left_px;
        let viewport_y = from_bottom_px;
        let viewport_width = width_px as u32;
        let viewport_height = height_px as u32;

        let clip_x = clip_size.left_px;
        let clip_y = clip_size.from_bottom_px;
        let clip_width = clip_size.width_px as u32;
        let clip_height = clip_size.height_px as u32;

        self.bindings.draw(
            gl,
            Draw {
                count: 3,
                shader: Some(&self.shader),
                uniforms: HashMap::from([(
                    "u_angle".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray { value: &self.angle }),
                )]),
                rasterize: Some(DrawRasterize {
                    viewport: Viewport {
                        x: Some(viewport_x),
                        y: Some(viewport_y),
                        width: Some(viewport_width),
                        height: Some(viewport_height),
                    },
                    scissor_test: Some(ScissorTest {
                        x: Some(clip_x),
                        y: Some(clip_y),
                        width: Some(clip_width),
                        height: Some(clip_height),
                    }),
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
        self.shader.delete(gl);
    }
}

#[cfg(not(target_arch = "wasm32"))]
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
