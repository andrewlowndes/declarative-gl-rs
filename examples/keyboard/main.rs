use declarative_gl::*;
use image::ImageReader;
use std::{collections::HashMap, path::Path};

struct Resources {
    shader: Shader,
    bindings: Bindings,
    keyboard_texture: Texture,
    texture: Texture,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.shader.delete(gl);
        self.bindings.delete(gl);
        self.keyboard_texture.delete(gl);
        self.texture.delete(gl);
    }
}

struct Demo {
    keyboard_data: LocalArray,
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        let keyboard_data = LocalArray::Uint8(zeros::<u8>(256 * 3));

        Self {
            keyboard_data,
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
                    source: include_str!("keyboard.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&shader),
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

        let keyboard_texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::R8,
                                datatype: TextureDataType::UnsignedByte,
                                width: Some(256),
                                height: Some(3),
                                ..Default::default()
                            },
                        }],
                    },
                }),
                ..Default::default()
            },
        )?;

        let example_dir = Path::new(file!())
            .parent()
            .ok_or("Could not find example dir")?;

        let mut img = ImageReader::open(example_dir.join("../shared/assets/font.png"))?.decode()?;
        img.apply_orientation(image::metadata::Orientation::FlipVertical);

        let texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::Texture2D(Texture2D {
                    base: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba,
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
            keyboard_texture,
            texture,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_ref() else {
            return Ok(());
        };

        // the keyboard texture is pretty custom so build it from the keys down and keys toggle when a key is pressed
        // only need to do this once a key is changed so this is tracked too
        if ctx.keys_changed {
            let keyboard_data_value = self
                .keyboard_data
                .as_mut_uint8()
                .ok_or("keyboard data should be a uint")?;

            // don't bother implementing keys pressed since it is not useful being based on frames - could base on time instead but the time would need to be controlled
            let mut keyboard_values = [
                as_u8_slice(ctx.keys_down),
                &zeros::<u8>(256),
                as_u8_slice(ctx.keys_toggle),
            ]
            .concat();

            keyboard_data_value.swap_with_slice(keyboard_values.as_mut_slice());
        }

        resources.keyboard_texture.copy_from_array(
            gl,
            &self.keyboard_data,
            CopyFromArray {
                width: 256,
                height: 3,
                ..Default::default()
            },
        )?;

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
                    (
                        "iChannel1".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &resources.keyboard_texture,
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
