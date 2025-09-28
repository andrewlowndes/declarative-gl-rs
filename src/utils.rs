use glow::{self as GL, HasContext};
use std::fmt::Debug;

#[derive(Debug, Clone, Copy, Default)]
pub enum PackAlignment {
    One,
    Two,
    #[default]
    Four,
    Eight,
}

impl From<PackAlignment> for i32 {
    fn from(value: PackAlignment) -> Self {
        match value {
            PackAlignment::One => 1,
            PackAlignment::Two => 2,
            PackAlignment::Four => 4,
            PackAlignment::Eight => 8,
        }
    }
}

// Downloads framebuffer contents from the GPU to a CPU array
#[derive(Default, Debug, Clone)]
pub struct Pack {
    pub alignment: PackAlignment,
    pub row_length: i32,
    pub skip_pixels: i32,
    pub skip_rows: i32,
}

pub fn set_pack(gl: &glow::Context, pack: &Pack) {
    unsafe {
        gl.pixel_store_i32(GL::PACK_ALIGNMENT, pack.alignment.into());
        gl.pixel_store_i32(GL::PACK_ROW_LENGTH, pack.row_length);
        gl.pixel_store_i32(GL::PACK_SKIP_PIXELS, pack.skip_pixels);
        gl.pixel_store_i32(GL::PACK_SKIP_ROWS, pack.skip_rows);
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum UnpackAlignment {
    One,
    Two,
    #[default]
    Four,
    Eight,
}

impl From<UnpackAlignment> for i32 {
    fn from(value: UnpackAlignment) -> Self {
        match value {
            UnpackAlignment::One => 1,
            UnpackAlignment::Two => 2,
            UnpackAlignment::Four => 4,
            UnpackAlignment::Eight => 8,
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct Unpack {
    pub alignment: Option<UnpackAlignment>,
    pub row_length: Option<i32>,
    pub image_height: Option<i32>,
    pub skip_pixels: Option<i32>,
    pub skip_rows: Option<i32>,
    pub skip_images: Option<i32>,
    //pub flip_y: Option<bool>,
    //pub premultiply_alpha: Option<bool>,
    //pub colorspace_conversion: Option<bool>,
}

pub fn set_unpack(gl: &glow::Context, unpack: Option<&Unpack>) {
    unsafe {
        // TODO: these should only be set for DOM-related elements
        //gl.pixel_storei(GL::UNPACK_FLIP_Y_WEBGL, unpack?.flipY ?? false);
        //gl.pixel_storei(GL::UNPACK_PREMULTIPLY_ALPHA_WEBGL, unpack?.premultiplyAlpha ?? false);
        gl.pixel_store_i32(
            GL::UNPACK_ALIGNMENT,
            unpack
                .and_then(|u| u.alignment.map(Into::into))
                .unwrap_or(4),
        );
        //gl.pixel_storei(GL::UNPACK_COLORSPACE_CONVERSION_WEBGL, unpack?.colorspaceConversion ? GL::BROWSER_DEFAULT_WEBGL : GL::NONE);
        gl.pixel_store_i32(
            GL::UNPACK_ROW_LENGTH,
            unpack.and_then(|u| u.row_length).unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_IMAGE_HEIGHT,
            unpack.and_then(|u| u.image_height).unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_PIXELS,
            unpack.and_then(|u| u.skip_pixels).unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_ROWS,
            unpack.and_then(|u| u.skip_rows).unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_IMAGES,
            unpack.and_then(|u| u.skip_images).unwrap_or_default(),
        );
    }
}

enum ParamType {
    Enum,
    Int,
    Bool,
    Float,
    String,
    Uint,
    Int64,
    BoolSeq,
    Float32Array(usize),
    Uint32Array(usize),
    Int32Arrray(usize),
    Buffer,
    Framebuffer,
    Renderbuffer,
    Program,
    Texture,
    Sampler,
    TransformFeedback,
    VertexArray,
}

struct Param {
    name: u32,
    ty: ParamType,
}

const GL_STATE_PARAMS: &[Param] = &[
    Param {
        name: GL::ACTIVE_TEXTURE,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::ALIASED_LINE_WIDTH_RANGE,
        ty: ParamType::Float32Array(2),
    },
    Param {
        name: GL::ALIASED_POINT_SIZE_RANGE,
        ty: ParamType::Float32Array(2),
    },
    Param {
        name: GL::ALPHA_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::ARRAY_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::BLEND,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::BLEND_COLOR,
        ty: ParamType::Float32Array(4),
    },
    Param {
        name: GL::BLEND_DST_ALPHA,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLEND_DST_RGB,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLEND_EQUATION,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLEND_EQUATION_ALPHA,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLEND_EQUATION_RGB,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLEND_SRC_ALPHA,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLEND_SRC_RGB,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::BLUE_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::COLOR_CLEAR_VALUE,
        ty: ParamType::Float32Array(4),
    },
    Param {
        name: GL::COLOR_WRITEMASK,
        ty: ParamType::BoolSeq,
    },
    Param {
        name: GL::COMPRESSED_TEXTURE_FORMATS,
        ty: ParamType::Uint32Array(51),
    },
    Param {
        name: GL::CULL_FACE,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::CULL_FACE_MODE,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::CURRENT_PROGRAM,
        ty: ParamType::Program,
    },
    Param {
        name: GL::DEPTH_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::DEPTH_CLEAR_VALUE,
        ty: ParamType::Float,
    },
    Param {
        name: GL::DEPTH_FUNC,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DEPTH_RANGE,
        ty: ParamType::Float32Array(2),
    },
    Param {
        name: GL::DEPTH_TEST,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::DEPTH_WRITEMASK,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::DITHER,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::ELEMENT_ARRAY_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::FRAMEBUFFER_BINDING,
        ty: ParamType::Framebuffer,
    },
    Param {
        name: GL::FRONT_FACE,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::GENERATE_MIPMAP_HINT,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::GREEN_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::IMPLEMENTATION_COLOR_READ_FORMAT,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::IMPLEMENTATION_COLOR_READ_TYPE,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::LINE_WIDTH,
        ty: ParamType::Float,
    },
    Param {
        name: GL::MAX_COMBINED_TEXTURE_IMAGE_UNITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_CUBE_MAP_TEXTURE_SIZE,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_FRAGMENT_UNIFORM_VECTORS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_RENDERBUFFER_SIZE,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_TEXTURE_IMAGE_UNITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_TEXTURE_SIZE,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VARYING_VECTORS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VERTEX_ATTRIBS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VERTEX_TEXTURE_IMAGE_UNITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VERTEX_UNIFORM_VECTORS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VIEWPORT_DIMS,
        ty: ParamType::Int32Arrray(2),
    },
    Param {
        name: GL::PACK_ALIGNMENT,
        ty: ParamType::Int,
    },
    Param {
        name: GL::POLYGON_OFFSET_FACTOR,
        ty: ParamType::Float,
    },
    Param {
        name: GL::POLYGON_OFFSET_FILL,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::POLYGON_OFFSET_UNITS,
        ty: ParamType::Float,
    },
    Param {
        name: GL::RED_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::RENDERBUFFER_BINDING,
        ty: ParamType::Renderbuffer,
    },
    Param {
        name: GL::RENDERER,
        ty: ParamType::String,
    },
    Param {
        name: GL::SAMPLE_BUFFERS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::SAMPLE_COVERAGE_INVERT,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::SAMPLE_COVERAGE_VALUE,
        ty: ParamType::Float,
    },
    Param {
        name: GL::SAMPLES,
        ty: ParamType::Int,
    },
    Param {
        name: GL::SCISSOR_BOX,
        ty: ParamType::Int32Arrray(4),
    },
    Param {
        name: GL::SCISSOR_TEST,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::SHADING_LANGUAGE_VERSION,
        ty: ParamType::String,
    },
    Param {
        name: GL::STENCIL_BACK_FAIL,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_BACK_FUNC,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_BACK_PASS_DEPTH_FAIL,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_BACK_PASS_DEPTH_PASS,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_BACK_REF,
        ty: ParamType::Int,
    },
    Param {
        name: GL::STENCIL_BACK_VALUE_MASK,
        ty: ParamType::Uint,
    },
    Param {
        name: GL::STENCIL_BACK_WRITEMASK,
        ty: ParamType::Uint,
    },
    Param {
        name: GL::STENCIL_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::STENCIL_CLEAR_VALUE,
        ty: ParamType::Int,
    },
    Param {
        name: GL::STENCIL_FAIL,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_FUNC,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_PASS_DEPTH_FAIL,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_PASS_DEPTH_PASS,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::STENCIL_REF,
        ty: ParamType::Int,
    },
    Param {
        name: GL::STENCIL_TEST,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::STENCIL_VALUE_MASK,
        ty: ParamType::Uint,
    },
    Param {
        name: GL::STENCIL_WRITEMASK,
        ty: ParamType::Uint,
    },
    Param {
        name: GL::SUBPIXEL_BITS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::TEXTURE_BINDING_2D,
        ty: ParamType::Texture,
    },
    Param {
        name: GL::TEXTURE_BINDING_CUBE_MAP,
        ty: ParamType::Texture,
    },
    Param {
        name: GL::UNPACK_ALIGNMENT,
        ty: ParamType::Int,
    },
    Param {
        name: GL::VENDOR,
        ty: ParamType::String,
    },
    Param {
        name: GL::VERSION,
        ty: ParamType::String,
    },
    Param {
        name: GL::VIEWPORT,
        ty: ParamType::Int32Arrray(4),
    },
    Param {
        name: GL::COPY_READ_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::COPY_WRITE_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::DRAW_BUFFER0,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER1,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER2,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER3,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER4,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER5,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER6,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_BUFFER7,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::DRAW_FRAMEBUFFER_BINDING,
        ty: ParamType::Framebuffer,
    },
    Param {
        name: GL::FRAGMENT_SHADER_DERIVATIVE_HINT,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::MAX_3D_TEXTURE_SIZE,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_ARRAY_TEXTURE_LAYERS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_COLOR_ATTACHMENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS,
        ty: ParamType::Int64,
    },
    Param {
        name: GL::MAX_COMBINED_UNIFORM_BLOCKS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS,
        ty: ParamType::Int64,
    },
    Param {
        name: GL::MAX_DRAW_BUFFERS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_ELEMENT_INDEX,
        ty: ParamType::Int64,
    },
    Param {
        name: GL::MAX_ELEMENTS_INDICES,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_ELEMENTS_VERTICES,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_FRAGMENT_INPUT_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_FRAGMENT_UNIFORM_BLOCKS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_FRAGMENT_UNIFORM_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_PROGRAM_TEXEL_OFFSET,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_SAMPLES,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_SERVER_WAIT_TIMEOUT,
        ty: ParamType::Int64,
    },
    Param {
        name: GL::MAX_TEXTURE_LOD_BIAS,
        ty: ParamType::Float,
    },
    Param {
        name: GL::MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_UNIFORM_BLOCK_SIZE,
        ty: ParamType::Int64,
    },
    Param {
        name: GL::MAX_UNIFORM_BUFFER_BINDINGS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VARYING_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VERTEX_OUTPUT_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VERTEX_UNIFORM_BLOCKS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MAX_VERTEX_UNIFORM_COMPONENTS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::MIN_PROGRAM_TEXEL_OFFSET,
        ty: ParamType::Int,
    },
    Param {
        name: GL::PACK_ROW_LENGTH,
        ty: ParamType::Int,
    },
    Param {
        name: GL::PACK_SKIP_PIXELS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::PACK_SKIP_ROWS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::PIXEL_PACK_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::PIXEL_UNPACK_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::RASTERIZER_DISCARD,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::READ_BUFFER,
        ty: ParamType::Enum,
    },
    Param {
        name: GL::READ_FRAMEBUFFER_BINDING,
        ty: ParamType::Framebuffer,
    },
    Param {
        name: GL::SAMPLE_ALPHA_TO_COVERAGE,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::SAMPLE_COVERAGE,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::SAMPLER_BINDING,
        ty: ParamType::Sampler,
    },
    Param {
        name: GL::TEXTURE_BINDING_2D_ARRAY,
        ty: ParamType::Texture,
    },
    Param {
        name: GL::TEXTURE_BINDING_3D,
        ty: ParamType::Texture,
    },
    Param {
        name: GL::TRANSFORM_FEEDBACK_ACTIVE,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::TRANSFORM_FEEDBACK_BINDING,
        ty: ParamType::TransformFeedback,
    },
    Param {
        name: GL::TRANSFORM_FEEDBACK_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::TRANSFORM_FEEDBACK_PAUSED,
        ty: ParamType::Bool,
    },
    Param {
        name: GL::UNIFORM_BUFFER_BINDING,
        ty: ParamType::Buffer,
    },
    Param {
        name: GL::UNIFORM_BUFFER_OFFSET_ALIGNMENT,
        ty: ParamType::Int,
    },
    Param {
        name: GL::UNPACK_IMAGE_HEIGHT,
        ty: ParamType::Int,
    },
    Param {
        name: GL::UNPACK_ROW_LENGTH,
        ty: ParamType::Int,
    },
    Param {
        name: GL::UNPACK_SKIP_IMAGES,
        ty: ParamType::Int,
    },
    Param {
        name: GL::UNPACK_SKIP_PIXELS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::UNPACK_SKIP_ROWS,
        ty: ParamType::Int,
    },
    Param {
        name: GL::VERTEX_ARRAY_BINDING,
        ty: ParamType::VertexArray,
    },
    Param {
        name: GL::MAX_TEXTURE_MAX_ANISOTROPY_EXT,
        ty: ParamType::Float,
    },
];

pub fn print_gl_state(gl: &glow::Context) {
    for param in GL_STATE_PARAMS {
        // how we read parameters diff based on the type of the parameter
        match param.ty {
            ParamType::Enum => {
                let value = unsafe { gl.get_parameter_i64(param.name) } as u32;
                println!("{} = {}", gl_enum_str(param.name), gl_enum_str(value));
            }
            ParamType::Int => {
                let value = unsafe { gl.get_parameter_i32(param.name) };
                println!("{} = {value}", gl_enum_str(param.name));
            }
            ParamType::Bool => {
                let value = unsafe { gl.get_parameter_bool(param.name) };
                println!("{} = {value}", gl_enum_str(param.name));
            }
            ParamType::Float => {
                let value = unsafe { gl.get_parameter_f32(param.name) };
                println!("{} = {value}", gl_enum_str(param.name));
            }
            ParamType::String => {
                let value = unsafe { gl.get_parameter_string(param.name) };
                println!("{} = {value}", gl_enum_str(param.name));
            }
            ParamType::Uint => {
                let value = unsafe { gl.get_parameter_i64(param.name) } as u32;
                println!("{} = {value}", gl_enum_str(param.name));
            }
            ParamType::Int64 => {
                let value = unsafe { gl.get_parameter_i64(param.name) };
                println!("{} = {value}", gl_enum_str(param.name));
            }
            ParamType::BoolSeq => {
                let value = unsafe { gl.get_parameter_bool_array::<4>(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Float32Array(size) => {
                let mut value = zeros::<f32>(size as u32);
                unsafe { gl.get_parameter_f32_slice(param.name, &mut value) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Uint32Array(size) => {
                let mut value = zeros::<i64>(size as u32);
                unsafe { gl.get_parameter_i64_slice(param.name, &mut value) };
                let value = value
                    .into_iter()
                    .map(|item| item as u32)
                    .collect::<Vec<_>>();
                println!(
                    "{} = {:?}",
                    gl_enum_str(param.name),
                    value.into_iter().map(gl_enum_str).collect::<Vec<_>>()
                );
            }
            ParamType::Int32Arrray(size) => {
                let mut value = zeros::<i32>(size as u32);
                unsafe { gl.get_parameter_i32_slice(param.name, &mut value) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Buffer => {
                let value = unsafe { gl.get_parameter_buffer(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Framebuffer => {
                let value = unsafe { gl.get_parameter_framebuffer(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Renderbuffer => {
                let value = unsafe { gl.get_parameter_renderbuffer(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Program => {
                let value = unsafe { gl.get_parameter_program(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Texture => {
                let value = unsafe { gl.get_parameter_texture(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::Sampler => {
                let value = unsafe { gl.get_parameter_sampler(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::TransformFeedback => {
                let value = unsafe { gl.get_parameter_transform_feedback(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
            ParamType::VertexArray => {
                let value = unsafe { gl.get_parameter_vertex_array(param.name) };
                println!("{} = {value:?}", gl_enum_str(param.name));
            }
        }
    }
}

// generic one-use functions that can be created and pushed onto a stack for cleanup
// note: may be quicker to implement some 'cleanup' functions wrapping each function instead of having a variable array
#[derive(Default)]
pub struct DisposableStack<'a> {
    cleanup: Vec<Box<dyn FnOnce() + 'a>>,
}

impl<'a> DisposableStack<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn defer(&mut self, func: impl FnOnce() + 'a) {
        self.cleanup.push(Box::new(func) as Box<dyn FnOnce()>);
    }
}

impl<'a> Drop for DisposableStack<'a> {
    fn drop(&mut self) {
        for func in self.cleanup.drain(..) {
            (func)();
        }
    }
}

pub fn as_u8_slice<T>(buffer: &[T]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts::<u8>(
            buffer.as_ptr() as *const u8,
            std::mem::size_of_val(buffer),
        )
    }
}

pub fn as_mut_u8_slice<T>(buffer: &mut [T]) -> &mut [u8] {
    unsafe {
        core::slice::from_raw_parts_mut::<u8>(
            buffer.as_ptr() as *mut u8,
            std::mem::size_of_val(buffer),
        )
    }
}

pub type BoxedError = Box<dyn std::error::Error + Send + Sync>;

// creates zeroed array from a dynamic size
pub trait Zeroed {
    type Ty: Clone;
    const ZERO: Self::Ty;
}

macro_rules! zeroed {
    ($($type:ty => $val:expr,)*) => {
        $(
            impl Zeroed for $type {
                type Ty = $type;
                const ZERO: Self::Ty = $val;
            }
        )*
    };
}

zeroed!(
    i8 => 0_i8,
    i16 => 0_i16,
    i32 => 0_i32,
    i64 => 0_i64,
    isize => 0_isize,
    u8 => 0_u8,
    u16 => 0_u16,
    u32 => 0_u32,
    u64 => 0_u64,
    usize => 0_usize,
    f32 => 0.0_f32,
    f64 => 0.0_f64,
);

pub fn zeros<F: Zeroed>(size: u32) -> Vec<F::Ty> {
    vec![F::ZERO; size as usize]
}

pub fn gl_enum_str(enum_val: u32) -> &'static str {
    match enum_val {
        GL::ACTIVE_ATOMIC_COUNTER_BUFFERS => "Active Atomic Counter Buffers",
        GL::ACTIVE_ATTRIBUTES => "Active Attributes",
        GL::ACTIVE_ATTRIBUTE_MAX_LENGTH => "Active Attribute Max Length",
        GL::ACTIVE_PROGRAM => "Active Program",
        GL::ACTIVE_RESOURCES => "Active Resources",
        GL::ACTIVE_SUBROUTINES => "Active Subroutines",
        GL::ACTIVE_SUBROUTINE_MAX_LENGTH => "Active Subroutine Max Length",
        GL::ACTIVE_SUBROUTINE_UNIFORMS => "Active Subroutine Uniforms",
        GL::ACTIVE_SUBROUTINE_UNIFORM_LOCATIONS => "Active Subroutine Uniform Locations",
        GL::ACTIVE_SUBROUTINE_UNIFORM_MAX_LENGTH => "Active Subroutine Uniform Max Length",
        GL::ACTIVE_TEXTURE => "Active Texture",
        GL::ACTIVE_UNIFORMS => "Active Uniforms",
        GL::ACTIVE_UNIFORM_BLOCKS => "Active Uniform Blocks",
        GL::ACTIVE_UNIFORM_BLOCK_MAX_NAME_LENGTH => "Active Uniform Block Max Name Length",
        GL::ACTIVE_UNIFORM_MAX_LENGTH => "Active Uniform Max Length",
        GL::ACTIVE_VARIABLES => "Active Variables",
        GL::ALIASED_LINE_WIDTH_RANGE => "Aliased Line Width Range",
        GL::ALIASED_POINT_SIZE_RANGE => "Aliased Point Size Range",
        GL::ALL_BARRIER_BITS => "All Barrier Bits",
        GL::ALPHA => "Alpha",
        GL::ALPHA_BITS => "Alpha Bits",
        GL::ALREADY_SIGNALED => "Already Signaled",
        GL::ALWAYS => "Always",
        GL::AND => "And",
        GL::AND_INVERTED => "And Inverted",
        GL::AND_REVERSE => "And Reverse",
        GL::ANY_SAMPLES_PASSED => "Any Samples Passed",
        GL::ANY_SAMPLES_PASSED_CONSERVATIVE => "Any Samples Passed Conservative",
        GL::ARRAY_BUFFER => "Array Buffer",
        GL::ARRAY_BUFFER_BINDING => "Array Buffer Binding",
        GL::ARRAY_SIZE => "Array Size",
        GL::ARRAY_STRIDE => "Array Stride",
        GL::ATOMIC_COUNTER_BUFFER => "Atomic Counter Buffer",
        GL::ATOMIC_COUNTER_BUFFER_ACTIVE_ATOMIC_COUNTERS => {
            "Atomic Counter Buffer Active Atomic Counters"
        }
        GL::ATOMIC_COUNTER_BUFFER_ACTIVE_ATOMIC_COUNTER_INDICES => {
            "Atomic Counter Buffer Active Atomic Counter Indices"
        }
        GL::ATOMIC_COUNTER_BUFFER_BINDING => "Atomic Counter Buffer Binding",
        GL::ATOMIC_COUNTER_BUFFER_DATA_SIZE => "Atomic Counter Buffer Data Size",
        GL::ATOMIC_COUNTER_BUFFER_INDEX => "Atomic Counter Buffer Index",
        GL::ATOMIC_COUNTER_BUFFER_REFERENCED_BY_COMPUTE_SHADER => {
            "Atomic Counter Buffer Referenced By Compute Shader"
        }
        GL::ATOMIC_COUNTER_BUFFER_REFERENCED_BY_FRAGMENT_SHADER => {
            "Atomic Counter Buffer Referenced By Fragment Shader"
        }
        GL::ATOMIC_COUNTER_BUFFER_REFERENCED_BY_GEOMETRY_SHADER => {
            "Atomic Counter Buffer Referenced By Geometry Shader"
        }
        GL::ATOMIC_COUNTER_BUFFER_REFERENCED_BY_TESS_CONTROL_SHADER => {
            "Atomic Counter Buffer Referenced By Tess Control Shader"
        }
        GL::ATOMIC_COUNTER_BUFFER_REFERENCED_BY_TESS_EVALUATION_SHADER => {
            "Atomic Counter Buffer Referenced By Tess Evaluation Shader"
        }
        GL::ATOMIC_COUNTER_BUFFER_REFERENCED_BY_VERTEX_SHADER => {
            "Atomic Counter Buffer Referenced By Vertex Shader"
        }
        GL::ATOMIC_COUNTER_BUFFER_SIZE => "Atomic Counter Buffer Size",
        GL::ATOMIC_COUNTER_BUFFER_START => "Atomic Counter Buffer Start",
        GL::ATTACHED_SHADERS => "Attached Shaders",
        GL::AUTO_GENERATE_MIPMAP => "Auto Generate Mipmap",
        GL::BACK => "Back",
        GL::BACK_LEFT => "Back Left",
        GL::BACK_RIGHT => "Back Right",
        GL::BGR => "Bgr",
        GL::BGRA => "Bgra",
        GL::BGRA_INTEGER => "Bgra Integer",
        GL::BGR_INTEGER => "Bgr Integer",
        GL::BLEND => "Blend",
        GL::BLEND_COLOR => "Blend Color",
        GL::BLEND_DST => "Blend Dst",
        GL::BLEND_DST_ALPHA => "Blend Dst Alpha",
        GL::BLEND_DST_RGB => "Blend Dst Rgb",
        GL::BLEND_EQUATION => "Blend Equation",
        GL::BLEND_EQUATION_ALPHA => "Blend Equation Alpha",
        GL::BLEND_SRC => "Blend Src",
        GL::BLEND_SRC_ALPHA => "Blend Src Alpha",
        GL::BLEND_SRC_RGB => "Blend Src Rgb",
        GL::BLOCK_INDEX => "Block Index",
        GL::BLUE => "Blue",
        GL::BLUE_BITS => "Blue Bits",
        GL::BLUE_INTEGER => "Blue Integer",
        GL::BOOL => "Bool",
        GL::BOOL_VEC2 => "Bool Vec2",
        GL::BOOL_VEC3 => "Bool Vec3",
        GL::BOOL_VEC4 => "Bool Vec4",
        GL::BUFFER => "Buffer",
        GL::BUFFER_ACCESS => "Buffer Access",
        GL::BUFFER_ACCESS_FLAGS => "Buffer Access Flags",
        GL::BUFFER_BINDING => "Buffer Binding",
        GL::BUFFER_DATA_SIZE => "Buffer Data Size",
        GL::BUFFER_IMMUTABLE_STORAGE => "Buffer Immutable Storage",
        GL::BUFFER_MAPPED => "Buffer Mapped",
        GL::BUFFER_MAP_LENGTH => "Buffer Map Length",
        GL::BUFFER_MAP_OFFSET => "Buffer Map Offset",
        GL::BUFFER_MAP_POINTER => "Buffer Map Pointer",
        GL::BUFFER_SIZE => "Buffer Size",
        GL::BUFFER_STORAGE_FLAGS => "Buffer Storage Flags",
        GL::BUFFER_USAGE => "Buffer Usage",
        GL::BUFFER_VARIABLE => "Buffer Variable",
        GL::BYTE => "Byte",
        GL::CAVEAT_SUPPORT => "Caveat Support",
        GL::CCW => "Ccw",
        GL::CLAMP_READ_COLOR => "Clamp Read Color",
        GL::CLAMP_TO_BORDER => "Clamp To Border",
        GL::CLAMP_TO_EDGE => "Clamp To Edge",
        GL::CLEAR => "Clear",
        GL::CLEAR_BUFFER => "Clear Buffer",
        GL::CLEAR_TEXTURE => "Clear Texture",
        GL::CLIPPING_INPUT_PRIMITIVES => "Clipping Input Primitives",
        GL::CLIPPING_OUTPUT_PRIMITIVES => "Clipping Output Primitives",
        GL::CLIP_DEPTH_MODE => "Clip Depth Mode",
        GL::CLIP_DISTANCE0 => "Clip Distance0",
        GL::CLIP_DISTANCE1 => "Clip Distance1",
        GL::CLIP_DISTANCE2 => "Clip Distance2",
        GL::CLIP_DISTANCE3 => "Clip Distance3",
        GL::CLIP_DISTANCE4 => "Clip Distance4",
        GL::CLIP_DISTANCE5 => "Clip Distance5",
        GL::CLIP_DISTANCE6 => "Clip Distance6",
        GL::CLIP_DISTANCE7 => "Clip Distance7",
        GL::CLIP_ORIGIN => "Clip Origin",
        GL::COLOR => "Color",
        GL::COLOR_ATTACHMENT0 => "Color Attachment0",
        GL::COLOR_ATTACHMENT1 => "Color Attachment1",
        GL::COLOR_ATTACHMENT10 => "Color Attachment10",
        GL::COLOR_ATTACHMENT11 => "Color Attachment11",
        GL::COLOR_ATTACHMENT12 => "Color Attachment12",
        GL::COLOR_ATTACHMENT13 => "Color Attachment13",
        GL::COLOR_ATTACHMENT14 => "Color Attachment14",
        GL::COLOR_ATTACHMENT15 => "Color Attachment15",
        GL::COLOR_ATTACHMENT16 => "Color Attachment16",
        GL::COLOR_ATTACHMENT17 => "Color Attachment17",
        GL::COLOR_ATTACHMENT18 => "Color Attachment18",
        GL::COLOR_ATTACHMENT19 => "Color Attachment19",
        GL::COLOR_ATTACHMENT2 => "Color Attachment2",
        GL::COLOR_ATTACHMENT20 => "Color Attachment20",
        GL::COLOR_ATTACHMENT21 => "Color Attachment21",
        GL::COLOR_ATTACHMENT22 => "Color Attachment22",
        GL::COLOR_ATTACHMENT23 => "Color Attachment23",
        GL::COLOR_ATTACHMENT24 => "Color Attachment24",
        GL::COLOR_ATTACHMENT25 => "Color Attachment25",
        GL::COLOR_ATTACHMENT26 => "Color Attachment26",
        GL::COLOR_ATTACHMENT27 => "Color Attachment27",
        GL::COLOR_ATTACHMENT28 => "Color Attachment28",
        GL::COLOR_ATTACHMENT29 => "Color Attachment29",
        GL::COLOR_ATTACHMENT3 => "Color Attachment3",
        GL::COLOR_ATTACHMENT30 => "Color Attachment30",
        GL::COLOR_ATTACHMENT31 => "Color Attachment31",
        GL::COLOR_ATTACHMENT4 => "Color Attachment4",
        GL::COLOR_ATTACHMENT5 => "Color Attachment5",
        GL::COLOR_ATTACHMENT6 => "Color Attachment6",
        GL::COLOR_ATTACHMENT7 => "Color Attachment7",
        GL::COLOR_ATTACHMENT8 => "Color Attachment8",
        GL::COLOR_ATTACHMENT9 => "Color Attachment9",
        GL::COLOR_CLEAR_VALUE => "Color Clear Value",
        GL::COLOR_COMPONENTS => "Color Components",
        GL::COLOR_ENCODING => "Color Encoding",
        GL::COLOR_LOGIC_OP => "Color Logic Op",
        GL::COLOR_RENDERABLE => "Color Renderable",
        GL::COLOR_WRITEMASK => "Color Writemask",
        GL::COMPARE_REF_TO_TEXTURE => "Compare Ref To Texture",
        GL::COMPATIBLE_SUBROUTINES => "Compatible Subroutines",
        GL::COMPILE_STATUS => "Compile Status",
        GL::COMPLETION_STATUS => "Completion Status",
        GL::COMPRESSED_R11_EAC => "Compressed R11 Eac",
        GL::COMPRESSED_RED => "Compressed Red",
        GL::COMPRESSED_RED_RGTC1 => "Compressed Red Rgtc1",
        GL::COMPRESSED_RG => "Compressed Rg",
        GL::COMPRESSED_RG11_EAC => "Compressed Rg11 Eac",
        GL::COMPRESSED_RGB => "Compressed Rgb",
        GL::COMPRESSED_RGB8_ETC2 => "Compressed Rgb8 Etc2",
        GL::COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2 => "Compressed Rgb8 Punchthrough Alpha1 Etc2",
        GL::COMPRESSED_RGBA => "Compressed Rgba",
        GL::COMPRESSED_RGBA8_ETC2_EAC => "Compressed Rgba8 Etc2 Eac",
        GL::COMPRESSED_RGBA_BPTC_UNORM => "Compressed Rgba Bptc Unorm",
        GL::COMPRESSED_RGB_BPTC_SIGNED_FLOAT => "Compressed Rgb Bptc Signed Float",
        GL::COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT => "Compressed Rgb Bptc Unsigned Float",
        GL::COMPRESSED_RG_RGTC2 => "Compressed Rg Rgtc2",
        GL::COMPRESSED_SIGNED_R11_EAC => "Compressed Signed R11 Eac",
        GL::COMPRESSED_SIGNED_RED_RGTC1 => "Compressed Signed Red Rgtc1",
        GL::COMPRESSED_SIGNED_RG11_EAC => "Compressed Signed Rg11 Eac",
        GL::COMPRESSED_SIGNED_RG_RGTC2 => "Compressed Signed Rg Rgtc2",
        GL::COMPRESSED_SRGB => "Compressed Srgb",
        GL::COMPRESSED_SRGB8_ALPHA8_ETC2_EAC => "Compressed Srgb8 Alpha8 Etc2 Eac",
        GL::COMPRESSED_SRGB8_ETC2 => "Compressed Srgb8 Etc2",
        GL::COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2 => {
            "Compressed Srgb8 Punchthrough Alpha1 Etc2"
        }
        GL::COMPRESSED_SRGB_ALPHA => "Compressed Srgb Alpha",
        GL::COMPRESSED_SRGB_ALPHA_BPTC_UNORM => "Compressed Srgb Alpha Bptc Unorm",
        GL::COMPRESSED_RGB_S3TC_DXT1_EXT => "Compressed Rgb S3tc Dxt1 Ext",
        GL::COMPRESSED_RGBA_S3TC_DXT1_EXT => "Compressed Rgba S3tc Dxt1 Ext",
        GL::COMPRESSED_RGBA_S3TC_DXT3_EXT => "Compressed Rgba S3tc Dxt3 Ext",
        GL::COMPRESSED_RGBA_S3TC_DXT5_EXT => "Compressed Rgba S3tc Dxt5 Ext",
        GL::COMPRESSED_SRGB_S3TC_DXT1_EXT => "Compressed Srgb S3tc Dxt1 Ext",
        GL::COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT => "Compressed Srgb Alpha S3tc Dxt1 Ext",
        GL::COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT => "Compressed Srgb Alpha S3tc Dxt3 Ext",
        GL::COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT => "Compressed Srgb Alpha S3tc Dxt5 Ext",
        GL::COMPRESSED_RGBA_ASTC_4x4_KHR => "Compressed Rgba Astc 4x4 Khr",
        GL::COMPRESSED_RGBA_ASTC_5x4_KHR => "Compressed Rgba Astc 5x4 Khr",
        GL::COMPRESSED_RGBA_ASTC_5x5_KHR => "Compressed Rgba Astc 5x5 Khr",
        GL::COMPRESSED_RGBA_ASTC_6x5_KHR => "Compressed Rgba Astc 6x5 Khr",
        GL::COMPRESSED_RGBA_ASTC_6x6_KHR => "Compressed Rgba Astc 6x6 Khr",
        GL::COMPRESSED_RGBA_ASTC_8x5_KHR => "Compressed Rgba Astc 8x5 Khr",
        GL::COMPRESSED_RGBA_ASTC_8x6_KHR => "Compressed Rgba Astc 8x6 Khr",
        GL::COMPRESSED_RGBA_ASTC_8x8_KHR => "Compressed Rgba Astc 8x8 Khr",
        GL::COMPRESSED_RGBA_ASTC_10x5_KHR => "Compressed Rgba Astc 10x5 Khr",
        GL::COMPRESSED_RGBA_ASTC_10x6_KHR => "Compressed Rgba Astc 10x6 Khr",
        GL::COMPRESSED_RGBA_ASTC_10x8_KHR => "Compressed Rgba Astc 10x8 Khr",
        GL::COMPRESSED_RGBA_ASTC_10x10_KHR => "Compressed Rgba Astc 10x10 Khr",
        GL::COMPRESSED_RGBA_ASTC_12x10_KHR => "Compressed Rgba Astc 12x10 Khr",
        GL::COMPRESSED_RGBA_ASTC_12x12_KHR => "Compressed Rgba Astc 12x12 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR => "Compressed Srgb8 Alpha8 Astc 4x4 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR => "Compressed Srgb8 Alpha8 Astc 5x4 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR => "Compressed Srgb8 Alpha8 Astc 5x5 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR => "Compressed Srgb8 Alpha8 Astc 6x5 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR => "Compressed Srgb8 Alpha8 Astc 6x6 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR => "Compressed Srgb8 Alpha8 Astc 8x5 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR => "Compressed Srgb8 Alpha8 Astc 8x6 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR => "Compressed Srgb8 Alpha8 Astc 8x8 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR => "Compressed Srgb8 Alpha8 Astc 10x5 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR => "Compressed Srgb8 Alpha8 Astc 10x6 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR => "Compressed Srgb8 Alpha8 Astc 10x8 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR => "Compressed Srgb8 Alpha8 Astc 10x10 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR => "Compressed Srgb8 Alpha8 Astc 12x10 Khr",
        GL::COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR => "Compressed Srgb8 Alpha8 Astc 12x12 Khr",
        GL::COMPRESSED_TEXTURE_FORMATS => "Compressed Texture Formats",
        GL::COMPUTE_SHADER => "Compute Shader",
        GL::COMPUTE_SHADER_INVOCATIONS => "Compute Shader Invocations",
        GL::COMPUTE_SUBROUTINE => "Compute Subroutine",
        GL::COMPUTE_SUBROUTINE_UNIFORM => "Compute Subroutine Uniform",
        GL::COMPUTE_TEXTURE => "Compute Texture",
        GL::COMPUTE_WORK_GROUP_SIZE => "Compute Work Group Size",
        GL::CONDITION_SATISFIED => "Condition Satisfied",
        GL::CONSTANT_ALPHA => "Constant Alpha",
        GL::CONSTANT_COLOR => "Constant Color",
        GL::CONTEXT_FLAGS => "Context Flags",
        GL::CONTEXT_LOST => "Context Lost",
        GL::CONTEXT_PROFILE_MASK => "Context Profile Mask",
        GL::CONTEXT_RELEASE_BEHAVIOR => "Context Release Behavior",
        GL::CONTEXT_RELEASE_BEHAVIOR_FLUSH => "Context Release Behavior Flush",
        GL::COPY => "Copy",
        GL::COPY_INVERTED => "Copy Inverted",
        GL::COPY_READ_BUFFER => "Copy Read Buffer",
        GL::COPY_WRITE_BUFFER => "Copy Write Buffer",
        GL::CULL_FACE => "Cull Face",
        GL::CULL_FACE_MODE => "Cull Face Mode",
        GL::CURRENT_PROGRAM => "Current Program",
        GL::CURRENT_QUERY => "Current Query",
        GL::CURRENT_VERTEX_ATTRIB => "Current Vertex Attrib",
        GL::CW => "Cw",
        GL::DEBUG_CALLBACK_FUNCTION => "Debug Callback Function",
        GL::DEBUG_CALLBACK_USER_PARAM => "Debug Callback User Param",
        GL::DEBUG_GROUP_STACK_DEPTH => "Debug Group Stack Depth",
        GL::DEBUG_LOGGED_MESSAGES => "Debug Logged Messages",
        GL::DEBUG_NEXT_LOGGED_MESSAGE_LENGTH => "Debug Next Logged Message Length",
        GL::DEBUG_OUTPUT => "Debug Output",
        GL::DEBUG_OUTPUT_SYNCHRONOUS => "Debug Output Synchronous",
        GL::DEBUG_SEVERITY_HIGH => "Debug Severity High",
        GL::DEBUG_SEVERITY_LOW => "Debug Severity Low",
        GL::DEBUG_SEVERITY_MEDIUM => "Debug Severity Medium",
        GL::DEBUG_SEVERITY_NOTIFICATION => "Debug Severity Notification",
        GL::DEBUG_SOURCE_API => "Debug Source Api",
        GL::DEBUG_SOURCE_APPLICATION => "Debug Source Application",
        GL::DEBUG_SOURCE_OTHER => "Debug Source Other",
        GL::DEBUG_SOURCE_SHADER_COMPILER => "Debug Source Shader Compiler",
        GL::DEBUG_SOURCE_THIRD_PARTY => "Debug Source Third Party",
        GL::DEBUG_SOURCE_WINDOW_SYSTEM => "Debug Source Window System",
        GL::DEBUG_TYPE_DEPRECATED_BEHAVIOR => "Debug Type Deprecated Behavior",
        GL::DEBUG_TYPE_ERROR => "Debug Type Error",
        GL::DEBUG_TYPE_MARKER => "Debug Type Marker",
        GL::DEBUG_TYPE_OTHER => "Debug Type Other",
        GL::DEBUG_TYPE_PERFORMANCE => "Debug Type Performance",
        GL::DEBUG_TYPE_POP_GROUP => "Debug Type Pop Group",
        GL::DEBUG_TYPE_PORTABILITY => "Debug Type Portability",
        GL::DEBUG_TYPE_PUSH_GROUP => "Debug Type Push Group",
        GL::DEBUG_TYPE_UNDEFINED_BEHAVIOR => "Debug Type Undefined Behavior",
        GL::DECR => "Decr",
        GL::DECR_WRAP => "Decr Wrap",
        GL::DELETE_STATUS => "Delete Status",
        GL::DEPTH => "Depth",
        GL::DEPTH24_STENCIL8 => "Depth24 Stencil8",
        GL::DEPTH32F_STENCIL8 => "Depth32f Stencil8",
        GL::DEPTH_ATTACHMENT => "Depth Attachment",
        GL::DEPTH_BITS => "Depth Bits",
        GL::DEPTH_CLAMP => "Depth Clamp",
        GL::DEPTH_CLEAR_VALUE => "Depth Clear Value",
        GL::DEPTH_COMPONENT => "Depth Component",
        GL::DEPTH_COMPONENT16 => "Depth Component16",
        GL::DEPTH_COMPONENT24 => "Depth Component24",
        GL::DEPTH_COMPONENT32 => "Depth Component32",
        GL::DEPTH_COMPONENT32F => "Depth Component32f",
        GL::DEPTH_COMPONENTS => "Depth Components",
        GL::DEPTH_FUNC => "Depth Func",
        GL::DEPTH_RANGE => "Depth Range",
        GL::DEPTH_RENDERABLE => "Depth Renderable",
        GL::DEPTH_STENCIL => "Depth Stencil",
        GL::DEPTH_STENCIL_ATTACHMENT => "Depth Stencil Attachment",
        GL::DEPTH_STENCIL_TEXTURE_MODE => "Depth Stencil Texture Mode",
        GL::DEPTH_TEST => "Depth Test",
        GL::DEPTH_WRITEMASK => "Depth Writemask",
        GL::DISPATCH_INDIRECT_BUFFER => "Dispatch Indirect Buffer",
        GL::DISPATCH_INDIRECT_BUFFER_BINDING => "Dispatch Indirect Buffer Binding",
        GL::DISPLAY_LIST => "Display List",
        GL::DITHER => "Dither",
        GL::DONT_CARE => "Dont Care",
        GL::DOUBLE => "Double",
        GL::DOUBLEBUFFER => "Doublebuffer",
        GL::DOUBLE_MAT2 => "Double Mat2",
        GL::DOUBLE_MAT2x3 => "Double Mat2x3",
        GL::DOUBLE_MAT2x4 => "Double Mat2x4",
        GL::DOUBLE_MAT3 => "Double Mat3",
        GL::DOUBLE_MAT3x2 => "Double Mat3x2",
        GL::DOUBLE_MAT3x4 => "Double Mat3x4",
        GL::DOUBLE_MAT4 => "Double Mat4",
        GL::DOUBLE_MAT4x2 => "Double Mat4x2",
        GL::DOUBLE_MAT4x3 => "Double Mat4x3",
        GL::DOUBLE_VEC2 => "Double Vec2",
        GL::DOUBLE_VEC3 => "Double Vec3",
        GL::DOUBLE_VEC4 => "Double Vec4",
        GL::DRAW_BUFFER => "Draw Buffer",
        GL::DRAW_BUFFER0 => "Draw Buffer0",
        GL::DRAW_BUFFER1 => "Draw Buffer1",
        GL::DRAW_BUFFER10 => "Draw Buffer10",
        GL::DRAW_BUFFER11 => "Draw Buffer11",
        GL::DRAW_BUFFER12 => "Draw Buffer12",
        GL::DRAW_BUFFER13 => "Draw Buffer13",
        GL::DRAW_BUFFER14 => "Draw Buffer14",
        GL::DRAW_BUFFER15 => "Draw Buffer15",
        GL::DRAW_BUFFER2 => "Draw Buffer2",
        GL::DRAW_BUFFER3 => "Draw Buffer3",
        GL::DRAW_BUFFER4 => "Draw Buffer4",
        GL::DRAW_BUFFER5 => "Draw Buffer5",
        GL::DRAW_BUFFER6 => "Draw Buffer6",
        GL::DRAW_BUFFER7 => "Draw Buffer7",
        GL::DRAW_BUFFER8 => "Draw Buffer8",
        GL::DRAW_BUFFER9 => "Draw Buffer9",
        GL::DRAW_FRAMEBUFFER => "Draw Framebuffer",
        GL::DRAW_FRAMEBUFFER_BINDING => "Draw Framebuffer Binding",
        GL::DRAW_INDIRECT_BUFFER => "Draw Indirect Buffer",
        GL::DRAW_INDIRECT_BUFFER_BINDING => "Draw Indirect Buffer Binding",
        GL::DST_ALPHA => "Dst Alpha",
        GL::DST_COLOR => "Dst Color",
        GL::DYNAMIC_COPY => "Dynamic Copy",
        GL::DYNAMIC_DRAW => "Dynamic Draw",
        GL::DYNAMIC_READ => "Dynamic Read",
        GL::ELEMENT_ARRAY_BUFFER => "Element Array Buffer",
        GL::ELEMENT_ARRAY_BUFFER_BINDING => "Element Array Buffer Binding",
        GL::EQUAL => "Equal",
        GL::EQUIV => "Equiv",
        GL::EXTENSIONS => "Extensions",
        GL::FASTEST => "Fastest",
        GL::FILL => "Fill",
        GL::FILTER => "Filter",
        GL::FIRST_VERTEX_CONVENTION => "First Vertex Convention",
        GL::FIXED => "Fixed",
        GL::FIXED_ONLY => "Fixed Only",
        GL::FLOAT => "Float",
        GL::FLOAT_32_UNSIGNED_INT_24_8_REV => "Float 32 Unsigned Int 24 8 Rev",
        GL::FLOAT_MAT2 => "Float Mat2",
        GL::FLOAT_MAT2x3 => "Float Mat2x3",
        GL::FLOAT_MAT2x4 => "Float Mat2x4",
        GL::FLOAT_MAT3 => "Float Mat3",
        GL::FLOAT_MAT3x2 => "Float Mat3x2",
        GL::FLOAT_MAT3x4 => "Float Mat3x4",
        GL::FLOAT_MAT4 => "Float Mat4",
        GL::FLOAT_MAT4x2 => "Float Mat4x2",
        GL::FLOAT_MAT4x3 => "Float Mat4x3",
        GL::FLOAT_VEC2 => "Float Vec2",
        GL::FLOAT_VEC3 => "Float Vec3",
        GL::FLOAT_VEC4 => "Float Vec4",
        GL::FRACTIONAL_EVEN => "Fractional Even",
        GL::FRACTIONAL_ODD => "Fractional Odd",
        GL::FRAGMENT_INTERPOLATION_OFFSET_BITS => "Fragment Interpolation Offset Bits",
        GL::FRAGMENT_SHADER => "Fragment Shader",
        GL::FRAGMENT_SHADER_DERIVATIVE_HINT => "Fragment Shader Derivative Hint",
        GL::FRAGMENT_SHADER_INVOCATIONS => "Fragment Shader Invocations",
        GL::FRAGMENT_SUBROUTINE => "Fragment Subroutine",
        GL::FRAGMENT_SUBROUTINE_UNIFORM => "Fragment Subroutine Uniform",
        GL::FRAGMENT_TEXTURE => "Fragment Texture",
        GL::FRAMEBUFFER => "Framebuffer",
        GL::FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE => "Framebuffer Attachment Alpha Size",
        GL::FRAMEBUFFER_ATTACHMENT_BLUE_SIZE => "Framebuffer Attachment Blue Size",
        GL::FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING => "Framebuffer Attachment Color Encoding",
        GL::FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE => "Framebuffer Attachment Component Type",
        GL::FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE => "Framebuffer Attachment Depth Size",
        GL::FRAMEBUFFER_ATTACHMENT_GREEN_SIZE => "Framebuffer Attachment Green Size",
        GL::FRAMEBUFFER_ATTACHMENT_LAYERED => "Framebuffer Attachment Layered",
        GL::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME => "Framebuffer Attachment Object Name",
        GL::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE => "Framebuffer Attachment Object Type",
        GL::FRAMEBUFFER_ATTACHMENT_RED_SIZE => "Framebuffer Attachment Red Size",
        GL::FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE => "Framebuffer Attachment Stencil Size",
        GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE => {
            "Framebuffer Attachment Texture Cube Map Face"
        }
        GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER => "Framebuffer Attachment Texture Layer",
        GL::FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL => "Framebuffer Attachment Texture Level",
        GL::FRAMEBUFFER_BLEND => "Framebuffer Blend",
        GL::FRAMEBUFFER_COMPLETE => "Framebuffer Complete",
        GL::FRAMEBUFFER_DEFAULT => "Framebuffer Default",
        GL::FRAMEBUFFER_DEFAULT_FIXED_SAMPLE_LOCATIONS => {
            "Framebuffer Default Fixed Sample Locations"
        }
        GL::FRAMEBUFFER_DEFAULT_HEIGHT => "Framebuffer Default Height",
        GL::FRAMEBUFFER_DEFAULT_LAYERS => "Framebuffer Default Layers",
        GL::FRAMEBUFFER_DEFAULT_SAMPLES => "Framebuffer Default Samples",
        GL::FRAMEBUFFER_DEFAULT_WIDTH => "Framebuffer Default Width",
        GL::FRAMEBUFFER_INCOMPLETE_ATTACHMENT => "Framebuffer Incomplete Attachment",
        GL::FRAMEBUFFER_INCOMPLETE_DIMENSIONS => "Framebuffer Incomplete Dimensions",
        GL::FRAMEBUFFER_INCOMPLETE_DRAW_BUFFER => "Framebuffer Incomplete Draw Buffer",
        GL::FRAMEBUFFER_INCOMPLETE_LAYER_TARGETS => "Framebuffer Incomplete Layer Targets",
        GL::FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT => {
            "Framebuffer Incomplete Missing Attachment"
        }
        GL::FRAMEBUFFER_INCOMPLETE_MULTISAMPLE => "Framebuffer Incomplete Multisample",
        GL::FRAMEBUFFER_INCOMPLETE_READ_BUFFER => "Framebuffer Incomplete Read Buffer",
        GL::FRAMEBUFFER_RENDERABLE => "Framebuffer Renderable",
        GL::FRAMEBUFFER_RENDERABLE_LAYERED => "Framebuffer Renderable Layered",
        GL::FRAMEBUFFER_SRGB => "Framebuffer Srgb",
        GL::FRAMEBUFFER_UNDEFINED => "Framebuffer Undefined",
        GL::FRAMEBUFFER_UNSUPPORTED => "Framebuffer Unsupported",
        GL::FRONT => "Front",
        GL::FRONT_AND_BACK => "Front And Back",
        GL::FRONT_FACE => "Front Face",
        GL::FRONT_LEFT => "Front Left",
        GL::FRONT_RIGHT => "Front Right",
        GL::FULL_SUPPORT => "Full Support",
        GL::FUNC_ADD => "Func Add",
        GL::FUNC_REVERSE_SUBTRACT => "Func Reverse Subtract",
        GL::FUNC_SUBTRACT => "Func Subtract",
        GL::GENERATE_MIPMAP_HINT => "Generate Mipmap Hint",
        GL::GEOMETRY_INPUT_TYPE => "Geometry Input Type",
        GL::GEOMETRY_OUTPUT_TYPE => "Geometry Output Type",
        GL::GEOMETRY_SHADER => "Geometry Shader",
        GL::GEOMETRY_SHADER_INVOCATIONS => "Geometry Shader Invocations",
        GL::GEOMETRY_SHADER_PRIMITIVES_EMITTED => "Geometry Shader Primitives Emitted",
        GL::GEOMETRY_SUBROUTINE => "Geometry Subroutine",
        GL::GEOMETRY_SUBROUTINE_UNIFORM => "Geometry Subroutine Uniform",
        GL::GEOMETRY_TEXTURE => "Geometry Texture",
        GL::GEOMETRY_VERTICES_OUT => "Geometry Vertices Out",
        GL::GEQUAL => "Gequal",
        GL::GET_TEXTURE_IMAGE_FORMAT => "Get Texture Image Format",
        GL::GET_TEXTURE_IMAGE_TYPE => "Get Texture Image Type",
        GL::GREATER => "Greater",
        GL::GREEN => "Green",
        GL::GREEN_BITS => "Green Bits",
        GL::GREEN_INTEGER => "Green Integer",
        GL::GUILTY_CONTEXT_RESET => "Guilty Context Reset",
        GL::HALF_FLOAT_OES => "Half Float Oes",
        GL::HALF_FLOAT => "Half Float",
        GL::HIGH_FLOAT => "High Float",
        GL::HIGH_INT => "High Int",
        GL::IMAGE_1D => "Image 1d",
        GL::IMAGE_1D_ARRAY => "Image 1d Array",
        GL::IMAGE_2D => "Image 2d",
        GL::IMAGE_2D_ARRAY => "Image 2d Array",
        GL::IMAGE_2D_MULTISAMPLE => "Image 2d Multisample",
        GL::IMAGE_2D_MULTISAMPLE_ARRAY => "Image 2d Multisample Array",
        GL::IMAGE_2D_RECT => "Image 2d Rect",
        GL::IMAGE_3D => "Image 3d",
        GL::IMAGE_BINDING_ACCESS => "Image Binding Access",
        GL::IMAGE_BINDING_FORMAT => "Image Binding Format",
        GL::IMAGE_BINDING_LAYER => "Image Binding Layer",
        GL::IMAGE_BINDING_LAYERED => "Image Binding Layered",
        GL::IMAGE_BINDING_LEVEL => "Image Binding Level",
        GL::IMAGE_BINDING_NAME => "Image Binding Name",
        GL::IMAGE_BUFFER => "Image Buffer",
        GL::IMAGE_CLASS_10_10_10_2 => "Image Class 10 10 10 2",
        GL::IMAGE_CLASS_11_11_10 => "Image Class 11 11 10",
        GL::IMAGE_CLASS_1_X_16 => "Image Class 1 X 16",
        GL::IMAGE_CLASS_1_X_32 => "Image Class 1 X 32",
        GL::IMAGE_CLASS_1_X_8 => "Image Class 1 X 8",
        GL::IMAGE_CLASS_2_X_16 => "Image Class 2 X 16",
        GL::IMAGE_CLASS_2_X_32 => "Image Class 2 X 32",
        GL::IMAGE_CLASS_2_X_8 => "Image Class 2 X 8",
        GL::IMAGE_CLASS_4_X_16 => "Image Class 4 X 16",
        GL::IMAGE_CLASS_4_X_32 => "Image Class 4 X 32",
        GL::IMAGE_CLASS_4_X_8 => "Image Class 4 X 8",
        GL::IMAGE_COMPATIBILITY_CLASS => "Image Compatibility Class",
        GL::IMAGE_CUBE => "Image Cube",
        GL::IMAGE_CUBE_MAP_ARRAY => "Image Cube Map Array",
        GL::IMAGE_FORMAT_COMPATIBILITY_BY_CLASS => "Image Format Compatibility By Class",
        GL::IMAGE_FORMAT_COMPATIBILITY_BY_SIZE => "Image Format Compatibility By Size",
        GL::IMAGE_FORMAT_COMPATIBILITY_TYPE => "Image Format Compatibility Type",
        GL::IMAGE_PIXEL_FORMAT => "Image Pixel Format",
        GL::IMAGE_PIXEL_TYPE => "Image Pixel Type",
        GL::IMAGE_TEXEL_SIZE => "Image Texel Size",
        GL::IMPLEMENTATION_COLOR_READ_FORMAT => "Implementation Color Read Format",
        GL::IMPLEMENTATION_COLOR_READ_TYPE => "Implementation Color Read Type",
        GL::INCR => "Incr",
        GL::INCR_WRAP => "Incr Wrap",
        GL::INDEX => "Index",
        GL::INFO_LOG_LENGTH => "Info Log Length",
        GL::INNOCENT_CONTEXT_RESET => "Innocent Context Reset",
        GL::INT => "Int",
        GL::INTERLEAVED_ATTRIBS => "Interleaved Attribs",
        GL::INTERNALFORMAT_ALPHA_SIZE => "Internalformat Alpha Size",
        GL::INTERNALFORMAT_ALPHA_TYPE => "Internalformat Alpha Type",
        GL::INTERNALFORMAT_BLUE_SIZE => "Internalformat Blue Size",
        GL::INTERNALFORMAT_BLUE_TYPE => "Internalformat Blue Type",
        GL::INTERNALFORMAT_DEPTH_SIZE => "Internalformat Depth Size",
        GL::INTERNALFORMAT_DEPTH_TYPE => "Internalformat Depth Type",
        GL::INTERNALFORMAT_GREEN_SIZE => "Internalformat Green Size",
        GL::INTERNALFORMAT_GREEN_TYPE => "Internalformat Green Type",
        GL::INTERNALFORMAT_PREFERRED => "Internalformat Preferred",
        GL::INTERNALFORMAT_RED_SIZE => "Internalformat Red Size",
        GL::INTERNALFORMAT_RED_TYPE => "Internalformat Red Type",
        GL::INTERNALFORMAT_SHARED_SIZE => "Internalformat Shared Size",
        GL::INTERNALFORMAT_STENCIL_SIZE => "Internalformat Stencil Size",
        GL::INTERNALFORMAT_STENCIL_TYPE => "Internalformat Stencil Type",
        GL::INTERNALFORMAT_SUPPORTED => "Internalformat Supported",
        GL::INT_2_10_10_10_REV => "Int 2 10 10 10 Rev",
        GL::INT_IMAGE_1D => "Int Image 1d",
        GL::INT_IMAGE_1D_ARRAY => "Int Image 1d Array",
        GL::INT_IMAGE_2D => "Int Image 2d",
        GL::INT_IMAGE_2D_ARRAY => "Int Image 2d Array",
        GL::INT_IMAGE_2D_MULTISAMPLE => "Int Image 2d Multisample",
        GL::INT_IMAGE_2D_MULTISAMPLE_ARRAY => "Int Image 2d Multisample Array",
        GL::INT_IMAGE_2D_RECT => "Int Image 2d Rect",
        GL::INT_IMAGE_3D => "Int Image 3d",
        GL::INT_IMAGE_BUFFER => "Int Image Buffer",
        GL::INT_IMAGE_CUBE => "Int Image Cube",
        GL::INT_IMAGE_CUBE_MAP_ARRAY => "Int Image Cube Map Array",
        GL::INT_SAMPLER_1D => "Int Sampler 1d",
        GL::INT_SAMPLER_1D_ARRAY => "Int Sampler 1d Array",
        GL::INT_SAMPLER_2D => "Int Sampler 2d",
        GL::INT_SAMPLER_2D_ARRAY => "Int Sampler 2d Array",
        GL::INT_SAMPLER_2D_MULTISAMPLE => "Int Sampler 2d Multisample",
        GL::INT_SAMPLER_2D_MULTISAMPLE_ARRAY => "Int Sampler 2d Multisample Array",
        GL::INT_SAMPLER_2D_RECT => "Int Sampler 2d Rect",
        GL::INT_SAMPLER_3D => "Int Sampler 3d",
        GL::INT_SAMPLER_BUFFER => "Int Sampler Buffer",
        GL::INT_SAMPLER_CUBE => "Int Sampler Cube",
        GL::INT_SAMPLER_CUBE_MAP_ARRAY => "Int Sampler Cube Map Array",
        GL::INT_VEC2 => "Int Vec2",
        GL::INT_VEC3 => "Int Vec3",
        GL::INT_VEC4 => "Int Vec4",
        GL::INVALID_ENUM => "Invalid Enum",
        GL::INVALID_FRAMEBUFFER_OPERATION => "Invalid Framebuffer Operation",
        GL::INVALID_OPERATION => "Invalid Operation",
        GL::INVALID_VALUE => "Invalid Value",
        GL::INVERT => "Invert",
        GL::ISOLINES => "Isolines",
        GL::IS_PER_PATCH => "Is Per Patch",
        GL::IS_ROW_MAJOR => "Is Row Major",
        GL::KEEP => "Keep",
        GL::LAST_VERTEX_CONVENTION => "Last Vertex Convention",
        GL::LAYER_PROVOKING_VERTEX => "Layer Provoking Vertex",
        GL::LEFT => "Left",
        GL::LEQUAL => "Lequal",
        GL::LESS => "Less",
        GL::LINE => "Line",
        GL::LINEAR => "Linear",
        GL::LINEAR_MIPMAP_LINEAR => "Linear Mipmap Linear",
        GL::LINEAR_MIPMAP_NEAREST => "Linear Mipmap Nearest",
        GL::LINES => "Lines",
        GL::LINES_ADJACENCY => "Lines Adjacency",
        GL::LINE_LOOP => "Line Loop",
        GL::LINE_SMOOTH => "Line Smooth",
        GL::LINE_SMOOTH_HINT => "Line Smooth Hint",
        GL::LINE_STRIP => "Line Strip",
        GL::LINE_STRIP_ADJACENCY => "Line Strip Adjacency",
        GL::LINE_WIDTH => "Line Width",
        GL::LINE_WIDTH_GRANULARITY => "Line Width Granularity",
        GL::LINE_WIDTH_RANGE => "Line Width Range",
        GL::LINK_STATUS => "Link Status",
        GL::LOCATION => "Location",
        GL::LOCATION_COMPONENT => "Location Component",
        GL::LOCATION_INDEX => "Location Index",
        GL::LOGIC_OP_MODE => "Logic Op Mode",
        GL::LOSE_CONTEXT_ON_RESET => "Lose Context On Reset",
        GL::LOWER_LEFT => "Lower Left",
        GL::LOW_FLOAT => "Low Float",
        GL::LOW_INT => "Low Int",
        GL::LUMINANCE => "Luminance",
        GL::LUMINANCE_ALPHA => "Luminance Alpha",
        GL::MAJOR_VERSION => "Major Version",
        GL::MANUAL_GENERATE_MIPMAP => "Manual Generate Mipmap",
        GL::MATRIX_STRIDE => "Matrix Stride",
        GL::MAX => "Max",
        GL::MAX_3D_TEXTURE_SIZE => "Max 3d Texture Size",
        GL::MAX_ARRAY_TEXTURE_LAYERS => "Max Array Texture Layers",
        GL::MAX_ATOMIC_COUNTER_BUFFER_BINDINGS => "Max Atomic Counter Buffer Bindings",
        GL::MAX_ATOMIC_COUNTER_BUFFER_SIZE => "Max Atomic Counter Buffer Size",
        GL::MAX_CLIP_DISTANCES => "Max Clip Distances",
        GL::MAX_COLOR_ATTACHMENTS => "Max Color Attachments",
        GL::MAX_COLOR_TEXTURE_SAMPLES => "Max Color Texture Samples",
        GL::MAX_COMBINED_ATOMIC_COUNTERS => "Max Combined Atomic Counters",
        GL::MAX_COMBINED_ATOMIC_COUNTER_BUFFERS => "Max Combined Atomic Counter Buffers",
        GL::MAX_COMBINED_CLIP_AND_CULL_DISTANCES => "Max Combined Clip And Cull Distances",
        GL::MAX_COMBINED_COMPUTE_UNIFORM_COMPONENTS => "Max Combined Compute Uniform Components",
        GL::MAX_COMBINED_DIMENSIONS => "Max Combined Dimensions",
        GL::MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS => "Max Combined Fragment Uniform Components",
        GL::MAX_COMBINED_GEOMETRY_UNIFORM_COMPONENTS => "Max Combined Geometry Uniform Components",
        GL::MAX_COMBINED_IMAGE_UNIFORMS => "Max Combined Image Uniforms",
        GL::MAX_COMBINED_IMAGE_UNITS_AND_FRAGMENT_OUTPUTS => {
            "Max Combined Image Units And Fragment Outputs"
        }
        GL::MAX_COMBINED_SHADER_STORAGE_BLOCKS => "Max Combined Shader Storage Blocks",
        GL::MAX_COMBINED_TESS_CONTROL_UNIFORM_COMPONENTS => {
            "Max Combined Tess Control Uniform Components"
        }
        GL::MAX_COMBINED_TESS_EVALUATION_UNIFORM_COMPONENTS => {
            "Max Combined Tess Evaluation Uniform Components"
        }
        GL::MAX_COMBINED_TEXTURE_IMAGE_UNITS => "Max Combined Texture Image Units",
        GL::MAX_COMBINED_UNIFORM_BLOCKS => "Max Combined Uniform Blocks",
        GL::MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS => "Max Combined Vertex Uniform Components",
        GL::MAX_COMPUTE_ATOMIC_COUNTERS => "Max Compute Atomic Counters",
        GL::MAX_COMPUTE_ATOMIC_COUNTER_BUFFERS => "Max Compute Atomic Counter Buffers",
        GL::MAX_COMPUTE_IMAGE_UNIFORMS => "Max Compute Image Uniforms",
        GL::MAX_COMPUTE_SHADER_STORAGE_BLOCKS => "Max Compute Shader Storage Blocks",
        GL::MAX_COMPUTE_SHARED_MEMORY_SIZE => "Max Compute Shared Memory Size",
        GL::MAX_COMPUTE_TEXTURE_IMAGE_UNITS => "Max Compute Texture Image Units",
        GL::MAX_COMPUTE_UNIFORM_BLOCKS => "Max Compute Uniform Blocks",
        GL::MAX_COMPUTE_UNIFORM_COMPONENTS => "Max Compute Uniform Components",
        GL::MAX_COMPUTE_WORK_GROUP_COUNT => "Max Compute Work Group Count",
        GL::MAX_COMPUTE_WORK_GROUP_INVOCATIONS => "Max Compute Work Group Invocations",
        GL::MAX_COMPUTE_WORK_GROUP_SIZE => "Max Compute Work Group Size",
        GL::MAX_CUBE_MAP_TEXTURE_SIZE => "Max Cube Map Texture Size",
        GL::MAX_CULL_DISTANCES => "Max Cull Distances",
        GL::MAX_DEBUG_GROUP_STACK_DEPTH => "Max Debug Group Stack Depth",
        GL::MAX_DEBUG_LOGGED_MESSAGES => "Max Debug Logged Messages",
        GL::MAX_DEBUG_MESSAGE_LENGTH => "Max Debug Message Length",
        GL::MAX_DEPTH => "Max Depth",
        GL::MAX_DEPTH_TEXTURE_SAMPLES => "Max Depth Texture Samples",
        GL::MAX_DRAW_BUFFERS => "Max Draw Buffers",
        GL::MAX_DUAL_SOURCE_DRAW_BUFFERS => "Max Dual Source Draw Buffers",
        GL::MAX_ELEMENTS_INDICES => "Max Elements Indices",
        GL::MAX_ELEMENTS_VERTICES => "Max Elements Vertices",
        GL::MAX_ELEMENT_INDEX => "Max Element Index",
        GL::MAX_FRAGMENT_ATOMIC_COUNTERS => "Max Fragment Atomic Counters",
        GL::MAX_FRAGMENT_ATOMIC_COUNTER_BUFFERS => "Max Fragment Atomic Counter Buffers",
        GL::MAX_FRAGMENT_IMAGE_UNIFORMS => "Max Fragment Image Uniforms",
        GL::MAX_FRAGMENT_INPUT_COMPONENTS => "Max Fragment Input Components",
        GL::MAX_FRAGMENT_INTERPOLATION_OFFSET => "Max Fragment Interpolation Offset",
        GL::MAX_FRAGMENT_SHADER_STORAGE_BLOCKS => "Max Fragment Shader Storage Blocks",
        GL::MAX_FRAGMENT_UNIFORM_BLOCKS => "Max Fragment Uniform Blocks",
        GL::MAX_FRAGMENT_UNIFORM_COMPONENTS => "Max Fragment Uniform Components",
        GL::MAX_FRAGMENT_UNIFORM_VECTORS => "Max Fragment Uniform Vectors",
        GL::MAX_FRAMEBUFFER_HEIGHT => "Max Framebuffer Height",
        GL::MAX_FRAMEBUFFER_LAYERS => "Max Framebuffer Layers",
        GL::MAX_FRAMEBUFFER_SAMPLES => "Max Framebuffer Samples",
        GL::MAX_FRAMEBUFFER_WIDTH => "Max Framebuffer Width",
        GL::MAX_GEOMETRY_ATOMIC_COUNTERS => "Max Geometry Atomic Counters",
        GL::MAX_GEOMETRY_ATOMIC_COUNTER_BUFFERS => "Max Geometry Atomic Counter Buffers",
        GL::MAX_GEOMETRY_IMAGE_UNIFORMS => "Max Geometry Image Uniforms",
        GL::MAX_GEOMETRY_INPUT_COMPONENTS => "Max Geometry Input Components",
        GL::MAX_GEOMETRY_OUTPUT_COMPONENTS => "Max Geometry Output Components",
        GL::MAX_GEOMETRY_OUTPUT_VERTICES => "Max Geometry Output Vertices",
        GL::MAX_GEOMETRY_SHADER_INVOCATIONS => "Max Geometry Shader Invocations",
        GL::MAX_GEOMETRY_SHADER_STORAGE_BLOCKS => "Max Geometry Shader Storage Blocks",
        GL::MAX_GEOMETRY_TEXTURE_IMAGE_UNITS => "Max Geometry Texture Image Units",
        GL::MAX_GEOMETRY_TOTAL_OUTPUT_COMPONENTS => "Max Geometry Total Output Components",
        GL::MAX_GEOMETRY_UNIFORM_BLOCKS => "Max Geometry Uniform Blocks",
        GL::MAX_GEOMETRY_UNIFORM_COMPONENTS => "Max Geometry Uniform Components",
        GL::MAX_HEIGHT => "Max Height",
        GL::MAX_IMAGE_SAMPLES => "Max Image Samples",
        GL::MAX_IMAGE_UNITS => "Max Image Units",
        GL::MAX_INTEGER_SAMPLES => "Max Integer Samples",
        GL::MAX_LABEL_LENGTH => "Max Label Length",
        GL::MAX_LAYERS => "Max Layers",
        GL::MAX_NAME_LENGTH => "Max Name Length",
        GL::MAX_NUM_ACTIVE_VARIABLES => "Max Num Active Variables",
        GL::MAX_NUM_COMPATIBLE_SUBROUTINES => "Max Num Compatible Subroutines",
        GL::MAX_PATCH_VERTICES => "Max Patch Vertices",
        GL::MAX_PROGRAM_TEXEL_OFFSET => "Max Program Texel Offset",
        GL::MAX_PROGRAM_TEXTURE_GATHER_OFFSET => "Max Program Texture Gather Offset",
        GL::MAX_RECTANGLE_TEXTURE_SIZE => "Max Rectangle Texture Size",
        GL::MAX_RENDERBUFFER_SIZE => "Max Renderbuffer Size",
        GL::MAX_SAMPLES => "Max Samples",
        GL::MAX_SAMPLE_MASK_WORDS => "Max Sample Mask Words",
        GL::MAX_SERVER_WAIT_TIMEOUT => "Max Server Wait Timeout",
        GL::MAX_SHADER_COMPILER_THREADS => "Max Shader Compiler Threads",
        GL::MAX_SHADER_STORAGE_BLOCK_SIZE => "Max Shader Storage Block Size",
        GL::MAX_SHADER_STORAGE_BUFFER_BINDINGS => "Max Shader Storage Buffer Bindings",
        GL::MAX_SUBROUTINES => "Max Subroutines",
        GL::MAX_SUBROUTINE_UNIFORM_LOCATIONS => "Max Subroutine Uniform Locations",
        GL::MAX_TESS_CONTROL_ATOMIC_COUNTERS => "Max Tess Control Atomic Counters",
        GL::MAX_TESS_CONTROL_ATOMIC_COUNTER_BUFFERS => "Max Tess Control Atomic Counter Buffers",
        GL::MAX_TESS_CONTROL_IMAGE_UNIFORMS => "Max Tess Control Image Uniforms",
        GL::MAX_TESS_CONTROL_INPUT_COMPONENTS => "Max Tess Control Input Components",
        GL::MAX_TESS_CONTROL_OUTPUT_COMPONENTS => "Max Tess Control Output Components",
        GL::MAX_TESS_CONTROL_SHADER_STORAGE_BLOCKS => "Max Tess Control Shader Storage Blocks",
        GL::MAX_TESS_CONTROL_TEXTURE_IMAGE_UNITS => "Max Tess Control Texture Image Units",
        GL::MAX_TESS_CONTROL_TOTAL_OUTPUT_COMPONENTS => "Max Tess Control Total Output Components",
        GL::MAX_TESS_CONTROL_UNIFORM_BLOCKS => "Max Tess Control Uniform Blocks",
        GL::MAX_TESS_CONTROL_UNIFORM_COMPONENTS => "Max Tess Control Uniform Components",
        GL::MAX_TESS_EVALUATION_ATOMIC_COUNTERS => "Max Tess Evaluation Atomic Counters",
        GL::MAX_TESS_EVALUATION_ATOMIC_COUNTER_BUFFERS => {
            "Max Tess Evaluation Atomic Counter Buffers"
        }
        GL::MAX_TESS_EVALUATION_IMAGE_UNIFORMS => "Max Tess Evaluation Image Uniforms",
        GL::MAX_TESS_EVALUATION_INPUT_COMPONENTS => "Max Tess Evaluation Input Components",
        GL::MAX_TESS_EVALUATION_OUTPUT_COMPONENTS => "Max Tess Evaluation Output Components",
        GL::MAX_TESS_EVALUATION_SHADER_STORAGE_BLOCKS => {
            "Max Tess Evaluation Shader Storage Blocks"
        }
        GL::MAX_TESS_EVALUATION_TEXTURE_IMAGE_UNITS => "Max Tess Evaluation Texture Image Units",
        GL::MAX_TESS_EVALUATION_UNIFORM_BLOCKS => "Max Tess Evaluation Uniform Blocks",
        GL::MAX_TESS_EVALUATION_UNIFORM_COMPONENTS => "Max Tess Evaluation Uniform Components",
        GL::MAX_TESS_GEN_LEVEL => "Max Tess Gen Level",
        GL::MAX_TESS_PATCH_COMPONENTS => "Max Tess Patch Components",
        GL::MAX_TEXTURE_BUFFER_SIZE => "Max Texture Buffer Size",
        GL::MAX_TEXTURE_IMAGE_UNITS => "Max Texture Image Units",
        GL::MAX_TEXTURE_LOD_BIAS => "Max Texture Lod Bias",
        GL::MAX_TEXTURE_MAX_ANISOTROPY => "Max Texture Max Anisotropy",
        GL::MAX_TEXTURE_SIZE => "Max Texture Size",
        GL::MAX_TRANSFORM_FEEDBACK_BUFFERS => "Max Transform Feedback Buffers",
        GL::MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS => {
            "Max Transform Feedback Interleaved Components"
        }
        GL::MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS => "Max Transform Feedback Separate Attribs",
        GL::MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS => {
            "Max Transform Feedback Separate Components"
        }
        GL::MAX_UNIFORM_BLOCK_SIZE => "Max Uniform Block Size",
        GL::MAX_UNIFORM_BUFFER_BINDINGS => "Max Uniform Buffer Bindings",
        GL::MAX_UNIFORM_LOCATIONS => "Max Uniform Locations",
        GL::MAX_VARYING_COMPONENTS => "Max Varying Components",
        GL::MAX_VARYING_VECTORS => "Max Varying Vectors",
        GL::MAX_VERTEX_ATOMIC_COUNTERS => "Max Vertex Atomic Counters",
        GL::MAX_VERTEX_ATOMIC_COUNTER_BUFFERS => "Max Vertex Atomic Counter Buffers",
        GL::MAX_VERTEX_ATTRIBS => "Max Vertex Attribs",
        GL::MAX_VERTEX_ATTRIB_BINDINGS => "Max Vertex Attrib Bindings",
        GL::MAX_VERTEX_ATTRIB_RELATIVE_OFFSET => "Max Vertex Attrib Relative Offset",
        GL::MAX_VERTEX_ATTRIB_STRIDE => "Max Vertex Attrib Stride",
        GL::MAX_VERTEX_IMAGE_UNIFORMS => "Max Vertex Image Uniforms",
        GL::MAX_VERTEX_OUTPUT_COMPONENTS => "Max Vertex Output Components",
        GL::MAX_VERTEX_SHADER_STORAGE_BLOCKS => "Max Vertex Shader Storage Blocks",
        GL::MAX_VERTEX_STREAMS => "Max Vertex Streams",
        GL::MAX_VERTEX_TEXTURE_IMAGE_UNITS => "Max Vertex Texture Image Units",
        GL::MAX_VERTEX_UNIFORM_BLOCKS => "Max Vertex Uniform Blocks",
        GL::MAX_VERTEX_UNIFORM_COMPONENTS => "Max Vertex Uniform Components",
        GL::MAX_VERTEX_UNIFORM_VECTORS => "Max Vertex Uniform Vectors",
        GL::MAX_VIEWPORTS => "Max Viewports",
        GL::MAX_VIEWPORT_DIMS => "Max Viewport Dims",
        GL::MAX_WIDTH => "Max Width",
        GL::MEDIUM_FLOAT => "Medium Float",
        GL::MEDIUM_INT => "Medium Int",
        GL::MIN => "Min",
        GL::MINOR_VERSION => "Minor Version",
        GL::MIN_FRAGMENT_INTERPOLATION_OFFSET => "Min Fragment Interpolation Offset",
        GL::MIN_MAP_BUFFER_ALIGNMENT => "Min Map Buffer Alignment",
        GL::MIN_PROGRAM_TEXEL_OFFSET => "Min Program Texel Offset",
        GL::MIN_PROGRAM_TEXTURE_GATHER_OFFSET => "Min Program Texture Gather Offset",
        GL::MIN_SAMPLE_SHADING_VALUE => "Min Sample Shading Value",
        GL::MIPMAP => "Mipmap",
        GL::MIRRORED_REPEAT => "Mirrored Repeat",
        GL::MIRROR_CLAMP_TO_EDGE => "Mirror Clamp To Edge",
        GL::MULTISAMPLE => "Multisample",
        GL::NAME_LENGTH => "Name Length",
        GL::NAND => "Nand",
        GL::NEAREST => "Nearest",
        GL::NEAREST_MIPMAP_LINEAR => "Nearest Mipmap Linear",
        GL::NEAREST_MIPMAP_NEAREST => "Nearest Mipmap Nearest",
        GL::NEGATIVE_ONE_TO_ONE => "Negative One To One",
        GL::NEVER => "Never",
        GL::NICEST => "Nicest",
        GL::NONE => "None",
        GL::NOOP => "Noop",
        GL::NOR => "Nor",
        GL::NOTEQUAL => "Notequal",
        GL::NO_RESET_NOTIFICATION => "No Reset Notification",
        GL::NUM_ACTIVE_VARIABLES => "Num Active Variables",
        GL::NUM_COMPATIBLE_SUBROUTINES => "Num Compatible Subroutines",
        GL::NUM_COMPRESSED_TEXTURE_FORMATS => "Num Compressed Texture Formats",
        GL::NUM_EXTENSIONS => "Num Extensions",
        GL::NUM_PROGRAM_BINARY_FORMATS => "Num Program Binary Formats",
        GL::NUM_SAMPLE_COUNTS => "Num Sample Counts",
        GL::NUM_SHADER_BINARY_FORMATS => "Num Shader Binary Formats",
        GL::NUM_SHADING_LANGUAGE_VERSIONS => "Num Shading Language Versions",
        GL::NUM_SPIR_V_EXTENSIONS => "Num Spir V Extensions",
        GL::OBJECT_TYPE => "Object Type",
        GL::OFFSET => "Offset",
        GL::ONE_MINUS_CONSTANT_ALPHA => "One Minus Constant Alpha",
        GL::ONE_MINUS_CONSTANT_COLOR => "One Minus Constant Color",
        GL::ONE_MINUS_DST_ALPHA => "One Minus Dst Alpha",
        GL::ONE_MINUS_DST_COLOR => "One Minus Dst Color",
        GL::ONE_MINUS_SRC1_ALPHA => "One Minus Src1 Alpha",
        GL::ONE_MINUS_SRC1_COLOR => "One Minus Src1 Color",
        GL::ONE_MINUS_SRC_ALPHA => "One Minus Src Alpha",
        GL::ONE_MINUS_SRC_COLOR => "One Minus Src Color",
        GL::OR => "Or",
        GL::OR_INVERTED => "Or Inverted",
        GL::OR_REVERSE => "Or Reverse",
        GL::OUT_OF_MEMORY => "Out Of Memory",
        GL::PACK_ALIGNMENT => "Pack Alignment",
        GL::PACK_COMPRESSED_BLOCK_DEPTH => "Pack Compressed Block Depth",
        GL::PACK_COMPRESSED_BLOCK_HEIGHT => "Pack Compressed Block Height",
        GL::PACK_COMPRESSED_BLOCK_SIZE => "Pack Compressed Block Size",
        GL::PACK_COMPRESSED_BLOCK_WIDTH => "Pack Compressed Block Width",
        GL::PACK_IMAGE_HEIGHT => "Pack Image Height",
        GL::PACK_LSB_FIRST => "Pack Lsb First",
        GL::PACK_ROW_LENGTH => "Pack Row Length",
        GL::PACK_SKIP_IMAGES => "Pack Skip Images",
        GL::PACK_SKIP_PIXELS => "Pack Skip Pixels",
        GL::PACK_SKIP_ROWS => "Pack Skip Rows",
        GL::PACK_SWAP_BYTES => "Pack Swap Bytes",
        GL::PARAMETER_BUFFER => "Parameter Buffer",
        GL::PARAMETER_BUFFER_BINDING => "Parameter Buffer Binding",
        GL::PATCHES => "Patches",
        GL::PATCH_DEFAULT_INNER_LEVEL => "Patch Default Inner Level",
        GL::PATCH_DEFAULT_OUTER_LEVEL => "Patch Default Outer Level",
        GL::PATCH_VERTICES => "Patch Vertices",
        GL::PIXEL_PACK_BUFFER => "Pixel Pack Buffer",
        GL::PIXEL_PACK_BUFFER_BINDING => "Pixel Pack Buffer Binding",
        GL::PIXEL_UNPACK_BUFFER => "Pixel Unpack Buffer",
        GL::PIXEL_UNPACK_BUFFER_BINDING => "Pixel Unpack Buffer Binding",
        GL::POINT => "Point",
        GL::POINT_FADE_THRESHOLD_SIZE => "Point Fade Threshold Size",
        GL::POINT_SIZE => "Point Size",
        GL::POINT_SIZE_GRANULARITY => "Point Size Granularity",
        GL::POINT_SIZE_RANGE => "Point Size Range",
        GL::POINT_SPRITE_COORD_ORIGIN => "Point Sprite Coord Origin",
        GL::POLYGON_MODE => "Polygon Mode",
        GL::POLYGON_OFFSET_CLAMP => "Polygon Offset Clamp",
        GL::POLYGON_OFFSET_FACTOR => "Polygon Offset Factor",
        GL::POLYGON_OFFSET_FILL => "Polygon Offset Fill",
        GL::POLYGON_OFFSET_LINE => "Polygon Offset Line",
        GL::POLYGON_OFFSET_POINT => "Polygon Offset Point",
        GL::POLYGON_OFFSET_UNITS => "Polygon Offset Units",
        GL::POLYGON_SMOOTH => "Polygon Smooth",
        GL::POLYGON_SMOOTH_HINT => "Polygon Smooth Hint",
        GL::PRIMITIVES_GENERATED => "Primitives Generated",
        GL::PRIMITIVES_SUBMITTED => "Primitives Submitted",
        GL::PRIMITIVE_RESTART => "Primitive Restart",
        GL::PRIMITIVE_RESTART_FIXED_INDEX => "Primitive Restart Fixed Index",
        GL::PRIMITIVE_RESTART_FOR_PATCHES_SUPPORTED => "Primitive Restart For Patches Supported",
        GL::PRIMITIVE_RESTART_INDEX => "Primitive Restart Index",
        GL::PROGRAM => "Program",
        GL::PROGRAM_BINARY_FORMATS => "Program Binary Formats",
        GL::PROGRAM_BINARY_LENGTH => "Program Binary Length",
        GL::PROGRAM_BINARY_RETRIEVABLE_HINT => "Program Binary Retrievable Hint",
        GL::PROGRAM_INPUT => "Program Input",
        GL::PROGRAM_OUTPUT => "Program Output",
        GL::PROGRAM_PIPELINE => "Program Pipeline",
        GL::PROGRAM_PIPELINE_BINDING => "Program Pipeline Binding",
        GL::PROGRAM_POINT_SIZE => "Program Point Size",
        GL::PROGRAM_SEPARABLE => "Program Separable",
        GL::PROVOKING_VERTEX => "Provoking Vertex",
        GL::PROXY_TEXTURE_1D => "Proxy Texture 1d",
        GL::PROXY_TEXTURE_1D_ARRAY => "Proxy Texture 1d Array",
        GL::PROXY_TEXTURE_2D => "Proxy Texture 2d",
        GL::PROXY_TEXTURE_2D_ARRAY => "Proxy Texture 2d Array",
        GL::PROXY_TEXTURE_2D_MULTISAMPLE => "Proxy Texture 2d Multisample",
        GL::PROXY_TEXTURE_2D_MULTISAMPLE_ARRAY => "Proxy Texture 2d Multisample Array",
        GL::PROXY_TEXTURE_3D => "Proxy Texture 3d",
        GL::PROXY_TEXTURE_CUBE_MAP => "Proxy Texture Cube Map",
        GL::PROXY_TEXTURE_CUBE_MAP_ARRAY => "Proxy Texture Cube Map Array",
        GL::PROXY_TEXTURE_RECTANGLE => "Proxy Texture Rectangle",
        GL::QUADS => "Quads",
        GL::QUADS_FOLLOW_PROVOKING_VERTEX_CONVENTION => "Quads Follow Provoking Vertex Convention",
        GL::QUERY => "Query",
        GL::QUERY_BUFFER => "Query Buffer",
        GL::QUERY_BUFFER_BINDING => "Query Buffer Binding",
        GL::QUERY_BY_REGION_NO_WAIT => "Query By Region No Wait",
        GL::QUERY_BY_REGION_NO_WAIT_INVERTED => "Query By Region No Wait Inverted",
        GL::QUERY_BY_REGION_WAIT => "Query By Region Wait",
        GL::QUERY_BY_REGION_WAIT_INVERTED => "Query By Region Wait Inverted",
        GL::QUERY_NO_WAIT => "Query No Wait",
        GL::QUERY_NO_WAIT_INVERTED => "Query No Wait Inverted",
        GL::QUERY_RESULT => "Query Result",
        GL::QUERY_RESULT_AVAILABLE => "Query Result Available",
        GL::QUERY_RESULT_NO_WAIT => "Query Result No Wait",
        GL::QUERY_TARGET => "Query Target",
        GL::QUERY_WAIT => "Query Wait",
        GL::QUERY_WAIT_INVERTED => "Query Wait Inverted",
        GL::R11F_G11F_B10F => "R11f G11f B10f",
        GL::R16 => "R16",
        GL::R16F => "R16f",
        GL::R16I => "R16i",
        GL::R16UI => "R16ui",
        GL::R16_SNORM => "R16 Snorm",
        GL::R32F => "R32f",
        GL::R32I => "R32i",
        GL::R32UI => "R32ui",
        GL::R3_G3_B2 => "R3 G3 B2",
        GL::R8 => "R8",
        GL::R8I => "R8i",
        GL::R8UI => "R8ui",
        GL::R8_SNORM => "R8 Snorm",
        GL::RASTERIZER_DISCARD => "Rasterizer Discard",
        GL::READ_BUFFER => "Read Buffer",
        GL::READ_FRAMEBUFFER => "Read Framebuffer",
        GL::READ_FRAMEBUFFER_BINDING => "Read Framebuffer Binding",
        GL::READ_ONLY => "Read Only",
        GL::READ_PIXELS => "Read Pixels",
        GL::READ_PIXELS_FORMAT => "Read Pixels Format",
        GL::READ_PIXELS_TYPE => "Read Pixels Type",
        GL::READ_WRITE => "Read Write",
        GL::RED => "Red",
        GL::RED_BITS => "Red Bits",
        GL::RED_INTEGER => "Red Integer",
        GL::REFERENCED_BY_COMPUTE_SHADER => "Referenced By Compute Shader",
        GL::REFERENCED_BY_FRAGMENT_SHADER => "Referenced By Fragment Shader",
        GL::REFERENCED_BY_GEOMETRY_SHADER => "Referenced By Geometry Shader",
        GL::REFERENCED_BY_TESS_CONTROL_SHADER => "Referenced By Tess Control Shader",
        GL::REFERENCED_BY_TESS_EVALUATION_SHADER => "Referenced By Tess Evaluation Shader",
        GL::REFERENCED_BY_VERTEX_SHADER => "Referenced By Vertex Shader",
        GL::RENDERBUFFER => "Renderbuffer",
        GL::RENDERBUFFER_ALPHA_SIZE => "Renderbuffer Alpha Size",
        GL::RENDERBUFFER_BINDING => "Renderbuffer Binding",
        GL::RENDERBUFFER_BLUE_SIZE => "Renderbuffer Blue Size",
        GL::RENDERBUFFER_DEPTH_SIZE => "Renderbuffer Depth Size",
        GL::RENDERBUFFER_GREEN_SIZE => "Renderbuffer Green Size",
        GL::RENDERBUFFER_HEIGHT => "Renderbuffer Height",
        GL::RENDERBUFFER_INTERNAL_FORMAT => "Renderbuffer Internal Format",
        GL::RENDERBUFFER_RED_SIZE => "Renderbuffer Red Size",
        GL::RENDERBUFFER_SAMPLES => "Renderbuffer Samples",
        GL::RENDERBUFFER_STENCIL_SIZE => "Renderbuffer Stencil Size",
        GL::RENDERBUFFER_WIDTH => "Renderbuffer Width",
        GL::RENDERER => "Renderer",
        GL::REPEAT => "Repeat",
        GL::REPLACE => "Replace",
        GL::RESET_NOTIFICATION_STRATEGY => "Reset Notification Strategy",
        GL::RG => "Rg",
        GL::RG16 => "Rg16",
        GL::RG16F => "Rg16f",
        GL::RG16I => "Rg16i",
        GL::RG16UI => "Rg16ui",
        GL::RG16_SNORM => "Rg16 Snorm",
        GL::RG32F => "Rg32f",
        GL::RG32I => "Rg32i",
        GL::RG32UI => "Rg32ui",
        GL::RG8 => "Rg8",
        GL::RG8I => "Rg8i",
        GL::RG8UI => "Rg8ui",
        GL::RG8_SNORM => "Rg8 Snorm",
        GL::RGB => "Rgb",
        GL::RGB10 => "Rgb10",
        GL::RGB10_A2 => "Rgb10 A2",
        GL::RGB10_A2UI => "Rgb10 A2ui",
        GL::RGB12 => "Rgb12",
        GL::RGB16 => "Rgb16",
        GL::RGB16F => "Rgb16f",
        GL::RGB16I => "Rgb16i",
        GL::RGB16UI => "Rgb16ui",
        GL::RGB16_SNORM => "Rgb16 Snorm",
        GL::RGB32F => "Rgb32f",
        GL::RGB32I => "Rgb32i",
        GL::RGB32UI => "Rgb32ui",
        GL::RGB4 => "Rgb4",
        GL::RGB5 => "Rgb5",
        GL::RGB565 => "Rgb565",
        GL::RGB5_A1 => "Rgb5 A1",
        GL::RGB8 => "Rgb8",
        GL::RGB8I => "Rgb8i",
        GL::RGB8UI => "Rgb8ui",
        GL::RGB8_SNORM => "Rgb8 Snorm",
        GL::RGB9_E5 => "Rgb9 E5",
        GL::RGBA => "Rgba",
        GL::RGBA12 => "Rgba12",
        GL::RGBA16 => "Rgba16",
        GL::RGBA16F => "Rgba16f",
        GL::RGBA16I => "Rgba16i",
        GL::RGBA16UI => "Rgba16ui",
        GL::RGBA16_SNORM => "Rgba16 Snorm",
        GL::RGBA2 => "Rgba2",
        GL::RGBA32F => "Rgba32f",
        GL::RGBA32I => "Rgba32i",
        GL::RGBA32UI => "Rgba32ui",
        GL::RGBA4 => "Rgba4",
        GL::RGBA8 => "Rgba8",
        GL::RGBA8I => "Rgba8i",
        GL::RGBA8UI => "Rgba8ui",
        GL::RGBA8_SNORM => "Rgba8 Snorm",
        GL::RGBA_INTEGER => "Rgba Integer",
        GL::RGB_INTEGER => "Rgb Integer",
        GL::RG_INTEGER => "Rg Integer",
        GL::RIGHT => "Right",
        GL::SAMPLER => "Sampler",
        GL::SAMPLER_1D => "Sampler 1d",
        GL::SAMPLER_1D_ARRAY => "Sampler 1d Array",
        GL::SAMPLER_1D_ARRAY_SHADOW => "Sampler 1d Array Shadow",
        GL::SAMPLER_1D_SHADOW => "Sampler 1d Shadow",
        GL::SAMPLER_2D => "Sampler 2d",
        GL::SAMPLER_2D_ARRAY => "Sampler 2d Array",
        GL::SAMPLER_2D_ARRAY_SHADOW => "Sampler 2d Array Shadow",
        GL::SAMPLER_2D_MULTISAMPLE => "Sampler 2d Multisample",
        GL::SAMPLER_2D_MULTISAMPLE_ARRAY => "Sampler 2d Multisample Array",
        GL::SAMPLER_2D_RECT => "Sampler 2d Rect",
        GL::SAMPLER_2D_RECT_SHADOW => "Sampler 2d Rect Shadow",
        GL::SAMPLER_2D_SHADOW => "Sampler 2d Shadow",
        GL::SAMPLER_3D => "Sampler 3d",
        GL::SAMPLER_BINDING => "Sampler Binding",
        GL::SAMPLER_BUFFER => "Sampler Buffer",
        GL::SAMPLER_CUBE => "Sampler Cube",
        GL::SAMPLER_CUBE_MAP_ARRAY => "Sampler Cube Map Array",
        GL::SAMPLER_CUBE_MAP_ARRAY_SHADOW => "Sampler Cube Map Array Shadow",
        GL::SAMPLER_CUBE_SHADOW => "Sampler Cube Shadow",
        GL::SAMPLES => "Samples",
        GL::SAMPLES_PASSED => "Samples Passed",
        GL::SAMPLE_ALPHA_TO_COVERAGE => "Sample Alpha To Coverage",
        GL::SAMPLE_ALPHA_TO_ONE => "Sample Alpha To One",
        GL::SAMPLE_BUFFERS => "Sample Buffers",
        GL::SAMPLE_COVERAGE => "Sample Coverage",
        GL::SAMPLE_COVERAGE_INVERT => "Sample Coverage Invert",
        GL::SAMPLE_COVERAGE_VALUE => "Sample Coverage Value",
        GL::SAMPLE_MASK => "Sample Mask",
        GL::SAMPLE_MASK_VALUE => "Sample Mask Value",
        GL::SAMPLE_POSITION => "Sample Position",
        GL::SAMPLE_SHADING => "Sample Shading",
        GL::SCISSOR_BOX => "Scissor Box",
        GL::SCISSOR_TEST => "Scissor Test",
        GL::SEPARATE_ATTRIBS => "Separate Attribs",
        GL::SET => "Set",
        GL::SHADER => "Shader",
        GL::SHADER_BINARY_FORMATS => "Shader Binary Formats",
        GL::SHADER_BINARY_FORMAT_SPIR_V => "Shader Binary Format Spir V",
        GL::SHADER_COMPILER => "Shader Compiler",
        GL::SHADER_IMAGE_ATOMIC => "Shader Image Atomic",
        GL::SHADER_IMAGE_LOAD => "Shader Image Load",
        GL::SHADER_IMAGE_STORE => "Shader Image Store",
        GL::SHADER_SOURCE_LENGTH => "Shader Source Length",
        GL::SHADER_STORAGE_BLOCK => "Shader Storage Block",
        GL::SHADER_STORAGE_BUFFER => "Shader Storage Buffer",
        GL::SHADER_STORAGE_BUFFER_BINDING => "Shader Storage Buffer Binding",
        GL::SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT => "Shader Storage Buffer Offset Alignment",
        GL::SHADER_STORAGE_BUFFER_SIZE => "Shader Storage Buffer Size",
        GL::SHADER_STORAGE_BUFFER_START => "Shader Storage Buffer Start",
        GL::SHADER_TYPE => "Shader Type",
        GL::SHADING_LANGUAGE_VERSION => "Shading Language Version",
        GL::SHORT => "Short",
        GL::SIGNALED => "Signaled",
        GL::SIGNED_NORMALIZED => "Signed Normalized",
        GL::SIMULTANEOUS_TEXTURE_AND_DEPTH_TEST => "Simultaneous Texture And Depth Test",
        GL::SIMULTANEOUS_TEXTURE_AND_DEPTH_WRITE => "Simultaneous Texture And Depth Write",
        GL::SIMULTANEOUS_TEXTURE_AND_STENCIL_TEST => "Simultaneous Texture And Stencil Test",
        GL::SIMULTANEOUS_TEXTURE_AND_STENCIL_WRITE => "Simultaneous Texture And Stencil Write",
        GL::SPIR_V_BINARY => "Spir V Binary",
        GL::SPIR_V_EXTENSIONS => "Spir V Extensions",
        GL::SRC1_ALPHA => "Src1 Alpha",
        GL::SRC1_COLOR => "Src1 Color",
        GL::SRC_ALPHA => "Src Alpha",
        GL::SRC_ALPHA_SATURATE => "Src Alpha Saturate",
        GL::SRC_COLOR => "Src Color",
        GL::SRGB => "Srgb",
        GL::SRGB8 => "Srgb8",
        GL::SRGB8_ALPHA8 => "Srgb8 Alpha8",
        GL::SRGB_ALPHA => "Srgb Alpha",
        GL::SRGB_READ => "Srgb Read",
        GL::SRGB_WRITE => "Srgb Write",
        GL::STACK_OVERFLOW => "Stack Overflow",
        GL::STACK_UNDERFLOW => "Stack Underflow",
        GL::STATIC_COPY => "Static Copy",
        GL::STATIC_DRAW => "Static Draw",
        GL::STATIC_READ => "Static Read",
        GL::STENCIL => "Stencil",
        GL::STENCIL_ATTACHMENT => "Stencil Attachment",
        GL::STENCIL_BACK_FAIL => "Stencil Back Fail",
        GL::STENCIL_BACK_FUNC => "Stencil Back Func",
        GL::STENCIL_BACK_PASS_DEPTH_FAIL => "Stencil Back Pass Depth Fail",
        GL::STENCIL_BACK_PASS_DEPTH_PASS => "Stencil Back Pass Depth Pass",
        GL::STENCIL_BACK_REF => "Stencil Back Ref",
        GL::STENCIL_BACK_VALUE_MASK => "Stencil Back Value Mask",
        GL::STENCIL_BACK_WRITEMASK => "Stencil Back Writemask",
        GL::STENCIL_BITS => "Stencil Bits",
        GL::STENCIL_CLEAR_VALUE => "Stencil Clear Value",
        GL::STENCIL_COMPONENTS => "Stencil Components",
        GL::STENCIL_FAIL => "Stencil Fail",
        GL::STENCIL_FUNC => "Stencil Func",
        GL::STENCIL_INDEX => "Stencil Index",
        GL::STENCIL_INDEX1 => "Stencil Index1",
        GL::STENCIL_INDEX16 => "Stencil Index16",
        GL::STENCIL_INDEX4 => "Stencil Index4",
        GL::STENCIL_INDEX8 => "Stencil Index8",
        GL::STENCIL_PASS_DEPTH_FAIL => "Stencil Pass Depth Fail",
        GL::STENCIL_PASS_DEPTH_PASS => "Stencil Pass Depth Pass",
        GL::STENCIL_REF => "Stencil Ref",
        GL::STENCIL_RENDERABLE => "Stencil Renderable",
        GL::STENCIL_TEST => "Stencil Test",
        GL::STENCIL_VALUE_MASK => "Stencil Value Mask",
        GL::STENCIL_WRITEMASK => "Stencil Writemask",
        GL::STEREO => "Stereo",
        GL::STREAM_COPY => "Stream Copy",
        GL::STREAM_DRAW => "Stream Draw",
        GL::STREAM_READ => "Stream Read",
        GL::SUBPIXEL_BITS => "Subpixel Bits",
        GL::SYNC_CONDITION => "Sync Condition",
        GL::SYNC_FENCE => "Sync Fence",
        GL::SYNC_FLAGS => "Sync Flags",
        GL::SYNC_GPU_COMMANDS_COMPLETE => "Sync Gpu Commands Complete",
        GL::SYNC_STATUS => "Sync Status",
        GL::TESS_CONTROL_OUTPUT_VERTICES => "Tess Control Output Vertices",
        GL::TESS_CONTROL_SHADER => "Tess Control Shader",
        GL::TESS_CONTROL_SHADER_PATCHES => "Tess Control Shader Patches",
        GL::TESS_CONTROL_SUBROUTINE => "Tess Control Subroutine",
        GL::TESS_CONTROL_SUBROUTINE_UNIFORM => "Tess Control Subroutine Uniform",
        GL::TESS_CONTROL_TEXTURE => "Tess Control Texture",
        GL::TESS_EVALUATION_SHADER => "Tess Evaluation Shader",
        GL::TESS_EVALUATION_SHADER_INVOCATIONS => "Tess Evaluation Shader Invocations",
        GL::TESS_EVALUATION_SUBROUTINE => "Tess Evaluation Subroutine",
        GL::TESS_EVALUATION_SUBROUTINE_UNIFORM => "Tess Evaluation Subroutine Uniform",
        GL::TESS_EVALUATION_TEXTURE => "Tess Evaluation Texture",
        GL::TESS_GEN_MODE => "Tess Gen Mode",
        GL::TESS_GEN_POINT_MODE => "Tess Gen Point Mode",
        GL::TESS_GEN_SPACING => "Tess Gen Spacing",
        GL::TESS_GEN_VERTEX_ORDER => "Tess Gen Vertex Order",
        GL::TEXTURE => "Texture",
        GL::TEXTURE0 => "Texture0",
        GL::TEXTURE1 => "Texture1",
        GL::TEXTURE10 => "Texture10",
        GL::TEXTURE11 => "Texture11",
        GL::TEXTURE12 => "Texture12",
        GL::TEXTURE13 => "Texture13",
        GL::TEXTURE14 => "Texture14",
        GL::TEXTURE15 => "Texture15",
        GL::TEXTURE16 => "Texture16",
        GL::TEXTURE17 => "Texture17",
        GL::TEXTURE18 => "Texture18",
        GL::TEXTURE19 => "Texture19",
        GL::TEXTURE2 => "Texture2",
        GL::TEXTURE20 => "Texture20",
        GL::TEXTURE21 => "Texture21",
        GL::TEXTURE22 => "Texture22",
        GL::TEXTURE23 => "Texture23",
        GL::TEXTURE24 => "Texture24",
        GL::TEXTURE25 => "Texture25",
        GL::TEXTURE26 => "Texture26",
        GL::TEXTURE27 => "Texture27",
        GL::TEXTURE28 => "Texture28",
        GL::TEXTURE29 => "Texture29",
        GL::TEXTURE3 => "Texture3",
        GL::TEXTURE30 => "Texture30",
        GL::TEXTURE31 => "Texture31",
        GL::TEXTURE4 => "Texture4",
        GL::TEXTURE5 => "Texture5",
        GL::TEXTURE6 => "Texture6",
        GL::TEXTURE7 => "Texture7",
        GL::TEXTURE8 => "Texture8",
        GL::TEXTURE9 => "Texture9",
        GL::TEXTURE_1D => "Texture 1d",
        GL::TEXTURE_1D_ARRAY => "Texture 1d Array",
        GL::TEXTURE_2D => "Texture 2d",
        GL::TEXTURE_2D_ARRAY => "Texture 2d Array",
        GL::TEXTURE_2D_MULTISAMPLE => "Texture 2d Multisample",
        GL::TEXTURE_2D_MULTISAMPLE_ARRAY => "Texture 2d Multisample Array",
        GL::TEXTURE_3D => "Texture 3d",
        GL::TEXTURE_ALPHA_SIZE => "Texture Alpha Size",
        GL::TEXTURE_ALPHA_TYPE => "Texture Alpha Type",
        GL::TEXTURE_BASE_LEVEL => "Texture Base Level",
        GL::TEXTURE_BINDING_1D => "Texture Binding 1d",
        GL::TEXTURE_BINDING_1D_ARRAY => "Texture Binding 1d Array",
        GL::TEXTURE_BINDING_2D => "Texture Binding 2d",
        GL::TEXTURE_BINDING_2D_ARRAY => "Texture Binding 2d Array",
        GL::TEXTURE_BINDING_2D_MULTISAMPLE => "Texture Binding 2d Multisample",
        GL::TEXTURE_BINDING_2D_MULTISAMPLE_ARRAY => "Texture Binding 2d Multisample Array",
        GL::TEXTURE_BINDING_3D => "Texture Binding 3d",
        GL::TEXTURE_BINDING_BUFFER => "Texture Binding Buffer",
        GL::TEXTURE_BINDING_CUBE_MAP => "Texture Binding Cube Map",
        GL::TEXTURE_BINDING_CUBE_MAP_ARRAY => "Texture Binding Cube Map Array",
        GL::TEXTURE_BINDING_RECTANGLE => "Texture Binding Rectangle",
        GL::TEXTURE_BLUE_SIZE => "Texture Blue Size",
        GL::TEXTURE_BLUE_TYPE => "Texture Blue Type",
        GL::TEXTURE_BORDER_COLOR => "Texture Border Color",
        GL::TEXTURE_BUFFER => "Texture Buffer",
        GL::TEXTURE_BUFFER_DATA_STORE_BINDING => "Texture Buffer Data Store Binding",
        GL::TEXTURE_BUFFER_OFFSET => "Texture Buffer Offset",
        GL::TEXTURE_BUFFER_OFFSET_ALIGNMENT => "Texture Buffer Offset Alignment",
        GL::TEXTURE_BUFFER_SIZE => "Texture Buffer Size",
        GL::TEXTURE_COMPARE_FUNC => "Texture Compare Func",
        GL::TEXTURE_COMPARE_MODE => "Texture Compare Mode",
        GL::TEXTURE_COMPRESSED => "Texture Compressed",
        GL::TEXTURE_COMPRESSED_BLOCK_HEIGHT => "Texture Compressed Block Height",
        GL::TEXTURE_COMPRESSED_BLOCK_SIZE => "Texture Compressed Block Size",
        GL::TEXTURE_COMPRESSED_BLOCK_WIDTH => "Texture Compressed Block Width",
        GL::TEXTURE_COMPRESSED_IMAGE_SIZE => "Texture Compressed Image Size",
        GL::TEXTURE_COMPRESSION_HINT => "Texture Compression Hint",
        GL::TEXTURE_CUBE_MAP => "Texture Cube Map",
        GL::TEXTURE_CUBE_MAP_ARRAY => "Texture Cube Map Array",
        GL::TEXTURE_CUBE_MAP_NEGATIVE_X => "Texture Cube Map Negative X",
        GL::TEXTURE_CUBE_MAP_NEGATIVE_Y => "Texture Cube Map Negative Y",
        GL::TEXTURE_CUBE_MAP_NEGATIVE_Z => "Texture Cube Map Negative Z",
        GL::TEXTURE_CUBE_MAP_POSITIVE_X => "Texture Cube Map Positive X",
        GL::TEXTURE_CUBE_MAP_POSITIVE_Y => "Texture Cube Map Positive Y",
        GL::TEXTURE_CUBE_MAP_POSITIVE_Z => "Texture Cube Map Positive Z",
        GL::TEXTURE_CUBE_MAP_SEAMLESS => "Texture Cube Map Seamless",
        GL::TEXTURE_DEPTH => "Texture Depth",
        GL::TEXTURE_DEPTH_SIZE => "Texture Depth Size",
        GL::TEXTURE_DEPTH_TYPE => "Texture Depth Type",
        GL::TEXTURE_FIXED_SAMPLE_LOCATIONS => "Texture Fixed Sample Locations",
        GL::TEXTURE_GATHER => "Texture Gather",
        GL::TEXTURE_GATHER_SHADOW => "Texture Gather Shadow",
        GL::TEXTURE_GREEN_SIZE => "Texture Green Size",
        GL::TEXTURE_GREEN_TYPE => "Texture Green Type",
        GL::TEXTURE_HEIGHT => "Texture Height",
        GL::TEXTURE_IMAGE_FORMAT => "Texture Image Format",
        GL::TEXTURE_IMAGE_TYPE => "Texture Image Type",
        GL::TEXTURE_IMMUTABLE_FORMAT => "Texture Immutable Format",
        GL::TEXTURE_IMMUTABLE_LEVELS => "Texture Immutable Levels",
        GL::TEXTURE_INTERNAL_FORMAT => "Texture Internal Format",
        GL::TEXTURE_LOD_BIAS => "Texture Lod Bias",
        GL::TEXTURE_MAG_FILTER => "Texture Mag Filter",
        GL::TEXTURE_MAX_ANISOTROPY => "Texture Max Anisotropy",
        GL::TEXTURE_MAX_LEVEL => "Texture Max Level",
        GL::TEXTURE_MAX_LOD => "Texture Max Lod",
        GL::TEXTURE_MIN_FILTER => "Texture Min Filter",
        GL::TEXTURE_MIN_LOD => "Texture Min Lod",
        GL::TEXTURE_RECTANGLE => "Texture Rectangle",
        GL::TEXTURE_RED_SIZE => "Texture Red Size",
        GL::TEXTURE_RED_TYPE => "Texture Red Type",
        GL::TEXTURE_SAMPLES => "Texture Samples",
        GL::TEXTURE_SHADOW => "Texture Shadow",
        GL::TEXTURE_SHARED_SIZE => "Texture Shared Size",
        GL::TEXTURE_STENCIL_SIZE => "Texture Stencil Size",
        GL::TEXTURE_SWIZZLE_A => "Texture Swizzle A",
        GL::TEXTURE_SWIZZLE_B => "Texture Swizzle B",
        GL::TEXTURE_SWIZZLE_G => "Texture Swizzle G",
        GL::TEXTURE_SWIZZLE_R => "Texture Swizzle R",
        GL::TEXTURE_SWIZZLE_RGBA => "Texture Swizzle Rgba",
        GL::TEXTURE_TARGET => "Texture Target",
        GL::TEXTURE_VIEW => "Texture View",
        GL::TEXTURE_VIEW_MIN_LAYER => "Texture View Min Layer",
        GL::TEXTURE_VIEW_MIN_LEVEL => "Texture View Min Level",
        GL::TEXTURE_VIEW_NUM_LAYERS => "Texture View Num Layers",
        GL::TEXTURE_VIEW_NUM_LEVELS => "Texture View Num Levels",
        GL::TEXTURE_WIDTH => "Texture Width",
        GL::TEXTURE_WRAP_R => "Texture Wrap R",
        GL::TEXTURE_WRAP_S => "Texture Wrap S",
        GL::TEXTURE_WRAP_T => "Texture Wrap T",
        GL::TIMEOUT_EXPIRED => "Timeout Expired",
        GL::TIMESTAMP => "Timestamp",
        GL::TIME_ELAPSED => "Time Elapsed",
        GL::TOP_LEVEL_ARRAY_SIZE => "Top Level Array Size",
        GL::TOP_LEVEL_ARRAY_STRIDE => "Top Level Array Stride",
        GL::TRANSFORM_FEEDBACK => "Transform Feedback",
        GL::TRANSFORM_FEEDBACK_ACTIVE => "Transform Feedback Active",
        GL::TRANSFORM_FEEDBACK_BINDING => "Transform Feedback Binding",
        GL::TRANSFORM_FEEDBACK_BUFFER => "Transform Feedback Buffer",
        GL::TRANSFORM_FEEDBACK_BUFFER_BINDING => "Transform Feedback Buffer Binding",
        GL::TRANSFORM_FEEDBACK_BUFFER_INDEX => "Transform Feedback Buffer Index",
        GL::TRANSFORM_FEEDBACK_BUFFER_MODE => "Transform Feedback Buffer Mode",
        GL::TRANSFORM_FEEDBACK_BUFFER_SIZE => "Transform Feedback Buffer Size",
        GL::TRANSFORM_FEEDBACK_BUFFER_START => "Transform Feedback Buffer Start",
        GL::TRANSFORM_FEEDBACK_BUFFER_STRIDE => "Transform Feedback Buffer Stride",
        GL::TRANSFORM_FEEDBACK_OVERFLOW => "Transform Feedback Overflow",
        GL::TRANSFORM_FEEDBACK_PAUSED => "Transform Feedback Paused",
        GL::TRANSFORM_FEEDBACK_PRIMITIVES_WRITTEN => "Transform Feedback Primitives Written",
        GL::TRANSFORM_FEEDBACK_STREAM_OVERFLOW => "Transform Feedback Stream Overflow",
        GL::TRANSFORM_FEEDBACK_VARYING => "Transform Feedback Varying",
        GL::TRANSFORM_FEEDBACK_VARYINGS => "Transform Feedback Varyings",
        GL::TRANSFORM_FEEDBACK_VARYING_MAX_LENGTH => "Transform Feedback Varying Max Length",
        GL::TRIANGLES => "Triangles",
        GL::TRIANGLES_ADJACENCY => "Triangles Adjacency",
        GL::TRIANGLE_FAN => "Triangle Fan",
        GL::TRIANGLE_STRIP => "Triangle Strip",
        GL::TRIANGLE_STRIP_ADJACENCY => "Triangle Strip Adjacency",
        GL::TYPE => "Type",
        GL::UNDEFINED_VERTEX => "Undefined Vertex",
        GL::UNIFORM => "Uniform",
        GL::UNIFORM_ARRAY_STRIDE => "Uniform Array Stride",
        GL::UNIFORM_ATOMIC_COUNTER_BUFFER_INDEX => "Uniform Atomic Counter Buffer Index",
        GL::UNIFORM_BLOCK => "Uniform Block",
        GL::UNIFORM_BLOCK_ACTIVE_UNIFORMS => "Uniform Block Active Uniforms",
        GL::UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES => "Uniform Block Active Uniform Indices",
        GL::UNIFORM_BLOCK_BINDING => "Uniform Block Binding",
        GL::UNIFORM_BLOCK_DATA_SIZE => "Uniform Block Data Size",
        GL::UNIFORM_BLOCK_INDEX => "Uniform Block Index",
        GL::UNIFORM_BLOCK_NAME_LENGTH => "Uniform Block Name Length",
        GL::UNIFORM_BLOCK_REFERENCED_BY_COMPUTE_SHADER => {
            "Uniform Block Referenced By Compute Shader"
        }
        GL::UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER => {
            "Uniform Block Referenced By Fragment Shader"
        }
        GL::UNIFORM_BLOCK_REFERENCED_BY_GEOMETRY_SHADER => {
            "Uniform Block Referenced By Geometry Shader"
        }
        GL::UNIFORM_BLOCK_REFERENCED_BY_TESS_CONTROL_SHADER => {
            "Uniform Block Referenced By Tess Control Shader"
        }
        GL::UNIFORM_BLOCK_REFERENCED_BY_TESS_EVALUATION_SHADER => {
            "Uniform Block Referenced By Tess Evaluation Shader"
        }
        GL::UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER => {
            "Uniform Block Referenced By Vertex Shader"
        }
        GL::UNIFORM_BUFFER => "Uniform Buffer",
        GL::UNIFORM_BUFFER_BINDING => "Uniform Buffer Binding",
        GL::UNIFORM_BUFFER_OFFSET_ALIGNMENT => "Uniform Buffer Offset Alignment",
        GL::UNIFORM_BUFFER_SIZE => "Uniform Buffer Size",
        GL::UNIFORM_BUFFER_START => "Uniform Buffer Start",
        GL::UNIFORM_IS_ROW_MAJOR => "Uniform Is Row Major",
        GL::UNIFORM_MATRIX_STRIDE => "Uniform Matrix Stride",
        GL::UNIFORM_NAME_LENGTH => "Uniform Name Length",
        GL::UNIFORM_OFFSET => "Uniform Offset",
        GL::UNIFORM_SIZE => "Uniform Size",
        GL::UNIFORM_TYPE => "Uniform Type",
        GL::UNKNOWN_CONTEXT_RESET => "Unknown Context Reset",
        GL::UNPACK_ALIGNMENT => "Unpack Alignment",
        GL::UNPACK_COMPRESSED_BLOCK_DEPTH => "Unpack Compressed Block Depth",
        GL::UNPACK_COMPRESSED_BLOCK_HEIGHT => "Unpack Compressed Block Height",
        GL::UNPACK_COMPRESSED_BLOCK_SIZE => "Unpack Compressed Block Size",
        GL::UNPACK_COMPRESSED_BLOCK_WIDTH => "Unpack Compressed Block Width",
        GL::UNPACK_IMAGE_HEIGHT => "Unpack Image Height",
        GL::UNPACK_LSB_FIRST => "Unpack Lsb First",
        GL::UNPACK_ROW_LENGTH => "Unpack Row Length",
        GL::UNPACK_SKIP_IMAGES => "Unpack Skip Images",
        GL::UNPACK_SKIP_PIXELS => "Unpack Skip Pixels",
        GL::UNPACK_SKIP_ROWS => "Unpack Skip Rows",
        GL::UNPACK_SWAP_BYTES => "Unpack Swap Bytes",
        GL::UNSIGNALED => "Unsignaled",
        GL::UNSIGNED_BYTE => "Unsigned Byte",
        GL::UNSIGNED_BYTE_2_3_3_REV => "Unsigned Byte 2 3 3 Rev",
        GL::UNSIGNED_BYTE_3_3_2 => "Unsigned Byte 3 3 2",
        GL::UNSIGNED_INT => "Unsigned Int",
        GL::UNSIGNED_INT_10F_11F_11F_REV => "Unsigned Int 10f 11f 11f Rev",
        GL::UNSIGNED_INT_10_10_10_2 => "Unsigned Int 10 10 10 2",
        GL::UNSIGNED_INT_24_8 => "Unsigned Int 24 8",
        GL::UNSIGNED_INT_2_10_10_10_REV => "Unsigned Int 2 10 10 10 Rev",
        GL::UNSIGNED_INT_5_9_9_9_REV => "Unsigned Int 5 9 9 9 Rev",
        GL::UNSIGNED_INT_8_8_8_8 => "Unsigned Int 8 8 8 8",
        GL::UNSIGNED_INT_8_8_8_8_REV => "Unsigned Int 8 8 8 8 Rev",
        GL::UNSIGNED_INT_ATOMIC_COUNTER => "Unsigned Int Atomic Counter",
        GL::UNSIGNED_INT_IMAGE_1D => "Unsigned Int Image 1d",
        GL::UNSIGNED_INT_IMAGE_1D_ARRAY => "Unsigned Int Image 1d Array",
        GL::UNSIGNED_INT_IMAGE_2D => "Unsigned Int Image 2d",
        GL::UNSIGNED_INT_IMAGE_2D_ARRAY => "Unsigned Int Image 2d Array",
        GL::UNSIGNED_INT_IMAGE_2D_MULTISAMPLE => "Unsigned Int Image 2d Multisample",
        GL::UNSIGNED_INT_IMAGE_2D_MULTISAMPLE_ARRAY => "Unsigned Int Image 2d Multisample Array",
        GL::UNSIGNED_INT_IMAGE_2D_RECT => "Unsigned Int Image 2d Rect",
        GL::UNSIGNED_INT_IMAGE_3D => "Unsigned Int Image 3d",
        GL::UNSIGNED_INT_IMAGE_BUFFER => "Unsigned Int Image Buffer",
        GL::UNSIGNED_INT_IMAGE_CUBE => "Unsigned Int Image Cube",
        GL::UNSIGNED_INT_IMAGE_CUBE_MAP_ARRAY => "Unsigned Int Image Cube Map Array",
        GL::UNSIGNED_INT_SAMPLER_1D => "Unsigned Int Sampler 1d",
        GL::UNSIGNED_INT_SAMPLER_1D_ARRAY => "Unsigned Int Sampler 1d Array",
        GL::UNSIGNED_INT_SAMPLER_2D => "Unsigned Int Sampler 2d",
        GL::UNSIGNED_INT_SAMPLER_2D_ARRAY => "Unsigned Int Sampler 2d Array",
        GL::UNSIGNED_INT_SAMPLER_2D_MULTISAMPLE => "Unsigned Int Sampler 2d Multisample",
        GL::UNSIGNED_INT_SAMPLER_2D_MULTISAMPLE_ARRAY => {
            "Unsigned Int Sampler 2d Multisample Array"
        }
        GL::UNSIGNED_INT_SAMPLER_2D_RECT => "Unsigned Int Sampler 2d Rect",
        GL::UNSIGNED_INT_SAMPLER_3D => "Unsigned Int Sampler 3d",
        GL::UNSIGNED_INT_SAMPLER_BUFFER => "Unsigned Int Sampler Buffer",
        GL::UNSIGNED_INT_SAMPLER_CUBE => "Unsigned Int Sampler Cube",
        GL::UNSIGNED_INT_SAMPLER_CUBE_MAP_ARRAY => "Unsigned Int Sampler Cube Map Array",
        GL::UNSIGNED_INT_VEC2 => "Unsigned Int Vec2",
        GL::UNSIGNED_INT_VEC3 => "Unsigned Int Vec3",
        GL::UNSIGNED_INT_VEC4 => "Unsigned Int Vec4",
        GL::UNSIGNED_NORMALIZED => "Unsigned Normalized",
        GL::UNSIGNED_SHORT => "Unsigned Short",
        GL::UNSIGNED_SHORT_1_5_5_5_REV => "Unsigned Short 1 5 5 5 Rev",
        GL::UNSIGNED_SHORT_4_4_4_4 => "Unsigned Short 4 4 4 4",
        GL::UNSIGNED_SHORT_4_4_4_4_REV => "Unsigned Short 4 4 4 4 Rev",
        GL::UNSIGNED_SHORT_5_5_5_1 => "Unsigned Short 5 5 5 1",
        GL::UNSIGNED_SHORT_5_6_5 => "Unsigned Short 5 6 5",
        GL::UNSIGNED_SHORT_5_6_5_REV => "Unsigned Short 5 6 5 Rev",
        GL::UPPER_LEFT => "Upper Left",
        GL::VALIDATE_STATUS => "Validate Status",
        GL::VENDOR => "Vendor",
        GL::VERSION => "Version",
        GL::VERTEX_ARRAY => "Vertex Array",
        GL::VERTEX_ARRAY_BINDING => "Vertex Array Binding",
        GL::VERTEX_ATTRIB_ARRAY_BUFFER_BINDING => "Vertex Attrib Array Buffer Binding",
        GL::VERTEX_ATTRIB_ARRAY_DIVISOR => "Vertex Attrib Array Divisor",
        GL::VERTEX_ATTRIB_ARRAY_ENABLED => "Vertex Attrib Array Enabled",
        GL::VERTEX_ATTRIB_ARRAY_INTEGER => "Vertex Attrib Array Integer",
        GL::VERTEX_ATTRIB_ARRAY_LONG => "Vertex Attrib Array Long",
        GL::VERTEX_ATTRIB_ARRAY_NORMALIZED => "Vertex Attrib Array Normalized",
        GL::VERTEX_ATTRIB_ARRAY_POINTER => "Vertex Attrib Array Pointer",
        GL::VERTEX_ATTRIB_ARRAY_SIZE => "Vertex Attrib Array Size",
        GL::VERTEX_ATTRIB_ARRAY_STRIDE => "Vertex Attrib Array Stride",
        GL::VERTEX_ATTRIB_ARRAY_TYPE => "Vertex Attrib Array Type",
        GL::VERTEX_ATTRIB_BINDING => "Vertex Attrib Binding",
        GL::VERTEX_ATTRIB_RELATIVE_OFFSET => "Vertex Attrib Relative Offset",
        GL::VERTEX_BINDING_BUFFER => "Vertex Binding Buffer",
        GL::VERTEX_BINDING_DIVISOR => "Vertex Binding Divisor",
        GL::VERTEX_BINDING_OFFSET => "Vertex Binding Offset",
        GL::VERTEX_BINDING_STRIDE => "Vertex Binding Stride",
        GL::VERTEX_SHADER => "Vertex Shader",
        GL::VERTEX_SHADER_INVOCATIONS => "Vertex Shader Invocations",
        GL::VERTEX_SUBROUTINE => "Vertex Subroutine",
        GL::VERTEX_SUBROUTINE_UNIFORM => "Vertex Subroutine Uniform",
        GL::VERTEX_TEXTURE => "Vertex Texture",
        GL::VERTICES_SUBMITTED => "Vertices Submitted",
        GL::VIEWPORT => "Viewport",
        GL::VIEWPORT_BOUNDS_RANGE => "Viewport Bounds Range",
        GL::VIEWPORT_INDEX_PROVOKING_VERTEX => "Viewport Index Provoking Vertex",
        GL::VIEWPORT_SUBPIXEL_BITS => "Viewport Subpixel Bits",
        GL::VIEW_CLASS_128_BITS => "View Class 128 Bits",
        GL::VIEW_CLASS_16_BITS => "View Class 16 Bits",
        GL::VIEW_CLASS_24_BITS => "View Class 24 Bits",
        GL::VIEW_CLASS_32_BITS => "View Class 32 Bits",
        GL::VIEW_CLASS_48_BITS => "View Class 48 Bits",
        GL::VIEW_CLASS_64_BITS => "View Class 64 Bits",
        GL::VIEW_CLASS_8_BITS => "View Class 8 Bits",
        GL::VIEW_CLASS_96_BITS => "View Class 96 Bits",
        GL::VIEW_CLASS_BPTC_FLOAT => "View Class Bptc Float",
        GL::VIEW_CLASS_BPTC_UNORM => "View Class Bptc Unorm",
        GL::VIEW_CLASS_RGTC1_RED => "View Class Rgtc1 Red",
        GL::VIEW_CLASS_RGTC2_RG => "View Class Rgtc2 Rg",
        GL::VIEW_CLASS_S3TC_DXT1_RGB => "View Class S3tc Dxt1 Rgb",
        GL::VIEW_CLASS_S3TC_DXT1_RGBA => "View Class S3tc Dxt1 Rgba",
        GL::VIEW_CLASS_S3TC_DXT3_RGBA => "View Class S3tc Dxt3 Rgba",
        GL::VIEW_CLASS_S3TC_DXT5_RGBA => "View Class S3tc Dxt5 Rgba",
        GL::VIEW_COMPATIBILITY_CLASS => "View Compatibility Class",
        GL::WAIT_FAILED => "Wait Failed",
        GL::WRITE_ONLY => "Write Only",
        GL::XOR => "Xor",
        GL::ZERO_TO_ONE => "Zero To One",
        _ => "Unknown",
    }
}
