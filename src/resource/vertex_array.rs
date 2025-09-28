use crate::{resource::Resource, utils::BoxedError};
use glow::HasContext;

pub const DEFAULT_VERTEX_ARRAY: VertexArray = VertexArray {
    vertex_array: None,
    deleted: false,
};

pub struct VertexArray {
    pub vertex_array: Option<glow::VertexArray>,
    pub deleted: bool,
}

impl VertexArray {
    pub fn new(gl: &glow::Context) -> Result<Self, BoxedError> {
        let vertex_array = unsafe { gl.create_vertex_array()? };

        Ok(Self {
            vertex_array: Some(vertex_array),
            deleted: false,
        })
    }

    pub fn is_default(&self) -> bool {
        self.vertex_array.is_none()
    }
}

impl Resource for VertexArray {
    fn delete(&mut self, gl: &glow::Context) {
        // do not allow deletion of the default vertex array
        let Some(vertex_array) = self.vertex_array else {
            return;
        };

        unsafe { gl.delete_vertex_array(vertex_array) };

        self.deleted = true;
    }
}

impl Drop for VertexArray {
    fn drop(&mut self) {
        if !self.deleted && self.vertex_array.is_some() {
            eprintln!("Vertex array dropped without being deleted");
        }
    }
}
