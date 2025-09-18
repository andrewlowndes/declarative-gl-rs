use crate::{BoxedError, Resource};
use glow::HasContext;

pub struct VertexArray<GLContext: HasContext> {
    pub vertex_array: GLContext::VertexArray,
    deleted: bool,
}

impl<GLContext: HasContext> VertexArray<GLContext> {
    pub fn new(gl: &GLContext) -> Result<Self, BoxedError> {
        let vertex_array = unsafe { gl.create_vertex_array()? };
        Ok(Self {
            vertex_array,
            deleted: false,
        })
    }
}

impl<GLContext: HasContext> Resource<GLContext> for VertexArray<GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        unsafe { gl.delete_vertex_array(self.vertex_array) };
        self.deleted = true;
    }
}

impl<GLContext: HasContext> Drop for VertexArray<GLContext> {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Vertex array dropped without being deleted");
        }
    }
}
