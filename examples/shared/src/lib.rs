// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use chrono::Utc;
use declarative_gl::BoxedError;
use eframe::{
    egui, egui_glow,
    glow::{self, HasContext},
};
use egui::{Frame, Modifiers};
use parking_lot::Mutex;
use std::{collections::HashSet, sync::Arc};

#[derive(Debug, Clone)]
pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub struct PaintContext<'a> {
    pub viewport: Viewport,
    pub mouse_pos: &'a [f32; 4],
    pub frame_number: u32,
    pub time: f32,
    pub keys_down: &'a [bool; 256],
    pub keys_toggle: &'a [bool; 256],
    pub keys_changed: bool,
    pub has_focus: bool,
}

pub trait Example {
    fn init(&mut self, egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError>;
    fn paint(&mut self, gl: &glow::Context, ctx: PaintContext) -> Result<(), BoxedError>;
    fn delete(&mut self, gl: &glow::Context);
}

struct App {
    example: Arc<Mutex<Box<dyn Example + Send>>>,
    mouse_previously_down: Arc<Mutex<bool>>,
    mouse_pos: Arc<Mutex<[f32; 4]>>,
    frame_number: Arc<Mutex<u32>>,
    start_time: Arc<Mutex<i64>>,
    last_keys_down: HashSet<egui::Key>,
    last_modifiers: Modifiers,
    keys_down: Arc<Mutex<[bool; 256]>>,
    keys_toggle: Arc<Mutex<[bool; 256]>>,
    keys_changed: Arc<Mutex<bool>>,
}

impl App {
    fn new(
        cc: &eframe::CreationContext<'_>,
        mut example: Box<dyn Example + Send>,
    ) -> Result<Self, BoxedError> {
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
            mouse_pos: Arc::new(Mutex::new([0.0, 0.0, 0.0, 0.0])),
            frame_number: Arc::new(Mutex::new(0)),
            start_time: Arc::new(Mutex::new(Utc::now().timestamp_millis())),
            last_keys_down: Default::default(),
            last_modifiers: Default::default(),
            keys_down: Arc::new(Mutex::new([false; 256])),
            keys_toggle: Arc::new(Mutex::new([false; 256])),
            keys_changed: Arc::new(Mutex::new(false)),
        })
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // update the keyboard state on the app
        ctx.input(|input| {
            // check the keys down
            let keys_changed = input.keys_down != self.last_keys_down;
            let modifiers_changed = !input.modifiers.matches_exact(self.last_modifiers);
            let key_or_modifier_changed = keys_changed || modifiers_changed;

            if key_or_modifier_changed {
                let mut keys_added = Vec::new();
                let mut keys_removed = Vec::new();

                if keys_changed {
                    // added
                    for key in input.keys_down.difference(&self.last_keys_down) {
                        if let Some(code) = key_code(*key) {
                            keys_added.push(code as usize);
                        }
                    }

                    // removed
                    for key in self.last_keys_down.difference(&input.keys_down) {
                        if let Some(code) = key_code(*key) {
                            keys_removed.push(code as usize);
                        }
                    }

                    self.last_keys_down = input.keys_down.clone();
                }

                // check the modifiers
                if modifiers_changed {
                    match (input.modifiers.alt, self.last_modifiers.alt) {
                        (true, false) => keys_added.push(18),
                        (false, true) => keys_removed.push(18),
                        _ => {}
                    }

                    match (input.modifiers.command, self.last_modifiers.command) {
                        (true, false) => keys_added.push(17),
                        (false, true) => keys_removed.push(17),
                        _ => {}
                    }

                    match (input.modifiers.shift, self.last_modifiers.shift) {
                        (true, false) => keys_added.push(16),
                        (false, true) => keys_removed.push(16),
                        _ => {}
                    }

                    self.last_modifiers = input.modifiers;
                }

                let mut keys_down = self.keys_down.lock();
                let mut keys_toggle = self.keys_toggle.lock();

                for code in keys_added {
                    keys_down[code] = true;
                    keys_toggle[code] = !keys_toggle[code];
                }

                for code in keys_removed {
                    keys_down[code as usize] = false;
                }
            }

            *self.keys_changed.lock() = key_or_modifier_changed;
        });

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());

                // Clone locals so we can move them into the paint callback:
                let example = self.example.clone();
                let mouse_pos = self.mouse_pos.clone();
                let mouse_previously_down = self.mouse_previously_down.clone();
                let frame_number = self.frame_number.clone();
                let start_time = self.start_time.clone();
                let keys_down = self.keys_down.clone();
                let keys_toggle = self.keys_toggle.clone();
                let keys_changed = self.keys_changed.clone();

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
                        let viewport_x =
                            (info.pixels_per_point * info.viewport.min.x).round() as i32;
                        let top_px = (info.pixels_per_point * info.viewport.min.y).round() as i32;
                        let right_px = (info.pixels_per_point * info.viewport.max.x).round() as i32;
                        let bottom_px =
                            (info.pixels_per_point * info.viewport.max.y).round() as i32;
                        let viewport_width = (right_px - viewport_x) as u32;
                        let viewport_height = (bottom_px - top_px) as u32;
                        let viewport_y =
                            (info.screen_size_px[1] as i32 - viewport_height as i32) - top_px;

                        let viewport = Viewport {
                            x: viewport_x,
                            y: viewport_y,
                            width: viewport_width,
                            height: viewport_height,
                        };

                        let mut mouse_previously_down = mouse_previously_down.lock();
                        let mut mouse_pos = mouse_pos.lock();
                        let mut frame_number = frame_number.lock();
                        let keys_down = keys_down.lock();
                        let keys_toggle = keys_toggle.lock();
                        let keys_changed = keys_changed.lock();

                        if response.is_pointer_button_down_on() {
                            response.request_focus();

                            let cursor_pos = response.interact_pointer_pos().unwrap_or_default()
                                * info.pixels_per_point;

                            mouse_pos[0] = cursor_pos.x;
                            mouse_pos[1] = viewport.height as f32 - cursor_pos.y;

                            if !*mouse_previously_down {
                                mouse_pos[2] = cursor_pos.x;
                                mouse_pos[3] = viewport.height as f32 - cursor_pos.y;
                            }

                            *mouse_previously_down = true;
                        } else {
                            *mouse_previously_down = false;
                        }

                        // capture the keys that would otherwise shift focus
                        if response.has_focus() {
                            response.ctx.memory_mut(|mem| mem.set_focus_lock_filter(response.id, egui::EventFilter {
                                tab: true,
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                escape: false, // need this to escape fullscreen still
                            }));
                        }

                        let time =
                            (Utc::now().timestamp_millis() - *start_time.lock()) as f32 / 1000.0;

                        let ctx = PaintContext {
                            viewport,
                            mouse_pos: &mouse_pos,
                            frame_number: *frame_number,
                            time,
                            keys_down: &keys_down,
                            keys_toggle: &keys_toggle,
                            keys_changed: *keys_changed,
                            has_focus: response.has_focus(),
                        };

                        let mut example = example.lock();
                        example.paint(&gl, ctx).unwrap();

                        *frame_number += 1;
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

/**
* Code on par with web keycode 'which' for keyboard characters
* Modifiers are excluded, keys requiring modifiers output the same keycode without the modifier
* Notes:
*  - some keys are excluded as egui does not output keys for pause/caps lock/windows keys/select/num lock/scroll lock
*  - numpad and numeric keys are the same (uses the code for numerics)
*  - function keys only go from 1-12
*/
fn key_code(key: egui::Key) -> Option<u8> {
    Some(match key {
        egui::Key::Backspace => 8,
        egui::Key::Tab => 9,
        egui::Key::Enter => 13,
        egui::Key::Escape => 27,
        egui::Key::Space => 32,
        egui::Key::PageUp => 33,
        egui::Key::PageDown => 34,
        egui::Key::End => 35,
        egui::Key::Home => 36,
        egui::Key::ArrowLeft => 37,
        egui::Key::ArrowUp => 38,
        egui::Key::ArrowRight => 39,
        egui::Key::ArrowDown => 40,
        egui::Key::Insert => 45,
        egui::Key::Delete => 46,
        egui::Key::Num0 => 48,
        egui::Key::Num1 => 49,
        egui::Key::Num2 => 50,
        egui::Key::Num3 => 51,
        egui::Key::Num4 => 52,
        egui::Key::Num5 => 53,
        egui::Key::Num6 => 54,
        egui::Key::Num7 => 55,
        egui::Key::Num8 => 56,
        egui::Key::Num9 => 57,
        egui::Key::Semicolon => 59,
        egui::Key::Equals => 61,
        egui::Key::A => 65,
        egui::Key::B => 66,
        egui::Key::C => 67,
        egui::Key::D => 68,
        egui::Key::E => 69,
        egui::Key::F => 70,
        egui::Key::G => 71,
        egui::Key::H => 72,
        egui::Key::I => 73,
        egui::Key::J => 74,
        egui::Key::K => 75,
        egui::Key::L => 76,
        egui::Key::M => 77,
        egui::Key::N => 78,
        egui::Key::O => 79,
        egui::Key::P => 80,
        egui::Key::Q => 81,
        egui::Key::R => 82,
        egui::Key::S => 83,
        egui::Key::T => 84,
        egui::Key::U => 85,
        egui::Key::V => 86,
        egui::Key::W => 87,
        egui::Key::X => 88,
        egui::Key::Y => 89,
        egui::Key::Z => 90,
        egui::Key::Plus => 107,
        egui::Key::F1 => 112,
        egui::Key::F2 => 113,
        egui::Key::F3 => 114,
        egui::Key::F4 => 115,
        egui::Key::F5 => 116,
        egui::Key::F6 => 117,
        egui::Key::F7 => 118,
        egui::Key::F8 => 119,
        egui::Key::F9 => 120,
        egui::Key::F10 => 121,
        egui::Key::F11 => 122,
        egui::Key::F12 => 123,
        egui::Key::Comma => 188,
        egui::Key::Minus => 189,
        egui::Key::Period => 190,
        egui::Key::Slash => 191,
        egui::Key::Backtick => 192,
        egui::Key::OpenBracket => 219,
        egui::Key::Backslash => 220,
        egui::Key::CloseBracket => 221,
        egui::Key::Quote => 222,

        // these keys require modifiers so just return the key they reside under
        egui::Key::Questionmark => 191,
        egui::Key::Colon => 59,
        egui::Key::Pipe => 220,
        egui::Key::Exclamationmark => 49,
        egui::Key::OpenCurlyBracket => 219,
        egui::Key::CloseCurlyBracket => 221,
        egui::Key::Copy => 67,
        egui::Key::Cut => 88,
        egui::Key::Paste => 86,
        egui::Key::BrowserBack
        | egui::Key::F13
        | egui::Key::F14
        | egui::Key::F15
        | egui::Key::F16
        | egui::Key::F17
        | egui::Key::F18
        | egui::Key::F19
        | egui::Key::F20
        | egui::Key::F21
        | egui::Key::F22
        | egui::Key::F23
        | egui::Key::F24
        | egui::Key::F25
        | egui::Key::F26
        | egui::Key::F27
        | egui::Key::F28
        | egui::Key::F29
        | egui::Key::F30
        | egui::Key::F31
        | egui::Key::F32
        | egui::Key::F33
        | egui::Key::F34
        | egui::Key::F35 => {
            return None;
        }
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn init<E: Example + Send + 'static>(example: E) {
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
    )
    .unwrap();
}
