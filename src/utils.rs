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
