use crate::{BoxedError, Resource};
use glow::HasContext;

pub struct VertexArray<GLContext: HasContext> {
    pub vertex_array: GLContext::VertexArray,
}

impl<GLContext: HasContext> VertexArray<GLContext> {
    pub fn new(gl: &GLContext) -> Result<Self, BoxedError> {
        let vertex_array = unsafe { gl.create_vertex_array()? };
        Ok(Self { vertex_array })
    }
}

impl<GLContext: HasContext> Resource<GLContext> for VertexArray<GLContext> {
    fn delete(&self, gl: &GLContext) {
        unsafe { gl.delete_vertex_array(self.vertex_array) };
    }
}
