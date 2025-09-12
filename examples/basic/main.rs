use declarative_gl::{
    Clear, ClearColor, Command, CreateClear, CreateDraw, CreateShader, Draw, DrawRasterize, FramebufferDrawBuffer, RenderingLoop, Resource, Shader, ShaderStage, Viewport
};
use glow::*;
use glutin::{
    config::{ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext},
    display::{GetGlDisplay, GlDisplay},
    surface::{GlSurface, Surface, SwapInterval, WindowSurface},
};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use std::{num::NonZeroU32, sync::Arc};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

struct App<'a> {
    window: Window,
    gl_surface: Surface<WindowSurface>,
    gl_context: PossiblyCurrentContext,
    resources: Vec<Resource<'a, Context>>,
}

impl<'a> App<'a> {
    fn new(event_loop: &EventLoop<()>) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            let window_size = (1024, 768);

            let window_builder = Window::default_attributes()
                .with_title("Hello triangle!")
                .with_inner_size(LogicalSize::new(window_size.0, window_size.1));

            let template = ConfigTemplateBuilder::new();

            let display_builder =
                DisplayBuilder::new().with_window_attributes(Some(window_builder));

            let (window, gl_config) = display_builder.build(event_loop, template, |configs| {
                configs
                    .reduce(|accum, config| {
                        if config.num_samples() > accum.num_samples() {
                            config
                        } else {
                            accum
                        }
                    })
                    .unwrap()
            })?;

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

            let gl = Arc::new(glow::Context::from_loader_function_cstr(|s| gl_display.get_proc_address(s)));

            gl_surface
                .set_swap_interval(&gl_context, SwapInterval::Wait(NonZeroU32::new(1).unwrap()))
                .unwrap();

            let vertex_shader_source = r#"#version 410
                const vec2 verts[3] = vec2[3](
                    vec2(0.5f, 1.0f),
                    vec2(0.0f, 0.0f),
                    vec2(1.0f, 0.0f)
                );
                out vec2 vert;
                void main() {
                    vert = verts[gl_VertexID];
                    gl_Position = vec4(vert - 0.5, 0.0, 1.0);
                }"#;

            let fragment_shader_source = r#"#version 410
                precision mediump float;
                in vec2 vert;
                out vec4 color;
                void main() {
                    color = vec4(vert, 0.5, 1.0);
                }"#;

            // create and store all of the resources (linked)
            let mut resources: Vec<Resource<Context>> = vec![];

            let shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: vertex_shader_source.to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: fragment_shader_source.to_string(),
                    },
                    ..Default::default()
                },
            )?;

            resources.push(Resource::RenderingLoop(RenderingLoop::new(Arc::clone(&gl), vec![
                Command::Clear(Clear::new(
                    Arc::clone(&gl),
                    CreateClear {
                        color_attachments: Some(vec![ClearColor {
                            draw_buffer: 0,
                            color: vec![0.1, 0.2, 0.3, 1.0],
                        }]),
                        ..Default::default()
                    },
                )),
                Command::Draw(Box::new(Draw::new(
                    Arc::clone(&gl),
                    CreateDraw {
                        count: 3,
                        program: Some(Box::new(shader)),
                        rasterize: Some(DrawRasterize {
                            viewport: Viewport {
                                x: 0,
                                y: 0,
                                width: window_size.0,
                                height: window_size.1,
                            },
                            draw_buffers: Some(vec![
                                FramebufferDrawBuffer {
                                    draw: true,
                                    ..Default::default()
                                }
                            ]),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                )?)),
            ])));

            Ok(Self {
                window,
                gl_surface,
                gl_context,
                resources,
            })
        }
    }
}

impl<'a> ApplicationHandler for App<'a> {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        /*self.window = event_loop
        .create_window(Window::default_attributes())
        .unwrap();*/
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                let Self {
                    gl_context,
                    gl_surface,
                    window,
                    resources,
                } = self;

                // just step through the rendering loop resource (which runs the commands)
                for resource in resources {
                    resource
                        .run()
                        .inspect_err(|err| {
                            dbg!(err);
                        })
                        .ok(); //ignore errors for now
                }

                gl_surface.swap_buffers(&gl_context).unwrap();

                window.request_redraw();
            }
            _ => (),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new().unwrap();

    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new(&event_loop)?;
    event_loop.run_app(&mut app)?;

    Ok(())
}
