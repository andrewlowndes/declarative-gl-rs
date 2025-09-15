use crate::BoxedError;
use glow::HasContext;
use std::sync::Arc;

pub struct VertexArray<GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub vertex_array: GLContext::VertexArray,
}

impl<GLContext: HasContext> VertexArray<GLContext> {
    pub fn new(gl: Arc<GLContext>) -> Result<Self, BoxedError> {
        let vertex_array = unsafe { gl.create_vertex_array()? };
        Ok(Self { gl, vertex_array })
    }
}

impl<GLContext: HasContext> Drop for VertexArray<GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_vertex_array(self.vertex_array) };
    }
}
