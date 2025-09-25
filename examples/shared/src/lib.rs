// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use declarative_gl::*;
use eframe::{egui, egui_glow, glow};
use egui::Frame;
use parking_lot::Mutex;
use std::sync::Arc;

pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub struct PaintContext {
    pub viewport: Viewport, 
    pub response: egui::Response,
}

pub trait Example {
    fn init(&mut self, gl: &glow::Context) -> Result<(), BoxedError>;
    fn paint(&mut self, gl: &glow::Context, ctx: PaintContext) -> Result<(), BoxedError>;
    fn delete(&mut self, gl: &glow::Context);
}

struct App {
    example: Arc<Mutex<Box<dyn Example + Send + Sync>>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, mut example: Box<dyn Example + Send + Sync>) -> Result<Self, BoxedError> {
        let gl = cc
            .gl
            .as_ref()
            .expect("You need to run eframe with the glow backend")
            .clone();

        example.init(gl.as_ref())?;

        Ok(Self {
            example: Arc::new(Mutex::new(example)),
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

            // using callbacks is not something we can do really since in wasm the gl structures are not Send!
            let callback = egui::PaintCallback {
                rect,
                callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                    let mut writer = example.lock();

                    // need to bake own viewport settings so we get the clipping behaviour when resizing
                    let viewport_x = (info.pixels_per_point * info.viewport.min.x).round() as i32;
                    let top_px = (info.pixels_per_point * info.viewport.min.y).round() as i32;
                    let right_px = (info.pixels_per_point * info.viewport.max.x).round() as i32;
                    let bottom_px = (info.pixels_per_point * info.viewport.max.y).round() as i32;
                    let viewport_width = (right_px - viewport_x) as u32;
                    let viewport_height = (bottom_px - top_px) as u32;
                    let viewport_y = (info.screen_size_px[1] - viewport_height) as i32 - top_px;

                    let viewport = Viewport { x: viewport_x, y: viewport_y, width: viewport_width, height: viewport_height };

                    writer.paint(&painter.gl(), PaintContext { viewport, response: response.clone() }).unwrap();
                })),
            };

            ui.painter().add(callback);
        });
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
        renderer: eframe::Renderer::Glow,
        hardware_acceleration: eframe::HardwareAcceleration::Required,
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
