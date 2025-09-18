use crate::{BoxedError, Resource};
use glow::HasContext;

pub struct TransformFeedback<GLContext: HasContext> {
    pub transform_feedback: GLContext::TransformFeedback,
    deleted: bool,
}

impl<GLContext: HasContext> TransformFeedback<GLContext> {
    pub fn new(gl: &GLContext) -> Result<Self, BoxedError> {
        let transform_feedback = unsafe { gl.create_transform_feedback()? };
        Ok(Self {
            transform_feedback,
            deleted: false,
        })
    }
}

impl<GLContext: HasContext> Resource<GLContext> for TransformFeedback<GLContext> {
    fn delete(&mut self, gl: &GLContext) {
        unsafe { gl.delete_transform_feedback(self.transform_feedback) };
        self.deleted = true;
    }
}

impl<GLContext: HasContext> Drop for TransformFeedback<GLContext> {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Transform feedback dropped without being deleted");
        }
    }
}
