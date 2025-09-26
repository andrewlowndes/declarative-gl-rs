// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use chrono::Utc;
use declarative_gl::{ LocalArray, BoxedError };
use eframe::{egui, egui_glow, glow::{self, HasContext}};
use egui::Frame;
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub struct PaintContext {
    pub viewport: Viewport, 
    pub response: egui::Response,
    pub mouse_pos: LocalArray,
    pub frame_number: LocalArray,
    pub time: LocalArray,
}

pub trait Example {
    fn init(&mut self, egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError>;
    fn paint(&mut self, gl: &glow::Context, ctx: PaintContext) -> Result<(), BoxedError>;
    fn delete(&mut self, gl: &glow::Context);
}

struct App {
    example: Arc<Mutex<Box<dyn Example + Send + Sync>>>,
    mouse_previously_down: Arc<Mutex<bool>>,
    mouse_pos: Arc<Mutex<LocalArray>>,
    frame_number: Arc<Mutex<LocalArray>>,
    start_time: Arc<Mutex<i64>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, mut example: Box<dyn Example + Send + Sync>) -> Result<Self, BoxedError> {
        let gl = cc
            .gl
            .as_ref()
            .expect("You need to run eframe with the glow backend")
            .clone();

        let egui_ctx = cc.egui_ctx.clone();

        // undo egui glow state
        unsafe {
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.bind_vertex_array(None);
        }

        example.init(egui_ctx, gl.as_ref())?;

        Ok(Self {
            example: Arc::new(Mutex::new(example)),
            mouse_previously_down: Arc::new(Mutex::new(false)),
            mouse_pos: Arc::new(Mutex::new(LocalArray::Float32(vec![0.0, 0.0, 0.0, 0.0]))),
            frame_number: Arc::new(Mutex::new(LocalArray::Int32(vec![0]))),
            start_time: Arc::new(Mutex::new(Utc::now().timestamp_millis())),
        })
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());

            // Clone locals so we can move them into the paint callback:
            let example = self.example.clone();
            let mouse_pos = self.mouse_pos.clone();
            let mouse_previously_down = self.mouse_previously_down.clone();
            let frame_number = self.frame_number.clone();
            let start_time = self.start_time.clone();

            // using callbacks is not something we can do really since in wasm the gl structures are not Send!
            let callback = egui::PaintCallback {
                rect,
                callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                    let gl = painter.gl();

                    // undo egui glow state
                    unsafe {
                        gl.disable(glow::SCISSOR_TEST);
                        gl.disable(glow::BLEND);
                    }
                    
                    // need to bake own viewport settings so we get the clipping behaviour when resizing
                    let viewport_x = (info.pixels_per_point * info.viewport.min.x).round() as i32;
                    let top_px = (info.pixels_per_point * info.viewport.min.y).round() as i32;
                    let right_px = (info.pixels_per_point * info.viewport.max.x).round() as i32;
                    let bottom_px = (info.pixels_per_point * info.viewport.max.y).round() as i32;
                    let viewport_width = (right_px - viewport_x) as u32;
                    let viewport_height = (bottom_px - top_px) as u32;
                    let viewport_y = (info.screen_size_px[1] as i32 - viewport_height as i32) - top_px;

                    let viewport = Viewport { x: viewport_x, y: viewport_y, width: viewport_width, height: viewport_height };

                    let mut mouse_previously_down = mouse_previously_down.lock();
                    let mut mouse_pos = mouse_pos.lock();
                    let mut frame_number = frame_number.lock();

                    if response.is_pointer_button_down_on() {
                        let cursor_pos = response.interact_pointer_pos().unwrap_or_default() * info.pixels_per_point;

                        if let Some(mouse_pos) = mouse_pos.as_mut_float32() {
                            mouse_pos[0] = cursor_pos.x;
                            mouse_pos[1] = viewport.height as f32 - cursor_pos.y;

                            if !*mouse_previously_down {
                                mouse_pos[2] = cursor_pos.x;
                                mouse_pos[3] = viewport.height as f32 - cursor_pos.y;
                            }
                        }

                        *mouse_previously_down = true;
                    } else {
                        *mouse_previously_down = false;
                    }

                    let time = LocalArray::Float32(vec![(Utc::now().timestamp_millis() - *start_time.lock()) as f32 / 1000.0]);

                    let mut example = example.lock();
                    example.paint(&gl, PaintContext { viewport, response: response.clone(), mouse_pos: mouse_pos.clone(), frame_number: frame_number.clone(), time, }).unwrap();

                    frame_number.as_mut_int32().map(|frame_number| frame_number[0] += 1);
                })),
            };

            ui.painter().add(callback);
        });

        ctx.request_repaint();
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        let Some(gl) = gl else {
            return;
        };

        self.example.lock().delete(gl);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn init<E: Example + Send + Sync + 'static>(example: E) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        multisampling: 0,
        vsync: true,
        renderer: eframe::Renderer::Glow,
        hardware_acceleration: eframe::HardwareAcceleration::Required,
        dithering: false,
        depth_buffer: 16,
        ..Default::default()
    };

    eframe::run_native(
        "Example",
        options,
        Box::new(move |cc| {
            let app = App::new(cc, Box::new(example)).unwrap();

            Ok(Box::new(app))
        }),
    ).unwrap();
}
