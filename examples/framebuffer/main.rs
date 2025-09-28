use declarative_gl::*;
use image::ImageReader;
use std::{collections::HashMap, path::Path};

struct PassResource {
    texture: Texture,
    framebuffer: Framebuffer,
}

impl PassResource {
    fn new(gl: &glow::Context) -> Result<Self, BoxedError> {
        let texture = Texture::new(gl, CreateTexture::default())?;

        let framebuffer = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&texture),
                    ..Default::default()
                })],
                ..Default::default()
            },
        )?;

        Ok(Self {
            texture,
            framebuffer,
        })
    }

    fn delete(&mut self, gl: &glow::Context) {
        self.texture.delete(gl);
        self.framebuffer.delete(gl);
    }
}

struct Resources {
    buffer_a_shader: Shader,
    buffer_a_bindings: Bindings,
    buffer_a_front: PassResource,
    buffer_a_back: PassResource,

    buffer_b_shader: Shader,
    buffer_b_bindings: Bindings,
    buffer_b_front: PassResource,
    buffer_b_back: PassResource,

    image_shader: Shader,
    image_bindings: Bindings,
    texture: Texture,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.buffer_a_shader.delete(gl);
        self.buffer_a_bindings.delete(gl);
        self.buffer_a_front.delete(gl);
        self.buffer_a_back.delete(gl);
        self.buffer_b_shader.delete(gl);
        self.buffer_b_bindings.delete(gl);
        self.buffer_b_front.delete(gl);
        self.buffer_b_back.delete(gl);
        self.image_shader.delete(gl);
        self.image_bindings.delete(gl);
        self.texture.delete(gl);
    }
}

#[derive(Default)]
struct Demo {
    viewport_width: u32,
    viewport_height: u32,
    resources: Option<Resources>,
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let common_code = include_str!("common.glsl");

        let buffer_a_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: [common_code, include_str!("buffer_a.frag")]
                        .into_iter()
                        .collect(),
                },
                ..Default::default()
            },
        )?;

        let buffer_b_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: [common_code, include_str!("buffer_b.frag")]
                        .into_iter()
                        .collect(),
                },
                ..Default::default()
            },
        )?;

        let image_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: [common_code, include_str!("image.frag")]
                        .into_iter()
                        .collect(),
                },
                ..Default::default()
            },
        )?;

        let buffer_a_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&buffer_a_shader),
                uniform_samplers: HashMap::from([
                    (
                        "iChannel0".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Linear,
                            mag_filter: SamplerMagFilter::Linear,
                            ..Default::default()
                        },
                    ),
                    (
                        "iChannel1".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Nearest,
                            mag_filter: SamplerMagFilter::Nearest,
                            ..Default::default()
                        },
                    ),
                ]),
                ..Default::default()
            },
        )?;

        let buffer_b_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&buffer_b_shader),
                uniform_samplers: HashMap::from([
                    (
                        "iChannel0".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Nearest,
                            mag_filter: SamplerMagFilter::Nearest,
                            ..Default::default()
                        },
                    ),
                    (
                        "iChannel1".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Nearest,
                            mag_filter: SamplerMagFilter::Nearest,
                            ..Default::default()
                        },
                    ),
                ]),
                ..Default::default()
            },
        )?;

        let image_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&image_shader),
                uniform_samplers: HashMap::from([
                    (
                        "iChannel0".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Linear,
                            mag_filter: SamplerMagFilter::Linear,
                            ..Default::default()
                        },
                    ),
                    (
                        "iChannel1".to_string(),
                        CreateSampler {
                            min_filter: SamplerMinFilter::Nearest,
                            mag_filter: SamplerMagFilter::Nearest,
                            ..Default::default()
                        },
                    ),
                ]),
                ..Default::default()
            },
        )?;

        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        let mut img =
            ImageReader::open(example_dir.join("../shared/assets/pebbles.png"))?.decode()?;
        img.apply_orientation(image::metadata::Orientation::FlipVertical);

        let texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::R8,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(img.width()),
                                height: Some(img.height()),
                                source: Some(TextureSource::TypedArray(img.into_bytes())),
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
            buffer_a_shader,
            buffer_a_bindings,
            buffer_a_front: PassResource::new(gl)?,
            buffer_a_back: PassResource::new(gl)?,
            buffer_b_shader,
            buffer_b_bindings,
            buffer_b_front: PassResource::new(gl)?,
            buffer_b_back: PassResource::new(gl)?,
            image_shader,
            image_bindings,
            texture,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        // update all of the framebuffer textures as needed when resizing
        if self.viewport_width != ctx.viewport.width || self.viewport_height != ctx.viewport.height
        {
            self.viewport_width = ctx.viewport.width;
            self.viewport_height = ctx.viewport.height;

            for pass in [
                &mut resources.buffer_a_front,
                &mut resources.buffer_a_back,
                &mut resources.buffer_b_front,
                &mut resources.buffer_b_back,
            ] {
                pass.texture.update(
                    gl,
                    CreateTexture {
                        ty: TextureType::Texture2D(Texture2D {
                            base: Texture2DBase {
                                levels: vec![Texture2DLevel {
                                    base: TextureLevelBase {
                                        internalformat: TextureInternalFormat::Rgba32f,
                                        datatype: TextureDataType::Float,
                                        width: Some(ctx.viewport.width),
                                        height: Some(ctx.viewport.height),
                                        ..Default::default()
                                    },
                                }],
                            },
                        }),
                        ..Default::default()
                    },
                )?;
            }
        }

        // toggle between front and back framebuffers for each buffer based on the frame index
        let (buffer_a_write, buffer_a_read, buffer_b_write, buffer_b_read) = if ctx
            .frame_number
            .as_int32()
            .map(|frame_number| frame_number[0])
            .unwrap_or_default()
            % 2
            == 0
        {
            (
                &resources.buffer_a_front,
                &resources.buffer_a_back,
                &resources.buffer_b_front,
                &resources.buffer_b_back,
            )
        } else {
            (
                &resources.buffer_a_back,
                &resources.buffer_a_front,
                &resources.buffer_b_back,
                &resources.buffer_b_front,
            )
        };

        let i_resolution = LocalArray::Float32(Vec::from([
            ctx.viewport.width as f32,
            ctx.viewport.height as f32,
        ]));

        resources.buffer_a_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.buffer_a_shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &i_resolution,
                        }),
                    ),
                    (
                        "iMouse".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.mouse_pos,
                        }),
                    ),
                    (
                        "iFrame".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.frame_number,
                        }),
                    ),
                    (
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.texture,
                        }),
                    ),
                    (
                        "iChannel1".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &buffer_a_read.texture,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&buffer_a_write.framebuffer),
                    viewport: Viewport {
                        x: Some(0),
                        y: Some(0),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    draw_buffers: Some(vec![FramebufferDrawBuffer {
                        draw: true,
                        ..Default::default()
                    }]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        resources.buffer_b_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.buffer_b_shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &i_resolution,
                        }),
                    ),
                    (
                        "iMouse".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.mouse_pos,
                        }),
                    ),
                    (
                        "iFrame".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.frame_number,
                        }),
                    ),
                    (
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &buffer_a_write.texture, // use the write here as the buffer a has just been written to
                        }),
                    ),
                    (
                        "iChannel1".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &buffer_b_read.texture,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&buffer_b_write.framebuffer),
                    viewport: Viewport {
                        x: Some(0),
                        y: Some(0),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    draw_buffers: Some(vec![FramebufferDrawBuffer {
                        draw: true,
                        ..Default::default()
                    }]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        resources.image_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.image_shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &i_resolution,
                        }),
                    ),
                    (
                        "iMouse".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.mouse_pos,
                        }),
                    ),
                    (
                        "iTime".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray { value: &ctx.time }),
                    ),
                    (
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.texture,
                        }),
                    ),
                    (
                        "iChannel1".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &buffer_b_write.texture,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    viewport: Viewport {
                        x: Some(ctx.viewport.y),
                        y: Some(ctx.viewport.y),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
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
        self.resources
            .as_mut()
            .map(|resources| resources.delete(gl));
    }
}

fn main() {
    shared::init(Demo::default());
}
