use concat_arrays::concat_arrays;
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

const LEFT_TOP_FRONT: [f32; 3] = [-1.0, 1.0, -1.0];
const LEFT_TOP_BACK: [f32; 3] = [-1.0, 1.0, 1.0];
const RIGHT_TOP_FRONT: [f32; 3] = [1.0, 1.0, -1.0];
const RIGHT_TOP_BACK: [f32; 3] = [1.0, 1.0, 1.0];
const LEFT_BOTTOM_FRONT: [f32; 3] = [-1.0, -1.0, -1.0];
const LEFT_BOTTOM_BACK: [f32; 3] = [-1.0, -1.0, 1.0];
const RIGHT_BOTTOM_FRONT: [f32; 3] = [1.0, -1.0, -1.0];
const RIGHT_BOTTOM_BACK: [f32; 3] = [1.0, -1.0, 1.0];

struct Demo {
    texture_width: u32,
    texture_height: u32,
    positive_x_points: [f32; 12],
    negative_x_points: [f32; 12],
    positive_y_points: [f32; 12],
    negative_y_points: [f32; 12],
    positive_z_points: [f32; 12],
    negative_z_points: [f32; 12],
    resources: Option<Resources>,
}

impl Default for Demo {
    fn default() -> Self {
        let positive_x_points = concat_arrays![
            RIGHT_TOP_BACK,
            RIGHT_TOP_FRONT,
            RIGHT_BOTTOM_BACK,
            RIGHT_BOTTOM_FRONT,
        ];

        let negative_x_points = concat_arrays![
            LEFT_TOP_FRONT,
            LEFT_TOP_BACK,
            LEFT_BOTTOM_FRONT,
            LEFT_BOTTOM_BACK,
        ];

        let positive_y_points = concat_arrays![
            LEFT_TOP_FRONT,
            RIGHT_TOP_FRONT,
            LEFT_TOP_BACK,
            RIGHT_TOP_BACK,
        ];

        let negative_y_points = concat_arrays![
            LEFT_BOTTOM_BACK,
            RIGHT_BOTTOM_BACK,
            LEFT_BOTTOM_FRONT,
            RIGHT_BOTTOM_FRONT,
        ];

        let positive_z_points = concat_arrays![
            LEFT_TOP_BACK,
            RIGHT_TOP_BACK,
            LEFT_BOTTOM_BACK,
            RIGHT_BOTTOM_BACK,
        ];

        let negative_z_points = concat_arrays![
            RIGHT_TOP_FRONT,
            LEFT_TOP_FRONT,
            RIGHT_BOTTOM_FRONT,
            LEFT_BOTTOM_FRONT,
        ];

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
            &image_program,
            CreateBindings {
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
            &cubemap_program,
            CreateBindings {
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
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    negative_x: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    positive_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    negative_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    positive_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    negative_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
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
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    negative_x: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    positive_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    negative_y: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    positive_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
                                ..Default::default()
                            },
                        }],
                    },
                    negative_z: Texture2DBase {
                        levels: vec![Texture2DLevel {
                            base: TextureLevelBase {
                                internalformat: TextureInternalFormat::Rgba16f,
                                datatype: TextureDataType::HalfFloat,
                                width: self.texture_width,
                                height: self.texture_height,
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

        let tex_resolution = [self.texture_width as f32, self.texture_height as f32];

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

        let (read_pass, write_pass) = if ctx.frame_number.is_multiple_of(2) {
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
                &resources.cubemap_program,
                Draw {
                    mode: DrawMode::Triangles,
                    count: 3,
                    uniforms: HashMap::from([
                        (
                            "iResolution".to_string(),
                            UniformBinding::Float(&tex_resolution),
                        ),
                        (
                            "iFrame".to_string(),
                            UniformBinding::Int(&[ctx.frame_number as i32]),
                        ),
                        ("corners".to_string(), UniformBinding::Float(corners)),
                        (
                            "iChannel0".to_string(),
                            UniformBinding::Sampler(&read_pass.cubemap_texture),
                        ),
                    ]),
                    rasterize: Some(DrawRasterize {
                        framebuffer,
                        viewport: Viewport {
                            x: 0,
                            y: 0,
                            width: self.texture_width,
                            height: self.texture_height,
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
        }

        resources.image_program_bindings.draw(
            gl,
            &resources.image_program,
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
                    (
                        "iFrame".to_string(),
                        UniformBinding::Int(&[ctx.frame_number as i32]),
                    ),
                    (
                        "iChannel0".to_string(),
                        UniformBinding::Sampler(&write_pass.cubemap_texture),
                    ),
                ]),
                rasterize: Some(DrawRasterize {
                    framebuffer: &resources.framebuffer,
                    viewport: Viewport {
                        x: 0,
                        y: 0,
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

        resources.framebuffer.blit(
            gl,
            &DEFAULT_FRAMEBUFFER,
            Blit {
                read_buffer: DrawBuffer::Color(ColorAttachmentName::ColorAttachment0),
                draw_buffers: Vec::from([DrawBuffer::Back]),
                src_x1: ctx.viewport.width as i32,
                src_y1: ctx.viewport.height as i32,
                dst_x0: ctx.viewport.x,
                dst_y0: ctx.viewport.y,
                dst_x1: ctx.viewport.x + ctx.viewport.width as i32,
                dst_y1: ctx.viewport.y + ctx.viewport.height as i32,
                color: true,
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
