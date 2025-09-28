use declarative_gl::*;
use std::collections::HashMap;

struct Resources {
    cubemap_shader: Shader,
    cubemap_shader_bindings: Bindings,
    image_shader: Shader,
    image_shader_bindings: Bindings,
    cubemap_framebuffer_texture: Texture,
    cubemap_framebuffer: Framebuffer,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.cubemap_shader.delete(gl);
        self.cubemap_shader_bindings.delete(gl);
        self.image_shader.delete(gl);
        self.image_shader_bindings.delete(gl);
        self.cubemap_framebuffer_texture.delete(gl);
        self.cubemap_framebuffer.delete(gl);
    }
}

struct Demo {
    texture_width: u32,
    texture_height: u32,
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            texture_width: 1024,
            texture_height: 1024,
            resources: None,
        }
    }
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let cubemap_shader = Shader::new(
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

        let image_shader = Shader::new(
            gl,
            CreateShader {
                vertex_shader: ShaderStage {
                    source: include_str!("../shared/assets/fullscreen_triangle.vert").to_string(),
                },
                fragment_shader: ShaderStage {
                    source: include_str!("image.frag").to_string(),
                },
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_texture = Texture::new(
            gl,
            CreateTexture {
                ty: TextureType::TextureCubeMap(TextureCubeMap {
                    positive_x: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: Some(self.texture_width),
                                height: Some(self.texture_height),
                                ..Default::default()
                            },
                        }],
                    },
                    negative_x: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: Some(self.texture_width),
                                height: Some(self.texture_height),
                                ..Default::default()
                            },
                        }],
                    },
                    positive_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: Some(self.texture_width),
                                height: Some(self.texture_height),
                                ..Default::default()
                            },
                        }],
                    },
                    negative_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: Some(self.texture_width),
                                height: Some(self.texture_height),
                                ..Default::default()
                            },
                        }],
                    },
                    positive_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: Some(self.texture_width),
                                height: Some(self.texture_height),
                                ..Default::default()
                            },
                        }],
                    },
                    negative_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: Some(self.texture_width),
                                height: Some(self.texture_height),
                                ..Default::default()
                            },
                        }],
                    },
                }),
                ..Default::default()
            },
        )?;

        //dbg!(cubemap_framebuffer_texture.info(gl));

        let cubemap_framebuffer = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&cubemap_framebuffer_texture),
                        face: Some(TextureCubeMapFace::PositiveX),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&cubemap_framebuffer_texture),
                        face: Some(TextureCubeMapFace::NegativeX),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&cubemap_framebuffer_texture),
                        face: Some(TextureCubeMapFace::PositiveY),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&cubemap_framebuffer_texture),
                        face: Some(TextureCubeMapFace::NegativeY),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&cubemap_framebuffer_texture),
                        face: Some(TextureCubeMapFace::PositiveZ),
                        ..Default::default()
                    }),
                    ColorAttachment::Texture(TextureAttachment {
                        texture: Some(&cubemap_framebuffer_texture),
                        face: Some(TextureCubeMapFace::NegativeZ),
                        ..Default::default()
                    }),
                ],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let image_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&image_shader),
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

        let cubemap_shader_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&cubemap_shader),
                ..Default::default()
            },
        )?;

        cubemap_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&cubemap_shader),
                uniforms: HashMap::from([(
                    "iResolution".to_string(),
                    UniformBinding::LocalArray(UniformLocalArray {
                        value: &LocalArray::Float32(vec![
                            self.texture_width as f32,
                            self.texture_height as f32,
                        ]),
                    }),
                )]),
                rasterize: Some(DrawRasterize {
                    framebuffer: Some(&cubemap_framebuffer),
                    viewport: Viewport {
                        x: Some(0),
                        y: Some(0),
                        width: Some(self.texture_width),
                        height: Some(self.texture_height),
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

        self.resources = Some(Resources {
            cubemap_shader,
            cubemap_shader_bindings,
            image_shader,
            image_shader_bindings,
            cubemap_framebuffer_texture,
            cubemap_framebuffer,
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_ref() else {
            return Ok(());
        };

        resources.image_shader_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.image_shader),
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
                            value: &resources.cubemap_framebuffer_texture,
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
