use declarative_gl::*;
use std::{collections::HashMap, path::Path};

struct Resources {
    shader: Shader,
    bindings: Bindings,
    luminance_texture: Texture,
    u_texture: Texture,
    v_texture: Texture,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.shader.delete(gl);
        self.bindings.delete(gl);
        self.luminance_texture.delete(gl);
        self.u_texture.delete(gl);
        self.v_texture.delete(gl);
    }
}

struct VideoFramePlayer {
    input: ffmpeg_next::format::context::input::Input,
    video_stream_index: usize,
    decoder: ffmpeg_next::codec::decoder::video::Video,
    //scaler: ffmpeg_next::software::scaling::context::Context,
    packet: ffmpeg_next::codec::packet::packet::Packet,
    time: i64,
}

impl VideoFramePlayer {
    fn new(path: impl AsRef<Path>) -> Result<Self, BoxedError> {
        let input = ffmpeg_next::format::input(&path)?;

        let streams = input
            .streams()
            .best(ffmpeg_next::media::Type::Video)
            .ok_or("No video stream found")?;

        let video_stream_index = streams.index();

        let context_decoder =
            ffmpeg_next::codec::context::Context::from_parameters(streams.parameters())?;

        let decoder = context_decoder.decoder().video()?;

        let packet = ffmpeg_next::codec::packet::packet::Packet::empty();

        Ok(Self {
            video_stream_index,
            decoder,
            //scaler,
            input,
            packet,
            time: 0,
        })
    }

    // time is in milliseconds
    fn next_frame_at(
        &mut self,
        time: i64,
    ) -> Result<Option<ffmpeg_next::util::frame::Video>, BoxedError> {
        // looks like the scalar cannot be stored on this structure as it does not implement Send so just fetch the cached context each frame
        // TODO: handle the format conversion on the gpu instead
        /*let mut scaler = ffmpeg_next::software::scaling::Context::get(
            self.decoder.format(),
            self.decoder.width(),
            self.decoder.height(),
            ffmpeg_next::format::Pixel::RGB24,
            self.decoder.width(),
            self.decoder.height(),
            ffmpeg_next::software::scaling::Flags::BILINEAR,
        )?;*/

        let input_ref = &mut self.input;

        loop {
            match self.packet.read(input_ref) {
                Ok(..) => unsafe {
                    let stream = ffmpeg_next::format::stream::Stream::wrap(
                        std::mem::transmute_copy(&input_ref),
                        self.packet.stream(),
                    );

                    if stream.index() != self.video_stream_index {
                        continue;
                    }

                    self.time += self.packet.duration();

                    // skip the frame if the frame end time has already elapsed
                    self.decoder.send_packet(&self.packet)?;

                    let mut decoded = ffmpeg_next::util::frame::Video::empty();

                    if self.decoder.receive_frame(&mut decoded).is_ok() {
                        if time > self.time {
                            continue;
                        }

                        //let mut frame = ffmpeg_next::util::frame::Video::empty();
                        //scaler.run(&decoded, &mut frame)?;
                        return Ok(Some(decoded));
                    }

                    break;
                },
                Err(ffmpeg_next::util::error::Error::Eof) => return Ok(None),
                Err(..) => (),
            }
        }

        Ok(None)
    }
}

struct Demo {
    video_frame_player: VideoFramePlayer,
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")
            .unwrap();

        let path = example_dir.join("../shared/assets/britney_spears.webm");

        let video_frame_player = VideoFramePlayer::new(path).unwrap();

        Self {
            video_frame_player,
            resources: None,
        }
    }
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
                uniform_samplers: HashMap::from([
                    (
                        "luminanceSampler".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Linear,
                            mag_filter: SamplerMagFilter::Nearest,
                            wrap_r: SamplerWrap::ClampToEdge,
                            wrap_s: SamplerWrap::ClampToEdge,
                            wrap_t: SamplerWrap::ClampToEdge,
                            ..Default::default()
                        },
                    ),
                    (
                        "uSampler".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Linear,
                            mag_filter: SamplerMagFilter::Nearest,
                            wrap_r: SamplerWrap::ClampToEdge,
                            wrap_s: SamplerWrap::ClampToEdge,
                            wrap_t: SamplerWrap::ClampToEdge,
                            ..Default::default()
                        },
                    ),
                    (
                        "vSampler".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Linear,
                            mag_filter: SamplerMagFilter::Nearest,
                            wrap_r: SamplerWrap::ClampToEdge,
                            wrap_s: SamplerWrap::ClampToEdge,
                            wrap_t: SamplerWrap::ClampToEdge,
                            ..Default::default()
                        },
                    ),
                ]),
                ..Default::default()
            },
        )?;

        // just sample one frame for now
        let Some(frame) = self.video_frame_player.next_frame_at(0)? else {
            Err("No video frame")?
        };

        let luminance_texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::R8,
                                datatype: TextureDataType::UnsignedByte,
                                width: frame.width(),
                                height: frame.height(),
                                source: Some(frame.data(0)),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                                ..Default::default()
                            },
                        }],
                    },
                }),
                ..Default::default()
            },
        )?;

        let u_texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::R8,
                                datatype: TextureDataType::UnsignedByte,
                                width: frame.width() / 2,
                                height: frame.height() / 2,
                                source: Some(frame.data(1)),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                                ..Default::default()
                            },
                        }],
                    },
                }),
                ..Default::default()
            },
        )?;

        let v_texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::R8,
                                datatype: TextureDataType::UnsignedByte,
                                width: frame.width() / 2,
                                height: frame.height() / 2,
                                source: Some(frame.data(2)),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                                ..Default::default()
                            },
                        }],
                    },
                }),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources {
            shader,
            bindings,
            luminance_texture,
            u_texture,
            v_texture,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        // take the frame of the video if it has progressed (use time to extract the suitable frame) and update the texture
        let next_t = (ctx.time * 1000.0) as i64;

        if next_t > self.video_frame_player.time {
            if let Some(frame) = self.video_frame_player.next_frame_at(next_t)? {
                let Some(resources) = self.resources.as_ref() else {
                    return Ok(());
                };

                resources.luminance_texture.copy_from_array(
                    gl,
                    frame.data(0),
                    CopyFromArray {
                        width: frame.width(),
                        height: frame.height(),
                        ..Default::default()
                    },
                )?;
                resources.u_texture.copy_from_array(
                    gl,
                    frame.data(1),
                    CopyFromArray {
                        width: frame.width() / 2,
                        height: frame.height() / 2,
                        ..Default::default()
                    },
                )?;
                resources.v_texture.copy_from_array(
                    gl,
                    frame.data(2),
                    CopyFromArray {
                        width: frame.width() / 2,
                        height: frame.height() / 2,
                        ..Default::default()
                    },
                )?;
            }
        }

        let Some(resources) = self.resources.as_ref() else {
            return Ok(());
        };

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
                        "luminanceSampler".to_string(),
                        UniformBinding::Sampler(&resources.luminance_texture),
                    ),
                    (
                        "uSampler".to_string(),
                        UniformBinding::Sampler(&resources.u_texture),
                    ),
                    (
                        "vSampler".to_string(),
                        UniformBinding::Sampler(&resources.v_texture),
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
    ffmpeg_next::init().unwrap();

    shared::init(Demo::default());
}
