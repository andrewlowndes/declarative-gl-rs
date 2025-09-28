use declarative_gl::*;
use image::{DynamicImage, ImageReader};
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
                    source: include_str!("cubemap.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&shader),
                uniform_samplers: HashMap::from([(
                    "iChannel0".to_string(),
                    CreateSampler {
                        min_filter: SamplerMinFilter::LinearMipmapLinear,
                        mag_filter: SamplerMagFilter::Linear,
                        wrap_r: SamplerWrap::ClampToEdge,
                        wrap_s: SamplerWrap::ClampToEdge,
                        wrap_t: SamplerWrap::ClampToEdge,
                        max_anisotropy: Some(16.0),
                        ..Default::default()
                    },
                )]),
                ..Default::default()
            },
        )?;

        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        let texture_dir = example_dir.join("textures");

        let load_img = |url| -> Result<DynamicImage, BoxedError> {
            Ok(ImageReader::open(texture_dir.join(url))?.decode()?)
        };

        let right_image = load_img("right.png")?;
        let left_image = load_img("left.png")?;
        let top_image = load_img("top.png")?;
        let bottom_image = load_img("bottom.png")?;
        let back_image = load_img("back.png")?;
        let front_image = load_img("front.png")?;

        let texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::TextureCubeMap(TextureCubeMap {
                    positive_x: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(right_image.width()),
                                height: Some(right_image.height()),
                                source: Some(TextureSource::TypedArray(right_image.into_bytes())),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                    negative_x: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(left_image.width()),
                                height: Some(left_image.height()),
                                source: Some(TextureSource::TypedArray(left_image.into_bytes())),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                    positive_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(top_image.width()),
                                height: Some(top_image.height()),
                                source: Some(TextureSource::TypedArray(top_image.into_bytes())),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                    negative_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(bottom_image.width()),
                                height: Some(bottom_image.height()),
                                source: Some(TextureSource::TypedArray(bottom_image.into_bytes())),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                    positive_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(back_image.width()),
                                height: Some(back_image.height()),
                                source: Some(TextureSource::TypedArray(back_image.into_bytes())),
                                unpack: Some(Unpack {
                                    alignment: Some(UnpackAlignment::One),
                                    ..Default::default()
                                }),
                            },
                        }],
                    },
                    negative_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(front_image.width()),
                                height: Some(front_image.height()),
                                source: Some(TextureSource::TypedArray(front_image.into_bytes())),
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

        resources.bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.shader),
                uniforms: HashMap::from([
                    (
                        "iResolution".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &LocalArray::Float32(vec![
                                ctx.viewport.width as f32,
                                ctx.viewport.height as f32,
                            ]),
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
