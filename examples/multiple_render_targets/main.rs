use declarative_gl::*;
use image::ImageReader;
use std::{collections::HashMap, path::Path};

struct Resources {
    framebuffer_texture1: Texture,
    framebuffer_texture2: Texture,
    framebuffer_texture3: Texture,
    framebuffer: Framebuffer,
    scene_shader: Shader,
    scene_shader_bindings: Bindings,
    render_shader: Shader,
    render_shader_bindings: Bindings,
    texture: Texture,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer_texture1.delete(gl);
        self.framebuffer_texture2.delete(gl);
        self.framebuffer_texture3.delete(gl);
        self.framebuffer.delete(gl);
        self.scene_shader.delete(gl);
        self.scene_shader_bindings.delete(gl);
        self.render_shader.delete(gl);
        self.render_shader_bindings.delete(gl);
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
        let framebuffer_texture1 = Texture::new(gl, CreateTexture::default())?;

        let framebuffer_texture2 = Texture::new(gl, CreateTexture::default())?;

        let framebuffer_texture3 = Texture::new(gl, CreateTexture::default())?;

        let framebuffer = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&framebuffer_texture1),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&framebuffer_texture2),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&framebuffer_texture3),
                        ..Default::default()
                    }),
                ],
                ..Default::default()
            },
        )?;

        let scene_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("scene.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let render_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("render.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        let mut img =
            ImageReader::open(example_dir.join("../shared/assets/rgba_noise_medium.png"))?
                .decode()?;
        img.apply_orientation(image::metadata::Orientation::FlipVertical);

        let texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgb,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(img.width()),
                                height: Some(img.height()),
                                source: Some(TextureSource::TypedArray(img.into_bytes())),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                }),
                ..Default::default()
            },
        )?;

        let scene_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&scene_shader),
                uniform_samplers: HashMap::from([(
                    "iChannel0".to_string(),
                    CreateSampler {
                        min_filter: SamplerMinFilter::Linear,
                        mag_filter: SamplerMagFilter::Linear,
                        ..Default::default()
                    },
                )]),
                ..Default::default()
            },
        )?;

        let render_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&render_shader),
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
                    (
                        "iChannel2".to_string(),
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

        self.resources = Some(Resources {
            framebuffer_texture1,
            framebuffer_texture2,
            framebuffer_texture3,
            framebuffer,
            scene_shader,
            scene_shader_bindings,
            render_shader,
            render_shader_bindings,
            texture,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        // resize the framebuffer textures to fit the viewport
        if self.viewport_width != ctx.viewport.width || self.viewport_height != ctx.viewport.height
        {
            self.viewport_width = ctx.viewport.width;
            self.viewport_height = ctx.viewport.height;

            for texture in [
                &mut resources.framebuffer_texture1,
                &mut resources.framebuffer_texture2,
                &mut resources.framebuffer_texture3,
            ] {
                texture.update(
                    gl,
                    CreateTexture {
                        ty: TextureType::Texture2D(Texture2D {
                            base: Texture2DBase {
                                levels: vec![Texture2DLevel {
                                    base: TextureLevelBase {
                                        internalformat: TextureInternalFormat::Rgba,
                                        datatype: TextureDataType::UnsignedByte,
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

        let i_resolution = LocalArray::Float32(Vec::from([
            ctx.viewport.width as f32,
            ctx.viewport.height as f32,
        ]));

        resources.scene_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.scene_shader),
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
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.texture,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&resources.framebuffer),
                    viewport: Viewport {
                        x: Some(0),
                        y: Some(0),
                        width: Some(ctx.viewport.width),
                        height: Some(ctx.viewport.height),
                    },
                    draw_buffers: Some(vec![
                        FramebufferDrawBuffer {
                            draw: true,
                            ..Default::default()
                        },
                        FramebufferDrawBuffer {
                            draw: true,
                            ..Default::default()
                        },
                        FramebufferDrawBuffer {
                            draw: true,
                            ..Default::default()
                        },
                    ]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        resources.render_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.render_shader),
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
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.framebuffer_texture1,
                        }),
                    ),
                    (
                        "iChannel1".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.framebuffer_texture2,
                        }),
                    ),
                    (
                        "iChannel2".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.framebuffer_texture3,
                        }),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    viewport: Viewport {
                        x: Some(ctx.viewport.x),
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
