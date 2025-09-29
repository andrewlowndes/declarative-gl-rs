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

struct VideoFramePlayer {
    input: ffmpeg_next::format::context::input::Input,
    //packet_iterator: ffmpeg_next::format::context::input::PacketIter<'a>,
    video_stream_index: usize,
    decoder: ffmpeg_next::codec::decoder::video::Video,
    //scaler: ffmpeg_next::software::scaling::context::Context,
    packet: ffmpeg_next::codec::packet::packet::Packet,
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

        dbg!(decoder.format());

        let packet = ffmpeg_next::codec::packet::packet::Packet::empty();

        Ok(Self {
            video_stream_index,
            decoder,
            //scaler,
            input,
            packet,
        })
    }

    fn width(&self) -> u32 {
        self.decoder.width()
    }

    fn height(&self) -> u32 {
        self.decoder.height()
    }

    fn next_frame(&mut self) -> Result<Option<ffmpeg_next::util::frame::Video>, BoxedError> {
        // looks like the scalar cannot be stored on this structure as it does not implement Send so just fetch the cached context each frame
        let mut scaler = ffmpeg_next::software::scaling::Context::get(
            self.decoder.format(),
            self.decoder.width(),
            self.decoder.height(),
            ffmpeg_next::format::Pixel::RGB24,
            self.decoder.width(),
            self.decoder.height(),
            ffmpeg_next::software::scaling::Flags::BILINEAR,
        )?;

        let stream: ffmpeg_next::format::stream::Stream;
        let input_ref = &mut self.input;

        loop {
            match self.packet.read(input_ref) {
                Ok(..) => unsafe {
                    stream = ffmpeg_next::format::stream::Stream::wrap(
                        std::mem::transmute_copy(&input_ref),
                        self.packet.stream(),
                    );
                    break;
                },
                Err(ffmpeg_next::util::error::Error::Eof) => return Ok(None),
                Err(..) => (),
            }
        }

        //for (stream, packet) in &mut self.packet_iterator {
        if stream.index() != self.video_stream_index {
            return Ok(None);
        }

        //packet.duration()

        // use the packet duration to see if we need to fetch the next frame Z
        self.decoder.send_packet(&self.packet)?;

        let mut decoded = ffmpeg_next::util::frame::Video::empty();

        if self.decoder.receive_frame(&mut decoded).is_ok() {
            let mut frame = ffmpeg_next::util::frame::Video::empty();
            scaler.run(&decoded, &mut frame)?;
            return Ok(Some(frame));
        }
        //}

        Ok(None)
    }
}

struct Demo {
    //video_time: i64,
    //video_frame_time: i64,
    video_frame_player: VideoFramePlayer,
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")
            .unwrap();

        // just hard-code the video fps for now
        //let video_fps = 25.0; // frames
        //let video_duration = 180.0; // seconds

        //self.video_frame_time = (1000.0 / video_fps) as i64;
        //self.video_time = Utc::now().timestamp_millis();

        let path = example_dir.join("../shared/assets/britney_spears.webm");

        let video_frame_player = VideoFramePlayer::new(path).unwrap();

        Self {
            //input,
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
                                width: self.video_frame_player.width(),
                                height: self.video_frame_player.height(),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                                ..Default::default()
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
        // take the frame of the video if it has progressed (use time to extract the suitable frame) and update the texture

        // just take the next frame and render it for now
        if let Some(frame) = self.video_frame_player.next_frame()? {
            self.resources.as_ref().unwrap().texture.copy_from_array(
                gl,
                frame.data(0),
                CopyFromArray {
                    width: frame.width(),
                    height: frame.height(),
                    ..Default::default()
                },
            )?;
        }

        /*
        let new_time = Utc::now().timestamp_millis();

        if new_time - self.video_time > self.video_frame_time {
            self.video_time = new_time;

            if let Some(frame) = self.next_frame()? {
                self.resources.as_ref().unwrap().texture.copy_from_array(gl, frame.data(0), CopyFromArray {
                    width: frame.width(),
                    height: frame.height(),
                    ..Default::default()
                })?;
            }
        }
        */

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
    ffmpeg_next::init().unwrap();

    shared::init(Demo::default());
}
