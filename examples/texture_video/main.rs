use declarative_gl::*;
use std::{collections::HashMap, path::Path};

struct Resources {
    shader: Shader,
    bindings: Bindings,
    texture: Texture,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.shader.delete(gl);
        self.bindings.delete(gl);
        self.texture.delete(gl);
    }
}

#[derive(Default)]
struct Demo {
    resources: Option<Resources>,
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("texture.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let bindings = Bindings::new(
            gl,
            &shader,
            CreateBindings {
                uniform_samplers: HashMap::from([(
                    "iChannel0".to_string(),
                    CreateSampler {
                        min_filter: SamplerMinFilter::LinearMipmapLinear,
                        mag_filter: SamplerMagFilter::Nearest,
                        ..Default::default()
                    },
                )]),
                ..Default::default()
            },
        )?;

        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        // load the video
        ffmpeg_next::init().unwrap();

        let mut ictx =
            ffmpeg_next::format::input(&example_dir.join("../shared/assets/britney_spears.webm"))?;

        let input = ictx
            .streams()
            .best(ffmpeg_next::media::Type::Video)
            .ok_or("No video stream found")?;

        let video_stream_index = input.index();

        let context_decoder =
            ffmpeg_next::codec::context::Context::from_parameters(input.parameters())?;
        let mut decoder = context_decoder.decoder().video()?;

        let mut scaler = ffmpeg_next::software::scaling::Context::get(
            decoder.format(),
            decoder.width(),
            decoder.height(),
            ffmpeg_next::format::Pixel::RGB24,
            decoder.width(),
            decoder.height(),
            ffmpeg_next::software::scaling::Flags::BILINEAR,
        )?;

        // just read the first frame and exit
        let mut frame = ffmpeg_next::util::frame::Video::empty();

        for (stream, packet) in ictx.packets() {
            if stream.index() == video_stream_index {
                decoder.send_packet(&packet)?;

                let mut decoded = ffmpeg_next::util::frame::Video::empty();

                if decoder.receive_frame(&mut decoded).is_ok() {
                    scaler.run(&decoded, &mut frame)?;
                    break;
                }
            }
        }

        decoder.send_eof()?;

        // just sample one frame for now
        let texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgb,
                                datatype: TextureDataType::UnsignedByte,
                                width: frame.width(),
                                height: frame.height(),
                                source: Some(frame.data(0)),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                }),
                generate_mipmap: Some(MipmapHint::Nicest),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources {
            shader,
            bindings,
            texture,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_ref() else {
            return Ok(());
        };

        // take the frame of the video if it has progressed (use time to extract the suitable frame) and update the texture

        resources.bindings.draw(
            gl,
            &resources.shader,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::Float(&[
                            ctx.viewport.width as f32,
                            ctx.viewport.height as f32,
                        ]),
                    ),
                    ("iMouse".to_string(), UniformBinding::Float(ctx.mouse_pos)),
                    (
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(&resources.texture),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    viewport: Viewport {
                        x: ctx.viewport.x,
                        y: ctx.viewport.y,
                        width: ctx.viewport.width,
                        height: ctx.viewport.height,
                    },
                    draw_buffers: Vec::from([FramebufferDrawBuffer {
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
