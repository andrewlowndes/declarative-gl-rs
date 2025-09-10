use std::fmt::Debug;
use glow::{self as GL, HasContext};

#[derive(Debug, Clone, Copy)]
pub enum PackAlignment {
    One,
    Two,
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
#[derive(Debug, Clone)]
pub struct Pack {
    alignment: PackAlignment,
    row_length: i32,
    skip_pixels: i32,
    skip_rows: i32,
}

pub fn set_pack<GLContext: HasContext>(gl: &GLContext, pack: &Pack) {
    unsafe {
        gl.pixel_store_i32(GL::PACK_ALIGNMENT, pack.alignment.into());
        gl.pixel_store_i32(GL::PACK_ROW_LENGTH, pack.row_length);
        gl.pixel_store_i32(GL::PACK_SKIP_PIXELS, pack.skip_pixels);
        gl.pixel_store_i32(GL::PACK_SKIP_ROWS, pack.skip_rows);
    }
}

#[derive(Debug, Clone, Copy)]
pub enum UnpackAlignment {
    One,
    Two,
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

#[derive(Debug, Clone)]
pub struct Unpack {
    alignment: Option<UnpackAlignment>,
    row_length: Option<i32>,
    image_height: Option<i32>,
    skip_pixels: Option<i32>,
    skip_rows: Option<i32>,
    skip_images: Option<i32>,
    flip_y: Option<bool>,
    premultiply_alpha: Option<bool>,
    colorspace_conversion: Option<bool>,
}

pub fn set_unpack<GLContext: HasContext>(gl: &GLContext, unpack: Option<&Unpack>) {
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
            unpack
                .and_then(|u| u.row_length)
                .unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_IMAGE_HEIGHT,
            unpack
                .and_then(|u| u.image_height)
                .unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_PIXELS,
            unpack
                .and_then(|u| u.skip_pixels)
                .unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_ROWS,
            unpack
                .and_then(|u| u.skip_rows)
                .unwrap_or_default(),
        );
        gl.pixel_store_i32(
            GL::UNPACK_SKIP_IMAGES,
            unpack
                .and_then(|u| u.skip_images)
                .unwrap_or_default(),
        );
    }
}

// generic one-use functions that can be created and pushed onto a stack for cleanup
// note: may be quicker to implement some 'cleanup' functions wrapping each function instead of having a variable array
pub struct DisposableStack<'a> {
    cleanup: Vec<Box<dyn FnOnce() + 'a>>,
}

impl<'a> DisposableStack<'a> {
    pub fn new() -> Self {
        Self {
            cleanup: Vec::new(),
        }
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

// A trait for interacting with referenced values managed elsewhere
pub trait WithValue<T: Debug> {
    // to erase the intermediate types and just deal with references we need to pass in functions so guards can be used properly
    // need to use dyn Fn so the trait is dyn-compatible
    fn with_value(&self, func: &dyn Fn(&T));
}

// literals can be used directly
impl<T: Debug> WithValue<T> for T {
    fn with_value(&self, func: &dyn Fn(&T)) {
        func(&self)
    }
}
