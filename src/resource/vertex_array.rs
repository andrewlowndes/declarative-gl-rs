use crate::{resource::Resource, utils::BoxedError};
use glow::HasContext;

pub struct VertexArray {
    pub vertex_array: glow::VertexArray,
    deleted: bool,
}

impl VertexArray {
    pub fn new(gl: &glow::Context) -> Result<Self, BoxedError> {
        let vertex_array = unsafe { gl.create_vertex_array()? };
        Ok(Self {
            vertex_array,
            deleted: false,
        })
    }
}

impl Resource for VertexArray {
    fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_vertex_array(self.vertex_array) };
        self.deleted = true;
    }
}

impl Drop for VertexArray {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Vertex array dropped without being deleted");
        }
    }
}
