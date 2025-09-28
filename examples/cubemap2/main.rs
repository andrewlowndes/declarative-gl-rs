use declarative_gl::*;
use std::collections::HashMap;

struct PassResource {
    cubemap_texture: Texture,
    positive_x: Framebuffer,
    negative_x: Framebuffer,
    positive_y: Framebuffer,
    negative_y: Framebuffer,
    positive_z: Framebuffer,
    negative_z: Framebuffer,
}

impl PassResource {
    fn delete(&mut self, gl: &glow::Context) {
        self.cubemap_texture.delete(gl);
        self.positive_x.delete(gl);
        self.negative_x.delete(gl);
        self.positive_y.delete(gl);
        self.negative_y.delete(gl);
        self.positive_z.delete(gl);
        self.negative_z.delete(gl);
    }
}

struct Resources {
    framebuffer: Framebuffer,
    cubemap_program: Shader,
    image_program: Shader,
    image_program_bindings: Bindings,
    cubemap_program_bindings: Bindings,

    // we will double buffer this
    front: PassResource,
    back: PassResource,
}

impl Resources {
    fn delete(&mut self, gl: &glow::Context) {
        self.framebuffer.delete(gl);
        self.cubemap_program.delete(gl);
        self.image_program.delete(gl);
        self.image_program_bindings.delete(gl);
        self.cubemap_program_bindings.delete(gl);
        self.front.delete(gl);
        self.back.delete(gl);
    }
}

struct Demo {
    texture_width: u32,
    texture_height: u32,
    positive_x_points: LocalArray,
    negative_x_points: LocalArray,
    positive_y_points: LocalArray,
    negative_y_points: LocalArray,
    positive_z_points: LocalArray,
    negative_z_points: LocalArray,
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        let left_top_front: &[f32] = &[-1.0, 1.0, -1.0];
        let left_top_back: &[f32] = &[-1.0, 1.0, 1.0];
        let right_top_front: &[f32] = &[1.0, 1.0, -1.0];
        let right_top_back: &[f32] = &[1.0, 1.0, 1.0];
        let left_bottom_front: &[f32] = &[-1.0, -1.0, -1.0];
        let left_bottom_back: &[f32] = &[-1.0, -1.0, 1.0];
        let right_bottom_front: &[f32] = &[1.0, -1.0, -1.0];
        let right_bottom_back: &[f32] = &[1.0, -1.0, 1.0];

        let positive_x_points = LocalArray::Float32(
            [
                right_top_back,
                right_top_front,
                right_bottom_back,
                right_bottom_front,
            ]
            .concat(),
        );

        let negative_x_points = LocalArray::Float32(
            [
                left_top_front,
                left_top_back,
                left_bottom_front,
                left_bottom_back,
            ]
            .concat(),
        );

        let positive_y_points = LocalArray::Float32(
            [
                left_top_front,
                right_top_front,
                left_top_back,
                right_top_back,
            ]
            .concat(),
        );

        let negative_y_points = LocalArray::Float32(
            [
                left_bottom_back,
                right_bottom_back,
                left_bottom_front,
                right_bottom_front,
            ]
            .concat(),
        );

        let positive_z_points = LocalArray::Float32(
            [
                left_top_back,
                right_top_back,
                left_bottom_back,
                right_bottom_back,
            ]
            .concat(),
        );

        let negative_z_points = LocalArray::Float32(
            [
                right_top_front,
                left_top_front,
                right_bottom_front,
                left_bottom_front,
            ]
            .concat(),
        );

        Self {
            texture_width: 1024,
            texture_height: 1024,

            positive_x_points,
            negative_x_points,
            positive_y_points,
            negative_y_points,
            positive_z_points,
            negative_z_points,

            resources: None,
        }
    }
}

impl shared::Example for Demo {
    fn init(&mut self, _egui_ctx: egui::Context, gl: &glow::Context) -> Result<(), BoxedError> {
        let framebuffer = Framebuffer::new(gl, CreateFramebuffer::default())?;

        let cubemap_program = Shader::new(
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

        let image_program = Shader::new(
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

        let image_program_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&image_program),
                uniform_samplers: HashMap::from([(
                    "iChannel0".to_string(),
                    CreateSampler {
                        min_filter: SamplerMinFilter::Nearest,
                        mag_filter: SamplerMagFilter::Nearest,
                        wrap_r: SamplerWrap::ClampToEdge,
                        wrap_s: SamplerWrap::ClampToEdge,
                        wrap_t: SamplerWrap::ClampToEdge,
                        ..Default::default()
                    },
                )]),
                ..Default::default()
            },
        )?;

        let cubemap_program_bindings = Bindings::new(
            gl,
            CreateBindings {
                shader: Some(&cubemap_program),
                uniform_samplers: HashMap::from([(
                    "iChannel0".to_string(),
                    CreateSampler {
                        min_filter: SamplerMinFilter::Nearest,
                        mag_filter: SamplerMagFilter::Nearest,
                        wrap_r: SamplerWrap::ClampToEdge,
                        wrap_s: SamplerWrap::ClampToEdge,
                        wrap_t: SamplerWrap::ClampToEdge,
                        ..Default::default()
                    },
                )]),
                ..Default::default()
            },
        )?;

        // since the cubemap shader can be self-referencial we double the textures and framebuffers
        let cubemap_framebuffer_texture1 = Texture::new(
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

        let cubemap_framebuffer_texture2 = Texture::new(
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

        // note: swapping textures after creating buffers has not affect on the attachment already specified
        let cubemap_framebuffer_positive_x1 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture1),
                    face: Some(TextureCubeMapFace::PositiveX),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_negative_x1 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture1),
                    face: Some(TextureCubeMapFace::NegativeX),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_positive_y1 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture1),
                    face: Some(TextureCubeMapFace::PositiveY),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_negative_y1 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture1),
                    face: Some(TextureCubeMapFace::NegativeY),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_positive_z1 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture1),
                    face: Some(TextureCubeMapFace::PositiveZ),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_negative_z1 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture1),
                    face: Some(TextureCubeMapFace::NegativeZ),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_positive_x2 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture2),
                    face: Some(TextureCubeMapFace::PositiveX),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_negative_x2 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture2),
                    face: Some(TextureCubeMapFace::NegativeX),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_positive_y2 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture2),
                    face: Some(TextureCubeMapFace::PositiveY),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_negative_y2 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture2),
                    face: Some(TextureCubeMapFace::NegativeY),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_positive_z2 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture2),
                    face: Some(TextureCubeMapFace::PositiveZ),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        let cubemap_framebuffer_negative_z2 = Framebuffer::new(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Texture(TextureAttachment {
                    texture: Some(&cubemap_framebuffer_texture2),
                    face: Some(TextureCubeMapFace::NegativeZ),
                    ..Default::default()
                })],
                width: Some(self.texture_width),
                height: Some(self.texture_height),
                ..Default::default()
            },
        )?;

        self.resources = Some(Resources {
            framebuffer,
            cubemap_program,
            cubemap_program_bindings,
            image_program,
            image_program_bindings,
            front: PassResource {
                cubemap_texture: cubemap_framebuffer_texture1,
                positive_x: cubemap_framebuffer_positive_x1,
                negative_x: cubemap_framebuffer_negative_x1,
                positive_y: cubemap_framebuffer_positive_y1,
                negative_y: cubemap_framebuffer_negative_y1,
                positive_z: cubemap_framebuffer_positive_z1,
                negative_z: cubemap_framebuffer_negative_z1,
            },
            back: PassResource {
                cubemap_texture: cubemap_framebuffer_texture2,
                positive_x: cubemap_framebuffer_positive_x2,
                negative_x: cubemap_framebuffer_negative_x2,
                positive_y: cubemap_framebuffer_positive_y2,
                negative_y: cubemap_framebuffer_negative_y2,
                positive_z: cubemap_framebuffer_positive_z2,
                negative_z: cubemap_framebuffer_negative_z2,
            },
        });

        Ok(())
    }

    fn paint(&mut self, gl: &glow::Context, ctx: shared::PaintContext) -> Result<(), BoxedError> {
        let Some(resources) = self.resources.as_mut() else {
            return Ok(());
        };

        let tex_resolution = LocalArray::Float32(Vec::from([
            self.texture_width as f32,
            self.texture_height as f32,
        ]));

        // resize the framebuffer to fit the viewport
        resources.framebuffer.update(
            gl,
            CreateFramebuffer {
                color_attachments: vec![ColorAttachment::Renderbuffer(RenderbufferColor {
                    internal_format: RenderbufferColorInternalFormat::Rgba8,
                })],
                width: Some(ctx.viewport.width),
                height: Some(ctx.viewport.height),
                ..Default::default()
            },
        )?;

        let frame = ctx
            .frame_number
            .as_int32()
            .map(|frame| frame[0])
            .unwrap_or_default();

        let (read_pass, write_pass) = if frame % 2 == 0 {
            (&resources.back, &resources.front)
        } else {
            (&resources.front, &resources.back)
        };

        let cubemap_draws = [
            (&self.positive_x_points, &write_pass.positive_x),
            (&self.negative_x_points, &write_pass.negative_x),
            (&self.positive_y_points, &write_pass.positive_y),
            (&self.negative_y_points, &write_pass.negative_y),
            (&self.positive_z_points, &write_pass.positive_z),
            (&self.negative_z_points, &write_pass.negative_z),
        ];

        for (corners, framebuffer) in cubemap_draws {
            resources.cubemap_program_bindings.draw(
                gl,
                Draw {
                    mode: DrawMode::Triangles,
                    count: 3,
                    shader: Some(&resources.cubemap_program),
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &tex_resolution,
                            }),
                        ),
                        (
                            "iFrame".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray {
                                value: &ctx.frame_number,
                            }),
                        ),
                        (
                            "corners".to_string(),
                            UniformBinding::LocalArray(UniformLocalArray { value: corners }),
                        ),
                        (
                            "iChannel0".to_string(),
                            UniformBinding::Sampler(UniformSampler {
                                value: &read_pass.cubemap_texture,
                            }),
                        ),
                    ]),
                    rasterize: Some(DrawRasterize {
                        framebuffer: Some(framebuffer),
                        viewport: Viewport {
                            x: Some(0),
                            y: Some(0),
                            width: Some(self.texture_width),
                            height: Some(self.texture_height),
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
        }

        resources.image_program_bindings.draw(
            gl,
            Draw {
                mode: DrawMode::Triangles,
                count: 3,
                shader: Some(&resources.image_program),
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
                        "iFrame".to_string(),
                        UniformBinding::LocalArray(UniformLocalArray {
                            value: &ctx.frame_number,
                        }),
                    ),
                    (
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(UniformSampler {
                            value: &write_pass.cubemap_texture,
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
                    draw_buffers: Some(vec![FramebufferDrawBuffer {
                        draw: true,
                        ..Default::default()
                    }]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?;

        resources.framebuffer.blit(
            gl,
            &DEFAULT_FRAMEBUFFER,
            Blit {
                read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                draw_buffers: Vec::from([DrawBuffer::Back]),
                src_x0: Some(0),
                src_y0: Some(0),
                src_x1: Some(ctx.viewport.width as i32),
                src_y1: Some(ctx.viewport.height as i32),
                dst_x0: Some(ctx.viewport.x),
                dst_y0: Some(ctx.viewport.y),
                dst_x1: Some(ctx.viewport.x + ctx.viewport.width as i32),
                dst_y1: Some(ctx.viewport.y + ctx.viewport.height as i32),
                color: true,
                depth: false,
                stencil: false,
                filter: BlitFramebufferFilter::Nearest,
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
