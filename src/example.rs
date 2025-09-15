use glow::Context;
use glutin::{
    config::{ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext},
    display::{GetGlDisplay, GlDisplay},
    surface::{GlSurface, Surface, SwapInterval, WindowSurface},
};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use std::{
    num::{NonZero, NonZeroU32},
    sync::Arc,
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{DeviceEvent, DeviceId, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::Key,
    window::{Window, WindowId},
};

use crate::{BoxedError, RenderingLoop, Resource, Resources};

// TODO: replace this with an eframe struct so examples can be compiled to wasm too :)
pub struct Example<'a> {
    window: Window,
    gl: Arc<Context>,
    gl_surface: Surface<WindowSurface>,
    gl_context: PossiblyCurrentContext,
    rendering_loop: RenderingLoop<'a, Context>,
    resources: Resources<'a, Context>,
    on_draw: Box<dyn Fn(ExampleContext) -> Result<(), BoxedError> + 'a>,
    //on_exit: Box<dyn Fn(ExampleContext) -> Result<(), BoxedError> + 'a>,
    window_size: (u32, u32),
    mouse_pos: (u32, u32),
    mouse_down: bool,
    keys_down: [bool; 256],
    keys_toggle: [bool; 256],
}

pub struct ExampleContext<'a> {
    pub gl: &'a Context,
    pub window_size: (u32, u32),
    pub mouse_pos: (u32, u32),
    pub mouse_down: bool,
    pub keys_down: &'a [bool; 256],
    pub keys_toggle: &'a [bool; 256],
}

impl<'a: 'b, 'b> Example<'a> {
    fn new(
        event_loop: &EventLoop<()>,
        on_create: impl Fn(
            Arc<Context>,
        )
            -> Result<(RenderingLoop<'a, Context>, Resources<'a, Context>), BoxedError>
        + 'b,
        on_draw: impl Fn(ExampleContext<'_>) -> Result<(), BoxedError> + 'a,
        //on_exit: impl Fn(ExampleContext) -> Result<(), BoxedError> + 'a,
    ) -> Result<Self, BoxedError> {
        unsafe {
            let window_size = (1024_u32, 768_u32);

            let window_builder = Window::default_attributes()
                .with_title("Example")
                .with_inner_size(LogicalSize::new(window_size.0, window_size.1));

            let template = ConfigTemplateBuilder::new();

            let display_builder =
                DisplayBuilder::new().with_window_attributes(Some(window_builder));

            let (window, gl_config) = display_builder
                .build(event_loop, template, |mut configs| {
                    configs
                        .find(|config| {
                            config.hardware_accelerated()
                                && config.depth_size() >= 16
                                && config.stencil_size() >= 8
                        })
                        .unwrap()
                })
                .map_err(|_| "Could not build window")?;

            let raw_window_handle = window
                .as_ref()
                .and_then(|window| window.window_handle().ok())
                .map(|handle| handle.as_raw());

            let gl_display = gl_config.display();
            let context_attributes = ContextAttributesBuilder::new()
                .with_context_api(ContextApi::OpenGl(Some(glutin::context::Version {
                    major: 3,
                    minor: 3,
                })))
                .build(raw_window_handle);

            let not_current_gl_context =
                gl_display.create_context(&gl_config, &context_attributes)?;

            let window = window.unwrap();

            let attrs = window.build_surface_attributes(Default::default())?;
            let gl_surface = gl_display.create_window_surface(&gl_config, &attrs)?;

            let gl_context = not_current_gl_context.make_current(&gl_surface).unwrap();

            let gl = Arc::new(glow::Context::from_loader_function_cstr(|s| {
                gl_display.get_proc_address(s)
            }));

            gl_surface
                .set_swap_interval(&gl_context, SwapInterval::Wait(NonZeroU32::new(1).unwrap()))
                .unwrap();

            let mouse_pos = (0, 0);
            let mouse_down = false;
            let keys_down = [false; 256];
            let keys_toggle = [false; 256];

            let dpi = window.scale_factor();
            let window_size = (
                (window_size.0 as f64 * dpi) as u32,
                (window_size.1 as f64 * dpi) as u32,
            );

            let (rendering_loop, resources) = on_create(gl.clone())?;

            Ok(Self {
                window,
                gl,
                gl_surface,
                gl_context,
                rendering_loop,
                resources,
                window_size,
                on_draw: Box::new(on_draw),
                //on_exit: Box::new(on_exit),
                mouse_down,
                mouse_pos,
                keys_down,
                keys_toggle,
            })
        }
    }
}

impl<'a> ApplicationHandler for Example<'a> {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        match event {
            DeviceEvent::Button { state, .. } => {
                self.mouse_down = state.is_pressed();
            }
            _ => {}
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                let Key::Character(str) = &event.logical_key else {
                    return;
                };

                let Some(character) = str.to_ascii_uppercase().chars().take(1).next() else {
                    return;
                };

                if !character.is_ascii() {
                    return;
                }

                let keycode = character as u8;

                if event.state.is_pressed() {
                    self.keys_down[keycode as usize] = true;
                } else {
                    self.keys_down[keycode as usize] = false;
                    self.keys_toggle[keycode as usize] = !self.keys_toggle[keycode as usize];
                }
            }
            WindowEvent::Destroyed => {
                let gl = &self.gl;

                self.rendering_loop.delete(gl);
                self.resources.delete(gl);
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                //let size = physical_size.to_logical(self.window.scale_factor());
                let size = physical_size;
                self.window_size = (size.width, size.height);

                // resize the underlying surface too
                self.gl_surface.resize(
                    &self.gl_context,
                    NonZero::new(size.width.max(1)).unwrap(),
                    NonZero::new(size.height.max(1)).unwrap(),
                );
            }
            WindowEvent::CursorMoved { position, .. } => {
                //let dpi = self.window.scale_factor();

                //let window_height = self.window.inner_size().to_logical(dpi).height;
                //let logical_position = position.to_logical::<f32>(dpi);

                let window_height = self.window.inner_size().height;
                let logical_position = position;

                self.mouse_pos = (
                    logical_position.x as u32,
                    (window_height - (logical_position.y as u32).min(window_height)),
                );
            }
            WindowEvent::RedrawRequested => {
                //ignore errors for now
                (self.on_draw)(ExampleContext {
                    window_size: self.window_size,
                    mouse_pos: self.mouse_pos,
                    mouse_down: self.mouse_down,
                    keys_down: &self.keys_down,
                    keys_toggle: &self.keys_toggle,
                    gl: &self.gl,
                })
                .inspect_err(|err| {
                    dbg!(err);
                })
                .ok();

                // just step through the rendering loop resource (which runs the commands)
                self.rendering_loop
                    .run(&self.gl)
                    .inspect_err(|err| {
                        dbg!(err);
                    })
                    .ok();

                self.window.pre_present_notify();

                self.gl_surface.swap_buffers(&self.gl_context).unwrap();

                self.window.request_redraw();
            }
            _ => (),
        }
    }
}

pub fn example<'a>(
    on_create: impl Fn(
        Arc<Context>,
    ) -> Result<(RenderingLoop<'a, Context>, Resources<'a, Context>), BoxedError>,
    on_draw: impl Fn(ExampleContext<'_>) -> Result<(), BoxedError> + 'a,
    //on_exit: impl Fn(ExampleContext) -> Result<(), BoxedError> + 'a,
) -> Result<(), BoxedError> {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut example = Example::new(&event_loop, on_create, on_draw)?; //, on_exit)?;
    event_loop.run_app(&mut example)?;

    Ok(())
}
