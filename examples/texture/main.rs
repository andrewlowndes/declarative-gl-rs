use declarative_gl::*;
use image::ImageReader;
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
                    source: include_str!("curtain.frag").to_string(),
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

        let mut img =
            ImageReader::open(example_dir.join("../shared/assets/london.jpg"))?.decode()?;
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
